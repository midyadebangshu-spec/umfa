//! What the screens show and do.

use crate::edit::{self, Edit, Picture};
use crate::library::{self, Photo};
use crate::phone::Phone;
use crate::{address, exif, print};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const FAVOURITES: &str = "favourites";

pub struct Session {
    pictures: PathBuf,
    /// The list of favourites
    store: PathBuf,
    /// The folder on show; None for the favourites
    folder: Option<PathBuf>,
    photos: Vec<Photo>,
    favourites: Vec<PathBuf>,
    said: String,
    /// Counts the messages, so that the same one said twice is shown twice
    told: u64,
    /// Counts the lists
    list: u64,
    /// Changes when a file's own details have changed
    changed: u64,
}

impl Session {
    pub fn new(pictures: PathBuf, store: PathBuf) -> Session {
        let favourites = library::favourites(&store);
        Session { folder: Some(pictures.clone()), pictures, store, photos: Vec::new(), favourites, said: String::new(), told: 0, list: 0, changed: 0 }
    }

    pub fn say(&mut self, words: impl Into<String>) {
        self.said = words.into();
        self.told += 1;
    }

    pub fn told(&self) -> Value {
        json!({ "said": self.said, "told": self.told })
    }

    fn read(&mut self) {
        self.photos = match &self.folder {
            Some(folder) => library::scan(folder).unwrap_or_default(),
            None => {
                let mut found: Vec<Photo> = self.favourites.iter().filter_map(|p| library::photo(p)).collect();
                library::sort(&mut found);
                found
            }
        };
        self.list += 1;
    }

    /// Opens a folder, the favourites, or a photo with the others beside it.
    /// Gives the photo to show, if one was asked for.
    pub fn open(&mut self, what: &str) -> Option<usize> {
        if what == FAVOURITES {
            self.folder = None;
            self.read();
            return None;
        }
        let path = if what.is_empty() { self.pictures.clone() } else { std::path::absolute(what).unwrap_or_else(|_| what.into()) };
        if path.is_dir() {
            if fs::read_dir(&path).is_err() {
                self.say("That folder cannot be opened.");
            }
            self.folder = Some(path);
            self.read();
            return None;
        }
        if !path.is_file() {
            // Pictures not made yet is not an error
            if path != self.pictures {
                self.say("That file is no longer there.");
            }
            self.folder = Some(self.pictures.clone());
            self.read();
            return None;
        }
        self.folder = path.parent().map(Path::to_path_buf);
        self.read();
        if let Some(at) = self.photos.iter().position(|p| p.path == path) {
            return Some(at);
        }
        // Named by hand, and not among the usual kinds or hidden
        match library::photo(&path) {
            Some(photo) => {
                self.photos.insert(0, photo);
                Some(0)
            }
            None => {
                self.say("That file cannot be opened.");
                None
            }
        }
    }

    /// The sidebar
    fn places(&self) -> Vec<Value> {
        let here = |p: &Path| self.folder.as_deref() == Some(p);
        let place = |id: &str, label: &str, icon: &str, on: bool| json!({ "id": id, "label": label, "icon": icon, "here": on });
        let text = |p: &Path| p.to_string_lossy().into_owned();
        let mut top = vec![place(&text(&self.pictures), "Pictures", "folder", here(&self.pictures))];
        let mut rest = Vec::new();
        for (name, path) in library::folders(&self.pictures) {
            let icon = match name.as_str() {
                "Camera" => "camera",
                "Screenshots" => "screen",
                _ => {
                    rest.push(place(&text(&path), &name, "folder", here(&path)));
                    continue;
                }
            };
            top.push(place(&text(&path), &name, icon, here(&path)));
        }
        top.push(place(FAVOURITES, "Favourites", "heart", self.folder.is_none()));
        // A folder from elsewhere is listed while it is open
        if let Some(folder) = &self.folder {
            if *folder != self.pictures && folder.parent() != Some(&self.pictures) {
                let name = folder.file_name().map_or_else(|| text(folder), |n| n.to_string_lossy().into_owned());
                rest.push(place(&text(folder), &name, "folder", true));
            }
        }
        if !rest.is_empty() {
            top.push(json!({ "id": "", "label": "", "icon": "", "here": false }));
            top.extend(rest);
        }
        top
    }

    fn title(&self) -> String {
        match &self.folder {
            None => "Favourites".into(),
            Some(folder) if *folder == self.pictures => "Pictures".into(),
            Some(folder) => folder.file_name().map_or_else(|| folder.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned()),
        }
    }

    pub fn list(&self) -> Value {
        let photos: Vec<Value> = self
            .photos
            .iter()
            .map(|p| {
                let [y, m, d, ..] = p.when;
                json!({ "url": address(&p.path), "name": p.name, "day": [y, m, d], "size": p.size, "editable": edit::can_edit(&p.path), "favourite": self.favourites.contains(&p.path) })
            })
            .collect();
        json!({ "list": self.list, "title": self.title(), "places": self.places(), "photos": photos })
    }

    fn at(&self, index: i32) -> Option<&Photo> {
        usize::try_from(index).ok().and_then(|i| self.photos.get(i))
    }

    pub fn path(&self, index: i32) -> Option<PathBuf> {
        self.at(index).map(|p| p.path.clone())
    }

    /// Saves an edited copy beside the photo and returns where it is
    pub fn save_copy(
        &mut self,
        index: i32,
        edit: &Edit,
        load: impl FnOnce(&Path) -> Option<Picture>,
        write: impl FnOnce(&Picture, &Path, &str) -> bool,
    ) -> Option<PathBuf> {
        let path = self.path(index)?;
        match edit::save_copy(&path, edit, load, write) {
            Ok(made) => {
                let name = made.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.say(format!("Saved as {name}. Your original is kept."));
                Some(made)
            }
            Err(why) => {
                self.say(why);
                None
            }
        }
    }

    /// The words in the part of the photo `edit` cuts out, or None with a word
    /// about why. The cut is written to `scratch` and removed again
    pub fn read_words(
        &mut self,
        index: i32,
        edit: &Edit,
        scratch: &Path,
        load: impl FnOnce(&Path) -> Option<Picture>,
        write: impl FnOnce(&Picture, &Path, &str) -> bool,
        read: impl FnOnce(&Path) -> Option<String>,
    ) -> Option<String> {
        let picture = self.path(index).and_then(|path| load(&path)).map(|whole| edit::apply(&whole, edit));
        let cut = scratch.join(format!("umfa-words-{}.png", std::process::id()));
        let words = picture.filter(|p| write(p, &cut, "png")).and_then(|_| read(&cut));
        let _ = fs::remove_file(&cut);
        match words.as_deref() {
            None => self.say("The words could not be read."),
            Some("") => self.say("No words were found there."),
            Some(_) => self.say("Copied. Paste it wherever you like."),
        }
        words.filter(|words| !words.is_empty())
    }

    /// Everything the side panel says of one photo
    pub fn details(&self, index: i32) -> Value {
        let Some(photo) = self.at(index) else { return Value::Null };
        let facts = exif::read(&photo.path, exif::WHOLE_HEAD);
        let bytes = fs::metadata(&photo.path).map_or(0, |m| m.len());
        let size = match bytes {
            0..=999 => format!("{bytes} bytes"),
            1_000..=999_999 => format!("{} kB", (bytes + 500) / 1_000),
            _ => format!("{:.1} MB", bytes as f64 / 1e6),
        };
        let folder = photo.path.parent().map(|f| {
            let near = self.pictures.parent().and_then(|home| f.strip_prefix(home).ok()).unwrap_or(f);
            near.to_string_lossy().into_owned()
        });
        let place = facts.place.map(|(n, e)| {
            format!("{:.4}° {}, {:.4}° {}", n.abs(), if n < 0.0 { "S" } else { "N" }, e.abs(), if e < 0.0 { "W" } else { "E" })
        });
        json!({
            "index": index,
            "name": photo.name,
            "when": photo.when,
            "width": facts.width,
            "height": facts.height,
            "file": size,
            "camera": facts.camera,
            "settings": facts.settings,
            "folder": folder,
            "located": facts.located,
            "place": place.unwrap_or_default(),
            "changed": self.changed,
        })
    }

    pub fn favourite(&mut self, index: i32) {
        let Some(path) = self.path(index) else { return };
        let mut all = library::favourites(&self.store);
        match all.iter().position(|p| *p == path) {
            Some(at) => {
                all.remove(at);
            }
            None => all.push(path),
        }
        if library::keep_favourites(&self.store, &all).is_err() {
            self.say("It could not be remembered.");
            return;
        }
        self.favourites = all;
        // The favourites on show keep it until they are opened again, so the
        // photo does not vanish from under the pointer
        self.list += 1;
    }

    /// True if it has gone to the Bin
    pub fn bin(&mut self, index: i32, with: impl Fn(&Path) -> Result<(), String>) -> bool {
        let Some(path) = self.path(index) else { return false };
        match with(&path) {
            Ok(()) => {
                self.photos.retain(|p| p.path != path);
                self.list += 1;
                self.say("Moved to the Bin.");
                true
            }
            Err(why) => {
                self.say(why);
                false
            }
        }
    }

    pub fn remove_location(&mut self, index: i32) {
        let Some(path) = self.path(index) else { return };
        match exif::remove_location(&path) {
            Ok(()) => {
                self.changed += 1;
                self.say("The location has been removed.");
            }
            Err(why) => self.say(why),
        }
    }

    pub fn wallpaper(&mut self, index: i32) {
        let Some(path) = self.path(index) else { return };
        match library::wallpaper(&path) {
            Ok(()) => self.say("Set as your wallpaper."),
            Err(why) => self.say(why),
        }
    }

    /// Sends the photo to the phone `chosen`, or to the only one there is. With
    /// more than one and none chosen, gives them back to be chosen from
    pub fn send_to_phone(
        &mut self,
        index: i32,
        chosen: &str,
        connected: impl Fn() -> Result<Vec<Phone>, String>,
        send: impl Fn(&str, &Path) -> Result<(), String>,
    ) -> Vec<Phone> {
        let Some(path) = self.path(index) else { return Vec::new() };
        let phones = match connected() {
            Ok(phones) => phones,
            Err(why) => {
                self.say(why);
                return Vec::new();
            }
        };
        if chosen.is_empty() && phones.len() > 1 {
            return phones;
        }
        match phones.iter().find(|phone| chosen.is_empty() || phone.id == chosen) {
            None if chosen.is_empty() => self.say("No phone is connected. Pair one from Quick Settings, on the same Wi-Fi."),
            None => self.say("That phone is no longer connected."),
            Some(phone) => match send(&phone.id, &path) {
                Ok(()) => self.say(format!("Sending to {}.", phone.name)),
                Err(why) => self.say(why),
            },
        }
        Vec::new()
    }

    pub fn print(&mut self, index: i32, printer: &str, copies: u32) {
        let Some(photo) = self.at(index) else { return };
        let job = print::Job { printer: printer.into(), copies, ..Default::default() };
        let sent = print::arguments(&job, &photo.name, &photo.path, 1).and_then(|said| print::send(&said));
        match sent {
            Ok(()) => self.say(format!("Sent to {}.", printer.replace('_', " "))),
            Err(why) => self.say(why),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test;

    fn names(session: &Session) -> Vec<String> {
        session.list()["photos"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap().to_string()).collect()
    }

    fn places(session: &Session) -> Vec<(String, bool)> {
        session.list()["places"].as_array().unwrap().iter().map(|p| (p["label"].as_str().unwrap().to_string(), p["here"].as_bool().unwrap())).collect()
    }

    fn sample() -> (PathBuf, Session) {
        let at = test::folder("session");
        let pictures = at.join("Pictures");
        for folder in ["Camera", "Holiday"] {
            fs::create_dir_all(pictures.join(folder)).unwrap();
        }
        for name in ["Holiday/a.jpg", "Holiday/b.jpg"] {
            fs::write(pictures.join(name), test::jpeg(true, 1)).unwrap();
        }
        let session = Session::new(pictures, at.join("data/umfa/photos.json"));
        (at, session)
    }

    #[test]
    fn opens_folders_photos_and_favourites() {
        let (at, mut session) = sample();
        assert_eq!(session.open(""), None);
        assert_eq!(session.list()["title"], "Pictures");
        assert!(names(&session).is_empty());

        let file = at.join("Pictures/Holiday/b.jpg");
        assert_eq!(session.open(file.to_str().unwrap()), Some(1));
        assert_eq!(names(&session), ["a.jpg", "b.jpg"]);
        assert_eq!(session.list()["title"], "Holiday");
        let want = [("Pictures", false), ("Camera", false), ("Favourites", false), ("", false), ("Holiday", true)];
        assert_eq!(places(&session), want.map(|(n, h)| (n.to_string(), h)));

        session.favourite(1);
        assert_eq!(session.list()["photos"][1]["favourite"], true);
        session.open(FAVOURITES);
        assert_eq!(names(&session), ["b.jpg"]);
        session.favourite(0);
        assert_eq!(names(&session), ["b.jpg"], "it stays until the list is opened again");
        session.open(FAVOURITES);
        assert!(names(&session).is_empty());

        // A folder from elsewhere is listed while open
        session.open(at.to_str().unwrap());
        assert!(places(&session).last().unwrap().1);
        session.open("/no/such/photo.jpg");
        assert_eq!(session.told()["said"], "That file is no longer there.");
        assert_eq!(session.list()["title"], "Pictures");
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn says_the_details_and_bins() {
        let (at, mut session) = sample();
        session.open(at.join("Pictures/Holiday").to_str().unwrap());
        let details = session.details(0);
        assert_eq!(details["folder"], "Pictures/Holiday");
        assert_eq!(details["width"], 640);
        assert_eq!(details["place"], "35.5000° N, 138.2500° W");
        session.remove_location(0);
        assert_eq!(session.details(0)["located"], false);
        assert_eq!(session.details(5), Value::Null);
        assert_eq!(session.details(-1), Value::Null);

        assert!(!session.bin(0, |_| Err("No.".into())));
        assert_eq!(names(&session).len(), 2);
        assert!(session.bin(0, |p| fs::remove_file(p).map_err(|e| e.to_string())));
        assert_eq!(names(&session), ["b.jpg"]);
        assert!(!session.bin(7, |_| Ok(())));
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn sends_to_the_only_phone_and_asks_when_there_are_more() {
        use std::cell::RefCell;
        let at = test::folder("phone");
        fs::write(at.join("one.jpg"), test::jpeg(false, 1)).unwrap();
        let mut session = Session::new(at.clone(), at.join("favourites.json"));
        session.open("");
        let sent = RefCell::new(Vec::new());
        let send = |id: &str, path: &Path| {
            sent.borrow_mut().push((id.to_string(), path.to_path_buf()));
            Ok(())
        };
        let phone = |id: &str| Phone { id: id.into(), name: format!("Phone {id}") };

        assert!(session.send_to_phone(0, "", || Ok(Vec::new()), send).is_empty());
        assert!(session.told()["said"].as_str().unwrap().starts_with("No phone is connected."));

        assert_eq!(session.send_to_phone(0, "", || Ok(vec![phone("a"), phone("b")]), send).len(), 2);
        assert!(sent.borrow().is_empty());

        session.send_to_phone(0, "b", || Ok(vec![phone("a"), phone("b")]), send);
        session.send_to_phone(0, "", || Ok(vec![phone("a")]), send);
        assert_eq!(*sent.borrow(), [("b".to_string(), at.join("one.jpg")), ("a".to_string(), at.join("one.jpg"))]);
        assert_eq!(session.told()["said"], "Sending to Phone a.");

        session.send_to_phone(0, "gone", || Ok(vec![phone("a")]), send);
        assert_eq!(session.told()["said"], "That phone is no longer connected.");
        assert_eq!(sent.borrow().len(), 2);
        fs::remove_dir_all(at).unwrap();
    }
}
