//! Ubuntu's own apps (.deb packages). Ubuntu's list of them is on the computer
//! already, in the YAML form of AppStream; `appstreamcli` turns it into the XML
//! the store reads. The result is kept in the cache until the list changes.

use crate::{read_catalogue, App, Catalogue, Source};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where apt's app lists and their icons are
pub const DATA: &str = "/var/lib/swcatalog";
const STATUS: &str = "/var/lib/dpkg/status";

/// These packages only install a Snap, which Umfa does not have
const SNAP_SHIMS: [&str; 3] = ["firefox", "thunderbird", "chromium-browser"];

/// An installed package is noted as "deb:<name>" beside the Flatpak ids
pub fn mark(package: &str) -> String {
    format!("deb:{package}")
}

/// Marks for every installed package, read from dpkg's own record
pub fn installed_marks(status: &str) -> HashSet<String> {
    status
        .split("\n\n")
        .filter(|block| block.lines().any(|l| l.starts_with("Status:") && l.ends_with(" ok installed")))
        .filter_map(|block| block.lines().find_map(|l| l.strip_prefix("Package: ")))
        .map(mark)
        .collect()
}

/// Bytes on disk of every installed package, under its mark
pub fn package_sizes(status: &str) -> HashMap<String, u64> {
    status
        .split("\n\n")
        .filter(|block| block.lines().any(|l| l.starts_with("Status:") && l.ends_with(" ok installed")))
        .filter_map(|block| {
            let field = |name: &str| block.lines().find_map(|l| l.strip_prefix(name));
            let kilobytes: u64 = field("Installed-Size: ")?.trim().parse().ok()?;
            Some((mark(field("Package: ")?), kilobytes * 1024))
        })
        .collect()
}

pub fn installed_sizes() -> HashMap<String, u64> {
    fs::read_to_string(STATUS).map(|s| package_sizes(&s)).unwrap_or_default()
}

pub fn installed() -> HashSet<String> {
    fs::read_to_string(STATUS).map(|s| installed_marks(&s)).unwrap_or_default()
}

fn newer(than: &Path, file: &Path) -> bool {
    let age = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    matches!((age(file), age(than)), (Some(a), Some(b)) if a >= b)
}

/// The lists as XML, converting those that changed since last time
fn converted(data: &Path, cache: &Path) -> Vec<PathBuf> {
    let Ok(lists) = fs::read_dir(data.join("yaml")) else { return Vec::new() };
    let _ = fs::create_dir_all(cache);
    let mut found = Vec::new();
    for list in lists.flatten().map(|l| l.path()) {
        let Some(name) = list.file_name().and_then(|n| n.to_str()).and_then(|n| n.split(".yml").next()) else { continue };
        // Backports are only installed when asked for by name, so they are not offered
        if name.contains("-backports_") {
            continue;
        }
        let xml = cache.join(format!("{name}.xml"));
        if !newer(&list, &xml) {
            // Written beside, then moved, so a stopped conversion leaves no half file
            let part = cache.join(format!("{name}.part.xml"));
            let done = Command::new("appstreamcli")
                .args(["convert", "--format=xml"])
                .arg(&list)
                .arg(&part)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            if !done.is_ok_and(|s| s.success()) || fs::rename(&part, &xml).is_err() {
                continue;
            }
        }
        found.push(xml);
    }
    found.sort();
    found
}

/// What an app can be matched by: its id and the ids it says it also goes by
fn keys(app: &App) -> impl Iterator<Item = String> + '_ {
    std::iter::once(&app.id).chain(&app.provides).map(|id| id.trim_end_matches(".desktop").to_lowercase())
}

fn icon_file(data: &Path, app: &App) -> PathBuf {
    // Both names come from the list: neither may wander out of the icon folder
    if app.icon.is_empty() || app.icon.contains('/') || app.origin.is_empty() || app.origin.contains(['/', '.']) {
        return PathBuf::new();
    }
    let folder = data.join("icons").join(&app.origin);
    ["128x128", "64x64@2", "64x64", "48x48"]
        .iter()
        .map(|size| folder.join(size).join(&app.icon))
        .find(|p| p.is_file())
        .unwrap_or_default()
}

/// Ubuntu's apps, one of each. Slow the first time: call it from a thread.
pub fn load(data: &Path, cache: &Path, lang: &str) -> Vec<App> {
    let mut apps: Vec<App> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for list in converted(data, cache) {
        let Ok(file) = fs::File::open(list) else { continue };
        let Ok(found) = read_catalogue(BufReader::with_capacity(1 << 16, file), lang) else { continue };
        for mut app in found {
            if app.package.is_empty() || SNAP_SHIMS.contains(&app.package.as_str()) {
                continue;
            }
            app.source = Source::Ubuntu;
            app.bundle.clear();
            app.package_version = app.version.clone();
            app.icon_file = icon_file(data, &app);
            // The release, its updates and its security fixes can all list it
            match seen.get(&app.id) {
                Some(&at) if apps[at].released >= app.released => {}
                Some(&at) => apps[at] = app,
                None => {
                    seen.insert(app.id.clone(), apps.len());
                    apps.push(app);
                }
            }
        }
    }
    one_per_menu_entry(apps)
}

/// An app renamed between two releases is listed under both ids. Its package
/// and menu entry stay the same: keep the newer, longer kind of id.
fn one_per_menu_entry(mut apps: Vec<App>) -> Vec<App> {
    let parts = |app: &App| app.id.matches('.').count();
    apps.sort_by_cached_key(|app| (app.package.clone(), app.launcher.clone(), std::cmp::Reverse(parts(app)), app.id.clone()));
    apps.dedup_by(|a, b| !a.launcher.is_empty() && a.package == b.package && a.launcher == b.launcher);
    apps
}

/// Adds Ubuntu's apps to Flathub's: an app both have is shown once, with a
/// choice of source
pub fn merge(catalogue: &mut Catalogue, debs: Vec<App>) {
    let mut known: HashMap<String, usize> = HashMap::new();
    for (at, app) in catalogue.apps.iter().enumerate() {
        for key in keys(app) {
            known.entry(key).or_insert(at);
        }
    }
    for deb in debs {
        let same = keys(&deb).find_map(|key| known.get(&key).copied());
        match same {
            Some(at) if catalogue.apps[at].source == Source::Flathub && catalogue.apps[at].package.is_empty() => {
                let app = &mut catalogue.apps[at];
                app.package = deb.package;
                app.package_version = deb.package_version;
                app.launcher = deb.launcher;
            }
            // Another package of an app already listed: leave it at one
            Some(_) => {}
            None => catalogue.apps.push(deb),
        }
    }
}

/// The menu entry a package brought, for opening an app the lists do not describe
pub fn desktop_file_of(package: &str) -> Option<std::path::PathBuf> {
    if package.is_empty() || package.contains('/') {
        return None;
    }
    let info = std::path::Path::new("/var/lib/dpkg/info");
    let list = [format!("{package}.list"), format!("{package}:amd64.list"), format!("{package}:arm64.list")]
        .iter()
        .find_map(|file| std::fs::read_to_string(info.join(file)).ok())?;
    list.lines()
        .filter(|l| l.starts_with("/usr/share/applications/") && l.ends_with(".desktop"))
        .map(std::path::PathBuf::from)
        // One that is shown in the menu
        .find(|p| std::fs::read_to_string(p).is_ok_and(|t| !t.contains("NoDisplay=true")))
}

#[cfg(test)]
mod renamed {
    use super::*;

    #[test]
    fn a_renamed_app_is_listed_once() {
        let app = |id: &str, launcher: &str| App { id: id.into(), package: "scan".into(), launcher: launcher.into(), ..App::default() };
        let kept = one_per_menu_entry(vec![
            app("scan.desktop", "scan.desktop"),
            app("org.gnome.Scan", "scan.desktop"),
            app("other", "other.desktop"),
            app("bare-a", ""),
            app("bare-b", ""),
        ]);
        let mut ids: Vec<&str> = kept.iter().map(|a| a.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["bare-a", "bare-b", "org.gnome.Scan", "other"]);
    }
}
