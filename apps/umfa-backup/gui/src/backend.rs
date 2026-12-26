//! The object the screens talk to. The work is in `umfa_backup_core`, on a
//! thread of its own: a backup takes as long as it takes.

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
        // "" when idle, else "setup", "setting", "backup", "open" or "restore"
        #[qproperty(QString, working)]
        #[qproperty(f64, fraction)]
        #[qproperty(QString, current)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Looks again for drives
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "setUp"]
        fn set_up(self: Pin<&mut Self>, uuid: &QString, password: &QString, again: &QString, protect: bool);
        #[qinvokable]
        #[cxx_name = "backUp"]
        fn back_up(self: Pin<&mut Self>);
        #[qinvokable]
        fn browse(self: Pin<&mut Self>, index: i32, folder: &QString);
        #[qinvokable]
        #[cxx_name = "bringBack"]
        fn bring_back(self: Pin<&mut Self>, what: &QString);
        #[qinvokable]
        #[cxx_name = "setDaily"]
        fn set_daily(self: Pin<&mut Self>, on: bool);
        /// Chooses no drive
        #[qinvokable]
        fn leave(self: Pin<&mut Self>);
        #[qinvokable]
        fn stop(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "openRestored"]
        fn open_restored(self: Pin<&mut Self>);
        /// Called by a QML timer; takes in what the thread has to say
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use umfa_backup_core::sample::Sample;
use umfa_backup_core::session::{Copies, Restic, Session};

pub enum Ask {
    Refresh,
    SetUp(String, String, String, bool),
    BackUp,
    Browse(i32, String),
    BringBack(String),
    Leave,
    Daily(bool),
    OpenRestored,
}

pub enum Reply {
    /// The screens' state, and how many requests had been carried out
    State(String, u64),
    Progress(f64, String),
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    working: QString,
    fraction: f64,
    current: QString,
    asked: u64,
    stop: Arc<AtomicBool>,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

fn serve<C: Copies>(mut session: Session<C>, asks: Receiver<Ask>, replies: Sender<Reply>, stop: Arc<AtomicBool>) {
    let theme = std::env::var("UMFA_THEME").ok();
    let mut done = 0;
    loop {
        let mut state = session.view();
        state["look"] = umfa_monitor_core::look(theme.as_deref());
        if replies.send(Reply::State(state.to_string(), done)).is_err() {
            return;
        }
        let Ok(ask) = asks.recv() else { return };
        let mut tell = |p: umfa_backup_core::Progress| {
            let _ = replies.send(Reply::Progress(p.done, p.current));
        };
        if !matches!(ask, Ask::Refresh | Ask::OpenRestored) {
            done += 1;
        }
        match ask {
            Ask::Refresh => session.refresh(),
            Ask::SetUp(uuid, password, again, protect) => session.set_up(&uuid, &password, &again, protect),
            Ask::BackUp => session.back_up(&stop, &mut tell),
            Ask::Browse(index, folder) => session.browse(index, &folder),
            Ask::BringBack(what) => session.bring_back(&what, &stop, &mut tell),
            Ask::Leave => session.leave(),
            Ask::Daily(on) => session.set_daily(on),
            Ask::OpenRestored => {
                let folder = session.view()["restored"].as_str().unwrap_or("").to_string();
                if !folder.is_empty() {
                    if let Ok(mut child) = Command::new("xdg-open").arg(folder).spawn() {
                        // Waited for elsewhere, so it does not linger
                        std::thread::spawn(move || child.wait());
                    }
                }
            }
        }
    }
}

/// `UMFA_BACKUP_SAMPLE` shows made-up drives: "new" starts with none chosen
fn work(asks: Receiver<Ask>, replies: Sender<Reply>, stop: Arc<AtomicBool>) {
    match std::env::var("UMFA_BACKUP_SAMPLE") {
        Ok(sample) => {
            let mut session = Session::new(Sample::default(), None);
            session.refresh();
            if sample != "new" {
                session.set_up("sample-disk", "made up", "", true);
            }
            serve(session, asks, replies, stop);
        }
        Err(_) => {
            let mut session = Session::new(Restic::here(), Some(umfa_backup_core::settings_folder()));
            session.refresh();
            serve(session, asks, replies, stop);
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        let stop = self.rust().stop.clone();
        std::thread::spawn(move || work(waiting, finished, stop));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
    }

    /// One piece of work at a time
    fn ask(mut self: Pin<&mut Self>, working: &str, ask: Ask) {
        if !self.working().is_empty() {
            return;
        }
        self.rust().stop.store(false, Ordering::SeqCst);
        self.as_mut().rust_mut().asked += 1;
        self.as_mut().set_fraction(0.0);
        self.as_mut().set_current(QString::from(""));
        self.as_mut().set_working(QString::from(working));
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(ask);
        }
    }

    pub fn refresh(self: Pin<&mut Self>) {
        if self.working().is_empty() {
            if let Some(asks) = &self.rust().asks {
                let _ = asks.send(Ask::Refresh);
            }
        }
    }

    pub fn set_up(self: Pin<&mut Self>, uuid: &QString, password: &QString, again: &QString, protect: bool) {
        self.ask("setup", Ask::SetUp(uuid.to_string(), password.to_string(), again.to_string(), protect));
    }

    pub fn back_up(self: Pin<&mut Self>) {
        self.ask("backup", Ask::BackUp);
    }

    pub fn browse(self: Pin<&mut Self>, index: i32, folder: &QString) {
        self.ask("open", Ask::Browse(index, folder.to_string()));
    }

    pub fn bring_back(self: Pin<&mut Self>, what: &QString) {
        self.ask("restore", Ask::BringBack(what.to_string()));
    }

    pub fn set_daily(self: Pin<&mut Self>, on: bool) {
        self.ask("setting", Ask::Daily(on));
    }

    pub fn leave(self: Pin<&mut Self>) {
        self.ask("setup", Ask::Leave);
    }

    pub fn stop(self: Pin<&mut Self>) {
        self.rust().stop.store(true, Ordering::SeqCst);
    }

    pub fn open_restored(self: Pin<&mut Self>) {
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(Ask::OpenRestored);
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            match reply {
                Reply::Progress(fraction, current) => {
                    self.as_mut().set_fraction(fraction);
                    self.as_mut().set_current(QString::from(&current));
                }
                Reply::State(state, done) => {
                    // Older than the latest request, it is not yet the answer to it
                    if done < self.rust().asked {
                        continue;
                    }
                    self.as_mut().set_state(QString::from(&state));
                    self.as_mut().set_working(QString::from(""));
                }
            }
        }
    }
}
