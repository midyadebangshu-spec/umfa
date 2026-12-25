//! Flathub's list of popular apps. Only the order of the ids is used: everything
//! shown about an app comes from the catalogue already on the computer. Nothing
//! about the person or the computer is sent.

use crate::valid_id;
use serde_json::Value;
use std::io;
use std::process::Command;

pub const ADDRESS: &str = "https://flathub.org/api/v2/collection/popular?page=1&per_page=40";

/// The ids in Flathub's answer, most popular first. Anything odd is left out.
pub fn parse(answer: &[u8]) -> Vec<String> {
    let Ok(answer) = serde_json::from_slice::<Value>(answer) else { return Vec::new() };
    answer["hits"]
        .as_array()
        .map(|hits| hits.iter().filter_map(|hit| hit["app_id"].as_str()).filter(|id| valid_id(id)).map(String::from).collect())
        .unwrap_or_default()
}

/// Asks Flathub. Takes a while, and fails without a network: call it from a
/// thread of its own.
pub fn fetch() -> io::Result<Vec<String>> {
    let answer = Command::new("curl")
        .args(["--silent", "--fail", "--location", "--proto", "=https"])
        .args(["--max-time", "15", "--max-filesize", "4000000", ADDRESS])
        .output()?;
    if !answer.status.success() {
        return Err(io::Error::other("Flathub did not answer"));
    }
    Ok(parse(&answer.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_ids_in_order() {
        let answer = br#"{"hits":[{"app_id":"org.b.Two"},{"app_id":"--system"},{"name":"no id"},{"app_id":"org.a.One"}]}"#;
        assert_eq!(parse(answer), ["org.b.Two", "org.a.One"]);
        assert!(parse(b"<html>not json").is_empty());
        assert!(parse(br#"{"hits":7}"#).is_empty());
    }

    #[test]
    #[ignore] // needs the network
    fn flathub_answers() {
        let ids = fetch().unwrap();
        println!("{} ids: {:?}", ids.len(), &ids[..ids.len().min(12)]);
        assert!(ids.len() >= 20);
    }
}
