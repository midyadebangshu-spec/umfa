//! Real installs, updates and removals against a small repository built on the
//! spot, in a temporary folder. Nothing is downloaded and nothing of the
//! computer's own is touched. Needs the `flatpak` program:
//!     cargo test -p umfa-store-install -- --ignored

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use umfa_store_install::{self as store, CancelJob};

const APP: &str = "org.umfa.TestApp";
const BASE: &str = "org.umfa.TestBase";

fn flatpak(args: &[&str]) {
    let done = Command::new("flatpak").args(args).output().expect("flatpak is not installed");
    assert!(done.status.success(), "flatpak {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

/// Publishes the app, or the runtime under it, holding `content`
fn publish(root: &Path, repo: &str, id: &str, content: &str) {
    let build = root.join(id);
    let _ = fs::remove_dir_all(&build);
    let arch = std::env::consts::ARCH;
    let runtime = format!("{BASE}/{arch}/stable");
    let is_app = id == APP;
    // A runtime's content is in "usr", but build-export also looks for "files"
    fs::create_dir_all(build.join("files")).unwrap();
    let files = build.join(if is_app { "files" } else { "usr" });
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("content"), content).unwrap();
    if is_app {
        fs::create_dir_all(build.join("export")).unwrap();
        fs::write(build.join("metadata"), format!("[Application]\nname={id}\nruntime={runtime}\ncommand=true\n")).unwrap();
        flatpak(&["build-export", repo, build.to_str().unwrap(), "stable"]);
    } else {
        fs::write(build.join("metadata"), format!("[Runtime]\nname={id}\nruntime={runtime}\n")).unwrap();
        flatpak(&["build-export", "--runtime", repo, build.to_str().unwrap(), "stable"]);
    }
}

#[test]
#[ignore]
fn install_update_and_remove() {
    let root = std::env::temp_dir().join(format!("umfa-store-test-{}", std::process::id()));
    let repo = root.join("repo");
    let repo = repo.to_str().unwrap();
    fs::create_dir_all(root.join("user")).unwrap();
    std::env::set_var("FLATPAK_USER_DIR", root.join("user"));
    std::env::set_var("FLATPAK_SYSTEM_DIR", root.join("system"));
    std::env::set_var("UMFA_STORE_INSTALL", "user");

    publish(&root, repo, BASE, "base");
    publish(&root, repo, APP, "one");
    flatpak(&["remote-add", "--user", "--no-gpg-verify", "flathub", &format!("file://{repo}")]);

    let cancel = store::Cancellable::new();
    let deployed = root.join("user/app").join(APP).join("current/active/files/content");
    let furthest = Arc::new(AtomicU32::new(0));
    let watch = || {
        let furthest = furthest.clone();
        move |percent: u32| {
            assert!(percent <= 100);
            furthest.fetch_max(percent, Ordering::SeqCst);
        }
    };

    let bundle = format!("app/{APP}/{}/stable", std::env::consts::ARCH);
    store::install(&bundle, &cancel, watch()).unwrap();
    assert_eq!(fs::read_to_string(&deployed).unwrap(), "one");
    assert!(furthest.load(Ordering::SeqCst) > 0, "no progress was reported");
    assert!(store::updates(&cancel).unwrap().is_empty());

    publish(&root, repo, APP, "two");
    let waiting = store::updates(&cancel).unwrap();
    assert_eq!(waiting.iter().map(|p| (p.id.as_str(), p.is_app)).collect::<Vec<_>>(), [(APP, true)]);
    store::update_all(&cancel, watch()).unwrap();
    assert_eq!(fs::read_to_string(&deployed).unwrap(), "two");

    let stop = store::Cancellable::new();
    stop.cancel_job();
    assert!(store::remove(APP, &stop, watch()).unwrap_err().cancelled);
    assert!(deployed.exists(), "a cancelled removal removed it");

    store::remove(APP, &cancel, watch()).unwrap();
    assert!(!deployed.exists());
    assert_eq!(store::remove(APP, &cancel, watch()).unwrap_err().message, "It is not installed.");
    fs::remove_dir_all(&root).unwrap();
}
