use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

/// Packs the deck's own glass and water drop into the app, so that they look
/// alike. The sources stay with the widgets; `UMFA_WIDGETS` says where, if not
/// in this tree.
fn glass() -> PathBuf {
    let widgets = env::var("UMFA_WIDGETS").map(PathBuf::from).unwrap_or_else(|_| "../../../overlay/usr/share/plasma/plasmoids".into());
    let out = PathBuf::from(env::var("OUT_DIR").expect("set by cargo"));
    let parts = [
        "org.umfa.home/contents/ui/LiquidGlass.qml",
        "org.umfa.home/contents/shaders/liquidglass.frag",
        "org.umfa.deckglass/contents/ui/WaterDrop.qml",
        "org.umfa.deckglass/contents/shaders/waterdrop.frag",
    ];
    let mut files = String::new();
    for part in parts {
        let (from, to) = (widgets.join(part), out.join(part));
        println!("cargo::rerun-if-changed={}", from.display());
        fs::create_dir_all(to.parent().expect("in a folder")).expect("can make the folder");
        let name = if part.ends_with(".frag") {
            let qsb = env::var("QSB").unwrap_or_else(|_| "/usr/lib/qt6/bin/qsb".into());
            let done = Command::new(qsb).args(["--glsl", "100 es,120,150", "-o"]).arg(format!("{}.qsb", to.display())).arg(&from).status();
            assert!(done.is_ok_and(|d| d.success()), "could not compile the glass: install qt6-shader-baker");
            format!("{part}.qsb")
        } else {
            fs::copy(&from, &to).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
            part.into()
        };
        files.push_str(&format!("<file>{name}</file>"));
    }
    let list = out.join("glass.qrc");
    fs::write(&list, format!("<RCC><qresource prefix=\"/umfa/widgets\">{files}</qresource></RCC>")).expect("can write the list");
    list
}

fn main() {
    println!("cargo::rerun-if-env-changed=UMFA_WIDGETS");
    let screens = ["main", "Txt", "Glass", "Button", "Menu", "Start", "OpenDialog"].map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.videos"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module)
        .qt_module("Network")
        .qt_module("Quick")
        .qt_module("OpenGL")
        .qt_module("DBus")
        .files(["src/backend.rs"])
        .cpp_file("cpp/mpvview.h")
        .cpp_file("cpp/mpvview.cpp")
        .cpp_file("cpp/mpris.cpp")
        .qrc(glass())
        .build();
    // After the C++ above, which is what needs it
    println!("cargo::rustc-link-lib=mpv");
}
