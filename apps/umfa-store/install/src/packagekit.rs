//! Installs and removes Ubuntu's packages through PackageKit, which asks for the
//! password itself. Blocks, like the rest of this crate.
//!
//! Every change is rehearsed first. If removing or installing one app would take
//! something else off the computer, nothing is done.

use crate::{failure, on_own_loop, Cancellable, Failure};
use libflatpak::gio::prelude::*;
use libflatpak::{gio, glib};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const SERVICE: &str = "org.freedesktop.PackageKit";
const MANAGER: &str = "/org/freedesktop/PackageKit";
const TRANSACTION: &str = "org.freedesktop.PackageKit.Transaction";

// PackageKit's numbers. Filters and flags are sets of bits.
const INSTALLED: u64 = 1 << 2;
const NOT_INSTALLED: u64 = 1 << 3;
const NEWEST: u64 = 1 << 16;
const THIS_ARCH: u64 = 1 << 18;
const ONLY_TRUSTED: u64 = 1 << 1;
const SIMULATE: u64 = 1 << 2;
const INFO_REMOVING: u32 = 13;
const INFO_OBSOLETING: u32 = 15;
const EXIT_SUCCESS: u32 = 1;
const EXIT_CANCELLED: u32 = 3;

const KEPT: &str = "Other things on this computer need it, so it stays.";

/// One line of PackageKit's answer: what happens to which "name;version;arch;from"
#[derive(Debug, Clone)]
pub struct Line {
    pub info: u32,
    pub id: String,
}

impl Line {
    pub fn name(&self) -> &str {
        self.id.split(';').next().unwrap_or_default()
    }
}

#[derive(Default)]
struct Answer {
    lines: Vec<Line>,
    problem: String,
    exit: Option<u32>,
}

type Report = Rc<dyn Fn(u32)>;

/// Runs one PackageKit transaction to its end. `ask` lets it show the password box.
fn transact(method: &str, arguments: glib::Variant, ask: bool, cancel: &Cancellable, report: Option<Report>) -> Result<Vec<Line>, Failure> {
    let context = glib::MainContext::thread_default().ok_or_else(|| failure("Could not start working with PackageKit."))?;
    let bus = gio::bus_get_sync(gio::BusType::System, Some(cancel))?;
    let call = |path: &str, interface: &str, method: &str, arguments: Option<&glib::Variant>| {
        bus.call_sync(Some(SERVICE), path, interface, method, arguments, None, gio::DBusCallFlags::NONE, 30_000, None::<&Cancellable>)
    };
    let created = call(MANAGER, SERVICE, "CreateTransaction", None)?;
    let path = created.child_value(0).str().unwrap_or_default().to_string();

    let answer = Rc::new(RefCell::new(Answer::default()));
    let main = glib::MainLoop::new(Some(&context), false);
    let (heard, done) = (answer.clone(), main.clone());
    // Listened to before anything is asked, so that no reply is missed
    let _listening = bus.subscribe_to_signal(Some(SERVICE), None, None, Some(&path), None, gio::DBusSignalFlags::NONE, move |signal| {
        let values = signal.parameters;
        let number = |at: usize| values.child_value(at).get::<u32>().unwrap_or(0);
        let text = |value: &glib::Variant, at: usize| value.child_value(at).str().unwrap_or_default().to_string();
        match signal.signal_name {
            "Package" => heard.borrow_mut().lines.push(Line { info: number(0) & 0xffff, id: text(values, 1) }),
            "Packages" => {
                for each in values.child_value(0).iter() {
                    let info = each.child_value(0).get::<u32>().unwrap_or(0) & 0xffff;
                    heard.borrow_mut().lines.push(Line { info, id: text(&each, 1) });
                }
            }
            "ErrorCode" => heard.borrow_mut().problem = text(values, 1),
            "Finished" => {
                heard.borrow_mut().exit = Some(number(0));
                done.quit();
            }
            "Destroy" => done.quit(),
            "PropertiesChanged" => {
                let changed = glib::VariantDict::new(Some(&values.child_value(1)));
                // 101 means PackageKit cannot tell
                if let (Some(report), Ok(Some(percent))) = (&report, changed.lookup::<u32>("Percentage")) {
                    if percent <= 100 {
                        report(percent);
                    }
                }
            }
            _ => {}
        }
    });

    let hints = vec![format!("interactive={ask}")];
    call(&path, TRANSACTION, "SetHints", Some(&(hints,).to_variant()))?;
    call(&path, TRANSACTION, method, Some(&arguments))?;

    // Cancel is pressed on another thread: look for it now and then
    let (stop, bus_for_stop, path_for_stop) = (cancel.clone(), bus.clone(), path.clone());
    let told = std::cell::Cell::new(false);
    let watch = glib::timeout_source_new(Duration::from_millis(200), None, glib::Priority::DEFAULT, move || {
        if stop.is_cancelled() && !told.replace(true) {
            let _ = bus_for_stop.call_sync(Some(SERVICE), &path_for_stop, TRANSACTION, "Cancel", None, None, gio::DBusCallFlags::NONE, 5_000, None::<&Cancellable>);
        }
        glib::ControlFlow::Continue
    });
    watch.attach(Some(&context));
    if answer.borrow().exit.is_none() {
        main.run();
    }
    watch.destroy();

    let answer = answer.borrow();
    match answer.exit {
        Some(EXIT_SUCCESS) => Ok(answer.lines.clone()),
        exit => Err(Failure {
            cancelled: exit == Some(EXIT_CANCELLED) || cancel.is_cancelled(),
            message: if answer.problem.is_empty() { "PackageKit did not finish.".to_string() } else { answer.problem.clone() },
        }),
    }
}

/// The exact package behind a name, in the wanted state
fn resolve(package: &str, state: u64, cancel: &Cancellable) -> Result<Option<String>, Failure> {
    let arguments = (state | THIS_ARCH, vec![package.to_string()]).to_variant();
    let lines = transact("Resolve", arguments, false, cancel, None)?;
    Ok(lines.into_iter().find(|l| l.name() == package).map(|l| l.id))
}

/// What installing would do, without doing it
pub fn rehearse_install(id: &str, cancel: &Cancellable) -> Result<Vec<Line>, Failure> {
    transact("InstallPackages", (ONLY_TRUSTED | SIMULATE, vec![id.to_string()]).to_variant(), false, cancel, None)
}

/// What removing would do, without doing it. Dependents are allowed here, so that
/// they are listed and can be seen.
pub fn rehearse_remove(id: &str, cancel: &Cancellable) -> Result<Vec<Line>, Failure> {
    transact("RemovePackages", (SIMULATE, vec![id.to_string()], true, false).to_variant(), false, cancel, None)
}

/// True if anything other than the package itself would be taken off
pub fn takes_others(lines: &[Line], package: &str) -> bool {
    lines.iter().any(|l| (l.info == INFO_REMOVING || l.info == INFO_OBSOLETING) && l.name() != package)
}

pub fn find_new(package: &str, cancel: &Cancellable) -> Result<Option<String>, Failure> {
    on_own_loop(|| resolve(package, NOT_INSTALLED | NEWEST, cancel))
}

/// For looking at what is installed, from inside `on_own_loop`
pub fn find_installed(package: &str, cancel: &Cancellable) -> Result<Option<String>, Failure> {
    resolve(package, INSTALLED, cancel)
}

pub fn install(package: &str, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    on_own_loop(|| {
        let id = resolve(package, NOT_INSTALLED | NEWEST, cancel)?.ok_or_else(|| failure("Ubuntu has no newer package to install."))?;
        let plan = rehearse_install(&id, cancel)?;
        // Anything taken off to make room, the package's old self aside
        if takes_others(&plan, package) {
            return Err(failure("Installing it would remove other things on this computer, so nothing was changed."));
        }
        let arguments = (ONLY_TRUSTED, vec![id]).to_variant();
        transact("InstallPackages", arguments, true, cancel, Some(Rc::new(report))).map(drop)
    })
}

/// What installing a .deb would do, without doing it
pub fn rehearse_file(path: &std::path::Path, cancel: &Cancellable) -> Result<Vec<Line>, Failure> {
    let full = std::fs::canonicalize(path).map_err(|e| failure(&format!("Could not read the file. {e}")))?;
    let name = full.to_str().ok_or_else(|| failure("The file's name cannot be used."))?.to_string();
    transact("InstallFiles", (SIMULATE, vec![name]).to_variant(), false, cancel, None)
}

/// A .deb from a file. It is unsigned by nature, so PackageKit asks for the
/// password knowing that.
pub fn install_file(path: &std::path::Path, package: &str, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    on_own_loop(|| {
        let full = std::fs::canonicalize(path).map_err(|e| failure(&format!("Could not read the file. {e}")))?;
        let files = vec![full.to_str().ok_or_else(|| failure("The file's name cannot be used."))?.to_string()];
        let plan = rehearse_file(&full, cancel)?;
        if takes_others(&plan, package) {
            return Err(failure("Installing it would remove other things on this computer, so nothing was changed."));
        }
        transact("InstallFiles", (0u64, files).to_variant(), true, cancel, Some(Rc::new(report))).map(drop)
    })
}

pub fn remove(package: &str, cancel: &Cancellable, report: impl Fn(u32) + 'static) -> Result<(), Failure> {
    on_own_loop(|| {
        let id = resolve(package, INSTALLED, cancel)?.ok_or_else(|| failure("It is not installed."))?;
        let plan = rehearse_remove(&id, cancel)?;
        if takes_others(&plan, package) {
            return Err(failure(KEPT));
        }
        // No dependents and no tidying up, whatever the rehearsal allowed
        let arguments = (0u64, vec![id], false, false).to_variant();
        transact("RemovePackages", arguments, true, cancel, Some(Rc::new(report))).map(drop)
    })
}
