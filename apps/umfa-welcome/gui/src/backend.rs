//! The object the QML screen talks to. The work itself is in `umfa_welcome_core`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QStringList, languages)]
        #[qproperty(QStringList, networks)]
        #[qproperty(i32, network)]
        #[qproperty(QString, message)]
        #[qproperty(bool, busy)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "needsPassword"]
        fn needs_password(self: &Self, index: i32) -> bool;
        #[qinvokable]
        #[cxx_name = "chooseNetwork"]
        fn choose_network(self: Pin<&mut Self>, index: i32, password: &QString);
        #[qinvokable]
        #[cxx_name = "chooseLanguage"]
        fn choose_language(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        fn install(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "tryLive"]
        fn try_live(self: Pin<&mut Self>);
        /// Called by a QML timer; finishes whatever was started earlier without freezing the screen.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QStringList};
use std::process::Child;
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_welcome_core::{self as system, Network, LANGUAGES};

#[derive(Default)]
pub struct BackendRust {
    languages: QStringList,
    networks: QStringList,
    network: i32,
    message: QString,
    busy: bool,
    found: Vec<Network>,
    task: Option<(Task, Child)>,
}

#[derive(Clone, Copy)]
enum Task {
    Wifi,
    Language,
    Installer,
}

fn string_list<'a>(items: impl Iterator<Item = &'a str>) -> QStringList {
    let mut list = QStringList::default();
    for item in items {
        list.append(QString::from(item));
    }
    list
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        self.as_mut().set_languages(string_list(LANGUAGES.iter().map(|l| l.0)));
        self.refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let found = system::networks();
        let labels: Vec<String> = found.iter().map(Network::label).collect();
        let current = found.iter().position(Network::connected).map_or(-1, |i| i as i32);
        self.as_mut().rust_mut().found = found;
        self.as_mut().set_networks(string_list(labels.iter().map(String::as_str)));
        self.set_network(current);
    }

    fn found_at(&self, index: i32) -> Option<Network> {
        usize::try_from(index).ok().and_then(|i| self.rust().found.get(i).cloned())
    }

    pub fn needs_password(&self, index: i32) -> bool {
        matches!(self.found_at(index), Some(Network::Wifi { secured: true, connected: false, .. }))
    }

    fn run(mut self: Pin<&mut Self>, task: Task, child: std::io::Result<Child>, message: &str) {
        match child {
            Ok(child) => {
                self.as_mut().rust_mut().task = Some((task, child));
                self.as_mut().set_busy(true);
                self.set_message(QString::from(message));
            }
            Err(error) => self.set_message(QString::from(&format!("Something went wrong: {error}"))),
        }
    }

    pub fn choose_network(self: Pin<&mut Self>, index: i32, password: &QString) {
        if let Some(Network::Wifi { ssid, connected: false, .. }) = self.found_at(index) {
            let child = system::connect_wifi(&ssid, &password.to_string());
            self.run(Task::Wifi, child, "Connecting…");
        }
    }

    pub fn choose_language(self: Pin<&mut Self>, index: i32) {
        let online = self.rust().found.iter().any(Network::connected);
        if let Ok(index) = usize::try_from(index) {
            let child = system::set_language(index, online);
            self.run(Task::Language, child, "Setting the language…");
        }
    }

    pub fn install(self: Pin<&mut Self>) {
        let child = system::start_installer();
        self.run(Task::Installer, child, "Starting the installer…");
    }

    pub fn try_live(self: Pin<&mut Self>) {
        if let Err(error) = system::start_desktop() {
            self.set_message(QString::from(&format!("Could not open the desktop: {error}")));
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let finished = match self.as_mut().rust_mut().task.as_mut() {
            Some((task, child)) => child.try_wait().ok().flatten().map(|status| (*task, status.success())),
            None => return,
        };
        let Some((task, ok)) = finished else { return };
        self.as_mut().rust_mut().task = None;
        self.as_mut().set_busy(false);
        self.as_mut().set_message(QString::from(""));
        match task {
            // Closed or crashed: go on to the desktop, as Kubuntu's screen does
            Task::Installer => self.try_live(),
            Task::Wifi => {
                self.as_mut().refresh();
                if !ok {
                    self.set_message(QString::from("Could not connect. Check the password and try again."));
                }
            }
            Task::Language => {
                if !ok {
                    self.set_message(QString::from("The language could not be set."));
                }
            }
        }
    }
}
