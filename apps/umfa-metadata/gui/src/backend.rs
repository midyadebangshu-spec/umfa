//! The object the window talks to. The cleaning is in `umfa_metadata_core`; it
//! runs aside, as a long video takes a while to copy.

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
        /// "reading", "ready", "working" or "done"
        #[qproperty(QString, state)]
        /// A list of { name, says, bad }
        #[qproperty(QString, files)]
        #[qproperty(QString, heading)]
        /// What cannot be removed, said plainly
        #[qproperty(QString, stays)]
        /// Whether any file has something to remove
        #[qproperty(bool, any)]
        type Backend = super::BackendRust;

        /// Look at the files named on the command line; changes nothing
        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// The main button
        #[qinvokable]
        fn remove(self: Pin<&mut Self>, replace: bool);
        /// Called by a timer while reading or working
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::json;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::thread::{spawn, JoinHandle};
use umfa_metadata_core::{clean, inspect, Report};

struct File {
    path: PathBuf,
    looked: Result<Report, String>,
    /// The clean file, once asked for
    done: Option<Result<PathBuf, String>>,
}

#[derive(Default)]
pub struct BackendRust {
    dark: bool,
    state: QString,
    files: QString,
    heading: QString,
    stays: QString,
    any: bool,
    list: Vec<PathBuf>,
    looked: Vec<(PathBuf, Result<Report, String>)>,
    job: Option<JoinHandle<Vec<File>>>,
}

/// Umfa starts dark, so only a scheme that says it is light counts as light
fn prefers_dark() -> bool {
    match std::env::var("UMFA_THEME").as_deref() {
        Ok("light") => return false,
        Ok("dark") => return true,
        _ => {}
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    let text = std::fs::read_to_string(config.join("kdeglobals")).unwrap_or_default();
    !text.lines().any(|l| l.starts_with("ColorScheme=") && l.contains("Light"))
}

fn name(path: &std::path::Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

fn joined(found: &BTreeSet<&str>) -> String {
    found.iter().copied().collect::<Vec<_>>().join(", ")
}

/// What a row says, and whether it is bad news
fn says(file: &File) -> (String, bool) {
    match (&file.looked, &file.done) {
        (Err(why), _) | (_, Some(Err(why))) => (why.clone(), true),
        (Ok(report), None) if report.found.is_empty() => ("Nothing hidden to remove".into(), false),
        (Ok(report), None) => (joined(&report.found), false),
        (Ok(_), Some(Ok(clean))) if *clean == file.path => ("Removed".into(), false),
        (Ok(_), Some(Ok(clean))) => (format!("Saved as {}", name(clean)), false),
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        self.as_mut().set_dark(prefers_dark());
        let here = std::env::current_dir().unwrap_or_else(|_| "/".into());
        let list: Vec<PathBuf> = std::env::args_os()
            .skip(1)
            .filter(|a| !a.to_string_lossy().starts_with("--"))
            .map(|a| here.join(a))
            .collect();
        self.as_mut().rust_mut().list = list.clone();
        self.as_mut().set_files(QString::from("[]"));
        self.as_mut().set_heading(QString::from(&match list.as_slice() {
            [] => "Right-click a file and choose Remove Metadata".into(),
            [one] => name(one),
            many => format!("{} files", many.len()),
        }));
        self.as_mut().set_state(QString::from("reading"));
        self.as_mut().rust_mut().job = Some(spawn(move || {
            list.into_iter().map(|path| File { looked: inspect(&path), path, done: None }).collect()
        }));
    }

    pub fn remove(mut self: Pin<&mut Self>, replace: bool) {
        if self.rust().job.is_some() || !*self.any() {
            return;
        }
        let looked = std::mem::take(&mut self.as_mut().rust_mut().looked);
        self.as_mut().set_state(QString::from("working"));
        self.as_mut().rust_mut().job = Some(spawn(move || {
            looked
                .into_iter()
                .map(|(path, looked)| {
                    let wanted = matches!(&looked, Ok(report) if !report.found.is_empty());
                    File { done: wanted.then(|| clean(&path, replace)), path, looked }
                })
                .collect()
        }));
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        if !self.rust().job.as_ref().is_some_and(JoinHandle::is_finished) {
            return;
        }
        let Some(Ok(files)) = self.as_mut().rust_mut().job.take().map(JoinHandle::join) else {
            self.as_mut().set_heading(QString::from("Something went wrong"));
            self.as_mut().set_state(QString::from("done"));
            return;
        };
        let working = self.state().to_string() == "working";
        let rows: Vec<_> = files
            .iter()
            .map(|file| {
                let (says, bad) = says(file);
                json!({ "name": name(&file.path), "says": says, "bad": bad })
            })
            .collect();
        self.as_mut().set_files(QString::from(&json!(rows).to_string()));
        let stays: BTreeSet<&str> = files.iter().filter_map(|f| f.looked.as_ref().ok()).flat_map(|r| r.stays.iter().copied()).collect();
        self.as_mut().set_stays(QString::from(&stays.into_iter().collect::<Vec<_>>().join("\n")));
        let any = files.iter().any(|f| matches!(&f.looked, Ok(r) if !r.found.is_empty()));
        self.as_mut().set_any(any);
        self.as_mut().rust_mut().looked = files.into_iter().map(|f| (f.path, f.looked)).collect();
        self.as_mut().set_state(QString::from(if working { "done" } else { "ready" }));
    }
}
