use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

fn compile(from: &std::path::Path, to: &std::path::Path) {
    let qsb = env::var("QSB").unwrap_or_else(|_| "/usr/lib/qt6/bin/qsb".into());
    let done = Command::new(qsb).args(["--glsl", "100 es,120,150", "-o"]).arg(to).arg(from).status();
    assert!(done.is_ok_and(|d| d.success()), "could not compile {}: install qt6-shader-baker", from.display());
}

/// Packs the deck's glass, and the round corners of Now playing's picture, into
/// the app, so that they look alike. The sources stay with the widgets;
/// `UMFA_WIDGETS` says where, if not in this tree.
fn glass() -> PathBuf {
    let widgets = env::var("UMFA_WIDGETS").map(PathBuf::from).unwrap_or_else(|_| "../../../overlay/usr/share/plasma/plasmoids".into());
    let out = PathBuf::from(env::var("OUT_DIR").expect("set by cargo"));
    let parts = [
        "org.umfa.home/contents/ui/LiquidGlass.qml",
        "org.umfa.home/contents/shaders/liquidglass.frag",
        "org.umfa.nowplaying/contents/shaders/rounded.frag",
    ];
    let mut files = String::new();
    for part in parts {
        let (from, to) = (widgets.join(part), out.join(part));
        println!("cargo::rerun-if-changed={}", from.display());
        fs::create_dir_all(to.parent().expect("in a folder")).expect("can make the folder");
        let name = if part.ends_with(".frag") {
            compile(&from, &out.join(format!("{part}.qsb")));
            format!("{part}.qsb")
        } else {
            fs::copy(&from, &to).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
            part.into()
        };
        files.push_str(&format!("<file>{name}</file>"));
    }
    // Our own, which shows what the editor's sliders do
    println!("cargo::rerun-if-changed=shaders/adjust.frag");
    compile("shaders/adjust.frag".as_ref(), &out.join("adjust.frag.qsb"));
    let list = out.join("shaders.qrc");
    let all = format!("<RCC><qresource prefix=\"/umfa/widgets\">{files}</qresource><qresource prefix=\"/umfa/photos\"><file>adjust.frag.qsb</file></qresource></RCC>");
    fs::write(&list, all).expect("can write the list");
    list
}

fn main() {
    println!("cargo::rerun-if-env-changed=UMFA_WIDGETS");
    let screens = ["main", "Txt", "Glass", "Tool", "Button", "Thumb", "Viewer", "Editor", "Slide", "Folder", "PrintPanel", "FolderPick"].map(|name| format!("qml/{name}.qml"));
    let icons = ["grid", "left", "right", "minus", "plus", "rotate", "info", "edit", "undo", "redo", "bin", "search", "folder", "camera", "screen", "heart", "phone", "text"]
        .map(|name| format!("qml/icons/{name}.svg"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.photos"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module).qt_module("Network").qrc_resources(icons).qrc(glass()).files(["src/backend.rs"]).cpp_file("cpp/codec.cpp").build();
}
