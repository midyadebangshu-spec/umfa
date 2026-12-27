//! The object the QML screen talks to. Looking and fixing take a moment, so
//! `umfa_help_core` does them on a thread of its own.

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
        #[qproperty(bool, busy)]
        type Backend = super::BackendRust;

        /// `first` is what to look at before everything else, or nothing
        #[qinvokable]
        fn start(self: Pin<&mut Self>, first: &QString);
        /// "check", or anything `Help::ask` understands
        #[qinvokable]
        fn ask(self: Pin<&mut Self>, what: &QString);
        /// Called by a QML timer; takes in what the thread has found.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::mpsc::{channel, Receiver, Sender};
use umfa_help_core::{
    look,
    session::{Help, CHECKS},
};

/// The state as it now is, and whether that was the last of what was asked
type Reply = (String, bool);

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    busy: bool,
    asks: Option<Sender<String>>,
    replies: Option<Receiver<Reply>>,
    waiting: u32,
}

fn work(asks: Receiver<String>, replies: Sender<Reply>) {
    let theme = std::env::var("UMFA_THEME").ok();
    let mut help = Help::new(std::env::var("UMFA_HELP_SAMPLE").ok().as_deref());
    for what in asks {
        // Everything is checked one by one, so each shows as soon as it is known
        let parts: Vec<String> = if what == "check" { CHECKS.iter().map(|which| format!("check:{which}")).collect() } else { vec![what] };
        for (at, part) in parts.iter().enumerate() {
            help.ask(part);
            let mut state = help.state();
            state["look"] = look(theme.as_deref());
            if replies.send((state.to_string(), at + 1 == parts.len())).is_err() {
                return;
            }
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>, first: &QString) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        std::thread::spawn(move || work(waiting, finished));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
        // So that someone who came about one thing does not wait for all the others
        if !first.to_string().is_empty() {
            self.as_mut().ask(first);
        }
        self.ask(&QString::from("check"));
    }

    pub fn ask(mut self: Pin<&mut Self>, what: &QString) {
        let sent = self.rust().asks.as_ref().is_some_and(|asks| asks.send(what.to_string()).is_ok());
        if sent {
            self.as_mut().rust_mut().waiting += 1;
            self.as_mut().set_busy(true);
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for (state, last) in arrived {
            let left = self.rust().waiting.saturating_sub(u32::from(last));
            self.as_mut().rust_mut().waiting = left;
            self.as_mut().set_state(QString::from(&state));
            self.as_mut().set_busy(left > 0);
        }
    }
}
