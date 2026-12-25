//! Asks this computer's PackageKit to rehearse changes. Nothing is installed or
//! removed, and no password is asked:
//!     cargo test -p umfa-store-install --test packagekit -- --ignored --nocapture

use umfa_store_install::{self as store, packagekit};

#[test]
#[ignore]
fn rehearses_without_changing_anything() {
    let cancel = store::Cancellable::new();
    // A small package nobody has: a toy train for the terminal
    let id = packagekit::find_new("sl", &cancel).unwrap().expect("sl was not found, or is installed");
    println!("found {id}");
    let plan = store::on_own_loop(|| packagekit::rehearse_install(&id, &cancel)).unwrap();
    for line in &plan {
        println!("install: {} {}", line.info, line.id);
    }
    assert!(plan.iter().any(|l| l.name() == "sl"));
    assert!(!packagekit::takes_others(&plan, "sl"));

    // Removing something much needed must be seen to take others with it
    let plan = store::on_own_loop(|| {
        let id = "xdg-utils";
        let found = packagekit::find_installed(id, &cancel)?.expect("xdg-utils is installed everywhere");
        packagekit::rehearse_remove(&found, &cancel)
    })
    .unwrap();
    for line in plan.iter().take(12) {
        println!("remove: {} {}", line.info, line.id);
    }
    assert!(packagekit::takes_others(&plan, "xdg-utils"), "nothing else seen: {plan:?}");
}

/// Builds a tiny package of its own and has its installation rehearsed
#[test]
#[ignore]
fn rehearses_a_package_from_a_file() {
    let root = std::env::temp_dir().join(format!("umfa-deb-{}", std::process::id()));
    std::fs::create_dir_all(root.join("pkg/DEBIAN")).unwrap();
    std::fs::write(
        root.join("pkg/DEBIAN/control"),
        "Package: umfa-test-nothing\nVersion: 1\nArchitecture: all\nMaintainer: nobody <nobody@example.org>\nDescription: does nothing\n",
    )
    .unwrap();
    let deb = root.join("umfa-test-nothing_1_all.deb");
    let built = std::process::Command::new("dpkg-deb").args(["--root-owner-group", "--build"]).arg(root.join("pkg")).arg(&deb).output().unwrap();
    assert!(built.status.success());
    let cancel = store::Cancellable::new();
    let plan = store::on_own_loop(|| packagekit::rehearse_file(&deb, &cancel)).unwrap();
    for line in &plan {
        println!("file: {} {}", line.info, line.id);
    }
    assert!(plan.iter().any(|l| l.name() == "umfa-test-nothing"));
    assert!(!packagekit::takes_others(&plan, "umfa-test-nothing"));
    std::fs::remove_dir_all(&root).unwrap();
}
