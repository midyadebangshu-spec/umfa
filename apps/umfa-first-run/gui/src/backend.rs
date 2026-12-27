//! The object the QML screens talk to. The work itself is in `umfa_first_run_core`.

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
        #[qproperty(QString, choice)]
        #[qproperty(QString, level)]
        #[qproperty(QString, engine)]
        #[qproperty(bool, auto_updates, cxx_name = "autoUpdates")]
        #[qproperty(QString, message)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, windows_drive, cxx_name = "windowsDrive")]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "chooseTheme"]
        fn choose_theme(self: Pin<&mut Self>, dark: bool);
        #[qinvokable]
        #[cxx_name = "chooseLevel"]
        fn choose_level(self: Pin<&mut Self>, choice: &QString);
        #[qinvokable]
        #[cxx_name = "chooseEngine"]
        fn choose_engine(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        #[cxx_name = "chooseAutoUpdates"]
        fn choose_auto_updates(self: Pin<&mut Self>, on: bool);
        #[qinvokable]
        #[cxx_name = "openPlace"]
        fn open_place(self: Pin<&mut Self>, what: &QString);
        #[qinvokable]
        fn finish(self: Pin<&mut Self>);
        /// Called by a QML timer; finishes whatever was started earlier without freezing the screen.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::process::Child;
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_first_run_core as system;

#[derive(Default)]
pub struct BackendRust {
    dark: bool,
    choice: QString,
    level: QString,
    engine: QString,
    auto_updates: bool,
    message: QString,
    busy: bool,
    windows_drive: bool,
    task: Option<(Task, Child)>,
}

#[derive(Clone, Copy)]
enum Task {
    Theme(bool),
    Updates,
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        self.as_mut().set_dark(true);
        self.as_mut().set_engine(QString::from(system::ENGINES[0].0));
        self.as_mut().set_auto_updates(system::auto_updates());
        self.as_mut().set_windows_drive(system::windows_drive());
        self.choose_level(&QString::from("Automatic"));
    }

    fn fail(self: Pin<&mut Self>, text: &str) {
        self.set_message(QString::from(text));
    }

    fn run(mut self: Pin<&mut Self>, task: Task, child: std::io::Result<Child>, message: &str) {
        match child {
            Ok(child) => {
                self.as_mut().rust_mut().task = Some((task, child));
                self.as_mut().set_busy(true);
                self.set_message(QString::from(message));
            }
            Err(error) => self.fail(&format!("Something went wrong: {error}")),
        }
    }

    pub fn choose_theme(self: Pin<&mut Self>, dark: bool) {
        self.run(Task::Theme(dark), system::set_theme(dark), "Changing the look…");
    }

    pub fn choose_level(mut self: Pin<&mut Self>, choice: &QString) {
        match system::apply_level(&choice.to_string()) {
            Ok(level) => {
                self.as_mut().set_choice(choice.clone());
                self.set_level(QString::from(level.name()));
            }
            Err(error) => self.fail(&format!("Could not change the visual effects: {error}")),
        }
    }

    pub fn choose_engine(mut self: Pin<&mut Self>, name: &QString) {
        match system::set_engine(&name.to_string()) {
            Ok(()) => self.as_mut().set_engine(name.clone()),
            Err(error) => self.fail(&format!("Could not save the search engine: {error}")),
        }
    }

    pub fn choose_auto_updates(self: Pin<&mut Self>, on: bool) {
        self.run(Task::Updates, system::set_auto_updates(on), "Waiting for your password…");
    }

    pub fn open_place(self: Pin<&mut Self>, what: &QString) {
        if let Err(error) = system::open(&what.to_string()) {
            self.fail(&format!("Could not open it: {error}"));
        }
    }

    pub fn finish(self: Pin<&mut Self>) {
        // If this fails the screens simply appear again at the next login
        if let Err(error) = system::mark_done() {
            eprintln!("umfa-first-run: {error}");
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
            Task::Theme(dark) if ok => self.set_dark(dark),
            Task::Theme(_) => self.fail("The look could not be changed."),
            Task::Updates => {
                // Show what the system really has, whether or not the change went through
                self.as_mut().set_auto_updates(system::auto_updates());
                if !ok {
                    self.fail("Automatic updates were not changed.");
                }
            }
        }
    }
}
