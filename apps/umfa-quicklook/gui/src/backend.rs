//! The object the screen talks to. Files are read, and PDF pages drawn, on a
//! thread of its own. The file to show is the program's argument.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, state)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Go to the file before (-1) or after (1) this one in its folder
        #[qinvokable]
        fn step(self: Pin<&mut Self>, by: i32);
        /// Ask for page `page` (from 0) of the PDF being shown; `drawn` answers
        #[qinvokable]
        fn render(self: Pin<&mut Self>, page: i32);
        /// Open the file in its usual app
        #[qinvokable]
        fn open(self: Pin<&mut Self>);
        /// Called by a QML timer; takes in what the thread has done.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }

    unsafe extern "RustQt" {
        #[qsignal]
        fn drawn(self: Pin<&mut Backend>, page: i32, picture: QString);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::{json, Value};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use umfa_quicklook_core::{address, draw_page, from_argument, look, neighbours, Kind, Look};

pub enum Ask {
    Step(i32),
    /// For the file shown as number `serial`, so that late asks are dropped
    Page(u32, i32),
}

pub enum Reply {
    /// The screen's state, and the file it is about
    State(String, PathBuf),
    Page(u32, i32, String),
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
    /// Counts the files shown
    serial: Arc<AtomicU32>,
    /// The file being shown
    path: Option<PathBuf>,
}

/// Where this window's PDF pages are drawn: readable by this user only
fn pages_folder() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(format!("umfa-quicklook-{}", std::process::id()))
}

pub fn clean_up() {
    let _ = std::fs::remove_dir_all(pages_folder());
}

fn state(look: &Look, serial: u32, at: usize, of: usize) -> String {
    let entries: Vec<Value> = look.entries.iter().map(|e| json!({ "name": e.name, "folder": e.folder, "size": e.size })).collect();
    let colours = umfa_monitor_core::look(std::env::var("UMFA_THEME").ok().as_deref());
    json!({
        "serial": serial,
        "name": look.name,
        "kind": look.kind.word(),
        "kindName": look.kind_name,
        "size": look.size,
        "modified": look.modified,
        "address": if matches!(look.kind, Kind::Image | Kind::Animation | Kind::Audio | Kind::Video) { address(&look.path) } else { String::new() },
        "extension": look.path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default(),
        "text": look.text,
        "cut": look.cut,
        "entries": entries,
        "count": look.count,
        "pages": look.pages,
        "ratio": look.ratio,
        "problem": look.problem,
        "at": at + 1,
        "of": of,
        "look": colours,
    })
    .to_string()
}

fn work(first: Option<PathBuf>, asks: Receiver<Ask>, replies: Sender<Reply>, current: Arc<AtomicU32>) {
    let Some(mut path) = first else {
        let mut none = look(std::path::Path::new(""));
        none.problem = "No file was chosen".into();
        let _ = replies.send(Reply::State(state(&none, 0, 0, 1), PathBuf::new()));
        return;
    };
    let beside = neighbours(&path);
    let mut at = beside.iter().position(|p| p == &path).unwrap_or(0);
    let folder = pages_folder();
    let mut serial = 1;
    let mut shown = look(&path);
    current.store(serial, Ordering::Relaxed);
    if replies.send(Reply::State(state(&shown, serial, at, beside.len()), path.clone())).is_err() {
        return;
    }
    for ask in asks {
        match ask {
            Ask::Step(by) => {
                let next = at.saturating_add_signed(by as isize).min(beside.len().saturating_sub(1));
                if next == at {
                    continue;
                }
                at = next;
                path = beside[at].clone();
                serial += 1;
                shown = look(&path);
                current.store(serial, Ordering::Relaxed);
                let _ = std::fs::remove_dir_all(&folder);
                if replies.send(Reply::State(state(&shown, serial, at, beside.len()), path.clone())).is_err() {
                    return;
                }
            }
            Ask::Page(of, page) => {
                let Ok(number) = u32::try_from(page) else { continue };
                if of != serial || number >= shown.pages {
                    continue;
                }
                let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder);
                let picture = draw_page(&path, number + 1, &folder, &format!("{serial}-{number}"));
                if replies.send(Reply::Page(serial, page, picture.map(|p| address(&p)).unwrap_or_default())).is_err() {
                    return;
                }
            }
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let here = std::env::current_dir().unwrap_or_else(|_| "/".into());
        let first = std::env::args_os()
            .skip(1)
            .find(|a| !a.to_string_lossy().starts_with("--"))
            .map(|a| from_argument(&a, &here));
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        let serial = self.rust().serial.clone();
        std::thread::spawn(move || work(first, waiting, finished, serial));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
    }

    fn ask(&self, ask: Ask) {
        if let Some(asks) = self.rust().asks.as_ref() {
            let _ = asks.send(ask);
        }
    }

    pub fn step(self: Pin<&mut Self>, by: i32) {
        self.ask(Ask::Step(by));
    }

    pub fn render(self: Pin<&mut Self>, page: i32) {
        let serial = self.rust().serial.load(Ordering::Relaxed);
        self.ask(Ask::Page(serial, page));
    }

    // Here and not on the thread, which may be busy drawing a page when the window closes
    pub fn open(self: Pin<&mut Self>) {
        let Some(path) = self.rust().path.as_ref().filter(|p| !p.as_os_str().is_empty()) else { return };
        if let Err(e) = std::process::Command::new("xdg-open").arg(path).spawn() {
            eprintln!("could not open {}: {e}", path.display());
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            match reply {
                Reply::State(state, path) => {
                    self.as_mut().rust_mut().path = Some(path);
                    self.as_mut().set_state(QString::from(&state));
                }
                // A page of a file no longer shown is dropped
                Reply::Page(serial, page, picture) if serial == self.rust().serial.load(Ordering::Relaxed) => {
                    self.as_mut().drawn(page, QString::from(&picture));
                }
                Reply::Page(..) => {}
            }
        }
    }
}
