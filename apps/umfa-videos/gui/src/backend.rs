//! The object the screen talks to. It owns the mpv player; the screen draws from
//! it and a timer asks it now and then how far it has got.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(u64, handle)]
        #[qproperty(QString, title)]
        #[qproperty(bool, open)]
        #[qproperty(bool, playing)]
        #[qproperty(bool, sound_only, cxx_name = "soundOnly")]
        #[qproperty(f64, position)]
        #[qproperty(f64, duration)]
        #[qproperty(i32, volume)]
        #[qproperty(bool, muted)]
        #[qproperty(f64, speed)]
        #[qproperty(QString, audio)]
        #[qproperty(QString, subtitles)]
        #[qproperty(QString, queue)]
        #[qproperty(QString, recent)]
        #[qproperty(QString, problem)]
        #[qproperty(QString, glass_source, cxx_name = "glassSource")]
        #[qproperty(QString, drop_source, cxx_name = "dropSource")]
        type Backend = super::BackendRust;

        /// The screen can draw: open what the program was given
        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// A path or a `file://` address; a subtitle file joins the film playing
        #[qinvokable]
        fn load(self: Pin<&mut Self>, what: QString);
        #[qinvokable]
        fn toggle(self: Pin<&mut Self>);
        #[qinvokable]
        fn seek(self: Pin<&mut Self>, to: f64);
        #[qinvokable]
        fn skip(self: Pin<&mut Self>, by: f64);
        #[qinvokable]
        #[cxx_name = "chooseVolume"]
        fn choose_volume(self: Pin<&mut Self>, volume: i32);
        #[qinvokable]
        #[cxx_name = "toggleMute"]
        fn toggle_mute(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "chooseSpeed"]
        fn choose_speed(self: Pin<&mut Self>, speed: f64);
        #[qinvokable]
        #[cxx_name = "chooseAudio"]
        fn choose_audio(self: Pin<&mut Self>, id: i32);
        /// 0 turns subtitles off
        #[qinvokable]
        #[cxx_name = "chooseSubtitle"]
        fn choose_subtitle(self: Pin<&mut Self>, id: i32);
        /// How far down subtitles sit, in percent of the window; 100 is the bottom
        #[qinvokable]
        #[cxx_name = "placeSubtitles"]
        fn place_subtitles(self: Pin<&mut Self>, percent: i32);
        /// Play the one before (-1) or after (1)
        #[qinvokable]
        fn step(self: Pin<&mut Self>, by: i32);
        #[qinvokable]
        fn jump(self: Pin<&mut Self>, to: i32);
        #[qinvokable]
        #[cxx_name = "clearRecent"]
        fn clear_recent(self: Pin<&mut Self>);
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
        /// The window is closing
        #[qinvokable]
        fn leave(self: Pin<&mut Self>);
    }
}

use crate::mpv::{Happened, Mpv};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::json;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::ffi::{c_char, c_int, CString};
use umfa_videos_core::{from_argument, media, on_lite, percent, playlist, seek_by, seek_to, tracks, Media, Places, Seek};

/// What is playing, as cpp/mpris.cpp takes it; the two must match
#[repr(C)]
struct Now {
    status: c_int, // 0 stopped, 1 playing, 2 paused
    title: *const c_char,
    artist: *const c_char,
    url: *const c_char,
    track: u32, // 0 when nothing is open
    position: f64,
    duration: f64,
    rate: f64,
    volume: f64, // 0 to 1
    next: bool,
    previous: bool,
}

extern "C" {
    fn umfa_videos_awake(on: bool);
    fn umfa_videos_mpris_show(now: *const Now);
    fn umfa_videos_mpris_take(value: *mut f64, track: *mut u32) -> c_int;
}

const GLASS: &str = "qrc:/umfa/widgets/org.umfa.home/contents/ui/LiquidGlass.qml";
const DROP: &str = "qrc:/umfa/widgets/org.umfa.deckglass/contents/ui/WaterDrop.qml";

pub struct BackendRust {
    handle: u64,
    title: QString,
    open: bool,
    playing: bool,
    sound_only: bool,
    position: f64,
    duration: f64,
    volume: i32,
    muted: bool,
    speed: f64,
    audio: QString,
    subtitles: QString,
    queue: QString,
    recent: QString,
    problem: QString,
    glass_source: QString,
    drop_source: QString,
    mpv: Option<Mpv>,
    files: Vec<PathBuf>,
    at: usize,
    places: Places,
    noted: Instant,
    loaded: bool,
    /// A number for each file played, by which a remote control knows it
    track: u32,
    /// A remote control said "stop": paused at the start until played again
    stopped: bool,
}

impl Default for BackendRust {
    fn default() -> Self {
        // Nothing of the user's own mpv settings or scripts, and nothing fetched
        // from the network
        let mpv = Mpv::new(&[
            ("vo", "libmpv"),
            ("hwdec", "auto-safe"),
            ("keep-open", "yes"),
            ("idle", "yes"),
            ("ytdl", "no"),
            ("load-scripts", "no"),
            ("sub-auto", "fuzzy"),
            ("audio-display", "embedded-first"),
            ("osd-level", "0"),
            ("input-default-bindings", "no"),
        ]);
        // mpv's lighter picture processing: its default is too much for an old
        // graphics chip and heats the computer. Built-in profiles exist only
        // once mpv has started
        if let Some(mpv) = mpv.as_ref() {
            mpv.command(&[b"apply-profile", b"fast"]);
        }
        // On the Lite level there is no glass and no water drop: the screen then
        // draws plain dark controls
        let lite = on_lite();
        BackendRust {
            handle: mpv.as_ref().map_or(0, Mpv::address),
            title: QString::default(),
            open: false,
            playing: false,
            sound_only: false,
            position: 0.0,
            duration: 0.0,
            volume: 100,
            muted: false,
            speed: 1.0,
            audio: QString::from("[]"),
            subtitles: QString::from("[]"),
            queue: QString::from("[]"),
            recent: QString::from("[]"),
            problem: QString::default(),
            glass_source: QString::from(if lite { "" } else { GLASS }),
            drop_source: QString::from(if lite { "" } else { DROP }),
            mpv,
            files: Vec::new(),
            at: 0,
            places: Places::file().map(|f| Places::load(&f)).unwrap_or_default(),
            noted: Instant::now(),
            loaded: false,
            track: 0,
            stopped: false,
        }
    }
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        self.as_mut().show_recent();
        if self.rust().mpv.is_none() {
            self.as_mut().set_problem(QString::from("The video engine could not start"));
            return;
        }
        let first = std::env::args_os().skip(1).find(|a| !a.to_string_lossy().starts_with("--"));
        if let Some(first) = first {
            let here = std::env::current_dir().unwrap_or_else(|_| "/".into());
            self.open_file(from_argument(&first, &here));
        }
    }

    pub fn load(self: Pin<&mut Self>, what: QString) {
        let here = std::env::current_dir().unwrap_or_else(|_| "/".into());
        let what = what.to_string();
        self.open_file(from_argument(OsStr::new(&what), &here));
    }

    fn open_file(mut self: Pin<&mut Self>, path: PathBuf) {
        if !path.is_file() {
            self.as_mut().set_problem(QString::from("That file is no longer there"));
            return;
        }
        if media(&path) == Some(Media::Subtitles) && self.rust().loaded {
            self.command(&[b"sub-add", path.as_os_str().as_bytes()]);
            return;
        }
        self.as_mut().note_place();
        let (files, at) = playlist(&path);
        self.as_mut().rust_mut().files = files;
        self.play_at(at);
    }

    fn play_at(mut self: Pin<&mut Self>, at: usize) {
        let Some(path) = self.rust().files.get(at).cloned() else { return };
        let from = self.rust().places.place(&path);
        if let Some(mpv) = self.rust().mpv.as_ref() {
            mpv.set("start", &from.map_or("none".into(), |seconds| format!("{seconds:.1}")));
            mpv.command(&[b"loadfile", path.as_os_str().as_bytes()]);
            mpv.set("pause", "no");
        }
        {
            let mut rust = self.as_mut().rust_mut();
            rust.at = at;
            rust.loaded = false;
            rust.noted = Instant::now();
            rust.track += 1;
            rust.stopped = false;
        }
        let shown: Vec<_> = self.rust().files.iter().enumerate().map(|(i, f)| json!({ "name": name(f), "on": i == at })).collect();
        self.as_mut().set_queue(QString::from(&json!(shown).to_string()));
        self.as_mut().set_title(QString::from(&name(&path)));
        self.as_mut().set_sound_only(media(&path) == Some(Media::Audio));
        self.as_mut().set_problem(QString::default());
        self.as_mut().set_position(from.unwrap_or(0.0));
        self.as_mut().set_duration(0.0);
        self.as_mut().set_open(true);
    }

    fn command(&self, args: &[&[u8]]) {
        if let Some(mpv) = self.rust().mpv.as_ref() {
            mpv.command(args);
        }
    }

    fn property(&self, key: &str, value: &str) {
        if let Some(mpv) = self.rust().mpv.as_ref() {
            mpv.set(key, value);
        }
    }

    pub fn toggle(self: Pin<&mut Self>) {
        if self.rust().mpv.as_ref().is_some_and(|m| m.flag("eof-reached")) {
            self.command(&[b"seek", b"0", b"absolute"]);
            self.property("pause", "no");
        } else {
            self.command(&[b"cycle", b"pause"]);
        }
    }

    pub fn seek(self: Pin<&mut Self>, to: f64) {
        self.command(&[b"seek", format!("{to:.2}").as_bytes(), b"absolute"]);
    }

    pub fn skip(self: Pin<&mut Self>, by: f64) {
        self.command(&[b"seek", format!("{by:.2}").as_bytes(), b"relative"]);
    }

    pub fn choose_volume(mut self: Pin<&mut Self>, volume: i32) {
        let volume = volume.clamp(0, 100);
        self.property("volume", &volume.to_string());
        self.property("mute", "no");
        self.as_mut().set_volume(volume);
        self.as_mut().set_muted(false);
    }

    pub fn toggle_mute(self: Pin<&mut Self>) {
        self.command(&[b"cycle", b"mute"]);
    }

    pub fn choose_speed(mut self: Pin<&mut Self>, speed: f64) {
        let speed = speed.clamp(0.25, 3.0);
        self.property("speed", &format!("{speed:.2}"));
        self.as_mut().set_speed(speed);
    }

    pub fn choose_audio(self: Pin<&mut Self>, id: i32) {
        self.property("aid", &id.to_string());
    }

    pub fn choose_subtitle(self: Pin<&mut Self>, id: i32) {
        self.property("sid", &if id > 0 { id.to_string() } else { "no".into() });
    }

    pub fn place_subtitles(self: Pin<&mut Self>, percent: i32) {
        self.property("sub-pos", &percent.clamp(50, 100).to_string());
    }

    pub fn step(self: Pin<&mut Self>, by: i32) {
        let to = self.rust().at as i64 + i64::from(by);
        self.jump(i32::try_from(to).unwrap_or(-1));
    }

    pub fn jump(mut self: Pin<&mut Self>, to: i32) {
        let Ok(to) = usize::try_from(to) else { return };
        if to < self.rust().files.len() && to != self.rust().at {
            self.as_mut().note_place();
            self.play_at(to);
        }
    }

    fn note_place(mut self: Pin<&mut Self>) {
        if !self.rust().loaded {
            return;
        }
        let Some(path) = self.rust().files.get(self.rust().at).cloned() else { return };
        let (at, of) = (self.rust().position, self.rust().duration);
        self.as_mut().rust_mut().places.note(&path, at, of);
        self.as_mut().rust_mut().noted = Instant::now();
        self.save_places();
    }

    fn save_places(mut self: Pin<&mut Self>) {
        if let Some(file) = Places::file() {
            if let Err(e) = self.rust().places.save(&file) {
                eprintln!("could not remember where this was left: {e}");
            }
        }
        self.as_mut().show_recent();
    }

    fn show_recent(mut self: Pin<&mut Self>) {
        let recent: Vec<_> = self.rust().places.recent(4).into_iter()
            .map(|p| json!({ "name": name(&p.path), "path": umfa_quicklook_core::address(&p.path), "at": p.at, "of": p.of }))
            .collect();
        self.as_mut().set_recent(QString::from(&json!(recent).to_string()));
    }

    pub fn clear_recent(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().places.clear();
        self.save_places();
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        self.as_mut().obey();
        self.as_mut().look();
        self.tell();
    }

    /// Does what a remote control has asked since the last look
    fn obey(mut self: Pin<&mut Self>) {
        loop {
            let (mut value, mut track) = (0.0, 0);
            // SAFETY: two places to write to, and the call is on the main thread
            let asked = unsafe { umfa_videos_mpris_take(&mut value, &mut track) };
            if asked == 0 {
                return;
            }
            if !*self.open() {
                continue;
            }
            // The numbers are those of `Ask` in cpp/mpris.cpp
            match asked {
                1 => self.as_mut().resume(),
                2 => self.property("pause", "yes"),
                3 => self.as_mut().toggle(),
                4 => {
                    self.property("pause", "yes");
                    self.command(&[b"seek", b"0", b"absolute"]);
                    self.as_mut().rust_mut().stopped = true;
                }
                5 => self.as_mut().step(1),
                6 => self.as_mut().step(-1),
                7 => match seek_by(*self.position(), value, *self.duration()) {
                    Seek::To(to) => self.as_mut().seek(to),
                    Seek::Next => self.as_mut().step(1),
                },
                // Meant for one file only: the next may have begun meanwhile
                8 if track == self.rust().track => {
                    if let Some(to) = seek_to(value, *self.duration()) {
                        self.as_mut().seek(to);
                    }
                }
                9 => self.as_mut().choose_volume(percent(value)),
                10 if value > 0.0 => self.as_mut().choose_speed(value),
                // A speed of nothing is a pause, as MPRIS has it
                10 => self.property("pause", "yes"),
                _ => {}
            }
        }
    }

    fn resume(mut self: Pin<&mut Self>) {
        if self.rust().mpv.as_ref().is_some_and(|m| m.flag("eof-reached")) {
            self.command(&[b"seek", b"0", b"absolute"]);
        }
        self.property("pause", "no");
        self.as_mut().rust_mut().stopped = false;
    }

    /// Says what is playing to whoever listens
    fn tell(mut self: Pin<&mut Self>) {
        let rust = self.rust();
        let path = rust.files.get(rust.at).filter(|_| rust.open);
        // A song is named by its own tags; a film by its file, as on the screen
        let tag = |key: &str| {
            let mpv = rust.mpv.as_ref().filter(|_| rust.loaded && rust.sound_only)?;
            mpv.get(&format!("metadata/by-key/{key}")).filter(|v| !v.is_empty())
        };
        let text = |s: String| CString::new(s).unwrap_or_default();
        let title = text(tag("title").unwrap_or_else(|| rust.title.to_string()));
        let artist = text(tag("artist").unwrap_or_default());
        let url = text(path.map(|p| umfa_quicklook_core::address(p)).unwrap_or_default());
        let now = Now {
            status: match (rust.loaded, rust.playing) {
                (false, _) => 0,
                (true, true) => 1,
                (true, false) if rust.stopped => 0,
                (true, false) => 2,
            },
            title: title.as_ptr(),
            artist: artist.as_ptr(),
            url: url.as_ptr(),
            track: if path.is_some() { rust.track } else { 0 },
            position: rust.position,
            duration: rust.duration,
            rate: rust.speed,
            volume: if rust.muted { 0.0 } else { f64::from(rust.volume) / 100.0 },
            next: path.is_some() && rust.at + 1 < rust.files.len(),
            previous: path.is_some() && rust.at > 0,
        };
        // SAFETY: the strings live until the call returns, and it copies them
        unsafe { umfa_videos_mpris_show(&now) };
        if self.rust().playing {
            self.as_mut().rust_mut().stopped = false;
        }
    }

    /// Takes in what mpv has to say
    fn look(mut self: Pin<&mut Self>) {
        let happened = self.rust().mpv.as_ref().map(Mpv::events).unwrap_or_default();
        for event in happened {
            match event {
                Happened::Loaded => self.as_mut().rust_mut().loaded = true,
                Happened::Failed(why) => {
                    eprintln!("could not play: {why}");
                    self.as_mut().rust_mut().loaded = false;
                    self.as_mut().set_problem(QString::from("This file could not be played"));
                }
            }
        }
        if !self.rust().loaded {
            self.as_mut().set_playing(false);
            unsafe { umfa_videos_awake(false) };
            return;
        }
        let Some(mpv) = self.rust().mpv.as_ref() else { return };
        let ended = mpv.flag("eof-reached");
        let playing = !mpv.flag("pause") && !ended;
        let position = mpv.number("time-pos");
        let duration = mpv.number("duration");
        let volume = mpv.number("volume");
        let muted = mpv.flag("mute");
        let speed = mpv.number("speed");
        let list = mpv.get("track-list").unwrap_or_default();
        let named = |kind| QString::from(&json!(tracks(&list, kind)).to_string());
        let (audio, subtitles) = (named("audio"), named("sub"));
        let sound_only = !list.is_empty() && tracks(&list, "video").is_empty();
        if let Some(position) = position {
            self.as_mut().set_position(position);
        }
        if let Some(duration) = duration {
            self.as_mut().set_duration(duration);
        }
        if let Some(volume) = volume {
            self.as_mut().set_volume(volume.round() as i32);
        }
        if let Some(speed) = speed {
            self.as_mut().set_speed(speed);
        }
        self.as_mut().set_muted(muted);
        self.as_mut().set_playing(playing);
        self.as_mut().set_audio(audio);
        self.as_mut().set_subtitles(subtitles);
        self.as_mut().set_sound_only(sound_only);
        let awake = playing && !sound_only;
        unsafe { umfa_videos_awake(awake) };
        if ended && self.rust().at + 1 < self.rust().files.len() {
            self.as_mut().note_place();
            let next = self.rust().at + 1;
            self.play_at(next);
        } else if playing && self.rust().noted.elapsed().as_secs() >= 5 {
            self.note_place();
        }
    }

    pub fn leave(mut self: Pin<&mut Self>) {
        self.as_mut().note_place();
        self.property("pause", "yes");
        unsafe { umfa_videos_awake(false) };
    }
}
