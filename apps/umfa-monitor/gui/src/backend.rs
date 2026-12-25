//! The object the QML screens talk to. The readings are taken by
//! `umfa_monitor_core` on a thread of their own, once a second.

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
        #[qproperty(QString, message)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Asks an app to close; with `force`, stops it where it is.
        #[qinvokable]
        #[cxx_name = "endApp"]
        fn end_app(self: Pin<&mut Self>, pid: i32, start: &QString, force: bool);
        /// Called by a QML timer; takes in what the thread has read.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use umfa_monitor_core::{look, Monitor};

struct End {
    pid: u32,
    start: u64,
    force: bool,
}

pub enum Reply {
    State(String),
    Said(String),
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    message: QString,
    asks: Option<Sender<End>>,
    replies: Option<Receiver<Reply>>,
}

fn work(asks: Receiver<End>, replies: Sender<Reply>) {
    let sample = std::env::var_os("UMFA_MONITOR_SAMPLE").is_some();
    let theme = std::env::var("UMFA_THEME").ok();
    let mut monitor = Monitor::new(sample);
    // The processor's use is a difference between two readings
    monitor.read();
    std::thread::sleep(Duration::from_millis(500));
    let mut looks = look(theme.as_deref());
    let mut beat = Instant::now();
    for turn in 1u64.. {
        let mut state = monitor.read();
        // The theme may be changed while this is open, but not often
        if turn % 10 == 0 {
            looks = look(theme.as_deref());
        }
        state["look"] = looks.clone();
        if replies.send(Reply::State(state.to_string())).is_err() {
            return;
        }
        // On a fixed beat, so that the graphs slide evenly
        beat = (beat + Duration::from_secs(1)).max(Instant::now());
        let mut until = beat;
        loop {
            match asks.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(end) => {
                    let said = monitor.end(end.pid, end.start, end.force).err().unwrap_or_default();
                    let _ = replies.send(Reply::Said(said));
                    // Read again soon, to show whether it went
                    until = Instant::now() + Duration::from_millis(700);
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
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

    pub fn end_app(mut self: Pin<&mut Self>, pid: i32, start: &QString, force: bool) {
        self.as_mut().set_message(QString::from(""));
        let (Ok(pid), Ok(start)) = (u32::try_from(pid), start.to_string().parse()) else { return };
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(End { pid, start, force });
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            match reply {
                Reply::State(state) => self.as_mut().set_state(QString::from(&state)),
                Reply::Said(said) => self.as_mut().set_message(QString::from(&said)),
            }
        }
    }
}
