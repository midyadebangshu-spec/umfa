use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let icons = ["overview", "sound", "note", "volume", "screen", "speaker", "tick", "computer", "wifi", "router", "internet", "space", "update", "download", "shield", "box", "done", "bluetooth", "headphones", "printer", "mic", "camera", "drive", "folder", "power", "picture", "app", "cpu", "chip", "battery", "heat"].map(|name| format!("qml/icons/{name}.svg"));
    let screens = ["main", "Txt", "Button", "Way", "Glyph", "Tag", "Panel", "FindingPage", "SpacePage"].map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.help"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module)
        .qt_module("Network")
        .qrc_resources(icons)
        .files(["src/backend.rs"])
        .build();
}
