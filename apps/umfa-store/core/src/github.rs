//! An app from a GitHub project's newest release: its AppImage, or its .deb.

use serde_json::Value;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const DOWNLOADS: &str = "https://github.com/";

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub project: String,
    pub version: String,
    pub file: String,
    pub url: String,
    pub size: u64,
}

/// "https://github.com/owner/project/releases" or just "owner/project"
pub fn project_of(link: &str) -> Option<(String, String)> {
    let link = link.trim();
    let path = ["https://github.com/", "http://github.com/", "github.com/"]
        .iter()
        .find_map(|start| link.strip_prefix(start))
        .unwrap_or(link);
    let mut parts = path.split(['/', '?', '#']);
    let (owner, project) = (parts.next()?, parts.next()?.trim_end_matches(".git"));
    let fine = |part: &str| !part.is_empty() && part != "." && part != ".." && part.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (fine(owner) && fine(project)).then(|| (owner.to_string(), project.to_string()))
}

/// The file for this kind of computer: an AppImage if there is one, else a .deb
pub fn choose(project: &str, answer: &[u8]) -> Result<Release, String> {
    let answer: Value = serde_json::from_slice(answer).map_err(|_| "GitHub's answer could not be read.")?;
    let assets = answer["assets"].as_array().ok_or("The project has no published release.")?;
    let other_machines = ["arm64", "aarch64", "armhf", "armv7", "i386", "i686"];
    let pick = |ending: &str| {
        let fitting = assets.iter().filter(|a| {
            let name = a["name"].as_str().unwrap_or_default().to_ascii_lowercase();
            name.ends_with(ending) && !other_machines.iter().any(|m| name.contains(m))
        });
        // One that says it is for this machine comes before one that says nothing
        fitting.max_by_key(|a| {
            let name = a["name"].as_str().unwrap_or_default().to_ascii_lowercase();
            ["x86_64", "amd64", "x64"].iter().any(|m| name.contains(m))
        })
    };
    let asset = pick(".appimage").or_else(|| pick(".deb")).ok_or("The newest release has no AppImage or .deb for this computer.")?;
    let url = asset["browser_download_url"].as_str().unwrap_or_default();
    let file = asset["name"].as_str().unwrap_or_default();
    if !url.starts_with(DOWNLOADS) || file.contains('/') || file.starts_with('.') {
        return Err("GitHub's answer could not be trusted.".into());
    }
    Ok(Release {
        project: project.to_string(),
        version: answer["tag_name"].as_str().unwrap_or_default().trim_start_matches('v').to_string(),
        file: file.to_string(),
        url: url.to_string(),
        size: asset["size"].as_u64().unwrap_or(0),
    })
}

/// Asks GitHub for the newest release. Call it from a thread of its own.
pub fn latest(link: &str) -> Result<Release, String> {
    let (owner, project) = project_of(link).ok_or("That is not a GitHub project's address.")?;
    let address = format!("https://api.github.com/repos/{owner}/{project}/releases/latest");
    let answer = Command::new("curl")
        .args(["--silent", "--fail", "--location", "--proto", "=https", "--max-time", "20", "--max-filesize", "4000000"])
        .arg(&address)
        .output()
        .map_err(|e| format!("Could not ask GitHub: {e}"))?;
    if !answer.status.success() {
        return Err("GitHub has no release to give for that project, or could not be reached.".into());
    }
    choose(&project, &answer.stdout)
}

/// Fetches the release's file into `to`, reporting 0 to 100
pub fn download(release: &Release, to: &Path, stop: impl Fn() -> bool, report: impl Fn(u32)) -> Result<(), String> {
    let mut curl = Command::new("curl")
        .args(["--silent", "--fail", "--location", "--proto", "=https", "--max-filesize", "4000000000", "--output"])
        .arg(to)
        .arg(&release.url)
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not download: {e}"))?;
    loop {
        if stop() {
            let _ = curl.kill();
            let _ = curl.wait();
            let _ = std::fs::remove_file(to);
            return Err(String::new());
        }
        match curl.try_wait() {
            Ok(Some(done)) if done.success() => return Ok(()),
            Ok(Some(_)) | Err(_) => {
                let _ = std::fs::remove_file(to);
                return Err("The download did not finish.".into());
            }
            Ok(None) => {}
        }
        if release.size > 0 {
            let have = std::fs::metadata(to).map(|m| m.len()).unwrap_or(0);
            report((have.min(release.size) * 100 / release.size) as u32);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_links() {
        let ok = Some(("o".to_string(), "p".to_string()));
        for link in ["https://github.com/o/p", "github.com/o/p/releases/tag/v1", " o/p.git "] {
            assert_eq!(project_of(link), ok, "{link}");
        }
        for link in ["https://example.org/o/p", "o", "../p", "o/p;rm"] {
            assert_eq!(project_of(link), None, "{link}");
        }
    }

    #[test]
    fn picks_the_file_for_this_computer() {
        let asset = |name: &str, host: &str| format!(r#"{{"name":"{name}","size":5,"browser_download_url":"{host}/o/p/{name}"}}"#);
        let release = |assets: &[String]| format!(r#"{{"tag_name":"v2.1","assets":[{}]}}"#, assets.join(","));
        let hub = "https://github.com";
        let all = release(&[asset("p-arm64.AppImage", hub), asset("p_amd64.deb", hub), asset("p.AppImage", hub), asset("p-x86_64.AppImage", hub)]);
        let chosen = choose("p", all.as_bytes()).unwrap();
        assert_eq!((chosen.file.as_str(), chosen.version.as_str(), chosen.size), ("p-x86_64.AppImage", "2.1", 5));
        assert_eq!(choose("p", release(&[asset("p_amd64.deb", hub)]).as_bytes()).unwrap().file, "p_amd64.deb");
        assert!(choose("p", release(&[asset("p.zip", hub)]).as_bytes()).is_err());
        assert!(choose("p", release(&[asset("p.AppImage", "https://evil.example")]).as_bytes()).is_err());
        assert!(choose("p", b"{}").is_err());
    }
}
