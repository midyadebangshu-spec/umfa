//! The object the store's screens talk to. The work itself is in `umfa_store_core`
//! and `umfa_store_install`. Lists and pages go to QML as JSON.
//!
//! One job (install, remove, update) runs at a time, on its own thread; the rest
//! wait in line. A QML timer calls `poll` while anything is going on.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, dark)]
        #[qproperty(bool, loading)]
        /// Waiting for Flathub's popular list
        #[qproperty(bool, fetching)]
        #[qproperty(QString, problem)]
        #[qproperty(QString, home)]
        #[qproperty(QString, rows)]
        #[qproperty(i32, total)]
        #[qproperty(QString, detail)]
        #[qproperty(QString, message)]
        /// Ids of what is installed: every Open or Install button reads this
        #[qproperty(QString, installed_ids)]
        /// The app being worked on; "*" while updating everything; empty when idle
        #[qproperty(QString, job_id)]
        /// "install", "remove", "update", "add" or "drop" (the last two: a source)
        #[qproperty(QString, job_kind)]
        #[qproperty(QString, job_name)]
        #[qproperty(QString, job_icon)]
        /// Animations are turned off
        #[qproperty(bool, calm)]
        #[qproperty(i32, installed_count)]
        /// What is installed, grouped, for its page
        #[qproperty(QString, shelves)]
        /// Of the app whose page is open; worked out on a thread of its own
        #[qproperty(QString, sizes)]
        #[qproperty(bool, sizing)]
        #[qproperty(i32, job_percent)]
        /// Ids of apps waiting their turn
        #[qproperty(QString, queued)]
        #[qproperty(bool, checking)]
        /// {"checked": bool, "apps": [names], "parts": n, "problem": ""}
        #[qproperty(QString, updates)]
        /// Looking at a file, a link or a source, or searching the Snap Store
        #[qproperty(bool, busy)]
        /// The card asking for a yes; empty without one
        #[qproperty(QString, offer)]
        /// The software sources the person added
        #[qproperty(QString, added)]
        #[qproperty(bool, has_snap)]
        /// Counts the Snap Store's answers, for `snap_words`
        #[qproperty(i32, snap_answers)]
        #[qproperty(QString, snap_words)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Called by a QML timer while the catalogue is being read.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
        #[qinvokable]
        fn show_home(self: Pin<&mut Self>);
        #[qinvokable]
        fn show_section(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        fn show_installed(self: Pin<&mut Self>);
        #[qinvokable]
        fn find(self: Pin<&mut Self>, query: &QString);
        /// The next rows of the list on screen
        #[qinvokable]
        fn more(self: Pin<&mut Self>) -> QString;
        #[qinvokable]
        fn choose_file(self: Pin<&mut Self>);
        #[qinvokable]
        fn look_up_link(self: Pin<&mut Self>, link: &QString);
        #[qinvokable]
        fn look_up_source(self: Pin<&mut Self>, address: &QString, suite: &QString, components: &QString, key: &QString);
        #[qinvokable]
        fn take_offer(self: Pin<&mut Self>);
        #[qinvokable]
        fn drop_offer(self: Pin<&mut Self>);
        #[qinvokable]
        fn remove_source(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        fn show_add(self: Pin<&mut Self>);
        #[qinvokable]
        fn find_snaps(self: Pin<&mut Self>, words: &QString);
        #[qinvokable]
        fn show_app(self: Pin<&mut Self>, id: &QString);
        #[qinvokable]
        fn launch(self: Pin<&mut Self>, id: &QString, from: &QString);
        #[qinvokable]
        /// `from` is a source's name; empty takes the one offered first
        fn install(self: Pin<&mut Self>, id: &QString, from: &QString);
        #[qinvokable]
        fn remove(self: Pin<&mut Self>, id: &QString, from: &QString);
        #[qinvokable]
        fn check_updates(self: Pin<&mut Self>);
        #[qinvokable]
        fn update_all(self: Pin<&mut Self>);
        /// Stops the running job, or takes an app out of the line
        #[qinvokable]
        fn cancel(self: Pin<&mut Self>, id: &QString);
        #[qinvokable]
        fn open_website(self: Pin<&mut Self>, id: &QString);
        #[qinvokable]
        fn system_updates(self: Pin<&mut Self>);
    }
}

use crate::work::{self, Task};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver};
use store::files::Library;
use store::{App, Source};
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_store_core as store;
use umfa_store_install::{self as flatpak, CancelJob};

const PAGE: usize = 60;
const ALL: &str = "*";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Install,
    Remove,
    Update,
    AddSource,
    DropSource,
}

enum Report {
    Percent(u32),
    Done(Result<(), flatpak::Failure>),
}

struct Job {
    kind: Kind,
    id: String,
    name: String,
    cancel: flatpak::Cancellable,
    reports: Receiver<Report>,
}

/// What was read at the start
struct Lists {
    /// Flathub's apps, with Ubuntu's added to them
    catalogue: store::Catalogue,
    snaps: Vec<App>,
    repository: Vec<App>,
}

fn read_lists(lang: &str) -> std::io::Result<Lists> {
    Library::of_this_user().add_missing_icons();
    let mut catalogue = store::Catalogue::load(&store::flatpak_folders(), lang)?;
    let debs = store::ubuntu::load(Path::new(store::ubuntu::DATA), &work::cache().join("ubuntu"), lang);
    store::ubuntu::merge(&mut catalogue, debs);
    Ok(Lists { catalogue, snaps: store::snap::installed(), repository: work::repository_apps() })
}

#[derive(Default)]
pub struct BackendRust {
    dark: bool,
    loading: bool,
    fetching: bool,
    asking: Option<Receiver<std::io::Result<Vec<String>>>>,
    /// Ids, most popular first; empty without a network
    popular: Vec<String>,
    problem: QString,
    home: QString,
    rows: QString,
    total: i32,
    detail: QString,
    message: QString,
    catalogue: Option<store::Catalogue>,
    installed: HashSet<String>,
    /// The list on screen, and how much of it has been sent
    listed: Vec<usize>,
    sent: usize,
    reading: Option<Receiver<std::io::Result<Lists>>>,
    installed_ids: QString,
    job_id: QString,
    job_kind: QString,
    job_percent: i32,
    queued: QString,
    checking: bool,
    updates: QString,
    job: Option<Job>,
    line: VecDeque<(Kind, String, Task)>,
    job_name: QString,
    job_icon: QString,
    calm: bool,
    installed_count: i32,
    shelves: QString,
    sizes: QString,
    sizing: bool,
    /// Bytes on disk of what is installed, by id and by package mark
    disk: HashMap<String, u64>,
    weighing: Option<Receiver<Value>>,
    busy: bool,
    offer: QString,
    added: QString,
    has_snap: bool,
    snap_answers: i32,
    snap_words: QString,
    /// Where the two big lists end; the apps after it come and go
    base: usize,
    snaps: Vec<App>,
    /// From the last search of the Snap Store
    found_snaps: Vec<App>,
    repository: Vec<App>,
    offered: Option<work::Offered>,
    looking_at: Option<Receiver<Result<Option<work::Offered>, String>>>,
    searching: Option<Receiver<(String, Result<Vec<App>, String>)>>,
    /// The app whose page is open
    shown: String,
    looking: Option<Receiver<Result<Vec<flatpak::Pending>, flatpak::Failure>>>,
}

impl BackendRust {
    fn app(&self, id: &str) -> Option<&App> {
        self.catalogue.as_ref().and_then(|c| c.find(id).map(|i| &c.apps[i]))
    }

    /// The source asked for, else the sensible one: where it is installed from
    /// when removing or opening, the one offered first when installing
    fn source_for(&self, app: &App, installed_first: bool, from: &str) -> Source {
        let sources = app.sources();
        sources.iter().copied().find(|s| s.name() == from)
            .or_else(|| sources.iter().copied().find(|&s| installed_first && app.installed_from(s, &self.installed)))
            .unwrap_or(app.source)
    }

    /// What installing or removing this app means
    fn task_for(&self, kind: Kind, id: &str, from: &str) -> Option<Task> {
        let app = self.app(id)?;
        let install = kind == Kind::Install;
        Some(match self.source_for(app, !install, from) {
            Source::Flathub if install => {
                // The catalogue says exactly what to install
                let bundle = if app.bundle.is_empty() { format!("app/{id}/{}/stable", std::env::consts::ARCH) } else { app.bundle.clone() };
                Task::Install(bundle)
            }
            Source::Flathub => Task::Remove(app.id.clone()),
            Source::Ubuntu | Source::Repository if install => Task::InstallPackage(app.package.clone()),
            Source::Ubuntu | Source::Repository => Task::RemovePackage(app.package.clone()),
            Source::Snap if install => Task::InstallSnap(app.package.clone(), app.classic),
            Source::Snap => Task::RemoveSnap(app.package.clone()),
            // A file is installed from its card, not from a page
            Source::File | Source::GitHub if install => return None,
            Source::File | Source::GitHub => Task::RemoveFile { id: app.id.clone(), package: app.package.clone() },
        })
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let dark = match std::env::var("UMFA_THEME").as_deref() {
            Ok("light") => false,
            Ok("dark") => true,
            _ => store::prefers_dark(),
        };
        self.as_mut().set_dark(dark);
        self.as_mut().set_calm(std::env::var_os("UMFA_STORE_CALM").is_some() || store::prefers_calm());
        self.as_mut().set_has_snap(store::snap::available());
        // A file given to the store, as when one is opened with it
        if let Some(path) = std::env::args_os().nth(1) {
            self.as_mut().look(move || work::file(Path::new(&path)).map(Some));
        }
        let lang = std::env::var("LANG").unwrap_or_default();
        let lang = lang.split(['_', '.']).next().unwrap_or_default().to_string();
        // The catalogue is large, so the window is up while it is read
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(read_lists(&lang)));
        self.as_mut().rust_mut().reading = Some(receive);
        self.as_mut().set_loading(true);
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(store::popular::fetch()));
        self.as_mut().rust_mut().asking = Some(receive);
        self.set_fetching(true);
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        self.as_mut().follow_job();
        self.as_mut().follow_check();
        self.as_mut().follow_popular();
        self.as_mut().follow_look();
        self.as_mut().follow_snaps();
        self.as_mut().follow_weigh();
        let Some(read) = self.rust().reading.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().reading = None;
        match read {
            Ok(lists) => {
                {
                    let mut inner = self.as_mut().rust_mut();
                    inner.base = lists.catalogue.apps.len();
                    inner.catalogue = Some(lists.catalogue);
                    inner.snaps = lists.snaps;
                    inner.repository = lists.repository;
                }
                self.as_mut().show_home();
            }
            Err(error) => self.as_mut().set_problem(QString::from(&format!("The list of apps could not be read: {error}"))),
        }
        self.set_loading(false);
    }

    /// What is installed may have changed since the last screen
    fn look_again(mut self: Pin<&mut Self>) {
        self.as_mut().set_message(QString::from(""));
        self.look_at_installed();
    }

    fn look_at_installed(mut self: Pin<&mut Self>) {
        let mut installed = store::installed(&store::flatpak_folders());
        installed.extend(store::ubuntu::installed());
        let files = Library::of_this_user().apps(&installed);
        installed.extend(files.iter().filter(|(_, here)| *here).map(|(app, _)| app.id.clone()));
        installed.extend(self.rust().snaps.iter().map(|app| app.id.clone()));
        self.as_mut().keep_others(files.into_iter().filter(|(_, here)| *here).map(|(app, _)| app).collect());
        let mut ids: HashSet<&str> = installed.iter().filter(|id| !id.contains(':')).map(String::as_str).collect();
        if let Some(catalogue) = &self.rust().catalogue {
            ids.extend(catalogue.apps.iter().filter(|a| a.is_installed(&installed)).map(|a| a.id.as_str()));
        }
        let ids = serde_json::json!(ids).to_string();
        let mut disk = flatpak::installed_sizes();
        disk.extend(store::ubuntu::installed_sizes());
        if let Some(catalogue) = &self.rust().catalogue {
            disk.extend(catalogue.apps.iter().filter(|a| a.installed_size > 0).map(|a| (a.id.clone(), a.installed_size)));
        }
        self.as_mut().rust_mut().disk = disk;
        let count = self.rust().catalogue.as_ref()
            .map_or(0, |c| c.apps.iter().filter(|a| a.is_installed(&installed)).count() as i32);
        self.as_mut().set_installed_count(count);
        self.as_mut().rust_mut().installed = installed;
        self.as_mut().set_installed_ids(QString::from(&ids));
        self.as_mut().publish_detail();
        self.publish_shelves();
    }

    fn publish_shelves(self: Pin<&mut Self>) {
        let inner = self.rust();
        let Some(catalogue) = &inner.catalogue else { return };
        let shelves = store::installed_shelves(catalogue, &inner.installed, &inner.disk).to_string();
        self.set_shelves(QString::from(&shelves));
    }

    /// Puts the apps from files, Snap and added sources after the two big lists
    fn keep_others(mut self: Pin<&mut Self>, files: Vec<App>) {
        let mut inner = self.as_mut().rust_mut();
        let inner = &mut *inner;
        let Some(catalogue) = &mut inner.catalogue else { return };
        catalogue.apps.truncate(inner.base);
        let mut have: HashSet<String> = catalogue.apps.iter().map(|a| a.id.clone()).collect();
        let packages: HashSet<String> = catalogue.apps.iter().filter(|a| !a.package.is_empty()).map(|a| a.package.clone()).collect();
        let repository = inner.repository.iter().filter(|a| !packages.contains(&a.package));
        for app in files.iter().chain(&inner.found_snaps).chain(&inner.snaps).chain(repository) {
            if have.insert(app.id.clone()) {
                catalogue.apps.push(app.clone());
            }
        }
    }

    /// The open page says what is installed from where, so it is kept current
    fn publish_detail(self: Pin<&mut Self>) {
        let inner = self.rust();
        let Some(catalogue) = &inner.catalogue else { return };
        if inner.shown.is_empty() {
            return;
        }
        // An app that came from a file is gone once removed, and so is its page
        let detail = catalogue.find(&inner.shown)
            .map(|index| store::detail(catalogue, index, &inner.installed).to_string())
            .unwrap_or_else(|| "{}".into());
        self.set_detail(QString::from(&detail));
    }

    /// The app's name, or its id if the catalogue does not know it
    fn name_of(&self, id: &str) -> String {
        self.app(id).map(|a| a.name.clone())
            .unwrap_or_else(|| id.split_once('.').map_or(id, |(_, name)| name).to_string())
    }

    fn show_queue(self: Pin<&mut Self>) {
        let ids: Vec<&String> = self.rust().line.iter().map(|(_, id, _)| id).collect();
        let json = serde_json::json!(ids).to_string();
        self.set_queued(QString::from(&json));
    }

    fn ask(mut self: Pin<&mut Self>, kind: Kind, id: String, task: Task) {
        let waiting = self.rust().job.as_ref().is_some_and(|j| j.id == id) || self.rust().line.iter().any(|(_, other, _)| *other == id);
        if waiting {
            return;
        }
        self.as_mut().rust_mut().line.push_back((kind, id, task));
        self.next_job();
    }

    fn next_job(mut self: Pin<&mut Self>) {
        if self.rust().job.is_some() {
            return self.show_queue();
        }
        let Some((kind, id, task)) = self.as_mut().rust_mut().line.pop_front() else {
            self.as_mut().set_job_id(QString::from(""));
            return self.show_queue();
        };
        // Something new is not in the lists yet: its offer has the name
        let name = match &task {
            Task::InstallFile(offer, _) => offer.name.clone(),
            Task::InstallRelease(release) => release.project.clone(),
            Task::AddSource(source, _) => source.address.clone(),
            _ => self.name_of(&id),
        };
        let cancel = flatpak::Cancellable::new();
        let (send, reports) = channel();
        let stop = cancel.clone();
        std::thread::spawn(move || {
            let progress = send.clone();
            let report = move |percent| {
                let _ = progress.send(Report::Percent(percent));
            };
            let done = work::run(task, &stop, report);
            let _ = send.send(Report::Done(done));
        });
        let word = match kind {
            Kind::Install => "install",
            Kind::Remove => "remove",
            Kind::Update => "update",
            Kind::AddSource => "add",
            Kind::DropSource => "drop",
        };
        let icon = self.app(&id)
            .and_then(|app| {
                let found = self.catalogue.as_ref().and_then(|c| c.icon_path(app));
                found.map(|p| format!("file://{}", p.display())).or_else(|| Some(app.icon_url.clone()))
            })
            .unwrap_or_default();
        self.as_mut().set_job_icon(QString::from(&icon));
        self.as_mut().set_job_percent(0);
        self.as_mut().set_job_kind(QString::from(word));
        self.as_mut().set_job_name(QString::from(&name));
        self.as_mut().set_job_id(QString::from(&id));
        self.as_mut().rust_mut().job = Some(Job { kind, id, name, cancel, reports });
        self.show_queue();
    }

    fn follow_job(mut self: Pin<&mut Self>) {
        let Some(job) = &self.rust().job else { return };
        let mut percent = None;
        let mut done = None;
        while let Ok(report) = job.reports.try_recv() {
            match report {
                Report::Percent(p) => percent = Some(p as i32),
                Report::Done(result) => done = Some(result),
            }
        }
        if let Some(percent) = percent {
            self.as_mut().set_job_percent(percent);
        }
        let Some(result) = done else { return };
        let Some(job) = self.as_mut().rust_mut().job.take() else { return };
        let name = job.name.clone();
        let message = match (&result, job.kind) {
            (Ok(()), Kind::Install) => format!("{name} is installed."),
            (Ok(()), Kind::Remove) => format!("{name} was removed."),
            (Ok(()), Kind::Update) => "Everything is up to date.".to_string(),
            (Err(failure), _) if failure.cancelled => String::new(),
            (Err(failure), Kind::Install) => format!("Could not install {name}. {failure}"),
            (Err(failure), Kind::Remove) => format!("Could not remove {name}. {failure}"),
            (Err(failure), Kind::Update) => format!("Could not update. {failure}"),
            (Ok(()), Kind::AddSource) => "The source is added. Search for its programs.".to_string(),
            (Ok(()), Kind::DropSource) => "The source is removed. What it installed stays.".to_string(),
            (Err(failure), Kind::AddSource) => format!("Could not add the source. {failure}"),
            (Err(failure), Kind::DropSource) => format!("Could not remove the source. {failure}"),
        };
        // Only these change what else there is to show
        if job.id.starts_with("snap.") {
            self.as_mut().rust_mut().snaps = store::snap::installed();
        }
        if matches!(job.kind, Kind::AddSource | Kind::DropSource) {
            self.as_mut().rust_mut().repository = work::repository_apps();
            self.as_mut().publish_added();
        }
        self.as_mut().look_at_installed();
        self.as_mut().set_message(QString::from(""));
        self.as_mut().set_message(QString::from(&message));
        self.as_mut().weigh();
        self.as_mut().next_job();
        if job.kind == Kind::Update {
            self.check_updates();
        }
    }

    pub fn install(self: Pin<&mut Self>, id: &QString, from: &QString) {
        let id = id.to_string();
        if let Some(task) = self.task_for(Kind::Install, &id, &from.to_string()) {
            self.ask(Kind::Install, id, task);
        }
    }

    pub fn remove(self: Pin<&mut Self>, id: &QString, from: &QString) {
        let id = id.to_string();
        if let Some(task) = self.task_for(Kind::Remove, &id, &from.to_string()) {
            self.ask(Kind::Remove, id, task);
        }
    }

    pub fn update_all(self: Pin<&mut Self>) {
        self.ask(Kind::Update, ALL.to_string(), Task::UpdateAll);
    }

    /// Looks at something offered, away from the screen
    fn look(mut self: Pin<&mut Self>, how: impl FnOnce() -> Result<Option<work::Offered>, String> + Send + 'static) {
        if self.rust().looking_at.is_some() {
            return;
        }
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(how()));
        self.as_mut().drop_offer();
        self.as_mut().rust_mut().looking_at = Some(receive);
        self.set_busy(true);
    }

    fn follow_look(mut self: Pin<&mut Self>) {
        let Some(found) = self.rust().looking_at.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().looking_at = None;
        let still = self.rust().searching.is_some();
        self.as_mut().set_busy(still);
        match found {
            Ok(Some(offered)) => {
                let card = work::card(&offered).to_string();
                self.as_mut().rust_mut().offered = Some(offered);
                self.set_offer(QString::from(&card));
            }
            Ok(None) => {}
            Err(why) => {
                self.as_mut().set_message(QString::from(""));
                self.set_message(QString::from(&format!("Could not use that. {why}")));
            }
        }
    }

    pub fn choose_file(self: Pin<&mut Self>) {
        self.look(work::choose_file);
    }

    pub fn look_up_link(self: Pin<&mut Self>, link: &QString) {
        let link = link.to_string();
        self.look(move || work::link(&link));
    }

    pub fn look_up_source(self: Pin<&mut Self>, address: &QString, suite: &QString, components: &QString, key: &QString) {
        let [address, suite, components, key] = [address, suite, components, key].map(|t| t.to_string());
        self.look(move || work::software_source(&address, &suite, &components, &key));
    }

    pub fn take_offer(mut self: Pin<&mut Self>) {
        let Some(offered) = self.as_mut().rust_mut().offered.take() else { return };
        self.as_mut().set_offer(QString::from(""));
        let (kind, id, task) = match offered {
            work::Offered::File(offer) => {
                let id = format!("file.{}", store::files::slug(&offer.name));
                (Kind::Install, id, Task::InstallFile(offer, Source::File))
            }
            work::Offered::Release(release) => {
                let id = format!("file.{}", store::files::slug(&release.project));
                (Kind::Install, id, Task::InstallRelease(release))
            }
            work::Offered::Source(source, key) => (Kind::AddSource, format!("source.{}", source.name), Task::AddSource(source, key)),
        };
        self.ask(kind, id, task);
    }

    pub fn drop_offer(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().offered = None;
        self.set_offer(QString::from(""));
    }

    pub fn remove_source(self: Pin<&mut Self>, name: &QString) {
        let name = name.to_string();
        self.ask(Kind::DropSource, format!("source.{name}"), Task::RemoveSource(name));
    }

    fn publish_added(self: Pin<&mut Self>) {
        let added = work::added_sources().to_string();
        self.set_added(QString::from(&added));
    }

    pub fn show_add(mut self: Pin<&mut Self>) {
        self.as_mut().look_again();
        self.publish_added();
    }

    pub fn find_snaps(mut self: Pin<&mut Self>, words: &QString) {
        let words = words.to_string();
        if self.rust().searching.is_some() {
            return;
        }
        let (send, receive) = channel();
        std::thread::spawn(move || send.send((words.clone(), store::snap::find(&words))));
        self.as_mut().rust_mut().searching = Some(receive);
        self.set_busy(true);
    }

    fn follow_snaps(mut self: Pin<&mut Self>) {
        let Some((words, found)) = self.rust().searching.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().searching = None;
        let still = self.rust().looking_at.is_some();
        self.as_mut().set_busy(still);
        match found {
            Ok(apps) => {
                let ids: Vec<String> = apps.iter().map(|a| a.id.clone()).collect();
                self.as_mut().rust_mut().found_snaps = apps;
                self.as_mut().look_at_installed();
                let Some(catalogue) = &self.rust().catalogue else { return };
                let listed = ids.iter().filter_map(|id| catalogue.find(id)).collect();
                self.as_mut().list(listed);
                let answers = self.rust().snap_answers + 1;
                self.as_mut().set_snap_words(QString::from(&words));
                self.set_snap_answers(answers);
            }
            Err(why) => {
                self.as_mut().set_message(QString::from(""));
                self.set_message(QString::from(&format!("Could not search the Snap Store. {why}")));
            }
        }
    }

    pub fn cancel(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        if let Some(job) = self.rust().job.as_ref().filter(|j| j.id == id) {
            job.cancel.cancel_job();
        }
        self.as_mut().rust_mut().line.retain(|(_, other, _)| *other != id);
        self.show_queue();
    }

    pub fn check_updates(mut self: Pin<&mut Self>) {
        if self.rust().looking.is_some() {
            return;
        }
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(flatpak::updates(&flatpak::Cancellable::new())));
        self.as_mut().rust_mut().looking = Some(receive);
        self.set_checking(true);
    }

    fn follow_check(mut self: Pin<&mut Self>) {
        let Some(found) = self.rust().looking.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().looking = None;
        let answer = match found {
            Ok(waiting) => {
                let mut apps: Vec<String> = waiting.iter().filter(|p| p.is_app).map(|p| self.name_of(&p.id)).collect();
                apps.sort_by_key(|n| n.to_lowercase());
                let parts = waiting.iter().filter(|p| !p.is_app).count();
                serde_json::json!({ "checked": true, "apps": apps, "parts": parts, "problem": "" })
            }
            Err(failure) => serde_json::json!({ "checked": true, "apps": [], "parts": 0, "problem": failure.message }),
        };
        self.as_mut().set_updates(QString::from(&answer.to_string()));
        self.set_checking(false);
    }

    pub fn show_home(mut self: Pin<&mut Self>) {
        self.as_mut().look_again();
        self.publish_home();
    }

    fn follow_popular(mut self: Pin<&mut Self>) {
        let Some(answer) = self.rust().asking.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().asking = None;
        // Without an answer the screen simply has no popular list
        self.as_mut().rust_mut().popular = answer.unwrap_or_default();
        self.as_mut().publish_home();
        self.set_fetching(false);
    }

    fn publish_home(self: Pin<&mut Self>) {
        let inner = self.rust();
        let Some(catalogue) = &inner.catalogue else { return };
        // UMFA_STORE_DAY shows another day's theme, for looking at them
        let day = std::env::var("UMFA_STORE_DAY").ok().and_then(|d| d.parse().ok()).unwrap_or_else(store::today);
        let home = store::home(catalogue, &inner.installed, &inner.popular, day).to_string();
        self.set_home(QString::from(&home));
    }

    fn list(mut self: Pin<&mut Self>, listed: Vec<usize>) {
        let total = listed.len() as i32;
        {
            let mut inner = self.as_mut().rust_mut();
            inner.listed = listed;
            inner.sent = 0;
        }
        self.as_mut().set_total(total);
        let first = self.as_mut().more();
        self.set_rows(first);
    }

    pub fn more(mut self: Pin<&mut Self>) -> QString {
        let inner = self.rust();
        let Some(catalogue) = &inner.catalogue else { return QString::from("[]") };
        let next: Vec<Value> = inner.listed.iter().skip(inner.sent).take(PAGE)
            .filter(|&&i| i < catalogue.apps.len())
            .map(|&i| store::row(catalogue, i, &inner.installed))
            .collect();
        let count = inner.listed.len().saturating_sub(inner.sent).min(PAGE);
        self.as_mut().rust_mut().sent += count;
        QString::from(&Value::Array(next).to_string())
    }

    pub fn show_section(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().look_again();
        let Some(section) = store::Section::from_name(&name.to_string()) else { return };
        let Some(catalogue) = &self.rust().catalogue else { return };
        let listed = store::browse(&catalogue.apps[..self.rust().base], section);
        self.list(listed);
    }

    pub fn show_installed(mut self: Pin<&mut Self>) {
        self.as_mut().look_again();
    }

    pub fn find(mut self: Pin<&mut Self>, query: &QString) {
        self.as_mut().look_again();
        let Some(catalogue) = &self.rust().catalogue else { return };
        let listed = store::search(&catalogue.apps, &query.to_string());
        self.list(listed);
    }

    pub fn show_app(mut self: Pin<&mut Self>, id: &QString) {
        self.as_mut().rust_mut().shown = id.to_string();
        self.as_mut().look_again();
        self.weigh();
    }

    fn weigh(mut self: Pin<&mut Self>) {
        let inner = self.rust();
        let Some(app) = inner.app(&inner.shown).cloned() else { return };
        let (installed, disk) = (inner.installed.clone(), inner.disk.clone());
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(work::sizes(&app, &installed, &disk)));
        self.as_mut().rust_mut().weighing = Some(receive);
        self.set_sizing(true);
    }

    fn follow_weigh(mut self: Pin<&mut Self>) {
        let Some(sizes) = self.rust().weighing.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.as_mut().rust_mut().weighing = None;
        self.as_mut().set_sizes(QString::from(&sizes.to_string()));
        self.set_sizing(false);
    }

    pub fn launch(self: Pin<&mut Self>, id: &QString, from: &QString) {
        let Some(app) = self.app(&id.to_string()) else { return };
        let source = self.source_for(app, true, &from.to_string());
        let Some(mut command) = work::opener(app, source) else {
            return self.set_message(QString::from("It has nothing to open: look for it where its kind of thing is used."));
        };
        let message = match command.spawn() {
            Ok(_) => "Opening…".to_string(),
            Err(error) => format!("Could not open it: {error}"),
        };
        self.set_message(QString::from(&message));
    }

    pub fn open_website(self: Pin<&mut Self>, id: &QString) {
        let inner = self.rust();
        let Some(catalogue) = &inner.catalogue else { return };
        let Some(index) = catalogue.find(&id.to_string()) else { return };
        // Only web addresses were kept when the catalogue was read
        let address = &catalogue.apps[index].homepage;
        if !address.is_empty() {
            if let Err(error) = Command::new("xdg-open").arg(address).spawn() {
                let message = format!("Could not open the website: {error}");
                self.set_message(QString::from(&message));
            }
        }
    }

    pub fn system_updates(self: Pin<&mut Self>) {
        if Command::new("plasma-discover").args(["--mode", "update"]).spawn().is_err() {
            self.set_message(QString::from("Discover, which updates the system, is not on this computer."));
        }
    }
}
