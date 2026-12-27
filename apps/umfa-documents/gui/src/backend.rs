//! The object the screens talk to. The work is in `umfa_documents_core`, on a
//! thread of its own, which owns the open file.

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

        /// Page `page` is drawn in `url`, `width` pixels across
        #[qsignal]
        fn drawn(self: Pin<&mut Backend>, page: i32, small: bool, url: &QString, width: i32, links: &QString);
        /// Where the term being looked for is on a page
        #[qsignal]
        fn found(self: Pin<&mut Backend>, page: i32, areas: &QString);
        #[qsignal]
        fn searched(self: Pin<&mut Backend>);
        #[qsignal]
        fn selected(self: Pin<&mut Backend>, page: i32, areas: &QString, text: &QString);
        #[qsignal]
        fn printers(self: Pin<&mut Backend>, list: &QString);
        /// A page has changed, so it is to be drawn again; with `all`, any may
        /// have. `page` is -1 when there is none to go to
        #[qsignal]
        fn redrawn(self: Pin<&mut Backend>, page: i32, all: bool);
        /// The field that was moved to
        #[qsignal]
        #[cxx_name = "fieldAt"]
        fn field_at(self: Pin<&mut Backend>, page: i32, field: &QString);
        #[qsignal]
        fn saved(self: Pin<&mut Backend>, ok: bool);

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        fn open(self: Pin<&mut Self>, file: &QString);
        #[qinvokable]
        fn unlock(self: Pin<&mut Self>, password: &QString);
        #[qinvokable]
        fn want(self: Pin<&mut Self>, page: i32, width: i32, small: bool);
        #[qinvokable]
        fn find(self: Pin<&mut Self>, term: &QString);
        #[qinvokable]
        fn select(self: Pin<&mut Self>, page: i32, x1: f64, y1: f64, x2: f64, y2: f64);
        #[qinvokable]
        fn turn(self: Pin<&mut Self>);
        #[qinvokable]
        fn reading(self: Pin<&mut Self>, page: i32);
        #[qinvokable]
        #[cxx_name = "askPrinters"]
        fn ask_printers(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "printFile"]
        fn print_file(self: Pin<&mut Self>, printer: &QString, copies: i32, pages: &QString, both_sides: bool);
        /// Marks the text from one point to another: "highlight", "underline"
        /// or "strike"
        #[qinvokable]
        fn mark(self: Pin<&mut Self>, page: i32, kind: &QString, x1: f64, y1: f64, x2: f64, y2: f64, paint: &QString);
        #[qinvokable]
        fn note(self: Pin<&mut Self>, page: i32, x: f64, y: f64, words: &QString, paint: &QString);
        #[qinvokable]
        fn reword(self: Pin<&mut Self>, page: i32, mark: i32, words: &QString);
        /// `points` is JSON: [[x, y], …]
        #[qinvokable]
        fn draw(self: Pin<&mut Self>, page: i32, points: &QString, paint: &QString);
        #[qinvokable]
        fn erase(self: Pin<&mut Self>, page: i32, mark: i32);
        /// `value` is JSON: {"text": …}, {"on": …} or {"choose": [0, …]}
        #[qinvokable]
        fn fill(self: Pin<&mut Self>, page: i32, id: i32, value: &QString);
        /// Asks for the field after or before this one; `id` -1 for none yet
        #[qinvokable]
        fn tab(self: Pin<&mut Self>, page: i32, id: i32, forward: bool);
        #[qinvokable]
        fn undo(self: Pin<&mut Self>);
        /// Over the file itself, or else into a copy beside it
        #[qinvokable]
        fn save(self: Pin<&mut Self>, over: bool);
        /// Called by a QML timer; passes on what the thread has to say
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};
use serde_json::json;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use umfa_documents_core::pdf::{Fill, Shade};
use umfa_documents_core::session::{Making, Session};
use umfa_documents_core::{from_argument, print, recent};

pub enum Ask {
    Open(String),
    Unlock(String),
    Want(i32, i32, bool),
    Find(String),
    Select(i32, (f64, f64), (f64, f64)),
    Turn,
    Reading(i32),
    Printers,
    Print(print::Job),
    Mark(i32, Making, String),
    Undo,
    Save(bool),
    Tab(i32, i32, bool),
}

pub enum Reply {
    State(String),
    Drawn(i32, bool, String, i32, String),
    Found(i32, String),
    Searched,
    Selected(i32, String, String),
    Printers(String),
    Redrawn(i32, bool),
    Field(i32, String),
    Saved(bool),
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

/// Where this run's drawn pages go: the person's own memory-backed folder
pub fn pictures() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(format!("umfa-documents-{}", std::process::id()))
}

/// The file named when the program was started, as Files passes it
fn given() -> Option<PathBuf> {
    let argument: OsString = std::env::args_os().nth(1)?;
    Some(from_argument(&argument, &std::env::current_dir().unwrap_or_default()))
}

fn work(asks: Receiver<Ask>, replies: Sender<Reply>) {
    let folder = pictures();
    {
        use std::os::unix::fs::DirBuilderExt;
        let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder);
    }
    let mut session = Session::new(Some(recent::file()), folder);
    let theme = std::env::var("UMFA_THEME").ok();
    let state = |session: &Session| {
        let mut state = session.view();
        state["look"] = umfa_monitor_core::look(theme.as_deref());
        Reply::State(state.to_string())
    };
    if let Some(path) = given() {
        session.open(path);
    }
    let _ = replies.send(state(&session));
    // Pages wait here, the latest asked for first; small ones after the large
    let mut wanted: [VecDeque<(i32, i32)>; 2] = Default::default();
    loop {
        let busy = session.finding() || wanted.iter().any(|w| !w.is_empty());
        let ask = if busy {
            match asks.try_recv() {
                Ok(ask) => Some(ask),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        } else {
            match asks.recv() {
                Ok(ask) => Some(ask),
                Err(_) => return,
            }
        };
        let mut changed = false;
        // The screens are to hear the state, with pages still wanted
        let mut tell = false;
        let mut saved = None;
        match ask {
            Some(Ask::Open(file)) => {
                session.open(from_argument(&OsString::from(file), &std::env::current_dir().unwrap_or_default()));
                changed = true;
            }
            Some(Ask::Unlock(password)) => {
                session.unlock(&password);
                changed = true;
            }
            Some(Ask::Want(page, width, small)) => {
                let list = &mut wanted[usize::from(small)];
                list.retain(|w| w.0 != page);
                list.push_front((page, width));
            }
            Some(Ask::Find(term)) => session.find(&term),
            Some(Ask::Select(page, from, to)) => {
                let (text, areas) = session.select(page.max(0) as usize, from, to);
                let _ = replies.send(Reply::Selected(page, areas.to_string(), text));
            }
            Some(Ask::Turn) => {
                session.turn();
                changed = true;
            }
            Some(Ask::Reading(page)) => session.reading(page.max(0) as usize),
            Some(Ask::Printers) => {
                let (all, usual) = print::printers();
                let _ = replies.send(Reply::Printers(json!({ "all": all, "usual": usual }).to_string()));
            }
            Some(Ask::Print(job)) => {
                session.print(&job);
                changed = true;
            }
            Some(Ask::Mark(page, making, paint)) => {
                let fill = matches!(making, Making::Fill { .. });
                if session.mark(page.max(0) as usize, making, &paint) {
                    // Filled where one is already looking: the screen stays put
                    let _ = replies.send(Reply::Redrawn(if fill { -1 } else { page }, fill));
                    tell = true;
                }
            }
            Some(Ask::Undo) => {
                let fill = session.last_is_fill();
                if let Some(page) = session.undo() {
                    let _ = replies.send(Reply::Redrawn(page as i32, fill));
                }
                tell = true;
            }
            Some(Ask::Tab(page, id, forward)) => {
                let page = page.max(0) as usize;
                let from = (id >= 0).then_some((page, id));
                if let Some((page, field)) = session.next_field(from, forward, page) {
                    let _ = replies.send(Reply::Field(page as i32, field.to_string()));
                }
            }
            Some(Ask::Save(over)) => {
                saved = Some(session.save(over));
                tell = true;
            }
            // Nothing new: do one piece of what is waiting
            None => {
                let next = wanted[0].pop_front().map(|w| (w, false)).or_else(|| wanted[1].pop_front().map(|w| (w, true)));
                if let Some(((page, width), small)) = next {
                    let number = page.max(0) as usize;
                    if let Some(path) = session.picture(number, width, small) {
                        let on = if small { json!({}) } else { json!({ "links": session.links(number), "marks": session.marks(number), "fields": session.fields(number) }) };
                        let url = QUrl::from_local_file(&QString::from(&path.to_string_lossy().into_owned()));
                        let _ = replies.send(Reply::Drawn(page, small, url.to_qstring().to_string(), width, on.to_string()));
                    }
                } else if let Some((page, areas)) = session.find_step() {
                    let _ = replies.send(Reply::Found(page as i32, areas.to_string()));
                    if !session.finding() {
                        let _ = replies.send(Reply::Searched);
                    }
                }
            }
        }
        if changed {
            wanted = Default::default();
        }
        if (changed || tell) && replies.send(state(&session)).is_err() {
            return;
        }
        // After the state, so that the screens know what was saved
        if let Some(ok) = saved {
            let _ = replies.send(Reply::Saved(ok));
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        std::thread::spawn(move || work(waiting, finished));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
    }

    fn ask(&self, ask: Ask) {
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(ask);
        }
    }

    pub fn open(self: Pin<&mut Self>, file: &QString) {
        self.ask(Ask::Open(file.to_string()));
    }

    pub fn unlock(self: Pin<&mut Self>, password: &QString) {
        self.ask(Ask::Unlock(password.to_string()));
    }

    pub fn want(self: Pin<&mut Self>, page: i32, width: i32, small: bool) {
        self.ask(Ask::Want(page, width, small));
    }

    pub fn find(self: Pin<&mut Self>, term: &QString) {
        self.ask(Ask::Find(term.to_string()));
    }

    pub fn select(self: Pin<&mut Self>, page: i32, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.ask(Ask::Select(page, (x1, y1), (x2, y2)));
    }

    pub fn turn(self: Pin<&mut Self>) {
        self.ask(Ask::Turn);
    }

    pub fn reading(self: Pin<&mut Self>, page: i32) {
        self.ask(Ask::Reading(page));
    }

    pub fn ask_printers(self: Pin<&mut Self>) {
        self.ask(Ask::Printers);
    }

    pub fn print_file(self: Pin<&mut Self>, printer: &QString, copies: i32, pages: &QString, both_sides: bool) {
        let job = print::Job { printer: printer.to_string(), copies: copies.clamp(1, 99) as u32, pages: pages.to_string(), both_sides };
        self.ask(Ask::Print(job));
    }

    pub fn mark(self: Pin<&mut Self>, page: i32, kind: &QString, x1: f64, y1: f64, x2: f64, y2: f64, paint: &QString) {
        let shade = match kind.to_string().as_str() {
            "underline" => Shade::Underline,
            "strike" => Shade::Strike,
            _ => Shade::Highlight,
        };
        self.ask(Ask::Mark(page, Making::Text { shade, from: (x1, y1), to: (x2, y2) }, paint.to_string()));
    }

    pub fn note(self: Pin<&mut Self>, page: i32, x: f64, y: f64, words: &QString, paint: &QString) {
        self.ask(Ask::Mark(page, Making::Note { at: (x, y), words: words.to_string() }, paint.to_string()));
    }

    pub fn reword(self: Pin<&mut Self>, page: i32, mark: i32, words: &QString) {
        self.ask(Ask::Mark(page, Making::Reword { mark: mark.max(0) as usize, words: words.to_string() }, String::new()));
    }

    pub fn draw(self: Pin<&mut Self>, page: i32, points: &QString, paint: &QString) {
        if let Ok(points) = serde_json::from_str::<Vec<(f64, f64)>>(&points.to_string()) {
            self.ask(Ask::Mark(page, Making::Draw { points }, paint.to_string()));
        }
    }

    pub fn erase(self: Pin<&mut Self>, page: i32, mark: i32) {
        self.ask(Ask::Mark(page, Making::Erase { mark: mark.max(0) as usize }, String::new()));
    }

    pub fn fill(self: Pin<&mut Self>, page: i32, id: i32, value: &QString) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&value.to_string()) else { return };
        let fill = if let Some(text) = value["text"].as_str() {
            Fill::Text(text.to_string())
        } else if let Some(on) = value["on"].as_bool() {
            Fill::Tick(on)
        } else if let Some(which) = value["choose"].as_array() {
            Fill::Choose(which.iter().filter_map(|i| i.as_u64()).map(|i| i as usize).collect())
        } else {
            return;
        };
        self.ask(Ask::Mark(page, Making::Fill { id, fill }, String::new()));
    }

    pub fn tab(self: Pin<&mut Self>, page: i32, id: i32, forward: bool) {
        self.ask(Ask::Tab(page, id, forward));
    }

    pub fn undo(self: Pin<&mut Self>) {
        self.ask(Ask::Undo);
    }

    pub fn save(self: Pin<&mut Self>, over: bool) {
        self.ask(Ask::Save(over));
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            match reply {
                Reply::State(state) => self.as_mut().set_state(QString::from(&state)),
                Reply::Drawn(page, small, url, width, links) => {
                    self.as_mut().drawn(page, small, &QString::from(&url), width, &QString::from(&links));
                }
                Reply::Found(page, areas) => self.as_mut().found(page, &QString::from(&areas)),
                Reply::Searched => self.as_mut().searched(),
                Reply::Selected(page, areas, text) => self.as_mut().selected(page, &QString::from(&areas), &QString::from(&text)),
                Reply::Printers(list) => self.as_mut().printers(&QString::from(&list)),
                Reply::Redrawn(page, all) => self.as_mut().redrawn(page, all),
                Reply::Field(page, field) => self.as_mut().field_at(page, &QString::from(&field)),
                Reply::Saved(ok) => self.as_mut().saved(ok),
            }
        }
    }
}
