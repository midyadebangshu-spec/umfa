//! Software repositories the person added. The files it writes are all named
//! "umfa-<name>", and it touches no others. Writing needs root (see main.rs);
//! everything given to it is checked here first.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCES: &str = "etc/apt/sources.list.d";
const KEYS: &str = "etc/apt/keyrings";
const PINS: &str = "etc/apt/preferences.d";
pub const KEY_LIMIT: usize = 200_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Repository {
    pub name: String,
    pub address: String,
    pub suite: String,
    /// Empty for a repository without components, whose suite ends in "/"
    pub components: Vec<String>,
}

fn only(text: &str, extra: &str) -> bool {
    !text.is_empty() && text.len() <= 200 && !text.starts_with('-') && text.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// A short name made from the address: the site, then a few digits from the
/// whole of it, so that two sources on one site do not share files
pub fn name_for(address: &str) -> String {
    let site: String = host(address).chars().take(30).map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    // FNV-1a
    let digits = address.trim_end_matches('/').bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    format!("{}-{:06x}", site.trim_matches('-'), digits & 0xff_ffff)
}

pub fn check(repo: &Repository) -> Result<(), &'static str> {
    if !only(&repo.name, "-") || repo.name.len() > 40 {
        return Err("The name is not usable.");
    }
    let rest = repo.address.strip_prefix("https://").ok_or("The address must start with https://")?;
    if !only(rest, "./-_~+:%") || rest.contains("..") {
        return Err("The address has characters it cannot have.");
    }
    if !only(&repo.suite, "./-_") || repo.suite.contains("..") {
        return Err("The distribution has characters it cannot have.");
    }
    if repo.components.is_empty() != repo.suite.ends_with('/') || !repo.components.iter().all(|c| only(c, ".-_")) {
        return Err("Give the components, or a distribution ending in / without any.");
    }
    Ok(())
}

/// ".asc" for a key written out as text, ".gpg" for the binary form
pub fn key_kind(key: &[u8]) -> Result<&'static str, &'static str> {
    if key.len() > KEY_LIMIT {
        return Err("The key is too large to be a key.");
    }
    let text = String::from_utf8_lossy(key);
    if text.trim_start().starts_with("-----BEGIN PGP PUBLIC KEY BLOCK-----") && text.contains("-----END PGP PUBLIC KEY BLOCK-----") {
        return Ok("asc");
    }
    // The first byte of a binary OpenPGP public key packet
    match key.first() {
        Some(0x98 | 0x99 | 0xc6) => Ok("gpg"),
        _ => Err("That is not a signing key."),
    }
}

pub fn sources_text(repo: &Repository, key: &str) -> String {
    let mut text = format!("# Added with Software Store\nTypes: deb\nURIs: {}\nSuites: {}\n", repo.address, repo.suite);
    if !repo.components.is_empty() {
        text.push_str(&format!("Components: {}\n", repo.components.join(" ")));
    }
    text.push_str(&format!("Signed-By: /{KEYS}/umfa-{}.{key}\n", repo.name));
    text
}

fn host(address: &str) -> &str {
    address.trim_start_matches("https://").split(['/', ':']).next().unwrap_or_default()
}

/// Holds an added source below the system's own (500), so that it can offer new
/// programs and update them but not replace Debian's
pub fn pin_text(repo: &Repository) -> String {
    format!("Package: *\nPin: origin \"{}\"\nPin-Priority: 100\n", host(&repo.address))
}

/// Whether apt is already told about this address by some other file. Two
/// entries for one address with different keys stop apt from working at all.
pub fn already_set_up(root: &Path, repo: &Repository) -> bool {
    let wanted = repo.address.trim_start_matches("https://").trim_end_matches('/');
    let own = sources_file(root, &repo.name);
    let mut files = vec![root.join("etc/apt/sources.list")];
    files.extend(fs::read_dir(root.join(SOURCES)).into_iter().flatten().flatten().map(|e| e.path()));
    files.iter().filter(|f| **f != own).filter_map(|f| fs::read_to_string(f).ok()).any(|text| {
        text.lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .flat_map(str::split_whitespace)
            .filter_map(|word| word.split_once("://").map(|(_, rest)| rest.trim_end_matches('/')))
            .any(|have| have == wanted)
    })
}

fn sources_file(root: &Path, name: &str) -> PathBuf {
    root.join(SOURCES).join(format!("umfa-{name}.sources"))
}

pub fn write(root: &Path, repo: &Repository, key: &[u8]) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    check(repo)?;
    let kind = key_kind(key)?;
    let site = host(&repo.address);
    if ["debian.org", "ubuntu.com"].iter().any(|own| site == *own || site.ends_with(&format!(".{own}"))) {
        return Err("Debian's own sources are already part of the system, and Ubuntu's do not fit it.".into());
    }
    if already_set_up(root, repo) {
        return Err("This source is already set up on this computer.".into());
    }
    let put = |path: PathBuf, content: &[u8]| -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap_or(root))?;
        fs::write(&path, content)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644))
    };
    put(root.join(KEYS).join(format!("umfa-{}.{kind}", repo.name)), key)
        .and_then(|()| put(root.join(PINS).join(format!("umfa-{}", repo.name)), pin_text(repo).as_bytes()))
        .and_then(|()| put(sources_file(root, &repo.name), sources_text(repo, kind).as_bytes()))
        .map_err(|e| format!("Could not write it: {e}"))
}

pub fn delete(root: &Path, name: &str) -> Result<(), String> {
    if !only(name, "-") {
        return Err("The name is not usable.".into());
    }
    let keys = root.join(KEYS);
    let pin = root.join(PINS).join(format!("umfa-{name}"));
    for path in [sources_file(root, name), pin, keys.join(format!("umfa-{name}.asc")), keys.join(format!("umfa-{name}.gpg"))] {
        match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(format!("Could not remove it: {e}")),
            _ => {}
        }
    }
    Ok(())
}

/// The repositories the store added
pub fn list(root: &Path) -> Vec<Repository> {
    let Ok(entries) = fs::read_dir(root.join(SOURCES)) else { return Vec::new() };
    let mut found: Vec<Repository> = entries
        .flatten()
        .filter_map(|entry| {
            let file = entry.file_name().into_string().ok()?;
            let name = file.strip_prefix("umfa-")?.strip_suffix(".sources")?.to_string();
            let text = fs::read_to_string(entry.path()).ok()?;
            let field = |f: &str| text.lines().find_map(|l| l.strip_prefix(f)).unwrap_or_default().trim().to_string();
            Some(Repository {
                name,
                address: field("URIs:"),
                suite: field("Suites:"),
                components: field("Components:").split_whitespace().map(String::from).collect(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub summary: String,
}

/// The packages in one of apt's list files
pub fn read_packages(text: &str) -> Vec<Package> {
    text.split("\n\n")
        .filter_map(|block| {
            let field = |f: &str| block.lines().find_map(|l| l.strip_prefix(f)).unwrap_or_default().trim().to_string();
            let name = field("Package:");
            (!name.is_empty()).then(|| Package { name, version: field("Version:"), summary: field("Description:") })
        })
        .collect()
}

/// What a repository offers this computer, from the lists apt has fetched
pub fn packages(repo: &Repository) -> Vec<Package> {
    let asked = Command::new("apt-get")
        .args(["indextargets", "--format", "$(REPO_URI) $(FILENAME)", "Created-By: Packages"])
        .output();
    let Ok(asked) = asked else { return Vec::new() };
    let wanted = repo.address.trim_end_matches('/');
    let mut found: Vec<Package> = Vec::new();
    for line in String::from_utf8_lossy(&asked.stdout).lines() {
        let Some((address, file)) = line.split_once(' ') else { continue };
        if address.trim_end_matches('/') != wanted {
            continue;
        }
        // Reads the list however apt compressed it
        let Ok(list) = Command::new("/usr/lib/apt/apt-helper").args(["cat-file", file]).output() else { continue };
        for package in read_packages(&String::from_utf8_lossy(&list.stdout)) {
            match found.iter_mut().find(|p| p.name == package.name) {
                Some(have) => *have = package,
                None => found.push(package),
            }
        }
        if found.len() > 200 {
            break;
        }
    }
    found.truncate(200);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> Repository {
        Repository {
            name: "example-org".into(),
            address: "https://example.org/apt".into(),
            suite: "stable".into(),
            components: vec!["main".into()],
        }
    }

    #[test]
    fn refuses_what_could_do_harm() {
        assert_eq!(check(&repo()), Ok(()));
        let docker = name_for("https://download.docker.com/linux/ubuntu");
        assert!(docker.starts_with("download-docker-com-") && docker.len() <= 40, "{docker}");
        assert_eq!(docker, name_for("https://download.docker.com/linux/ubuntu/"));
        assert_ne!(docker, name_for("https://download.docker.com/linux/debian"));
        let bad = |change: fn(&mut Repository)| {
            let mut r = repo();
            change(&mut r);
            assert!(check(&r).is_err(), "{r:?}");
        };
        bad(|r| r.name = "../passwd".into());
        bad(|r| r.name = "a b".into());
        bad(|r| r.address = "http://example.org".into());
        bad(|r| r.address = "https://example.org/a\nTrusted: yes".into());
        bad(|r| r.suite = "stable\nTrusted: yes".into());
        bad(|r| r.components = vec!["main\nSigned-By: x".into()]);
        bad(|r| r.components.clear());
        assert!(key_kind(b"#!/bin/sh").is_err());
        assert_eq!(key_kind(b"\x99\x02\x0d"), Ok("gpg"));
    }

    #[test]
    fn writes_lists_and_deletes_only_its_own() {
        let root = std::env::temp_dir().join(format!("umfa-repo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(SOURCES)).unwrap();
        fs::write(root.join(SOURCES).join("ubuntu.sources"), "URIs: https://x\n").unwrap();
        let key = b"-----BEGIN PGP PUBLIC KEY BLOCK-----\nabc\n-----END PGP PUBLIC KEY BLOCK-----\n";
        write(&root, &repo(), key).unwrap();
        assert_eq!(list(&root), [repo()]);
        let text = fs::read_to_string(sources_file(&root, "example-org")).unwrap();
        assert!(text.contains("Signed-By: /etc/apt/keyrings/umfa-example-org.asc\n"), "{text}");
        let pin = fs::read_to_string(root.join(PINS).join("umfa-example-org")).unwrap();
        assert!(pin.contains("origin \"example.org\"") && pin.contains("Pin-Priority: 100"), "{pin}");
        let mut again = repo();
        again.name = "other".into();
        assert!(write(&root, &again, key).unwrap_err().contains("already set up"));
        assert!(write(&root, &repo(), key).is_ok(), "replacing its own entry is fine");
        delete(&root, "example-org").unwrap();
        assert!(!root.join(PINS).join("umfa-example-org").exists());
        assert!(list(&root).is_empty() && !root.join(KEYS).join("umfa-example-org.asc").exists());
        assert!(root.join(SOURCES).join("ubuntu.sources").exists());
        assert!(delete(&root, "../x").is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reads_a_package_list() {
        let found = read_packages("Package: a\nVersion: 1\nDescription: one\n\nPackage: b\n\n");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0], Package { name: "a".into(), version: "1".into(), summary: "one".into() });
    }
}
