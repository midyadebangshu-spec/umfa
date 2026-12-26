//! What the player knows without playing anything: which files follow one another,
//! where each was left off, and what its audio and subtitle tracks are called.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
pub use umfa_quicklook_core::{from_argument, neighbours};

const VIDEO: &[&str] = &[
    "mp4", "m4v", "mkv", "webm", "avi", "mov", "wmv", "flv", "mpg", "mpeg", "ts", "m2ts", "mts", "3gp", "ogv", "vob",
];
const AUDIO: &[&str] = &["mp3", "m4a", "flac", "ogg", "opus", "wav", "aac", "wma"];
const SUBTITLES: &[&str] = &["srt", "ass", "ssa", "vtt", "sub"];

/// Where a remote control's "seek by" leads
#[derive(PartialEq, Debug)]
pub enum Seek {
    To(f64),
    /// Past the end: on to the next file
    Next,
}

/// `by` seconds from `position` in a film `duration` long (0 while not yet known)
pub fn seek_by(position: f64, by: f64, duration: f64) -> Seek {
    let to = (position + by).max(0.0);
    if duration > 0.0 && to > duration {
        Seek::Next
    } else {
        Seek::To(to)
    }
}

/// A remote control may name any place; one outside the film is left alone
pub fn seek_to(seconds: f64, duration: f64) -> Option<f64> {
    (seconds >= 0.0 && seconds <= duration).then_some(seconds)
}

/// The volume a remote control asks for, 0 to 1, in percent
pub fn percent(volume: f64) -> i32 {
    (volume.clamp(0.0, 1.0) * 100.0).round() as i32
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Media {
    Video,
    Audio,
    Subtitles,
}

pub fn media(path: &Path) -> Option<Media> {
    let extension = path.extension()?.to_string_lossy().to_lowercase();
    let is = |list: &[&str]| list.contains(&extension.as_str());
    if is(VIDEO) {
        Some(Media::Video)
    } else if is(AUDIO) {
        Some(Media::Audio)
    } else if is(SUBTITLES) {
        Some(Media::Subtitles)
    } else {
        None
    }
}

/// What plays after and before `path`: the files of its kind in its folder, and
/// where among them it stands.
pub fn playlist(path: &Path) -> (Vec<PathBuf>, usize) {
    let kind = media(path);
    let list: Vec<PathBuf> = neighbours(path).into_iter().filter(|p| p == path || (kind.is_some() && media(p) == kind)).collect();
    let at = list.iter().position(|p| p == path).unwrap_or(0);
    (list, at)
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Place {
    pub path: PathBuf,
    /// Seconds in, and the length of the whole
    pub at: f64,
    pub of: f64,
}

/// Where films were left off, the latest first. Kept on this computer only.
#[derive(Default, Serialize, Deserialize, Debug)]
pub struct Places {
    list: Vec<Place>,
}

const KEPT: usize = 100;
/// Shorter than this is not worth coming back to the middle of
const SHORT: f64 = 60.0;

impl Places {
    pub fn file() -> Option<PathBuf> {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;
        Some(state.join("umfa-videos/places.json"))
    }

    pub fn load(file: &Path) -> Places {
        std::fs::read(file).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
    }

    /// Written beside and then moved over, readable by this user only
    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
        }
        let part = file.with_extension("part");
        let mut out = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&part)?;
        out.write_all(&serde_json::to_vec(self)?)?;
        std::fs::rename(part, file)
    }

    /// Remember how far `path` got. Just begun or nearly over, it is forgotten.
    pub fn note(&mut self, path: &Path, at: f64, of: f64) {
        self.forget(path);
        if of >= SHORT && at >= 10.0 && at < of * 0.95 {
            self.list.insert(0, Place { path: path.to_path_buf(), at, of });
            self.list.truncate(KEPT);
        }
    }

    pub fn forget(&mut self, path: &Path) {
        self.list.retain(|p| p.path != path);
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn place(&self, path: &Path) -> Option<f64> {
        self.list.iter().find(|p| p.path == path).map(|p| p.at)
    }

    /// The latest that are still there
    pub fn recent(&self, most: usize) -> Vec<&Place> {
        self.list.iter().filter(|p| p.path.exists()).take(most).collect()
    }
}

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Track {
    pub id: i64,
    pub name: String,
    pub on: bool,
}

fn language(code: &str) -> &str {
    match code.split(['-', '_']).next().unwrap_or(code) {
        "en" | "eng" => "English",
        "hi" | "hin" => "Hindi",
        "bn" | "ben" => "Bengali",
        "ta" | "tam" => "Tamil",
        "te" | "tel" => "Telugu",
        "es" | "spa" => "Spanish",
        "fr" | "fra" | "fre" => "French",
        "de" | "deu" | "ger" => "German",
        "it" | "ita" => "Italian",
        "pt" | "por" => "Portuguese",
        "ru" | "rus" => "Russian",
        "ar" | "ara" => "Arabic",
        "ja" | "jpn" => "Japanese",
        "ko" | "kor" => "Korean",
        "zh" | "zho" | "chi" => "Chinese",
        _ => code,
    }
}

/// The tracks of one kind ("audio" or "sub") from mpv's `track-list`
pub fn tracks(list: &str, kind: &str) -> Vec<Track> {
    let list: serde_json::Value = serde_json::from_str(list).unwrap_or_default();
    let mut found = Vec::new();
    for track in list.as_array().into_iter().flatten() {
        if track["type"] != kind {
            continue;
        }
        let Some(id) = track["id"].as_i64() else { continue };
        let text = |key: &str| track[key].as_str().filter(|t| !t.is_empty());
        let language = text("lang").filter(|code| *code != "und").map(language);
        let name = match (language, text("title")) {
            (Some(language), Some(title)) if title != language => format!("{language} — {title}"),
            (Some(language), _) => language.to_string(),
            (None, Some(title)) => title.to_string(),
            (None, None) => format!("Track {id}"),
        };
        found.push(Track { id, name, on: track["selected"] == true });
    }
    found
}

/// Whether `umfarc` puts this computer on the Lite visual level (chosen by the
/// first-run screen). Glass over a moving film is the costliest thing the player
/// draws, so Lite does without it
pub fn lite(umfarc: &str) -> bool {
    let mut general = false;
    for line in umfarc.lines() {
        if line.starts_with('[') {
            general = line == "[General]";
        } else if general && line == "VisualLevel=Lite" {
            return true;
        }
    }
    false
}

/// The same, for the person's own settings
pub fn on_lite() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    config.and_then(|folder| std::fs::read_to_string(folder.join("umfarc")).ok()).is_some_and(|text| lite(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("umfa-videos-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn kinds_go_by_the_ending() {
        assert_eq!(media(Path::new("a/Film.MKV")), Some(Media::Video));
        assert_eq!(media(Path::new("song.flac")), Some(Media::Audio));
        assert_eq!(media(Path::new("film.srt")), Some(Media::Subtitles));
        assert_eq!(media(Path::new("notes.txt")), None);
        assert_eq!(media(Path::new("mp4")), None);
    }

    #[test]
    fn a_playlist_holds_one_kind_in_order() {
        let folder = scratch("list");
        for name in ["ep10.mkv", "ep2.mkv", "ep1.mkv", "ep1.srt", "song.mp3", "read.txt"] {
            std::fs::write(folder.join(name), "x").unwrap();
        }
        let (list, at) = playlist(&folder.join("ep2.mkv"));
        let names: Vec<_> = list.iter().map(|p| p.file_name().unwrap().to_str().unwrap()).collect();
        assert_eq!(names, ["ep1.mkv", "ep2.mkv", "ep10.mkv"]);
        assert_eq!(at, 1);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn places_are_kept_only_from_the_middle() {
        let folder = scratch("places");
        let film = folder.join("film.mkv");
        std::fs::write(&film, "x").unwrap();
        let mut places = Places::default();
        places.note(&film, 5.0, 3600.0);
        assert_eq!(places.place(&film), None);
        places.note(&film, 900.0, 3600.0);
        assert_eq!(places.place(&film), Some(900.0));
        let file = folder.join("state/places.json");
        places.save(&file).unwrap();
        assert_eq!(Places::load(&file).recent(5).len(), 1);
        places.note(&film, 3590.0, 3600.0);
        assert_eq!(places.place(&film), None);
        places.note(&film, 20.0, 30.0);
        assert_eq!(places.place(&film), None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_the_lite_level_does_without_glass() {
        assert!(lite("[Search]\nEngine=x\n[General]\nVisualChoice=Automatic\nVisualLevel=Lite\n"));
        assert!(!lite("[General]\nVisualLevel=Balanced\n"));
        assert!(!lite("[General]\nVisualLevel=Full\n"));
        assert!(!lite("[Other]\nVisualLevel=Lite\n"));
        assert!(!lite(""));
    }

    #[test]
    fn tracks_are_named_by_language_and_title() {
        let list = r#"[{"type":"video","id":1},
            {"type":"audio","id":1,"lang":"hin","selected":true},
            {"type":"audio","id":2,"lang":"eng","title":"Commentary","selected":false},
            {"type":"sub","id":1},
            {"type":"sub","id":2,"lang":"und","title":"Signs"}]"#;
        let audio = tracks(list, "audio");
        assert_eq!(audio[0], Track { id: 1, name: "Hindi".into(), on: true });
        assert_eq!(audio[1].name, "English — Commentary");
        let subtitles: Vec<String> = tracks(list, "sub").into_iter().map(|t| t.name).collect();
        assert_eq!(subtitles, ["Track 1", "Signs"]);
        assert!(tracks("not json", "audio").is_empty());
    }

    #[test]
    fn a_remote_control_stays_inside_the_film() {
        assert_eq!(seek_by(10.0, 5.0, 100.0), Seek::To(15.0));
        assert_eq!(seek_by(10.0, -30.0, 100.0), Seek::To(0.0));
        assert_eq!(seek_by(98.0, 5.0, 100.0), Seek::Next);
        assert_eq!(seek_by(10.0, 5.0, 0.0), Seek::To(15.0)); // length not yet known
        assert_eq!(seek_to(100.0, 100.0), Some(100.0));
        assert_eq!(seek_to(-1.0, 100.0), None);
        assert_eq!(seek_to(101.0, 100.0), None);
        assert_eq!(seek_to(f64::NAN, 100.0), None);
        assert_eq!((percent(0.5), percent(-1.0), percent(7.0), percent(0.004)), (50, 0, 100, 0));
    }
}
