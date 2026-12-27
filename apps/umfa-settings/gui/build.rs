use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let icons = ["appearance", "display", "network", "sound", "privacy", "apps", "accounts", "power", "about", "search", "check", "down", "shield", "add", "mark", "mark-ink",
        "accent", "motion", "tune", "sun", "moon", "mute", "headphones", "globe", "bluetooth", "link", "clock", "lock", "history",
        "bag", "key", "cpu", "memory", "disk", "terminal", "gear", "plug", "phone"]
        .map(|name| format!("qml/icons/{name}.svg"));
    let screens = ["main", "Txt", "Sidebar", "Page", "Card", "Setting", "Toggle", "Tube", "Surface", "Tile", "Segmented", "Desk", "Frost", "Choice", "Pill", "PasswordField", "Corners", "Label", "ThemeCard",
        "AppearancePage", "DisplayPage", "NetworkPage", "PhonePage", "FilePick", "SoundPage", "PrivacyPage", "AppsPage", "AccountsPage", "PowerPage", "AboutPage"]
        .map(|name| format!("qml/{name}.qml"));
    let module = screens.iter().fold(QmlModule::new("org.umfa.settings"), |module, file| module.qml_file(file));
    CxxQtBuilder::new_qml_module(module)
        .qt_module("Network")
        .qrc_resources(icons)
        .files(["src/backend.rs"])
        .build();
}
