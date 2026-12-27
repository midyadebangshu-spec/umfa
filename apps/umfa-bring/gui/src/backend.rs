//! The object the screens talk to. The work is in `umfa_bring_core`, on a thread
//! of its own: copying takes as long as it takes.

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
        // "" when idle, else "looking", "copying" or "closing"
        #[qproperty(QString, working)]
        #[qproperty(f64, fraction)]
        #[qproperty(QString, current)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Looks again for drives
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);
        /// Opens the drives
        #[qinvokable]
        fn look(self: Pin<&mut Self>);
        #[qinvokable]
        fn choose(self: Pin<&mut Self>, who: i32);
        /// `ticked` is a JSON list of ids
        #[qinvokable]
        #[cxx_name = "copyTicked"]
        fn copy_ticked(self: Pin<&mut Self>, ticked: &QString);
        /// To the first screen, closing the drives
        #[qinvokable]
        fn back(self: Pin<&mut Self>);
        #[qinvokable]
        fn stop(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "openHome"]
        fn open_home(self: Pin<&mut Self>);
        /// Closes the drives before the window goes
        #[qinvokable]
        #[cxx_name = "closeDown"]
        fn close_down(self: Pin<&mut Self>);
        /// Called by a QML timer; takes in what the thread has to say
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use umfa_bring_core::sample::Sample;
use umfa_bring_core::session::{Computer, Here, Session};
use umfa_bring_core::Progress;

pub enum Ask {
    Refresh,
    Look,
    Choose(i32),
    Copy(String),
    Back,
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

fn serve<C: Computer>(mut session: Session<C>, asks: Receiver<Ask>, replies: Sender<Reply>, stop: Arc<AtomicBool>) {
    let theme = std::env::var("UMFA_THEME").ok();
    let mut done = 0;
    session.refresh();
    loop {
        let mut state = session.view();
        state["look"] = umfa_monitor_core::look(theme.as_deref());
        if replies.send(Reply::State(state.to_string(), done)).is_err() {
            return;
        }
        let Ok(ask) = asks.recv() else { return };
        if !matches!(ask, Ask::Refresh) {
            done += 1;
        }
        // Many small files would otherwise flood the screen
        let mut said = Instant::now();
        let mut tell = |p: Progress| {
            if said.elapsed() >= Duration::from_millis(80) {
                said = Instant::now();
                let fraction = if p.total == 0 { 0.0 } else { p.done as f64 / p.total as f64 };
                let _ = replies.send(Reply::Progress(fraction, p.current.to_string_lossy().into_owned()));
            }
        };
        match ask {
            Ask::Refresh => session.refresh(),
            Ask::Look => session.look(),
            Ask::Choose(who) => session.choose(usize::try_from(who).ok()),
            Ask::Copy(ticked) => session.copy(&serde_json::from_str::<Vec<String>>(&ticked).unwrap_or_default(), &stop, &mut tell),
            Ask::Back => session.back(),
        }
    }
}

/// `UMFA_BRING_SAMPLE` shows made-up drives and copies into a made-up Home
fn work(asks: Receiver<Ask>, replies: Sender<Reply>, stop: Arc<AtomicBool>) {
    if std::env::var_os("UMFA_BRING_SAMPLE").is_some() {
        let sample = Sample::new(&std::env::temp_dir().join("umfa-bring-sample"));
        let home = sample.home();
        serve(Session::new(sample, home), asks, replies, stop);
    } else if let Some(home) = std::env::var_os("HOME") {
        serve(Session::new(Here::default(), PathBuf::from(home)), asks, replies, stop);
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

    pub fn look(self: Pin<&mut Self>) {
        self.ask("looking", Ask::Look);
    }

    pub fn choose(self: Pin<&mut Self>, who: i32) {
        self.ask("looking", Ask::Choose(who));
    }

    pub fn copy_ticked(self: Pin<&mut Self>, ticked: &QString) {
        self.ask("copying", Ask::Copy(ticked.to_string()));
    }

    pub fn back(self: Pin<&mut Self>) {
        self.ask("closing", Ask::Back);
    }

    pub fn stop(self: Pin<&mut Self>) {
        self.rust().stop.store(true, Ordering::SeqCst);
    }

    pub fn open_home(self: Pin<&mut Self>) {
        let sample = std::env::var_os("UMFA_BRING_SAMPLE").map(|_| std::env::temp_dir().join("umfa-bring-sample/home"));
        if let Some(home) = sample.or_else(|| std::env::var_os("HOME").map(PathBuf::from)) {
            if let Ok(mut child) = Command::new("xdg-open").arg(home).spawn() {
                // Waited for elsewhere, so it does not linger
                std::thread::spawn(move || child.wait());
            }
        }
    }

    pub fn close_down(mut self: Pin<&mut Self>) {
        self.as_mut().back();
        let asked = self.rust().asked;
        let Some(replies) = &self.rust().replies else { return };
        while let Ok(reply) = replies.recv_timeout(Duration::from_secs(5)) {
            if matches!(reply, Reply::State(_, done) if done >= asked) {
                return;
            }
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
