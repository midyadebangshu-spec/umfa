//! A video or song that will not play. The person chooses the file; this looks
//! at whether it is whole, whether it can be read, and what opens it. The file's
//! name is shown on the screen only.

use crate::{finish, line, open, run_all, Check};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

const PLAYER: &str = "org.umfa.videos.desktop";
/// Endings a browser gives a file it has not finished
const UNFINISHED: [&str; 4] = ["part", "crdownload", "partial", "tmp"];
/// Endings of files a shop has locked to its own app
const LOCKED: [&str; 3] = ["m4p", "aax", "aa"];

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Media {
    pub chosen: Option<String>,
    pub there: bool,
    pub size: u64,
    /// The kinds of stream inside, ("video", "h264"); none when it cannot be read
    pub streams: Vec<(String, String)>,
    /// Whether the tool that reads files could be run
    pub read: bool,
    /// Its type, such as "video/mp4"
    pub mime: String,
    /// The menu entry that opens it
    pub opener: String,
}

/// The streams in `ffprobe -show_entries stream=codec_type,codec_name -of json`
pub fn streams(said: &str) -> Vec<(String, String)> {
    let Ok(answer) = serde_json::from_str::<Value>(said) else { return Vec::new() };
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    answer["streams"].as_array().into_iter().flatten().map(|s| (text(&s["codec_type"]), text(&s["codec_name"]))).filter(|s| s.0 == "video" || s.0 == "audio").collect()
}

fn look_at(path: &str) -> Media {
    let facts = std::fs::metadata(path);
    let mut now = Media { chosen: Some(path.to_string()), there: facts.as_ref().is_ok_and(|m| m.is_file()), size: facts.map_or(0, |m| m.len()), ..Media::default() };
    if !now.there {
        return now;
    }
    let words = line(&["-v", "error", "-show_entries", "stream=codec_type,codec_name", "-of", "json", "-protocol_whitelist", "file", "-i", path]);
    if let Some((_, said)) = finish("ffprobe", &words, Duration::from_secs(20)) {
        now.read = true;
        now.streams = streams(&said);
    }
    now.mime = ask("xdg-mime", &["query", "filetype", path]).map(|m| m.trim().to_string()).unwrap_or_default();
    if !now.mime.is_empty() {
        now.opener = ask("xdg-mime", &["query", "default", &now.mime]).map(|m| m.trim().to_string()).unwrap_or_default();
    }
    now
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// Make this app the one that opens such files
    Opens { mime: String, app: String },
    Play(String),
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Opens { mime, app } => vec![line(&["xdg-mime", "default", app, mime])],
            Fix::Play(path) => vec![line(&["umfa-videos", path])],
        }
    }
}

const FILE: usize = 0;
const CONTENT: usize = 1;
const PLAYS: usize = 2;

fn way(now: &Media, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let has = |kind: &str| now.streams.iter().any(|s| s.0 == kind);
    let inside = match (has("video"), has("audio")) {
        (true, true) => "Picture and sound",
        (true, false) => "Picture only",
        (false, true) => "Sound",
        _ => "Readable",
    };
    crate::way(&[("note", "File", "Whole"), ("box", "Inside", inside), ("done", "Player", "Videos")], at)
}

fn extension(path: &str) -> String {
    Path::new(path).extension().map_or_else(String::new, |e| e.to_string_lossy().to_lowercase())
}

pub fn diagnose(now: &Media) -> Finding {
    let Some(path) = &now.chosen else {
        return Finding::absent("Which file will not play?", "Choose the video or song.", "A video on a website instead? Check the Sound and Internet pages.");
    };
    let name = Path::new(path).file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    if !now.there {
        return Finding::wrong("The file is not there", &format!("{name} cannot be found."), "It may have been moved, or its drive unplugged.", way(now, Some((FILE, "File", "Missing"))));
    }
    if now.size == 0 || UNFINISHED.contains(&extension(path).as_str()) {
        return Finding::wrong("The file is not complete", &format!("{name} did not finish downloading or copying."), "Umfa cannot finish it from here.", way(now, Some((FILE, "File", "Not complete"))))
            .steps(&["Download or copy it again, and let it finish.", "Coming from a drive or a phone? Eject it properly after copying."]);
    }
    if LOCKED.contains(&extension(path).as_str()) {
        return Finding::wrong("The file is locked by its shop", &format!("{name} only plays in the shop's own app."), "", way(now, Some((CONTENT, "Inside", "Locked"))))
            .steps(&["Play it in the shop's app or on its website.", "Look for a way to download it without the lock."]);
    }
    if now.read && now.streams.is_empty() {
        return Finding::wrong("The file cannot be read", &format!("{name} is damaged, or is not a video or song."), "", way(now, Some((CONTENT, "Inside", "Damaged"))))
            .steps(&["Download or copy it again.", "Ask whoever sent it to send it once more."]);
    }
    let playable = now.mime.starts_with("video/") || now.mime.starts_with("audio/");
    if playable && !now.opener.is_empty() && now.opener != PLAYER {
        return Finding::wrong("Another app opens this kind of file", "It may not be able to play it.", "Videos plays nearly everything. You can choose it for this kind of file.",
                              way(now, Some((PLAYS, "Player", "Another app")))).with("Open these with Videos", Fix::Opens { mime: now.mime.clone(), app: PLAYER.into() }).maybe();
    }
    let video = now.streams.iter().any(|s| s.0 == "video");
    if video && !now.streams.iter().any(|s| s.0 == "audio") {
        return Finding::fine("This video has no sound in it", &format!("{name} was made without sound."), "Nothing is wrong with your computer.", way(now, None));
    }
    Finding::fine("The file looks fine", &format!("{name} can be read."), "Play it below. Picture but no sound? Check the Sound page.", way(now, None))
}

pub fn sample(which: &str) -> Option<Media> {
    let stream = |kind: &str, codec: &str| (kind.to_string(), codec.to_string());
    let fine = Media { chosen: Some("/home/you/Videos/holiday.mp4".into()), there: true, size: 900_000_000, read: true, streams: vec![stream("video", "h264"), stream("audio", "aac")],
                       mime: "video/mp4".into(), opener: PLAYER.into() };
    Some(match which {
        "no-file" => Media::default(),
        "part-file" => Media { chosen: Some("/home/you/Downloads/film.mkv.part".into()), ..fine },
        "damaged" => Media { streams: Vec::new(), ..fine },
        "other-player" => Media { opener: "org.example.Player.desktop".into(), ..fine },
        "plays" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Media;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Media> {
        sample(which)
    }

    fn well() -> Media {
        Media::default()
    }

    fn read() -> Media {
        Media::default()
    }

    fn refresh(before: &Media) -> Media {
        before.chosen.as_deref().map(look_at).unwrap_or_default()
    }

    fn pick(now: &mut Media, what: &str, real: bool) {
        *now = match what {
            "" => Media::default(),
            path if real => Media { chosen: Some(path.to_string()), ..Media::default() },
            _ => sample("plays").unwrap_or_default(),
        };
    }

    fn diagnose(now: &Media) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        match fix {
            Fix::Play(path) => open(&["umfa-videos", path]),
            Fix::Opens { .. } => run_all(&fix.commands(), Duration::from_secs(10)),
        }
    }

    fn undone(fix: &Fix, before: &Media) -> Option<Fix> {
        match fix {
            Fix::Opens { mime, .. } if !before.opener.is_empty() => Some(Fix::Opens { mime: mime.clone(), app: before.opener.clone() }),
            _ => None,
        }
    }

    fn pretend(now: &mut Media, fix: &Fix) {
        if let Fix::Opens { app, .. } = fix {
            now.opener = app.clone();
        }
    }

    fn browses() -> bool {
        true
    }

    fn trial(now: &Media) -> Option<(&'static str, &'static str)> {
        let found = diagnose(now);
        (found.fine && !found.absent).then_some(("Play it", "Opening it…"))
    }

    fn try_out(now: &mut Media) -> &'static str {
        let played = now.chosen.as_ref().is_some_and(|path| Self::run(&Fix::Play(path.clone())));
        if played { "Is it playing?" } else { "Videos could not be opened." }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_is_inside() {
        let said = r#"{"streams":[{"codec_type":"video","codec_name":"h264"},{"codec_type":"subtitle","codec_name":"srt"}]}"#;
        assert_eq!(streams(said), [("video".to_string(), "h264".to_string())]);
        assert!(streams("").is_empty());
    }

    #[test]
    fn says_what_is_in_the_way() {
        let found = |which: &str| diagnose(&sample(which).unwrap());
        assert!(found("no-file").absent && found("plays").fine);
        assert_eq!(found("part-file").title, "The file is not complete");
        assert_eq!(found("damaged").title, "The file cannot be read");
        assert!(matches!(found("other-player").action, Some((_, Fix::Opens { .. }))));
        // The file's name stays out of what the report takes
        assert!(["part-file", "damaged", "plays"].iter().all(|w| !found(w).title.contains("holiday") && !found(w).title.contains("film")));
    }
}
