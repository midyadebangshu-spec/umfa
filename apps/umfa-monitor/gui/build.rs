use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let icons = ["qml/icons/search.svg".to_string()];
    let screens = ["main", "Txt", "Surface", "Segmented", "Pill", "Graph", "Section", "Key", "OverviewPage", "AppsPage"].map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.monitor"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module)
        .qt_module("Network")
        .qrc_resources(icons)
        .files(["src/backend.rs"])
        .build();
}
