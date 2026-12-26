//! Marking the open file, taking a mark back, and saving.

use super::Session;
use crate::pdf::{unturned, Change, Pdf, Shade};
use crate::recent;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// A mark to make, with places as fractions of the page as seen
#[derive(Debug, Clone, PartialEq)]
pub enum Making {
    Text { shade: Shade, from: (f64, f64), to: (f64, f64) },
    Note { at: (f64, f64), words: String },
    Reword { mark: usize, words: String },
    Draw { points: Vec<(f64, f64)> },
    Erase { mark: usize },
}

/// "#RRGGBB"; yellow if it is anything else
fn colour(text: &str) -> [u8; 3] {
    let part = |at: usize| text.get(at..at + 2).and_then(|two| u8::from_str_radix(two, 16).ok());
    match (text.len(), part(1), part(3), part(5)) {
        (7, Some(r), Some(g), Some(b)) => [r, g, b],
        _ => [255, 214, 0],
    }
}

/// "letter (marked).pdf" beside "letter.pdf", never over a file that is there
fn copy_name(of: &Path, folder: &Path) -> PathBuf {
    let mut stem = of.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // A copy of a copy is not marked twice over
    if let Some(at) = stem.rfind(" (marked") {
        let tail = &stem[at + " (marked".len()..];
        if tail.strip_suffix(')').is_some_and(|n| n.chars().all(|c| c == ' ' || c.is_ascii_digit())) {
            stem.truncate(at);
        }
    }
    let mut to = folder.join(format!("{stem} (marked).pdf"));
    let mut number = 2;
    while to.symlink_metadata().is_ok() {
        to = folder.join(format!("{stem} (marked {number}).pdf"));
        number += 1;
    }
    to
}

impl Session {
    /// Removes the drawings of one page, which no longer show what is on it
    fn forget_page(&mut self, page: usize) {
        for list in &mut self.drawn {
            list.retain(|((of, _), path)| {
                if *of == page {
                    let _ = std::fs::remove_file(path);
                }
                *of != page
            });
        }
    }

    /// Makes a mark on `page`. True if the page now looks different
    pub fn mark(&mut self, page: usize, making: Making, paint: &str) -> bool {
        self.said.clear();
        let Some(pdf) = self.pdf.as_ref().filter(|p| page < p.pages()) else { return false };
        let (w, h) = self.seen(pdf, page);
        let stored = |p: (f64, f64)| unturned((p.0 * w, p.1 * h), pdf.size(page), self.turns);
        let paint = colour(paint);
        let change = match making {
            Making::Text { shade, from, to } => {
                let areas = pdf.select(page, stored(from), stored(to)).1;
                Change::Text { page, shade, areas, colour: paint }
            }
            Making::Note { at, words } => Change::Note { page, at: stored(at), words, colour: paint },
            Making::Reword { mark, words } => Change::Reword { page, mark, words },
            Making::Draw { points } => Change::Draw { page, points: points.into_iter().map(stored).collect(), colour: paint },
            Making::Erase { mark } => Change::Erase { page, mark },
        };
        if !pdf.change(&change) {
            return false;
        }
        self.changes.push(change);
        self.forget_page(page);
        true
    }

    /// Takes back the last mark not yet saved; says which page it was on
    pub fn undo(&mut self) -> Option<usize> {
        self.said.clear();
        let path = self.path.clone()?;
        let last = self.changes.pop()?;
        // The file as it was, with every change but the last made again
        match Pdf::open(&path, self.password.as_deref()) {
            Ok(pdf) => {
                for change in &self.changes {
                    pdf.change(change);
                }
                self.pdf = Some(pdf);
                self.forget_page(last.page());
                Some(last.page())
            }
            Err(_) => {
                self.changes.push(last);
                self.say("It could not be undone: the file is no longer there.");
                None
            }
        }
    }

    /// Writes the marks over the file, or into a copy that is then the one open
    pub fn save(&mut self, over: bool) -> bool {
        let (Some(pdf), Some(path)) = (&self.pdf, self.path.clone()) else { return false };
        let written = if over {
            pdf.save(&path, &path).map(|()| path.clone())
        } else {
            let beside = copy_name(&path, path.parent().unwrap_or(Path::new("/")));
            pdf.save(&beside, &path).map(|()| beside).or_else(|_| {
                // A folder one may not write in, such as a locked drive
                let _ = std::fs::create_dir_all(&self.spare);
                let spare = copy_name(&path, &self.spare);
                pdf.save(&spare, &path).map(|()| spare)
            })
        };
        match written {
            Ok(to) => {
                let elsewhere = to.parent() != path.parent();
                self.path = Some(to);
                self.ours = true;
                self.changes.clear();
                if let (Some(recent), Some(path)) = (&self.recent, &self.path) {
                    recent::note(recent, path, Some(self.start));
                }
                let said = match (over, elsewhere) {
                    (true, _) => "Saved.".to_string(),
                    (false, false) => format!("Saved as {}.", self.name()),
                    (false, true) => format!("Saved in {} as {}.", self.spare.display(), self.name()),
                };
                self.say(said);
                true
            }
            Err(_) => {
                self.say(if over { "It could not be saved over the original. Try saving a copy." } else { "It could not be saved." });
                false
            }
        }
    }

    /// The marks on a page, placed on it as it is seen
    pub fn marks(&self, page: usize) -> Value {
        let Some(pdf) = self.pdf.as_ref() else { return json!([]) };
        pdf.marks(page)
            .into_iter()
            .map(|m| {
                let at: Vec<[f64; 4]> = m.areas.iter().map(|a| self.placed(pdf, page, *a)).collect();
                json!({ "number": m.number, "kind": m.kind, "words": m.words, "at": at })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
