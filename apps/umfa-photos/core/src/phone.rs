//! Sending a photo to a paired phone, through KDE Connect's own tool.

use std::path::Path;
use std::process::Command;

const TOOL: &str = "kdeconnect-cli";

/// A paired device that can be reached now
#[derive(Clone, Debug, PartialEq)]
pub struct Phone {
    pub id: String,
    pub name: String,
}

/// One "id name" to a line. Anything else the tool says is passed over
fn read(said: &str) -> Vec<Phone> {
    let id = |word: &str| word.len() >= 16 && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    said.lines()
        .filter_map(|line| line.trim().split_once(' '))
        .filter(|(first, _)| id(first))
        .map(|(first, name)| Phone { id: first.into(), name: name.trim().into() })
        .collect()
}

pub fn connected() -> Result<Vec<Phone>, String> {
    match Command::new(TOOL).args(["--list-available", "--id-name-only"]).output() {
        Ok(out) if out.status.success() => Ok(read(&String::from_utf8_lossy(&out.stdout))),
        _ => Err("This computer cannot look for phones.".into()),
    }
}

pub fn send(id: &str, file: &Path) -> Result<(), String> {
    match Command::new(TOOL).args(["--device", id, "--share"]).arg(file).status() {
        Ok(status) if status.success() => Ok(()),
        _ => Err("The photo could not be sent.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_phones_and_nothing_else() {
        let said = "0f3a9c1b_77de_4a11_b0c2_9d1e5a6f4b22 Asha's phone\n1 device found\n\n";
        assert_eq!(read(said), [Phone { id: "0f3a9c1b_77de_4a11_b0c2_9d1e5a6f4b22".into(), name: "Asha's phone".into() }]);
        assert!(read("No devices found\n0 devices found\n").is_empty());
    }
}
