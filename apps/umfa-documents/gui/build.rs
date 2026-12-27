use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let screens = ["main", "Txt", "Button", "Toggle", "Field", "Tool", "Segmented", "Side", "Pages", "Start", "PrintPanel", "OpenDialog", "MarkBar", "NotePanel", "SavePanel", "FieldEditor"].map(|name| format!("qml/{name}.qml"));
    let icons = ["side", "open", "minus", "plus", "search", "print", "rotate", "up", "down", "close", "mark", "highlight", "underline", "strike", "note", "draw", "erase", "undo"].map(|name| format!("qml/icons/{name}.svg"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.documents"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module).qt_module("Network").qrc_resources(icons).files(["src/backend.rs"]).build();
}
