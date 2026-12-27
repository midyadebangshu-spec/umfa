//! What the screens show and do. Places on a page go to them as fractions of
//! the page as it is seen, so they only have to multiply.

mod marking;
pub use marking::Making;

use crate::pdf::{turned, unturned, Area, Change, Pdf, Refused, Target};
use crate::{print, recent};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// How many drawn pages are kept at once, and how many small ones
const PAGES_KEPT: usize = 14;
const SMALL_KEPT: usize = 300;
/// No page is drawn wider, however far it is zoomed
pub const WIDEST: i32 = 2400;

pub struct Session {
    /// The list of recent files; None keeps none
    recent: Option<PathBuf>,
    /// Where drawn pages go: this run's own, emptied when done with
    pictures: PathBuf,
    path: Option<PathBuf>,
    pdf: Option<Pdf>,
    /// The file as it would be saved, to draw pages from while a field holds
    /// writing Poppler draws wrongly
    shown: Option<Pdf>,
    /// What the file was opened with, to open it again when undoing
    password: Option<String>,
    /// Marks not yet saved
    changes: Vec<Change>,
    /// The person has said this file may be saved over
    ours: bool,
    /// Where a copy goes when its own folder cannot be written to
    pub spare: PathBuf,
    locked: bool,
    turns: u8,
    start: usize,
    said: String,
    /// Counts the messages, so that the same one said twice is shown twice
    told: u64,
    /// Changes when a file is opened, or unlocked
    file: u64,
    /// Every drawing gets a name never used before, so a screen reloads it
    made: u64,
    /// Changes when the pages shown are no longer those drawn before
    serial: u64,
    /// Page and width of each drawing kept, the least lately asked for first
    drawn: [VecDeque<((usize, i32), PathBuf)>; 2],
    search: Option<(String, usize)>,
}

impl Session {
    pub fn new(recent: Option<PathBuf>, pictures: PathBuf) -> Session {
        let spare = Path::new(&std::env::var_os("HOME").unwrap_or_default()).join("Documents");
        Session { recent, pictures, spare, password: None, changes: Vec::new(), ours: false, path: None, pdf: None, shown: None, locked: false, turns: 0, start: 0, said: String::new(), told: 0, file: 0, made: 0, serial: 0, drawn: Default::default(), search: None }
    }

    fn name(&self) -> String {
        self.path.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    fn say(&mut self, words: impl Into<String>) {
        self.said = words.into();
        self.told += 1;
    }

    fn forget_pictures(&mut self) {
        self.serial += 1;
        for list in &mut self.drawn {
            for (_, path) in list.drain(..) {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    fn take(&mut self, path: PathBuf, password: Option<&str>) {
        self.said.clear();
        self.search = None;
        match Pdf::open(&path, password) {
            Ok(pdf) => {
                let left = self.recent.as_deref().map(|r| recent::note(r, &path, None)).unwrap_or(0);
                self.start = left.min(pdf.pages() - 1);
                self.pdf = Some(pdf);
                self.shown = None;
                self.password = password.map(String::from);
                self.changes.clear();
                self.ours = false;
                self.locked = false;
                self.turns = 0;
                self.path = Some(path);
                self.file += 1;
                self.forget_pictures();
                if self.pdf.as_ref().is_some_and(Pdf::unfillable) {
                    self.say("This kind of form (XFA) cannot be filled in here. Ask the sender for another copy.");
                }
            }
            Err(Refused::Password) => {
                self.pdf = None;
                self.shown = None;
                self.changes.clear();
                self.locked = true;
                self.path = Some(path);
                if password.is_some() {
                    self.say("That password is not right.");
                }
                self.forget_pictures();
            }
            // What was open stays open
            Err(Refused::Gone) => self.say("That file is no longer there."),
            Err(Refused::Broken) => self.say("This file could not be opened. It may be damaged, or not a PDF."),
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        self.take(path, None);
    }

    pub fn unlock(&mut self, password: &str) {
        if let Some(path) = self.path.clone().filter(|_| self.locked) {
            self.take(path, Some(password));
        }
    }

    pub fn turn(&mut self) {
        self.turns = (self.turns + 1) % 4;
        self.said.clear();
        self.forget_pictures();
    }

    /// Notes the page being read, to start there next time
    pub fn reading(&mut self, page: usize) {
        self.start = page;
        if let (Some(recent), Some(path), Some(_)) = (&self.recent, &self.path, &self.pdf) {
            recent::note(recent, path, Some(page));
        }
    }

    /// The page's size as seen, in points
    fn seen(&self, pdf: &Pdf, page: usize) -> (f64, f64) {
        let (w, h) = pdf.size(page);
        if self.turns % 2 == 1 {
            (h, w)
        } else {
            (w, h)
        }
    }

    /// An area as fractions of the page as seen: left, top, width, height
    fn placed(&self, pdf: &Pdf, page: usize, area: Area) -> [f64; 4] {
        let a = turned(area, pdf.size(page), self.turns);
        let (w, h) = self.seen(pdf, page);
        [a.x / w, a.y / h, a.w / w, a.h / h]
    }

    /// The file a page is drawn in, `width` pixels across
    pub fn picture(&mut self, page: usize, width: i32, small: bool) -> Option<PathBuf> {
        let pdf = self.pdf.as_ref().filter(|p| page < p.pages())?;
        let width = width.clamp(16, WIDEST);
        let list = &mut self.drawn[usize::from(small)];
        if let Some(kept) = list.iter().position(|(key, _)| *key == (page, width)).and_then(|at| list.remove(at)) {
            let path = kept.1.clone();
            list.push_back(kept);
            return Some(path);
        }
        self.made += 1;
        let path = self.pictures.join(format!("{}-{}.bmp", if small { "small" } else { "page" }, self.made));
        self.shown.as_ref().unwrap_or(pdf).draw(page, width, self.turns)?.save(&path).ok()?;
        list.push_back(((page, width), path.clone()));
        if list.len() > if small { SMALL_KEPT } else { PAGES_KEPT } {
            if let Some((_, old)) = list.pop_front() {
                let _ = std::fs::remove_file(old);
            }
        }
        Some(path)
    }

    pub fn links(&self, page: usize) -> Value {
        let Some(pdf) = self.pdf.as_ref() else { return json!([]) };
        pdf.links(page)
            .into_iter()
            .map(|(area, target)| match target {
                Target::Page(to) => json!({ "at": self.placed(pdf, page, area), "page": to }),
                Target::Web(to) => json!({ "at": self.placed(pdf, page, area), "web": to }),
            })
            .collect()
    }

    /// Starts looking through the file from `page` on
    pub fn find(&mut self, term: &str) {
        self.search = (!term.trim().is_empty() && self.pdf.is_some()).then(|| (term.to_string(), 0));
    }

    pub fn finding(&self) -> bool {
        self.search.is_some()
    }

    /// One page further: its number and where the term is on it
    pub fn find_step(&mut self) -> Option<(usize, Value)> {
        let (term, page) = self.search.take()?;
        let pdf = self.pdf.as_ref()?;
        let found: Vec<[f64; 4]> = pdf.find(page, &term).into_iter().map(|a| self.placed(pdf, page, a)).collect();
        if page + 1 < pdf.pages() {
            self.search = Some((term, page + 1));
        }
        Some((page, json!(found)))
    }

    /// Text between two points given as fractions of the page as seen
    pub fn select(&self, page: usize, from: (f64, f64), to: (f64, f64)) -> (String, Value) {
        let Some(pdf) = self.pdf.as_ref() else { return (String::new(), json!([])) };
        let (w, h) = self.seen(pdf, page);
        let stored = |p: (f64, f64)| unturned((p.0 * w, p.1 * h), pdf.size(page), self.turns);
        let (text, areas) = pdf.select(page, stored(from), stored(to));
        (text, areas.into_iter().map(|a| self.placed(pdf, page, a)).collect::<Vec<_>>().into())
    }

    /// Sends the open file to a printer. The word on how it went is in the view
    pub fn print(&mut self, job: &print::Job) -> bool {
        let sent = self.try_print(job);
        self.say(match &sent {
            Ok(()) => format!("Sent to {}.", job.printer.replace('_', " ")),
            Err(why) => why.clone(),
        });
        sent.is_ok()
    }

    fn try_print(&self, job: &print::Job) -> Result<(), String> {
        let (Some(pdf), Some(path)) = (&self.pdf, &self.path) else { return Err("Nothing is open.".into()) };
        if !pdf.protected && self.changes.is_empty() {
            return print::send(&print::arguments(job, &self.name(), path, pdf.pages())?);
        }
        let copy = self.pictures.join("print.pdf");
        let arguments = print::arguments(job, &self.name(), &copy, pdf.pages())?;
        let made = if pdf.protected {
            self.shown.as_ref().unwrap_or(pdf).copy_for_printing(&copy).map_err(|_| ())
        } else {
            pdf.save(&copy, path).map_err(|_| ())
        };
        let made = made.map_err(|()| "It could not be readied for printing.".to_string());
        let sent = made.and_then(|()| print::send(&arguments));
        // `lp` has taken its own copy by now
        let _ = std::fs::remove_file(copy);
        sent
    }

    pub fn view(&self) -> Value {
        let pages: Vec<[f64; 2]> = self.pdf.iter().flat_map(|p| (0..p.pages()).map(|i| self.seen(p, i)).map(|(w, h)| [w, h])).collect();
        let contents: Vec<Value> = self.pdf.iter().flat_map(|p| p.contents()).map(|h| json!({ "title": h.title, "level": h.level, "page": h.page })).collect();
        let recent: Vec<Value> = self
            .recent
            .as_deref()
            .map(recent::load)
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.path.is_file())
            .take(6)
            .filter_map(|e| {
                let folder = e.path.parent()?.to_string_lossy().into_owned();
                Some(json!({ "path": e.path.to_str()?, "name": e.path.file_name()?.to_string_lossy(), "folder": folder }))
            })
            .collect();
        json!({
            "name": self.name(),
            "locked": self.locked,
            "serial": self.serial,
            "file": self.file,
            "told": self.told,
            "changed": !self.changes.is_empty(),
            "form": self.pdf.as_ref().is_some_and(|p| p.fillable),
            "askWhere": !self.ours,
            "pages": pages,
            "start": self.start,
            "contents": contents,
            "recent": recent,
            "said": self.said,
        })
    }
}

#[cfg(test)]
mod tests;
