//! The object the QML screens talk to. The work itself is in `umfa_settings_core`,
//! and is done on its own thread: reading the system takes long enough to be seen.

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
        #[qproperty(bool, dark)]
        #[qproperty(QString, message)]
        #[qproperty(bool, busy)]
        #[qproperty(QString, answer)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        fn change(self: Pin<&mut Self>, key: &QString, value: &QString);
        #[qinvokable]
        #[cxx_name = "openPage"]
        fn open_page(self: Pin<&mut Self>, what: &QString);
        /// `answer` then says "ok", or why the password was not changed
        #[qinvokable]
        #[cxx_name = "changeDiskPassword"]
        fn change_disk_password(self: Pin<&mut Self>, current: &QString, new_password: &QString, again: &QString);
        /// "pair", "ring", "send" and the like, for one phone
        #[qinvokable]
        fn phone(self: Pin<&mut Self>, what: &QString, id: &QString, files: &QString);
        /// Reads again, for what was changed somewhere else.
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);
        /// Called by a QML timer; takes in what the thread has finished.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::mpsc::{channel, Receiver, Sender};
use umfa_settings_core::{latest, Ask, Session};

pub struct Reply {
    state: String,
    dark: bool,
    message: String,
    /// Empty unless a password change was among them
    answer: String,
    /// How many requests had been carried out
    done: u64,
}

pub struct BackendRust {
    state: QString,
    dark: bool,
    message: QString,
    busy: bool,
    answer: QString,
    asked: u64,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

impl Default for BackendRust {
    fn default() -> Self {
        BackendRust { state: QString::default(), dark: true, message: QString::default(), busy: false, answer: QString::default(), asked: 0, asks: None, replies: None }
    }
}

fn work(asks: Receiver<Ask>, replies: Sender<Reply>) {
    let preview = std::env::var("UMFA_SETTINGS_PREVIEW").ok();
    let theme = std::env::var("UMFA_THEME").ok();
    let mut session = Session::new(preview.as_deref(), theme.as_deref());
    let mut done = 0;
    while let Ok(first) = asks.recv() {
        let mut waiting = vec![first];
        waiting.extend(asks.try_iter());
        done += waiting.iter().filter(|a| **a != Ask::Refresh).count() as u64;
        let mut message = String::new();
        let mut answer = String::new();
        for ask in latest(waiting) {
            let result = match ask {
                Ask::Change(key, value) => session.change(&key, &value),
                Ask::Open(what) => session.open(&what),
                Ask::DiskPassword(current, new, again) => {
                    // Said on the page itself, not as a passing note
                    answer = session.change_disk_password(&current, &new, &again).err().unwrap_or_else(|| "ok".into());
                    Ok(())
                }
                Ask::Phone(what, id, files) => session.phone(&what, &id, &files).map(|said| message = said.unwrap_or_default()),
                Ask::Refresh => Ok(()),
            };
            if let Err(error) = result {
                message = error;
            }
        }
        let mut state = session.state();
        // So that a change which failed still arrives as something new
        state["seq"] = done.into();
        let dark = session.dark(&state);
        if replies.send(Reply { state: state.to_string(), dark, message, answer, done }).is_err() {
            break;
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        std::thread::spawn(move || work(waiting, finished));
        let _ = asks.send(Ask::Refresh);
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
        self.set_busy(true);
    }

    fn ask(mut self: Pin<&mut Self>, ask: Ask) {
        if ask != Ask::Refresh {
            self.as_mut().rust_mut().asked += 1;
        }
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(ask);
        }
        self.set_busy(true);
    }

    pub fn change(mut self: Pin<&mut Self>, key: &QString, value: &QString) {
        self.as_mut().set_message(QString::from(""));
        self.ask(Ask::Change(key.to_string(), value.to_string()));
    }

    pub fn open_page(mut self: Pin<&mut Self>, what: &QString) {
        self.as_mut().set_message(QString::from(""));
        self.ask(Ask::Open(what.to_string()));
    }

    pub fn change_disk_password(mut self: Pin<&mut Self>, current: &QString, new_password: &QString, again: &QString) {
        self.as_mut().set_answer(QString::from(""));
        self.ask(Ask::DiskPassword(current.to_string(), new_password.to_string(), again.to_string()));
    }

    pub fn phone(mut self: Pin<&mut Self>, what: &QString, id: &QString, files: &QString) {
        self.as_mut().set_message(QString::from(""));
        self.ask(Ask::Phone(what.to_string(), id.to_string(), files.to_string()));
    }

    pub fn refresh(self: Pin<&mut Self>) {
        self.ask(Ask::Refresh);
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            if !reply.message.is_empty() {
                self.as_mut().set_message(QString::from(&reply.message));
            }
            if !reply.answer.is_empty() {
                self.as_mut().set_answer(QString::from(&reply.answer));
            }
            // Older than the latest request, it would put a switch or slider back for a moment
            if reply.done < self.rust().asked {
                continue;
            }
            self.as_mut().set_dark(reply.dark);
            self.as_mut().set_state(QString::from(&reply.state));
            self.as_mut().set_busy(false);
        }
    }
}
