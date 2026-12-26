//! What `snapper list` says, in the words the screen uses.

use crate::history::{self, Change};
use serde_json::Value;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub number: u64,
    /// "2026-12-26 10:42:07", in local time
    pub date: String,
    pub title: String,
    pub detail: String,
}

/// Reads the output of `snapper --jsonout list`. A change is kept in two
/// snapshots, before and after; only the one before is something to go back to.
pub fn parse(json: &str, changes: &[Change]) -> Result<Vec<Point>, String> {
    let read: Value = serde_json::from_str(json).map_err(|e| format!("Snapper's list could not be read: {e}"))?;
    let list = read["root"].as_array().ok_or("Snapper's list has no system entries")?;
    let mut points: Vec<Point> = list
        .iter()
        .filter_map(|entry| {
            let number = entry["number"].as_u64().filter(|n| *n > 0)?;
            let date = entry["date"].as_str()?.to_string();
            let kind = entry["type"].as_str().unwrap_or("single");
            if kind == "post" {
                return None;
            }
            let said = entry["description"].as_str().unwrap_or("").trim();
            let (title, detail) = if kind == "pre" {
                history::describe(changes, &date)
            } else if said.is_empty() {
                ("Restore point".to_string(), String::new())
            } else {
                (said.to_string(), String::new())
            };
            Some(Point { number, date, title, detail })
        })
        .collect();
    points.sort_by(|a, b| b.number.cmp(&a.number));
    Ok(points)
}

fn snapper(args: &[&str]) -> Result<String, String> {
    let out = Command::new("snapper")
        .args(["-c", "root"])
        .args(args)
        .env("LC_ALL", "C.UTF-8")
        .output()
        .map_err(|e| format!("Snapper could not be started: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
}

pub fn list() -> Result<Vec<Point>, String> {
    let out = Command::new("snapper")
        .args(["--jsonout", "-c", "root", "list", "--disable-used-space"])
        .env("LC_ALL", "C.UTF-8")
        .output()
        .map_err(|e| format!("Snapper could not be started: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    parse(&String::from_utf8_lossy(&out.stdout), &history::read())
}

/// A point the person asked for. The oldest are cleared away with the others.
pub fn save() -> Result<(), String> {
    snapper(&["create", "--description", "Saved by you", "--cleanup-algorithm", "number"]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{"root": [
        {"number": 0, "type": "single", "date": "", "description": "current"},
        {"number": 1, "type": "single", "date": "2026-12-20 09:00:00", "description": "Saved by you"},
        {"number": 2, "type": "pre", "date": "2026-12-21 10:00:00", "description": "apt"},
        {"number": 3, "type": "post", "pre-number": 2, "date": "2026-12-21 10:01:00", "description": "apt"}
    ]}"#;

    #[test]
    fn only_what_can_be_gone_back_to_is_listed_newest_first() {
        let points = parse(LIST, &[]).unwrap();
        assert_eq!(points.iter().map(|p| p.number).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(points[0].title, "Before a change to the system");
        assert_eq!(points[1].title, "Saved by you");
    }

    #[test]
    fn a_broken_list_is_an_error_and_not_an_empty_one() {
        assert!(parse("", &[]).is_err());
        assert!(parse("{}", &[]).is_err());
    }
}
