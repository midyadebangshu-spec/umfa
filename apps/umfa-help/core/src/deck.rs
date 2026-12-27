//! "Get help" and "Uninstall" on the deck's icons. Plasma builds that menu from each app's own
//! menu entry, which updates write over. So copies with one action more are kept
//! in a folder of their own, which the desktop reads before the originals
//! (`overlay/etc/xdg/plasma-workspace/env/umfa-deck.sh`).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use umfa_search_core::removable;

/// Where apps put their menu entries; an earlier folder wins, as in the menu
pub const SOURCES: [&str; 3] = ["/var/lib/flatpak/exports/share/applications", "/usr/local/share/applications", "/usr/share/applications"];
/// Where the copies go
pub const MADE: &str = "/var/lib/umfa/deck/applications";

const ACTION: &str = "umfa-help";
const UNINSTALL: &str = "umfa-uninstall";
const GROUP: &str = "[Desktop Entry]";

/// The entry with "Get help" added, and "Uninstall" for an app that can be, or
/// nothing for one the deck never shows. `file` is where the entry is
pub fn with_actions(text: &str, file: &Path) -> Option<String> {
    let id = file.file_name()?.to_str()?.strip_suffix(".desktop")?;
    // The id goes into a command line: plain names only
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if !plain || id == "org.umfa.help" || text.contains(&format!("[Desktop Action {ACTION}]")) {
        return None;
    }
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let start = lines.iter().position(|l| l.trim() == GROUP)? + 1;
    let end = lines[start..].iter().position(|l| l.starts_with('[')).map_or(lines.len(), |at| start + at);
    let key = |line: &str| line.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string()));
    let entry: BTreeMap<String, String> = lines[start..end].iter().filter_map(|l| key(l)).collect();
    let is = |name: &str, what: &str| entry.get(name).is_some_and(|v| v == what);
    let names_kde = |name: &str| entry.get(name).map(|v| v.split(';').any(|d| d == "KDE"));
    if !is("Type", "Application") || !entry.contains_key("Exec") || is("NoDisplay", "true") || is("Hidden", "true")
        || names_kde("OnlyShowIn") == Some(false) || names_kde("NotShowIn") == Some(true)
    {
        return None;
    }
    let remove = removable(file, &umfa_search_core::home());
    let added = if remove { format!("{ACTION};{UNINSTALL};") } else { format!("{ACTION};") };
    match (start..end).find(|&at| key(&lines[at]).is_some_and(|(k, _)| k == "Actions")) {
        Some(at) => {
            let before = lines[at].trim_end().trim_end_matches(';').to_string();
            let join = if before.ends_with('=') { "" } else { ";" };
            lines[at] = format!("{before}{join}{added}");
        }
        None => lines.insert(start, format!("Actions={added}")),
    }
    // Started over D-Bus, the app would be asked to do an action it has never heard of
    lines.retain(|l| key(l).map_or(true, |(k, _)| k != "DBusActivatable"));
    lines.extend([
        String::new(),
        format!("[Desktop Action {ACTION}]"),
        "Name=Get help".into(),
        "Icon=umfa-help".into(),
        format!("Exec=umfa-help --about=apps:{id}"),
    ]);
    if remove {
        lines.extend([
            String::new(),
            format!("[Desktop Action {UNINSTALL}]"),
            "Name=Uninstall".into(),
            "Icon=edit-delete".into(),
            format!("Exec=umfa-uninstall {}", file.display()),
        ]);
    }
    Some(lines.join("\n") + "\n")
}

/// Makes `made` hold a copy for every app in `sources`, and nothing else.
/// Only what differs is written, so the desktop is not told of changes that are none
pub fn make(sources: &[&Path], made: &Path) -> io::Result<usize> {
    let mut seen = HashSet::new();
    let mut wanted = BTreeMap::new();
    for folder in sources {
        for file in fs::read_dir(folder).into_iter().flatten().flatten() {
            let Some(name) = file.file_name().to_str().map(str::to_string) else { continue };
            if !name.ends_with(".desktop") {
                continue;
            }
            // The first of a name wins, even when it is one that is not shown
            if !seen.insert(name.clone()) {
                continue;
            }
            if let Some(copy) = fs::read_to_string(file.path()).ok().and_then(|text| with_actions(&text, &file.path())) {
                wanted.insert(name, copy);
            }
        }
    }
    fs::create_dir_all(made)?;
    for old in fs::read_dir(made)?.flatten() {
        if !old.file_name().to_str().is_some_and(|name| wanted.contains_key(name)) {
            fs::remove_file(old.path())?;
        }
    }
    for (name, copy) in &wanted {
        let to = made.join(name);
        if fs::read_to_string(&to).is_ok_and(|now| now == *copy) {
            continue;
        }
        // Written beside, then moved, so half a file is never read
        let part = made.join(format!(".{name}.new"));
        fs::write(&part, copy)?;
        fs::set_permissions(&part, fs::Permissions::from_mode(0o644))?;
        fs::rename(&part, &to)?;
    }
    Ok(wanted.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = "[Desktop Entry]\nType=Application\nName=Files\nExec=files %U\n";

    /// An entry that stands where nothing can be uninstalled
    fn with_help(text: &str, id: &str) -> Option<String> {
        with_actions(text, Path::new(&format!("/somewhere/{id}.desktop")))
    }

    #[test]
    fn adds_one_action_and_keeps_the_others() {
        let new = with_help(APP, "org.kde.dolphin").unwrap();
        assert!(new.starts_with("[Desktop Entry]\nActions=umfa-help;\nType=Application\n"), "{new}");
        assert!(new.ends_with("[Desktop Action umfa-help]\nName=Get help\nIcon=umfa-help\nExec=umfa-help --about=apps:org.kde.dolphin\n"));
        assert_eq!(with_help(&new, "org.kde.dolphin"), None);

        let has = "[Desktop Entry]\nType=Application\nExec=x\nDBusActivatable=true\nActions=new-window\n\n[Desktop Action new-window]\nName=New\nExec=x -n\n";
        let new = with_help(has, "firefox").unwrap();
        assert!(new.contains("\nActions=new-window;umfa-help;\n") && new.contains("[Desktop Action new-window]") && !new.contains("DBusActivatable"), "{new}");
        assert!(with_help("[Desktop Entry]\nType=Application\nExec=x\nActions=\n", "a").unwrap().contains("\nActions=umfa-help;\n"));
    }

    #[test]
    fn leaves_alone_what_the_deck_never_shows() {
        for extra in ["NoDisplay=true\n", "Hidden=true\n", "OnlyShowIn=GNOME;\n", "NotShowIn=KDE;\n"] {
            assert_eq!(with_help(&format!("{APP}{extra}"), "a"), None, "{extra}");
        }
        assert!(with_help(&format!("{APP}OnlyShowIn=GNOME;KDE;\n"), "a").is_some());
        assert_eq!(with_help("[Desktop Entry]\nType=Link\nExec=x\n", "a"), None);
        assert_eq!(with_help("[Desktop Entry]\nType=Application\n", "a"), None);
        assert_eq!(with_help(APP, "org.umfa.help"), None);
        // Nothing that could say more than a name to the command line
        assert_eq!(with_help(APP, "a b;reboot"), None);
    }

    #[test]
    fn offers_uninstall_for_an_app_that_can_be() {
        let new = with_actions(APP, Path::new("/usr/share/applications/firefox.desktop")).unwrap();
        assert!(new.contains("\nActions=umfa-help;umfa-uninstall;\n"), "{new}");
        assert!(new.ends_with("[Desktop Action umfa-uninstall]\nName=Uninstall\nIcon=edit-delete\nExec=umfa-uninstall /usr/share/applications/firefox.desktop\n"));
        let kept = with_actions(APP, Path::new("/usr/share/applications/org.kde.dolphin.desktop")).unwrap();
        assert!(kept.contains("Get help") && !kept.contains("Uninstall"), "{kept}");
    }

    #[test]
    fn keeps_the_copies_in_step_with_the_apps() {
        let top = std::env::temp_dir().join(format!("umfa-deck-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let (first, second, made) = (top.join("first"), top.join("second"), top.join("made"));
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::write(first.join("a.desktop"), APP).unwrap();
        fs::write(second.join("a.desktop"), APP.replace("Files", "Other")).unwrap();
        fs::write(second.join("b.desktop"), APP).unwrap();
        fs::write(first.join("hidden.desktop"), format!("{APP}NoDisplay=true\n")).unwrap();
        fs::write(second.join("hidden.desktop"), APP).unwrap();
        let sources = [first.as_path(), second.as_path()];
        assert_eq!(make(&sources, &made).unwrap(), 2);
        assert!(fs::read_to_string(made.join("a.desktop")).unwrap().contains("Name=Files"));
        assert!(!made.join("hidden.desktop").exists());
        // An app removed takes its copy with it
        fs::remove_file(second.join("b.desktop")).unwrap();
        assert_eq!(make(&sources, &made).unwrap(), 1);
        assert!(!made.join("b.desktop").exists() && made.join("a.desktop").exists());
        assert_eq!(fs::read_dir(&made).unwrap().count(), 1);
        fs::remove_dir_all(top).unwrap();
    }
}
