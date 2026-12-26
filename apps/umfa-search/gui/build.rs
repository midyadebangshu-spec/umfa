use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

/// Packs the deck's own glass into the app, so that the two look alike. The
/// sources stay with the widgets; `UMFA_WIDGETS` says where, if not in this tree.
fn glass() -> PathBuf {
    let widgets = env::var("UMFA_WIDGETS").map(PathBuf::from).unwrap_or_else(|_| "../../../overlay/usr/share/plasma/plasmoids".into());
    let out = PathBuf::from(env::var("OUT_DIR").expect("set by cargo"));
    let parts = [
        "org.umfa.deckglass/contents/ui/DeckGlass.qml",
        "org.umfa.home/contents/ui/LiquidGlass.qml",
        "org.umfa.home/contents/shaders/liquidglass.frag",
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
    CxxQtBuilder::new_qml_module(QmlModule::new("org.umfa.search").qml_file("qml/main.qml"))
        .qt_module("Network")
        .files(["src/backend.rs"])
        .qrc(glass())
        .build();
}
