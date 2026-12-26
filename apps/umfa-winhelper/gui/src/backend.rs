//! The object the dialog talks to. The work itself is in `umfa_winhelper_core`.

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
        #[qproperty(QString, state)]
        #[qproperty(QString, file_name, cxx_name = "fileName")]
        #[qproperty(QString, detail)]
        #[qproperty(QString, message)]
        #[qproperty(QString, warning)]
        #[qproperty(QString, suggestion_title, cxx_name = "suggestionTitle")]
        #[qproperty(QString, suggestion_text, cxx_name = "suggestionText")]
        #[qproperty(QString, suggestion_button, cxx_name = "suggestionButton")]
        type Backend = super::BackendRust;

        /// Looks at the file named on the command line; starts nothing.
        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// The "Run with Wine" button.
        #[qinvokable]
        fn run(self: Pin<&mut Self>);
        /// The suggestion's button; true if the dialog should close.
        #[qinvokable]
        #[cxx_name = "takeSuggestion"]
        fn take_suggestion(self: Pin<&mut Self>) -> bool;
        #[qinvokable]
        #[cxx_name = "openDiscover"]
        fn open_discover(self: Pin<&mut Self>) -> bool;
        /// Called by a QML timer while starting; true if the dialog should close.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>) -> bool;
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::process::Child;
use std::time::Instant;
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_winhelper_core as helper;

#[derive(Default)]
pub struct BackendRust {
    dark: bool,
    state: QString,
    file_name: QString,
    detail: QString,
    message: QString,
    warning: QString,
    suggestion_title: QString,
    suggestion_text: QString,
    suggestion_button: QString,
    run: Option<helper::Action>,
    suggested: Option<helper::Action>,
    started: Option<(Child, Instant)>,
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let dark = match std::env::var("UMFA_THEME").as_deref() {
            Ok("light") => false,
            Ok("dark") => true,
            _ => helper::prefers_dark(),
        };
        self.as_mut().set_dark(dark);
        self.as_mut().set_warning(QString::from(helper::WARNING));

        // Options are for checking the screen; the file is what is left
        let Some(path) = std::env::args_os().skip(1).find(|a| !a.to_string_lossy().starts_with("--")) else {
            self.as_mut().set_file_name(QString::from("Windows programs"));
            self.as_mut().set_message(QString::from("Open a .exe or .msi file from your files, and it will be shown here."));
            self.set_state(QString::from("stopped"));
            return;
        };
        let screen = helper::screen(path.as_ref(), &helper::Places::system());
        self.as_mut().set_file_name(QString::from(&screen.file_name));
        self.as_mut().set_detail(QString::from(&screen.detail));
        self.as_mut().set_message(QString::from(&screen.message));
        if let Some(suggestion) = screen.suggestion {
            self.as_mut().set_suggestion_title(QString::from(&suggestion.title));
            self.as_mut().set_suggestion_text(QString::from(&suggestion.text));
            self.as_mut().set_suggestion_button(QString::from(&suggestion.button));
            self.as_mut().rust_mut().suggested = suggestion.action;
        }
        self.as_mut().rust_mut().run = screen.run;
        self.set_state(QString::from(match screen.state {
            helper::State::Ready => "ready",
            helper::State::NoWine => "nowine",
            helper::State::Stopped => "stopped",
        }));
    }

    fn fail(mut self: Pin<&mut Self>, message: &str) {
        self.as_mut().set_message(QString::from(message));
        self.set_state(QString::from("failed"));
    }

    pub fn run(mut self: Pin<&mut Self>) {
        // Taken, so that a second click cannot start it twice
        let Some(run) = self.as_mut().rust_mut().run.take() else { return };
        match run.start() {
            Ok(child) => {
                self.as_mut().rust_mut().started = Some((child, Instant::now()));
                self.as_mut().set_message(QString::from("Starting with Wine. The first time can take a minute."));
                self.set_state(QString::from("starting"));
            }
            Err(error) => self.fail(&format!("Wine could not be started: {error}")),
        }
    }

    /// Starts an alternative or Discover, and says so if that does not work
    fn open(mut self: Pin<&mut Self>, action: &helper::Action) -> bool {
        match action.start() {
            Ok(_) => true,
            Err(error) => {
                self.as_mut().set_message(QString::from(&format!("Could not open it: {error}")));
                false
            }
        }
    }

    pub fn take_suggestion(self: Pin<&mut Self>) -> bool {
        let Some(action) = self.rust().suggested.clone() else { return false };
        self.open(&action)
    }

    pub fn open_discover(self: Pin<&mut Self>) -> bool {
        self.open(&helper::open_discover())
    }

    pub fn poll(mut self: Pin<&mut Self>) -> bool {
        let outcome = {
            let mut inner = self.as_mut().rust_mut();
            let Some((child, since)) = inner.started.as_mut() else { return false };
            let succeeded = child.try_wait().ok().flatten().map(|status| status.success());
            helper::outcome(succeeded, since.elapsed())
        };
        match outcome {
            helper::Outcome::Waiting => false,
            helper::Outcome::Close => true,
            helper::Outcome::Failed => {
                self.as_mut().rust_mut().started = None;
                self.fail("It closed again straight away. It may not work with Wine.");
                false
            }
        }
    }
}
