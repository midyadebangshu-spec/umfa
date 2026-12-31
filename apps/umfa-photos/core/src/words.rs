//! The words in a part of a photo, read by Tesseract on this computer. Nothing
//! is sent anywhere.

use std::path::Path;
use std::process::Command;

/// Tesseract's name for each second keyboard Umfa offers (XKB's variant of "in")
const KEYBOARDS: &[(&str, &str)] = &[
    ("", "hin"),
    ("ben", "ben"),
    ("tam", "tam"),
    ("tel", "tel"),
    ("marathi", "mar"),
    ("guj", "guj"),
    ("kan", "kan"),
    ("mal", "mal"),
    ("guru", "pan"),
    ("ori", "ori"),
    ("urd-phonetic", "urd"),
];

/// What to read in: English, and the languages the person types in, as `kxkbrc`
/// lists them. Every language at once would be slow and guess worse
pub fn languages(kxkbrc: &str, installed: &[String]) -> String {
    let list = |key: &str| {
        kxkbrc
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.split(',').collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let (layouts, variants) = (list("LayoutList"), list("VariantList"));
    let mut all = vec!["eng"];
    for (at, layout) in layouts.iter().enumerate() {
        if *layout != "in" {
            continue;
        }
        let variant = variants.get(at).copied().unwrap_or("");
        all.extend(KEYBOARDS.iter().filter(|k| k.0 == variant).map(|k| k.1));
    }
    all.retain(|code| installed.iter().any(|i| i == code));
    all.join("+")
}

/// Without the blank lines and the page break Tesseract ends with
pub fn tidy(said: &str) -> String {
    let lines: Vec<&str> = said.split(['\n', '\u{c}']).map(str::trim_end).collect();
    let mut kept: Vec<&str> = Vec::new();
    for line in lines {
        if !(line.is_empty() && kept.last().is_none_or(|l| l.is_empty())) {
            kept.push(line);
        }
    }
    kept.join("\n").trim_end().to_string()
}

fn ask(arguments: &[&str]) -> Option<String> {
    let done = Command::new("tesseract").args(arguments).output().ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

/// The words in the picture at `path`; None where Tesseract cannot run
pub fn read(path: &Path, kxkbrc: &str) -> Option<String> {
    let installed: Vec<String> = ask(&["--list-langs"])?.lines().map(str::to_string).collect();
    let languages = languages(kxkbrc, &installed);
    let path = path.to_str()?;
    let said = if languages.is_empty() { ask(&[path, "stdout"]) } else { ask(&[path, "stdout", "-l", &languages]) };
    said.map(|said| tidy(&said))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Vec<String> {
        ["List of available languages (3):", "ben", "eng", "osd"].map(str::to_string).to_vec()
    }

    #[test]
    fn reads_in_english_and_what_the_person_types() {
        assert_eq!(languages("[Layout]\nLayoutList=us,in\nUse=true\nVariantList=,ben\n", &installed()), "eng+ben");
        assert_eq!(languages("", &installed()), "eng");
        // Hindi is asked for but not installed
        assert_eq!(languages("LayoutList=us,in\nVariantList=,\n", &installed()), "eng");
    }

    #[test]
    fn tidies_what_was_read() {
        assert_eq!(tidy("\n\nTwo  words \n\n\n\nmore\n\u{c}"), "Two  words\n\nmore");
        assert_eq!(tidy(" \n\u{c}"), "");
    }
}
