//! The object the search screen talks to. The work itself is in `umfa_search_core`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, dark)]
        #[qproperty(QString, level)]
        #[qproperty(QString, results)]
        #[qproperty(bool, indexing)]
        #[qproperty(bool, keep_open, cxx_name = "keepOpen")]
        #[qproperty(QString, message)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        fn search(self: Pin<&mut Self>, query: &QString);
        /// Opens the row; true if the box should close.
        #[qinvokable]
        fn activate(self: Pin<&mut Self>, row: i32) -> bool;
        /// Called by a QML timer until the list of files is ready.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::mpsc::{channel, Receiver};
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_search_core as system;

#[derive(Default)]
pub struct BackendRust {
    dark: bool,
    level: QString,
    results: QString,
    indexing: bool,
    keep_open: bool,
    message: QString,
    engine: (String, String),
    query: String,
    apps: Vec<system::Entry>,
    files: Vec<system::Entry>,
    rows: Vec<system::Entry>,
    scan: Option<Receiver<Vec<system::Entry>>>,
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let preferences = system::preferences();
        let lang = std::env::var("LANG").unwrap_or_default();
        let lang = lang.split(['_', '.']).next().unwrap_or_default();
        let apps = system::load_apps(&system::app_folders(), lang);
        // The home folder can be large, so it is read while the box is already usable
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(system::home_files()));
        {
            let mut inner = self.as_mut().rust_mut();
            inner.apps = apps;
            inner.engine = preferences.engine;
            inner.scan = Some(receive);
        }
        self.as_mut().set_dark(preferences.dark);
        self.as_mut().set_level(QString::from(&preferences.level));
        self.set_indexing(true);
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let this = self.as_ref();
        let inner = this.rust();
        let engine = (inner.engine.0.as_str(), inner.engine.1.as_str());
        let rows = system::search(&inner.apps, &inner.files, &inner.query, engine);
        let json = system::to_json(&rows);
        self.as_mut().rust_mut().rows = rows;
        self.set_results(QString::from(&json));
    }

    pub fn search(mut self: Pin<&mut Self>, query: &QString) {
        self.as_mut().rust_mut().query = query.to_string();
        self.as_mut().set_message(QString::from(""));
        self.refresh();
    }

    pub fn activate(self: Pin<&mut Self>, row: i32) -> bool {
        let Some(entry) = usize::try_from(row).ok().and_then(|i| self.rust().rows.get(i).cloned()) else {
            return false;
        };
        match system::open(&entry) {
            Ok(_) => true,
            Err(error) => {
                self.set_message(QString::from(&format!("Could not open {}: {error}", entry.name)));
                false
            }
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let Some(files) = self.rust().scan.as_ref().and_then(|scan| scan.try_recv().ok()) else { return };
        {
            let mut inner = self.as_mut().rust_mut();
            inner.files = files;
            inner.scan = None;
        }
        self.as_mut().set_indexing(false);
        self.refresh();
    }
}
