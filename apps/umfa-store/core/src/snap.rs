//! The Snap Store, through snapd's own socket on this computer. Snapd asks for
//! the password itself. Searching sends the words to Canonical, so it is only
//! done when the person asks for it.

use crate::{App, Source};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

const SOCKET: &str = "/run/snapd.socket";

pub fn available() -> bool {
    std::path::Path::new(SOCKET).exists()
}

/// An HTTP answer's body, whether it came whole or in chunks
fn body(answer: &[u8]) -> Option<Vec<u8>> {
    let at = answer.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&answer[..at]).to_ascii_lowercase();
    let mut rest = &answer[at + 4..];
    if !head.contains("transfer-encoding: chunked") {
        return Some(rest.to_vec());
    }
    let mut whole = Vec::new();
    loop {
        let line = rest.windows(2).position(|w| w == b"\r\n")?;
        let size = usize::from_str_radix(String::from_utf8_lossy(&rest[..line]).split(';').next()?.trim(), 16).ok()?;
        if size == 0 {
            return Some(whole);
        }
        whole.extend_from_slice(rest.get(line + 2..line + 2 + size)?);
        rest = rest.get(line + 2 + size + 2..)?;
    }
}

fn request(method: &str, path: &str, send: Option<&Value>) -> Result<Value, String> {
    let fail = |e: std::io::Error| format!("Could not talk to Snap: {e}");
    let mut socket = UnixStream::connect(SOCKET).map_err(fail)?;
    socket.set_read_timeout(Some(Duration::from_secs(120))).map_err(fail)?;
    let content = send.map(Value::to_string).unwrap_or_default();
    write!(
        socket,
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nX-Allow-Interaction: true\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{content}",
        content.len()
    )
    .map_err(fail)?;
    let mut answer = Vec::new();
    socket.read_to_end(&mut answer).map_err(fail)?;
    let value: Value = body(&answer).and_then(|b| serde_json::from_slice(&b).ok()).ok_or("Snap's answer could not be read.")?;
    if value["type"] == "error" {
        // Finding nothing is an error to snapd, not to a person
        if value["result"]["kind"] == "snap-not-found" {
            return Ok(json!({ "result": [] }));
        }
        return Err(value["result"]["message"].as_str().unwrap_or("Snap refused.").to_string());
    }
    Ok(value)
}

fn encode(words: &str) -> String {
    words.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The apps in snapd's answer
pub fn apps(answer: &Value) -> Vec<App> {
    let Some(found) = answer["result"].as_array() else { return Vec::new() };
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    found
        .iter()
        .filter(|s| s["type"] == "app" && s["name"].as_str().is_some_and(valid_name))
        .map(|s| {
            let pictures = |kind: &str| -> Vec<String> {
                s["media"].as_array().into_iter().flatten()
                    .filter(|m| m["type"] == kind)
                    .filter_map(|m| m["url"].as_str())
                    .filter(|u| u.starts_with("https://"))
                    .map(String::from)
                    .collect()
            };
            let name = text(&s["name"]);
            let title = text(&s["title"]);
            App {
                source: Source::Snap,
                id: format!("snap.{name}"),
                name: if title.is_empty() { name.clone() } else { title },
                package: name,
                summary: text(&s["summary"]),
                description: text(&s["description"]),
                developer: text(&s["publisher"]["display-name"]),
                verified: s["publisher"]["validation"] == "verified",
                license: text(&s["license"]),
                version: text(&s["version"]),
                classic: s["confinement"] == "classic",
                installed_size: s["installed-size"].as_u64().unwrap_or(0),
                download_size: s["download-size"].as_u64().unwrap_or(0),
                icon_url: pictures("icon").into_iter().next().unwrap_or_else(|| {
                    let local = text(&s["icon"]);
                    if local.starts_with("https://") { local } else { String::new() }
                }),
                screenshots: pictures("screenshot").into_iter().take(6).collect(),
                ..App::default()
            }
        })
        .collect()
}

pub fn find(words: &str) -> Result<Vec<App>, String> {
    Ok(apps(&request("GET", &format!("/v2/find?scope=wide&q={}", encode(words)), None)?))
}

pub fn installed() -> Vec<App> {
    if !available() {
        return Vec::new();
    }
    let Ok(mut answer) = request("GET", "/v2/snaps", None) else { return Vec::new() };
    // Runtimes and themes call themselves apps too: keep what has a menu entry
    if let Some(snaps) = answer["result"].as_array_mut() {
        snaps.retain(|s| s["apps"].as_array().is_some_and(|a| a.iter().any(|app| app["desktop-file"].is_string())));
    }
    let mut found = apps(&answer);
    for app in &mut found {
        let (icon, categories) = menu_entry(&app.package);
        if let Some(icon) = icon {
            app.icon_file = icon;
        }
        app.categories = categories;
    }
    found
}

/// The picture and the kinds named in an installed Snap's menu entries
fn menu_entry(name: &str) -> (Option<PathBuf>, Vec<String>) {
    let prefix = format!("{name}_");
    let entries: Vec<String> = std::fs::read_dir("/var/lib/snapd/desktop/applications")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .collect();
    let line = |text: &str, key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(str::to_string);
    let icon = entries.iter()
        .filter_map(|t| line(t, "Icon=").map(PathBuf::from))
        .find(|p| p.is_absolute() && p.is_file());
    let categories = entries.iter()
        .find_map(|t| line(t, "Categories="))
        .map(|c| c.split(';').filter(|c| !c.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    (icon, categories)
}

/// How far a change is, 0 to 100, each of its tasks counting the same
fn percent(change: &Value) -> u32 {
    let Some(tasks) = change["tasks"].as_array().filter(|t| !t.is_empty()) else { return 0 };
    let part = |t: &Value| {
        let (done, total) = (t["progress"]["done"].as_u64().unwrap_or(0), t["progress"]["total"].as_u64().unwrap_or(1).max(1));
        match t["status"].as_str() {
            Some("Done") => 100,
            Some("Doing") => done.min(total) * 100 / total,
            _ => 0,
        }
    };
    (tasks.iter().map(part).sum::<u64>() / tasks.len() as u64) as u32
}

/// Installs or removes. An error with no words means it was cancelled.
pub fn change(action: &str, name: &str, classic: bool, stop: impl Fn() -> bool, report: impl Fn(u32)) -> Result<(), String> {
    if !valid_name(name) {
        return Err("That is not a Snap's name.".into());
    }
    let mut ask = json!({ "action": action });
    if classic && action == "install" {
        ask["classic"] = json!(true);
    }
    let started = request("POST", &format!("/v2/snaps/{name}"), Some(&ask))?;
    let id = started["change"].as_str().ok_or("Snap did not start.")?.to_string();
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Snap did not start.".into());
    }
    let mut abandoned = false;
    loop {
        let now = request("GET", &format!("/v2/changes/{id}"), None)?;
        let change = &now["result"];
        report(percent(change));
        if change["ready"] == true {
            return match change["status"].as_str() {
                Some("Done") => Ok(()),
                _ if abandoned => Err(String::new()),
                _ => Err(change["err"].as_str().unwrap_or("Snap did not finish.").to_string()),
            };
        }
        if stop() && !abandoned {
            abandoned = true;
            let _ = request("POST", &format!("/v2/changes/{id}"), Some(&json!({ "action": "abort" })));
        }
        std::thread::sleep(Duration::from_millis(400));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_whole_and_chunked_answers() {
        assert_eq!(body(b"HTTP/1.1 200 OK\r\nA: b\r\n\r\nhello").unwrap(), b"hello");
        assert_eq!(body(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nhel\r\n2\r\nlo\r\n0\r\n\r\n").unwrap(), b"hello");
        assert!(body(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n9\r\nhel").is_none());
    }

    #[test]
    fn reads_apps_and_progress() {
        let answer = json!({ "result": [
            { "type": "app", "name": "toy", "title": "Toy", "publisher": { "display-name": "Ann", "validation": "verified" },
              "confinement": "classic", "media": [{ "type": "icon", "url": "https://x/i.png" }] },
            { "type": "base", "name": "core22" },
            { "type": "app", "name": "Bad Name" },
        ]});
        let found = apps(&answer);
        assert_eq!(found.len(), 1);
        let toy = &found[0];
        assert_eq!((toy.id.as_str(), toy.developer.as_str(), toy.icon_url.as_str()), ("snap.toy", "Ann", "https://x/i.png"));
        assert!(toy.classic && toy.verified);
        let change = json!({ "tasks": [{ "status": "Done" }, { "status": "Doing", "progress": { "done": 1, "total": 2 } }, { "status": "Do" }] });
        assert_eq!(percent(&change), 50);
    }

    #[test]
    #[ignore] // asks the Snap Store
    fn finds_a_snap() {
        let found = find("hello-world").unwrap();
        println!("{:?}", found.iter().take(5).map(|a| (&a.id, &a.name, a.verified)).collect::<Vec<_>>());
        println!("installed: {:?}", installed().iter().map(|a| a.name.clone()).collect::<Vec<_>>());
        assert!(found.iter().any(|a| a.id == "snap.hello-world"));
    }
}
