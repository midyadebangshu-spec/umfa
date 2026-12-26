//! The object the screen talks to. Plasma may be slow to answer, so it is asked
//! on a thread of its own. With `UMFA_WIDGETS_SAMPLE` set nothing is added.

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
        /// The widget that was just put on the home screen
        #[qproperty(QString, added)]
        #[qproperty(bool, busy)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Put widget `id` on the home screen, in its size number `size`
        #[qinvokable]
        fn add(self: Pin<&mut Self>, id: &QString, size: i32);
        /// Called by a QML timer; takes in what the thread has done.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, Sender};
use umfa_widgets_core::{add, find, folders, Widget};

pub struct Ask {
    id: String,
    size: usize,
}

pub struct Reply {
    state: Option<String>,
    added: String,
    said: String,
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    message: QString,
    added: QString,
    busy: bool,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

fn state(widgets: &[Widget]) -> String {
    let list: Vec<Value> = widgets
        .iter()
        .map(|w| {
            let sizes: Vec<Value> = w.sizes.iter().map(|s| json!({ "name": s.name, "width": s.width, "height": s.height })).collect();
            // A path, as a web address
            let view = w.view.to_string_lossy().replace('%', "%25").replace(' ', "%20").replace('#', "%23").replace('?', "%3F");
            json!({ "id": w.id, "title": w.title, "about": w.about, "view": format!("file://{view}"), "sizes": sizes })
        })
        .collect();
    let looks = umfa_monitor_core::look(std::env::var("UMFA_THEME").ok().as_deref());
    json!({ "widgets": list, "look": looks }).to_string()
}

fn work(asks: Receiver<Ask>, replies: Sender<Reply>) {
    let sample = std::env::var_os("UMFA_WIDGETS_SAMPLE").is_some();
    let widgets = find(&folders());
    if replies.send(Reply { state: Some(state(&widgets)), added: String::new(), said: String::new() }).is_err() {
        return;
    }
    for ask in asks {
        let Some((widget, size)) = widgets.iter().find(|w| w.id == ask.id).and_then(|w| Some((w, w.sizes.get(ask.size)?))) else { continue };
        let done = if sample {
            println!("would add {} at {} by {}", widget.id, size.width, size.height);
            Ok(())
        } else {
            add(&widget.id, size)
        };
        let (added, said) = match done {
            Ok(()) => (widget.id.clone(), String::new()),
            Err(problem) => (String::new(), problem),
        };
        if replies.send(Reply { state: None, added, said }).is_err() {
            return;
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

    pub fn add(mut self: Pin<&mut Self>, id: &QString, size: i32) {
        let Ok(size) = usize::try_from(size) else { return };
        if *self.busy() {
            return;
        }
        self.as_mut().set_message(QString::from(""));
        self.as_mut().set_added(QString::from(""));
        if self.rust().asks.as_ref().is_some_and(|asks| asks.send(Ask { id: id.to_string(), size }).is_ok()) {
            self.set_busy(true);
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            if let Some(state) = reply.state {
                self.as_mut().set_state(QString::from(&state));
            }
            self.as_mut().set_added(QString::from(&reply.added));
            self.as_mut().set_message(QString::from(&reply.said));
            self.as_mut().set_busy(false);
        }
    }
}
