use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let icons = ["discover", "apps", "games", "create", "work", "utilities", "installed", "updates", "add", "discover-on", "apps-on", "games-on", "create-on", "work-on", "utilities-on", "installed-on", "updates-on", "add-on", "install", "uninstall", "prev", "next", "close", "search", "verified", "mark", "mark-ink"]
        .map(|name| format!("qml/icons/{name}.svg"));
    let screens = ["main", "Txt", "Ring", "Pill", "AppIcon", "AppRow", "Panel", "Corners", "Field", "Page", "RoundButton", "Segmented", "Sidebar", "Hero", "DiscoverPage", "ListPage", "InstalledPage", "DetailPage", "UpdatesPage", "AddPage", "OfferCard", "Lightbox", "Skeleton"]
        .map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.store"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module)
        .qt_module("Network")
        .qrc_resources(icons)
        .files(["src/backend.rs"])
        .build();
}
