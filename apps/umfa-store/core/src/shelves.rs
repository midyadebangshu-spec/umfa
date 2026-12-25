//! Apps arranged for a screen: what is installed, by where it came from, and what
//! is like the app being looked at.

use crate::{row, size, ubuntu, App, Catalogue, Source};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// Came with the system and is for looking after it: folded away in Installed.
/// Only Ubuntu's and Snap's: what a person chose from elsewhere stays in view.
fn system_tool(app: &App, from: Source) -> bool {
    matches!(from, Source::Ubuntu | Source::Snap)
        && app.categories.iter().any(|c| matches!(c.as_str(), "System" | "Settings" | "Monitor" | "PackageManager" | "Core"))
}

/// The bytes on disk. `disk` holds them by id, and by "deb:<package>" mark
fn on_disk(app: &App, from: Source, disk: &HashMap<String, u64>) -> u64 {
    let package = || disk.get(&ubuntu::mark(&app.package));
    let found = match from {
        Source::Ubuntu | Source::Repository => package(),
        _ => disk.get(&app.id).or_else(package),
    };
    found.copied().unwrap_or(0)
}

/// {"groups": [{"title", "rows"}], "system": rows, "count"}
pub fn installed_shelves(catalogue: &Catalogue, installed: &HashSet<String>, disk: &HashMap<String, u64>) -> Value {
    const TITLES: [&str; 4] = ["From Flathub", "From Ubuntu", "From the Snap Store", "Added by you"];
    let mut listed: Vec<usize> = (0..catalogue.apps.len()).filter(|&i| catalogue.apps[i].is_installed(installed)).collect();
    listed.sort_by_key(|&i| catalogue.apps[i].name.to_lowercase());
    let mut groups: [Vec<Value>; 4] = Default::default();
    let mut system = Vec::new();
    for &i in &listed {
        let app = &catalogue.apps[i];
        let from = app.sources().into_iter().find(|&s| app.installed_from(s, installed)).unwrap_or(app.source);
        let mut entry = row(catalogue, i, installed);
        entry["size"] = json!(size::words(on_disk(app, from, disk)));
        if system_tool(app, from) {
            system.push(entry);
            continue;
        }
        groups[match from {
            Source::Flathub => 0,
            Source::Ubuntu => 1,
            Source::Snap => 2,
            Source::File | Source::GitHub | Source::Repository => 3,
        }]
        .push(entry);
    }
    let groups: Vec<Value> = TITLES.iter().zip(groups)
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(title, rows)| json!({ "title": title, "rows": rows }))
        .collect();
    json!({ "groups": groups, "system": system, "count": listed.len() })
}

/// Up to four apps of the same kinds, the closest first. Which toolkit an app is
/// made with says nothing about its kind.
pub fn similar(catalogue: &Catalogue, index: usize, installed: &HashSet<String>) -> Vec<Value> {
    let kinds = |app: &App| -> HashSet<String> {
        app.categories.iter()
            .filter(|c| !matches!(c.as_str(), "GTK" | "Qt" | "KDE" | "GNOME" | "Application" | "Utility"))
            .cloned()
            .collect()
    };
    let wanted = kinds(&catalogue.apps[index]);
    if wanted.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(usize, usize)> = catalogue.apps.iter().enumerate()
        .filter(|&(i, app)| i != index && app.source == Source::Flathub && !app.is_installed(installed))
        .map(|(i, app)| {
            let have = kinds(app);
            let shared = wanted.intersection(&have).count();
            // Out of ten: how much the two overlap
            (shared * 10 / wanted.union(&have).count().max(1), i)
        })
        .filter(|&(score, _)| score > 0)
        .collect();
    found.sort_by_key(|&(score, i)| {
        let app = &catalogue.apps[i];
        (std::cmp::Reverse(score), !app.verified, app.screenshots.is_empty(), std::cmp::Reverse(app.released))
    });
    found.into_iter().take(4).map(|(_, i)| row(catalogue, i, installed)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, source: Source, categories: &[&str]) -> App {
        App {
            id: id.into(),
            name: id.into(),
            package: id.into(),
            source,
            categories: categories.iter().map(|c| c.to_string()).collect(),
            ..App::default()
        }
    }

    #[test]
    fn groups_what_is_installed_and_folds_system_tools() {
        let all = Catalogue::new(
            vec![
                app("paint", Source::Ubuntu, &["Graphics"]),
                app("monitor", Source::Ubuntu, &["System"]),
                app("disks", Source::Flathub, &["System"]),
                app("absent", Source::Flathub, &["Game"]),
            ],
            Default::default(),
        );
        let have: HashSet<String> = ["deb:paint", "deb:monitor", "disks"].map(String::from).into();
        let disk: HashMap<String, u64> = [("deb:paint".to_string(), 3_000_000), ("disks".to_string(), 2_000_000_000)].into();
        let shelves = installed_shelves(&all, &have, &disk);
        assert_eq!(shelves["groups"][0]["rows"][0]["size"], "2.0 GB");
        assert_eq!(shelves["groups"][1]["rows"][0]["size"], "3 MB");
        let titles: Vec<&str> = shelves["groups"].as_array().unwrap().iter().map(|g| g["title"].as_str().unwrap()).collect();
        assert_eq!(titles, ["From Flathub", "From Ubuntu"]);
        assert_eq!(shelves["system"].as_array().unwrap().len(), 1);
        assert_eq!(shelves["system"][0]["id"], "monitor");
        assert_eq!(shelves["count"], 3);
    }

    #[test]
    fn finds_apps_of_the_same_kind() {
        let all = Catalogue::new(
            vec![
                app("sky", Source::Flathub, &["Science", "Astronomy", "Qt"]),
                app("stars", Source::Flathub, &["Science", "Astronomy"]),
                app("maths", Source::Flathub, &["Science", "Math"]),
                app("toolkit-only", Source::Flathub, &["Qt"]),
            ],
            Default::default(),
        );
        let ids: Vec<Value> = similar(&all, 0, &HashSet::new()).iter().map(|r| r["id"].clone()).collect();
        assert_eq!(ids, ["stars", "maths"]);
    }
}
