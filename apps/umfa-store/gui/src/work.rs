//! What the store does away from the screens: the jobs, looking at what the
//! person offers (a file, a link, a software source) and opening apps.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use store::files::{self, FileKind, Library, Offer};
use store::github::{self, Release};
use store::{snap, debian, App, Source};
use umfa_store_core as store;
use umfa_store_install::{self as flatpak, packagekit, Cancellable, CancellableExt, Failure};
use umfa_store_repo::{self as repo, Repository};

pub enum Task {
    Install(String),
    Remove(String),
    UpdateAll,
    InstallPackage(String),
    RemovePackage(String),
    InstallFile(Offer, Source),
    RemoveFile { id: String, package: String },
    InstallRelease(Release),
    InstallSnap(String, bool),
    RemoveSnap(String),
    AddSource(Repository, Vec<u8>),
    RemoveSource(String),
}

/// Something offered for adding, waiting for the person's yes
pub enum Offered {
    File(Offer),
    Release(Release),
    Source(Repository, Vec<u8>),
}

fn failed(message: impl Into<String>) -> Failure {
    Failure { cancelled: false, message: message.into() }
}

/// An error without words means the person stopped it
fn said(message: String) -> Failure {
    Failure { cancelled: message.is_empty(), message }
}

pub fn cache() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("umfa-store")
}

fn install_file(offer: &Offer, source: Source, stop: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    let library = Library::of_this_user();
    match offer.kind {
        FileKind::Deb => {
            packagekit::install_file(&offer.path, &offer.package, stop, report)?;
            library.note(offer, source)
        }
        FileKind::AppImage => library.add_appimage(offer, source),
    }
    .map_err(|e| failed(format!("Could not save it: {e}")))
}

fn install_release(release: &Release, stop: &Cancellable, report: impl Fn(u32) + Clone + 'static) -> Result<(), Failure> {
    let folder = cache().join("downloads");
    std::fs::create_dir_all(&folder).map_err(|e| failed(format!("Could not make room to download: {e}")))?;
    let file = folder.join(&release.file);
    let (stopped, downloading) = (stop.clone(), report.clone());
    github::download(release, &file, move || stopped.is_cancelled(), move |p| downloading(p * 7 / 10)).map_err(said)?;
    let done = files::inspect(&file).map_err(failed).and_then(|mut offer| {
        // The file is named for a machine; the project's name is the app's
        if offer.kind == FileKind::AppImage {
            offer.name = release.project.clone();
            offer.version = release.version.clone();
            offer.summary = "From GitHub".into();
        }
        install_file(&offer, Source::GitHub, stop, move |p| report(70 + p * 3 / 10))
    });
    let _ = std::fs::remove_file(&file);
    done
}

/// Runs the part that needs root. The system asks for the password.
fn helper(args: &[&str], input: &[u8]) -> Result<(), Failure> {
    let program = std::env::current_exe()
        .map(|p| p.with_file_name("umfa-store-repo"))
        .map_err(|e| failed(e.to_string()))?;
    let mut running = Command::new("pkexec")
        .arg(program)
        .args(args)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| failed(format!("Could not ask for the password: {e}")))?;
    if let Some(mut pipe) = running.stdin.take() {
        let _ = pipe.write_all(input);
    }
    let done = running.wait_with_output().map_err(|e| failed(e.to_string()))?;
    match done.status.code() {
        Some(0) => Ok(()),
        // The password box was closed
        Some(126) => Err(Failure { cancelled: true, message: String::new() }),
        _ => Err(failed(String::from_utf8_lossy(&done.stderr).lines().last().unwrap_or("It did not work.").to_string())),
    }
}

pub fn run(task: Task, stop: &Cancellable, report: impl Fn(u32) + Clone + 'static) -> Result<(), Failure> {
    let stopped = {
        let stop = stop.clone();
        move || stop.is_cancelled()
    };
    match task {
        Task::Install(bundle) => flatpak::install(&bundle, stop, report),
        Task::Remove(id) => flatpak::remove(&id, stop, report),
        Task::UpdateAll => flatpak::update_all(stop, report),
        Task::InstallPackage(package) => packagekit::install(&package, stop, report),
        Task::RemovePackage(package) => packagekit::remove(&package, stop, report),
        Task::InstallFile(offer, source) => install_file(&offer, source, stop, report),
        Task::RemoveFile { id, package } => {
            if !package.is_empty() {
                packagekit::remove(&package, stop, report)?;
            }
            let slug = id.strip_prefix("file.").unwrap_or(&id);
            Library::of_this_user().forget(slug).map_err(|e| failed(format!("Could not delete it: {e}")))
        }
        Task::InstallRelease(release) => install_release(&release, stop, report),
        Task::InstallSnap(name, classic) => snap::change("install", &name, classic, stopped, report).map_err(said),
        Task::RemoveSnap(name) => snap::change("remove", &name, false, stopped, report).map_err(said),
        Task::AddSource(source, key) => helper(
            &["add", &source.name, &source.address, &source.suite, &source.components.join(" ")],
            &key,
        ),
        Task::RemoveSource(name) => helper(&["remove", &name], &[]),
    }
}

// ---------------------------------------------------------------- what is offered

pub fn file(path: &Path) -> Result<Offered, String> {
    files::inspect(path).map(Offered::File)
}

/// The desktop's own file window; `None` if it was closed
pub fn choose_file() -> Result<Option<Offered>, String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let kdialog = Command::new("kdialog")
        .args(["--getopenfilename", &home, "Apps (*.deb *.AppImage *.appimage)"])
        .output();
    let chosen = match kdialog {
        Ok(done) => done,
        Err(_) => Command::new("zenity")
            .args(["--file-selection", "--title=Choose an app", "--file-filter=Apps | *.deb *.AppImage *.appimage"])
            .output()
            .map_err(|_| "No file window is available on this computer.".to_string())?,
    };
    let path = String::from_utf8_lossy(&chosen.stdout).trim_end_matches('\n').to_string();
    if !chosen.status.success() || path.is_empty() {
        return Ok(None);
    }
    file(Path::new(&path)).map(Some)
}

pub fn link(link: &str) -> Result<Option<Offered>, String> {
    github::latest(link).map(|release| Some(Offered::Release(release)))
}

pub fn software_source(address: &str, suite: &str, components: &str, key: &str) -> Result<Option<Offered>, String> {
    let address = address.trim().trim_end_matches('/').to_string();
    let source = Repository {
        name: repo::name_for(&address),
        address,
        suite: suite.trim().to_string(),
        components: components.split([' ', ',']).filter(|c| !c.is_empty()).map(String::from).collect(),
    };
    repo::check(&source)?;
    if repo::already_set_up(Path::new("/"), &source) {
        return Err("This source is already set up on this computer.".into());
    }
    let key = key.trim();
    if !key.starts_with("https://") {
        return Err("Give the address of the source's signing key, starting with https://".into());
    }
    let fetched = Command::new("curl")
        .args(["--silent", "--fail", "--location", "--proto", "=https", "--max-time", "20", "--max-filesize"])
        .arg(repo::KEY_LIMIT.to_string())
        .arg(key)
        .output()
        .map_err(|e| format!("Could not fetch the key: {e}"))?;
    if !fetched.status.success() {
        return Err("The signing key could not be fetched.".into());
    }
    repo::key_kind(&fetched.stdout)?;
    Ok(Some(Offered::Source(source, fetched.stdout)))
}

/// What each place an app comes from says about its size, as words:
/// {"id", "of": {source: {"disk", "download", "shared"}}}
pub fn sizes(app: &App, installed: &HashSet<String>, disk: &HashMap<String, u64>) -> Value {
    let mut of = serde_json::Map::new();
    for source in app.sources() {
        let here = app.installed_from(source, installed);
        let on_disk = || {
            let package = disk.get(&debian::mark(&app.package));
            let own = disk.get(&app.id).or(package);
            let found = if matches!(source, Source::Debian | Source::Repository) { package } else { own };
            found.copied().unwrap_or(app.installed_size)
        };
        let (download, space, shared) = match source {
            _ if here => (0, on_disk(), 0),
            Source::Flathub => {
                let bundle = if app.bundle.is_empty() { format!("app/{}/{}/stable", app.id, std::env::consts::ARCH) } else { app.bundle.clone() };
                let size = flatpak::size_of(&bundle).unwrap_or_default();
                (size.download + size.shared_download, size.installed + size.shared_installed, size.shared_download)
            }
            Source::Debian | Source::Repository => {
                let (download, space) = store::size::of_package(&app.package);
                (download, space, 0)
            }
            Source::Snap => (app.download_size, 0, 0),
            Source::File | Source::GitHub => (0, 0, 0),
        };
        of.insert(source.name().to_string(), json!({
            "disk": store::size::words(space),
            "download": store::size::words(download),
            "shared": store::size::words(shared),
        }));
    }
    json!({ "id": app.id, "of": of })
}

/// What the screen shows before anything is done
pub fn card(offered: &Offered) -> Value {
    let (title, facts, note, button) = match offered {
        Offered::File(offer) => (
            offer.name.clone(),
            vec![
                ["File", offer.path.file_name().and_then(|n| n.to_str()).unwrap_or_default()].map(String::from),
                ["Version", &offer.version].map(String::from),
                ["Size", &store::size::words(std::fs::metadata(&offer.path).map_or(0, |m| m.len()))].map(String::from),
                ["About", &offer.summary].map(String::from),
            ],
            Source::File.note(),
            "Install",
        ),
        Offered::Release(release) => (
            release.project.clone(),
            vec![
                ["Version", &release.version].map(String::from),
                ["File", &release.file].map(String::from),
                ["Size", &store::size::words(release.size)].map(String::from),
            ],
            Source::GitHub.note(),
            "Install",
        ),
        Offered::Source(source, _) => (
            "Add a software source".to_string(),
            vec![
                ["Address", &source.address].map(String::from),
                ["Distribution", &source.suite].map(String::from),
                ["Components", &source.components.join(" ")].map(String::from),
            ],
            Source::Repository.note(),
            "Add source",
        ),
    };
    let facts: Vec<_> = facts.into_iter().filter(|f| !f[1].is_empty()).collect();
    json!({ "title": title, "facts": facts, "note": note, "button": button })
}

// ---------------------------------------------------------------- apps beyond the two big lists

/// The programs of the sources the person added
pub fn repository_apps() -> Vec<App> {
    repo::list(Path::new("/"))
        .iter()
        .flat_map(|source| {
            repo::packages(source).into_iter().map(|p| App {
                source: Source::Repository,
                id: format!("repo.{}", p.name),
                name: p.name.clone(),
                package: p.name,
                summary: p.summary,
                version: p.version,
                developer: source.address.clone(),
                ..App::default()
            })
        })
        .collect()
}

pub fn added_sources() -> Value {
    json!(repo::list(Path::new("/"))
        .into_iter()
        .map(|s| json!({ "name": s.name, "address": s.address, "suite": format!("{} {}", s.suite, s.components.join(" ")) }))
        .collect::<Vec<_>>())
}

// ---------------------------------------------------------------- opening

fn desktop_of_snap(name: &str) -> Option<PathBuf> {
    let prefix = format!("{name}_");
    let mut found: Vec<PathBuf> = std::fs::read_dir("/var/lib/snapd/desktop/applications")
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .map(|e| e.path())
        .collect();
    // The app's own entry before its helpers'
    found.sort_by_key(|p| (!p.ends_with(format!("{name}_{name}.desktop")), p.clone()));
    found.into_iter().next()
}

fn menu_entry(path: PathBuf) -> Command {
    let mut command = Command::new("gio");
    command.arg("launch").arg(path);
    command
}

/// What starts `app`, installed from `from`; `None` if it has nothing to open
pub fn opener(app: &App, from: Source) -> Option<Command> {
    match from {
        Source::Flathub => {
            let mut command = Command::new("flatpak");
            command.args(["run", &app.id]);
            Some(command)
        }
        Source::Snap => desktop_of_snap(&app.package).map(menu_entry).or_else(|| {
            let mut command = Command::new("snap");
            command.args(["run", &app.package]);
            Some(command)
        }),
        _ => {
            if let Some(program) = Library::of_this_user().program(&app.id) {
                return Some(Command::new(program));
            }
            let listed = (!app.launcher.is_empty() && !app.launcher.contains('/'))
                .then(|| Path::new("/usr/share/applications").join(&app.launcher))
                .filter(|p| p.is_file());
            listed.or_else(|| debian::desktop_file_of(&app.package)).map(menu_entry)
        }
    }
}
