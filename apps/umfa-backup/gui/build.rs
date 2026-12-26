use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let screens = ["main", "Txt", "Button", "Toggle", "Field", "Bar", "Panel", "SetupPage", "HomePage", "BringPage"].map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.backup"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module).qt_module("Network").files(["src/backend.rs"]).build();
}
