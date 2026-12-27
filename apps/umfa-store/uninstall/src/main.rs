//! "Uninstall" on a right click, in the Apps menu and on the deck.
//!
//!     umfa-uninstall <the app's menu entry>
//!
//! It asks first. Ubuntu's packages and Flatpak apps are removed as the Store
//! removes them, and nothing that would take something else with it is. Files in
//! the Home folder stay.

use std::path::Path;
use std::process::{Command, ExitCode};
use umfa_search_core as system;
use umfa_store_core::files::Library;
use umfa_store_install::{self as flatpak, packagekit, Cancellable};

#[derive(Debug, PartialEq)]
enum What {
    Flatpak(String),
    /// Ubuntu's package, and what else in the menu comes with it
    Package { name: String, others: Vec<String> },
    /// An AppImage the Store added, by the name it is kept under
    AppImage(String),
}

const NEEDED: &str = "Umfa needs this one, so it cannot be uninstalled.";

/// Packages the desktop is made of, whatever their menu entries are called
fn needed(package: &str) -> bool {
    ["dolphin", "systemsettings", "kde-spectacle", "plasma-desktop", "plasma-workspace"].contains(&package)
        || package.starts_with("kwin")
        || package.starts_with("sddm")
}

/// "firefox: /usr/share/applications/firefox.desktop", as `dpkg-query -S` says it
fn owner(said: &str) -> Option<&str> {
    let line = said.lines().find(|l| !l.starts_with("diversion "))?;
    let (packages, _) = line.split_once(": ")?;
    let name = packages.split([',', ':']).next()?.trim();
    (!name.is_empty()).then_some(name)
}

fn ask_dpkg(args: &[&str]) -> Option<String> {
    let done = Command::new("dpkg-query").args(args).output().ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

fn name_in(file: &str) -> Option<String> {
    let lang = std::env::var("LANG").unwrap_or_default();
    let lang = lang.split(['_', '.']).next().unwrap_or_default();
    let text = std::fs::read_to_string(file).ok()?;
    system::parse_desktop(&text, file, lang).map(|entry| entry.name)
}

/// What is to be removed for the app whose menu entry is `file`
fn find(file: &str, home: &Path) -> Result<What, String> {
    let path = Path::new(file);
    if !system::removable(path, home) {
        return Err(NEEDED.into());
    }
    let text = std::fs::read_to_string(path).map_err(|_| "That app is no longer installed.")?;
    let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    if path.starts_with(home.join(".local/share/applications")) {
        return Ok(What::AppImage(id.trim_start_matches("umfa-appimage-").to_string()));
    }
    if file.contains("/flatpak/exports/") {
        // An app can add entries of other names: the entry says whose it is
        let app = text.lines().find_map(|l| l.strip_prefix("X-Flatpak=")).map_or(id, str::trim);
        return Ok(What::Flatpak(app.to_string()));
    }
    let said = ask_dpkg(&["-S", file]);
    let name = said.as_deref().and_then(owner).ok_or("The system did not install this app, so it cannot remove it.")?;
    if needed(name) {
        return Err(NEEDED.into());
    }
    let others = ask_dpkg(&["-L", name])
        .unwrap_or_default()
        .lines()
        .filter(|l| *l != file && l.starts_with("/usr/share/applications/") && l.ends_with(".desktop"))
        .filter_map(name_in)
        .collect();
    Ok(What::Package { name: name.to_string(), others })
}

fn question(app: &str, what: &What) -> String {
    let mut text = format!("Uninstall {app}?\n\nThe files in your Home folder stay.");
    if let What::Package { others, .. } = what {
        if !others.is_empty() {
            text.push_str(&format!("\nThis also removes: {}.", others.join(", ")));
        }
    }
    text
}

/// The desktop's own message box
fn kdialog(args: &[&str]) -> bool {
    Command::new("kdialog").args(["--title", "Uninstall"]).args(args).status().is_ok_and(|s| s.success())
}

fn remove(what: &What) -> Result<(), flatpak::Failure> {
    let cancel = Cancellable::new();
    match what {
        What::Flatpak(id) => flatpak::remove(id, &cancel, |_| {}),
        What::Package { name, .. } => {
            packagekit::remove(name, &cancel, |_| {})?;
            // A .deb the Store took from a file is noted down there
            let library = Library::of_this_user();
            for (app, _) in library.apps(&Default::default()) {
                if &app.package == name {
                    let _ = library.forget(app.id.trim_start_matches("file."));
                }
            }
            Ok(())
        }
        What::AppImage(slug) => Library::of_this_user()
            .forget(slug)
            .map_err(|e| flatpak::Failure { cancelled: false, message: format!("Could not delete it: {e}") }),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file] = args.as_slice() else {
        eprintln!("usage: umfa-uninstall <menu entry>");
        return ExitCode::FAILURE;
    };
    let what = match find(file, &system::home()) {
        Ok(what) => what,
        Err(why) => {
            kdialog(&["--sorry", &why]);
            return ExitCode::FAILURE;
        }
    };
    let app = name_in(file).unwrap_or_else(|| "this app".into());
    // Anything but a clear yes, a box that cannot be shown included, removes nothing
    if !kdialog(&["--warningcontinuecancel", &question(&app, &what), "--continue-label", "Uninstall"]) {
        return ExitCode::SUCCESS;
    }
    match remove(&what) {
        Ok(()) => {
            kdialog(&["--passivepopup", &format!("{app} was removed."), "6"]);
            ExitCode::SUCCESS
        }
        // The password box was closed
        Err(failure) if failure.cancelled => ExitCode::SUCCESS,
        Err(failure) => {
            kdialog(&["--error", &format!("Could not remove {app}. {}", failure.message)]);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_who_owns_a_file() {
        assert_eq!(owner("firefox: /usr/share/applications/firefox.desktop\n"), Some("firefox"));
        assert_eq!(owner("wine:i386: /a\n"), Some("wine"));
        assert_eq!(owner("diversion by x from: /a\nnano, vim: /a\n"), Some("nano"));
        assert_eq!(owner(""), None);
    }

    #[test]
    fn refuses_what_umfa_needs() {
        let home = Path::new("/home/a");
        assert_eq!(find("/usr/share/applications/org.kde.dolphin.desktop", home), Err(NEEDED.to_string()));
        assert_eq!(find("/etc/passwd", home), Err(NEEDED.to_string()));
        assert!(needed("kwin-x11") && needed("plasma-workspace") && !needed("firefox"));
        let text = question("Wine", &What::Package { name: "wine".into(), others: vec!["Regedit".into()] });
        assert!(text.starts_with("Uninstall Wine?") && text.ends_with("This also removes: Regedit."), "{text}");
    }
}
