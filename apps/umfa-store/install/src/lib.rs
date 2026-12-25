//! Installs, removes and updates Flatpak apps with libflatpak. No Qt.
//! Everything here blocks, so call it from a thread of its own.
//!
//! An app goes where Flathub is set up for the whole computer, else for this
//! user. `UMFA_STORE_INSTALL=user` keeps to the user's own apps, which needs no
//! password: use it when trying the store on a development computer.

use libflatpak::prelude::*;
use libflatpak::{gio, glib, Installation, InstalledRef, RefKind, Transaction};
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

pub mod packagekit;
pub use libflatpak::gio::{prelude::CancellableExt, Cancellable};

/// Asks a running job to stop
pub trait CancelJob {
    fn cancel_job(&self);
}

impl CancelJob for Cancellable {
    fn cancel_job(&self) {
        use gio::prelude::CancellableExt;
        self.cancel();
    }
}

const REMOTE: &str = "flathub";

#[derive(Debug, PartialEq)]
pub struct Failure {
    /// The person pressed Cancel: nothing to report
    pub cancelled: bool,
    pub message: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<glib::Error> for Failure {
    fn from(error: glib::Error) -> Self {
        Failure { cancelled: error.matches(gio::IOErrorEnum::Cancelled), message: error.message().to_string() }
    }
}

fn failure(message: &str) -> Failure {
    Failure { cancelled: false, message: message.to_string() }
}

/// Something with a newer version waiting
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    pub id: String,
    /// False for the shared parts that apps run on
    pub is_app: bool,
    reference: String,
}

fn installations() -> Vec<Installation> {
    let none = None::<&Cancellable>;
    let only_user = std::env::var("UMFA_STORE_INSTALL").is_ok_and(|v| v == "user");
    let system = if only_user { None } else { Installation::new_system(none).ok() };
    system.into_iter().chain(Installation::new_user(none).ok()).collect()
}

fn full_name(found: &InstalledRef) -> String {
    found.format_ref().map(|r| r.to_string()).unwrap_or_default()
}

/// Where the app is installed, and under what name
fn installed(id: &str) -> Option<(Installation, String)> {
    installations().into_iter().find_map(|place| {
        let refs = place.list_installed_refs(None::<&Cancellable>).ok()?;
        let found = refs.iter().find(|r| r.kind() == RefKind::App && r.name().as_deref() == Some(id))?;
        let name = full_name(found);
        Some((place, name))
    })
}

/// Lets libflatpak's signals arrive on this thread, and not on the screen's loop
#[doc(hidden)]
pub fn on_own_loop<T>(work: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
    let context = glib::MainContext::new();
    context.with_thread_default(work).map_err(|_| failure("Could not start working with Flatpak."))?
}

fn transaction(place: &Installation, cancel: &Cancellable) -> Result<Transaction, Failure> {
    let transaction = Transaction::for_installation(place, Some(cancel))?;
    // So that an app installed for one user can use shared parts already on the computer
    transaction.add_default_dependency_sources();
    Ok(transaction)
}

/// Runs it, reporting how far the whole job is, from 0 to 100
fn run(transaction: &Transaction, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    let report = Rc::new(report);
    let started = Cell::new(0u32);
    transaction.connect_new_operation(move |transaction, _, progress| {
        // One job can be several downloads: the app and what it runs on
        let total = (transaction.operations().len() as u32).max(1);
        let before = started.get().min(total - 1);
        started.set(started.get() + 1);
        let report = report.clone();
        report((before * 100) / total);
        progress.set_update_frequency(200);
        progress.connect_changed(move |progress| {
            report((before * 100 + progress.progress().clamp(0, 100) as u32) / total);
        });
    });
    transaction.run(Some(cancel)).map_err(Failure::from)
}

/// Every place apps can be, whatever `UMFA_STORE_INSTALL` says: for reading
fn everywhere() -> Vec<Installation> {
    let none = None::<&Cancellable>;
    Installation::new_system(none).ok().into_iter().chain(Installation::new_user(none).ok()).collect()
}

/// Bytes on disk of each installed app
pub fn installed_sizes() -> HashMap<String, u64> {
    everywhere()
        .iter()
        .filter_map(|place| place.list_installed_refs_by_kind(RefKind::App, None::<&Cancellable>).ok())
        .flatten()
        .filter_map(|r| Some((r.name()?.to_string(), r.installed_size())))
        .collect()
}

/// What installing an app takes, in bytes
#[derive(Debug, Default, Clone, Copy)]
pub struct Size {
    pub download: u64,
    pub installed: u64,
    /// The shared parts it runs on, if this computer does not have them yet
    pub shared_download: u64,
    pub shared_installed: u64,
}

/// "runtime=org.kde.Platform/x86_64/6.11" in an app's description of itself
fn runtime_of(metadata: &str) -> Option<(&str, &str, &str)> {
    let value = metadata.lines().find_map(|l| l.strip_prefix("runtime="))?;
    let mut parts = value.trim().split('/');
    Some((parts.next()?, parts.next()?, parts.next()?))
}

/// From Flathub's own index, which Flatpak keeps and refreshes
pub fn size_of(bundle: &str) -> Result<Size, Failure> {
    let parts: Vec<&str> = bundle.split('/').collect();
    let [_, id, arch, branch] = parts[..] else { return Err(failure("That app has no size listed.")) };
    on_own_loop(|| {
        let none = None::<&Cancellable>;
        let places = everywhere();
        let (place, found) = places
            .iter()
            .find_map(|p| p.fetch_remote_ref_sync(REMOTE, RefKind::App, id, Some(arch), Some(branch), none).ok().map(|r| (p, r)))
            .ok_or_else(|| failure("Flathub could not be asked."))?;
        let mut size = Size { download: found.download_size(), installed: found.installed_size(), ..Size::default() };
        let text = found.metadata().map(|m| String::from_utf8_lossy(&m).into_owned()).unwrap_or_default();
        if let Some((name, arch, branch)) = runtime_of(&text) {
            let here = places.iter().any(|p| p.installed_ref(RefKind::Runtime, name, Some(arch), Some(branch), none).is_ok());
            if !here {
                if let Ok(runtime) = place.fetch_remote_ref_sync(REMOTE, RefKind::Runtime, name, Some(arch), Some(branch), none) {
                    size.shared_download = runtime.download_size();
                    size.shared_installed = runtime.installed_size();
                }
            }
        }
        Ok(size)
    })
}

/// `bundle` is "app/<id>/<arch>/<branch>", as the catalogue gives it
pub fn install(bundle: &str, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    on_own_loop(|| {
        let place = installations()
            .into_iter()
            .find(|p| p.remote_by_name(REMOTE, Some(cancel)).is_ok_and(|r| !r.is_disabled()))
            .ok_or_else(|| failure("Flathub is not set up on this computer."))?;
        let transaction = transaction(&place, cancel)?;
        transaction.add_install(REMOTE, bundle, &[])?;
        run(&transaction, cancel, report)
    })
}

/// The app's own files and settings are kept, as `flatpak uninstall` does
pub fn remove(id: &str, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    on_own_loop(|| {
        let (place, name) = installed(id).ok_or_else(|| failure("It is not installed."))?;
        let transaction = transaction(&place, cancel)?;
        // Flatpak takes a shared part along only if nothing uses it and it is past
        // its end of life. The rest stay, as they do with `flatpak uninstall`.
        transaction.set_include_unused_uninstall_ops(true);
        transaction.add_uninstall(&name)?;
        run(&transaction, cancel, report)
    })
}

/// What could be updated. Asks Flathub, so it needs the network.
pub fn updates(cancel: &Cancellable) -> Result<Vec<Pending>, Failure> {
    on_own_loop(|| {
        let mut found = Vec::new();
        for place in installations() {
            for r in place.list_installed_refs_for_update(Some(cancel))? {
                found.push(Pending {
                    id: r.name().map(|n| n.to_string()).unwrap_or_default(),
                    is_app: r.kind() == RefKind::App,
                    reference: full_name(&r),
                });
            }
        }
        Ok(found)
    })
}

/// Updates everything that is waiting
pub fn update_all(cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    let waiting = updates(cancel)?;
    on_own_loop(|| {
        // Each installation has its own transaction, and its own share of the bar
        let places: Vec<(Installation, Vec<&Pending>)> = installations()
            .into_iter()
            .filter_map(|place| {
                let here = place.list_installed_refs(Some(cancel)).ok()?;
                let names: Vec<String> = here.iter().map(full_name).collect();
                let mine: Vec<&Pending> = waiting.iter().filter(|p| names.contains(&p.reference)).collect();
                (!mine.is_empty()).then_some((place, mine))
            })
            .collect();
        let count = places.len() as u32;
        let report = Rc::new(report);
        for (number, (place, mine)) in places.into_iter().enumerate() {
            let transaction = transaction(&place, cancel)?;
            for pending in mine {
                transaction.add_update(&pending.reference, &[], None)?;
            }
            let report = report.clone();
            let number = number as u32;
            run(&transaction, cancel, move |percent| report((number * 100 + percent) / count))?;
        }
        Ok(())
    })
}
