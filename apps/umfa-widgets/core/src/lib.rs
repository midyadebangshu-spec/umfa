//! The desktop widgets there are, and putting one on the home screen. No Qt.
//!
//! A widget appears in the Widgets app once its `metadata.json` says how to
//! show it, so a new one needs nothing changed here:
//!
//! ```text
//!     "X-Umfa-Widget": {
//!         "title": "Clock", "about": "Time and date",
//!         "view": "ClockView.qml",          in contents/ui, plain QtQuick
//!         "order": 10,
//!         "sizes": [["S", 120, 120], ["M", 252, 136]]
//!     }
//! ```

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Size {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Widget {
    pub id: String,
    pub title: String,
    pub about: String,
    /// The file that draws it
    pub view: PathBuf,
    pub order: i64,
    pub sizes: Vec<Size>,
}

/// Ids go into the script sent to Plasma, so only plain ones are taken
fn plain(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
}

pub fn read(folder: &Path) -> Option<Widget> {
    let meta: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("metadata.json")).ok()?).ok()?;
    let mark = &meta["X-Umfa-Widget"];
    let id = meta["KPlugin"]["Id"].as_str().filter(|id| plain(id))?;
    let view = mark["view"].as_str().filter(|v| plain(v))?;
    let view = folder.join("contents/ui").join(view);
    let sizes: Vec<Size> = mark["sizes"]
        .as_array()?
        .iter()
        .filter_map(|s| {
            let number = |i: usize| s[i].as_u64().filter(|n| (1..=4000).contains(n)).map(|n| n as u32);
            Some(Size { name: s[0].as_str()?.to_string(), width: number(1)?, height: number(2)? })
        })
        .collect();
    if sizes.is_empty() || !view.is_file() {
        return None;
    }
    Some(Widget {
        id: id.to_string(),
        title: mark["title"].as_str().unwrap_or(id).to_string(),
        about: mark["about"].as_str().unwrap_or("").to_string(),
        view,
        order: mark["order"].as_i64().unwrap_or(i64::MAX),
        sizes,
    })
}

/// Every marked widget in `folders`; the first folder to have one wins
pub fn find(folders: &[PathBuf]) -> Vec<Widget> {
    let mut found: Vec<Widget> = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else { continue };
        for widget in entries.flatten().filter_map(|e| read(&e.path())) {
            if !found.iter().any(|w| w.id == widget.id) {
                found.push(widget);
            }
        }
    }
    found.sort_by(|a, b| (a.order, &a.title).cmp(&(b.order, &b.title)));
    found
}

/// Where Plasma looks for widgets; `UMFA_WIDGETS_DIR` replaces them for trying out
pub fn folders() -> Vec<PathBuf> {
    if let Some(dir) = std::env::var_os("UMFA_WIDGETS_DIR") {
        return vec![dir.into()];
    }
    let mine = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")));
    let all = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    mine.into_iter()
        .chain(all.split(':').filter(|d| !d.is_empty()).map(PathBuf::from))
        .map(|d| d.join("plasma/plasmoids"))
        .collect()
}

/// Plasma's own script language: put the widget in the first free place on the
/// home screen, reading from the top left, clear of the panel.
pub fn script(id: &str, size: &Size) -> Result<String, String> {
    if !plain(id) {
        return Err("Not a widget".into());
    }
    let (w, h) = (size.width, size.height);
    Ok(format!(
        r#"var desk = desktopsForActivity(currentActivity())[0];
var screen = typeof screenGeometry === "function" ? screenGeometry(desk.screen) : {{ width: 1280, height: 720 }};
var taken = desk.widgets().map(function (widget) {{ return widget.geometry; }});
function free(x, y) {{
    return taken.every(function (t) {{
        return x + {w} + 12 <= t.x || t.x + t.width + 12 <= x || y + {h} + 12 <= t.y || t.y + t.height + 12 <= y;
    }});
}}
var spot = null;
for (var y = 40; spot === null && y + {h} <= screen.height - 90; y += 12) {{
    for (var x = 40; spot === null && x + {w} <= screen.width - 40; x += 12) {{
        if (free(x, y)) spot = [x, y];
    }}
}}
if (spot === null) spot = [40, 40];
desk.addWidget("{id}", spot[0], spot[1], {w}, {h});
print("umfa-added");"#
    ))
}

pub fn add(id: &str, size: &Size) -> Result<(), String> {
    let out = Command::new("dbus-send")
        .args(["--session", "--print-reply", "--dest=org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript"])
        .arg(format!("string:{}", script(id, size)?))
        .output()
        .map_err(|e| format!("The home screen could not be asked: {e}"))?;
    if out.status.success() && String::from_utf8_lossy(&out.stdout).contains("umfa-added") {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(if said.contains("locked") {
        "Widgets are locked. Unlock them from the home screen's menu".into()
    } else {
        "The home screen did not take the widget".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let dir = std::env::temp_dir().join(format!("umfa-widgets-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }
        fn widget(&self, id: &str, mark: &str) {
            let ui = self.0.join(id).join("contents/ui");
            fs::create_dir_all(&ui).unwrap();
            fs::write(ui.join("View.qml"), "").unwrap();
            fs::write(self.0.join(id).join("metadata.json"), format!(r#"{{"KPlugin": {{"Id": "{id}"}}{mark}}}"#)).unwrap();
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const MARK: &str = r#", "X-Umfa-Widget": {"title": "B", "view": "View.qml", "order": 2, "sizes": [["S", 10, 20], ["bad"]]}"#;

    #[test]
    fn only_marked_widgets_with_a_view_and_a_size_are_listed_in_order() {
        let dir = Dir::new("find");
        dir.widget("org.umfa.b", MARK);
        dir.widget("org.umfa.a", &MARK.replace("\"B\"", "\"A\"").replace("2,", "1,"));
        dir.widget("org.umfa.panel", "");
        dir.widget("org.umfa.gone", &MARK.replace("View.qml", "Gone.qml"));
        dir.widget("org.umfa.flat", &MARK.replace("[\"S\", 10, 20], ", ""));
        let found = find(&[dir.0.clone(), dir.0.clone()]);
        assert_eq!(found.iter().map(|w| w.title.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert_eq!(found[1].sizes, [Size { name: "S".into(), width: 10, height: 20 }]);
    }

    #[test]
    fn a_strange_name_never_reaches_the_script() {
        let size = Size { name: "S".into(), width: 1, height: 1 };
        assert!(script("x\"); panels()[0].remove(); (\"", &size).is_err());
        assert!(script("org.umfa.clock", &size).unwrap().contains("desk.addWidget(\"org.umfa.clock\", spot[0], spot[1], 1, 1);"));
        let dir = Dir::new("strange");
        dir.widget("org.umfa.ok", &MARK.replace("View.qml", "../View.qml"));
        assert!(find(&[dir.0.clone()]).is_empty());
    }
}
