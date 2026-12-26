//! The files opened lately, and the page each was left on. Kept on this
//! computer only, readable by the person only.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const MOST: usize = 30;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub page: usize,
}

/// `~/.local/share/umfa/documents.json`
pub fn file() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
        .join("umfa/documents.json")
}

pub fn load(file: &Path) -> Vec<Entry> {
    let read: Value = fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    read.as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| Some(Entry { path: e["path"].as_str()?.into(), page: e["page"].as_u64().unwrap_or(0) as usize }))
        .collect()
}

fn save(file: &Path, entries: &[Entry]) {
    let list: Vec<Value> = entries.iter().filter_map(|e| Some(json!({ "path": e.path.to_str()?, "page": e.page }))).collect();
    let Some(folder) = file.parent() else { return };
    let _ = fs::DirBuilder::new().recursive(true).mode(0o700).create(folder);
    let half = file.with_extension(format!("{}.new", std::process::id()));
    let written = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&half);
    if written.and_then(|mut f| f.write_all(Value::from(list).to_string().as_bytes())).is_ok() {
        let _ = fs::rename(half, file);
    }
}

/// Puts `path` first, on `page`, or where it was left if no page is given
pub fn note(file: &Path, path: &Path, page: Option<usize>) -> usize {
    let mut entries = load(file);
    let before = entries.iter().find(|e| e.path == path).map(|e| e.page);
    let page = page.or(before).unwrap_or(0);
    entries.retain(|e| e.path != path);
    entries.insert(0, Entry { path: path.into(), page });
    entries.truncate(MOST);
    save(file, &entries);
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_first_and_where_each_was_left() {
        let at = std::env::temp_dir().join(format!("umfa-documents-recent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        let file = at.join("umfa/documents.json");
        assert_eq!(note(&file, Path::new("/a.pdf"), None), 0);
        note(&file, Path::new("/a.pdf"), Some(7));
        note(&file, Path::new("/b.pdf"), None);
        assert_eq!(note(&file, Path::new("/a.pdf"), None), 7);
        assert_eq!(load(&file).iter().map(|e| e.path.to_str().unwrap()).collect::<Vec<_>>(), ["/a.pdf", "/b.pdf"]);
        for i in 0..40 {
            note(&file, Path::new(&format!("/{i}.pdf")), None);
        }
        assert_eq!(load(&file).len(), MOST);
        fs::remove_dir_all(at).unwrap();
    }
}
