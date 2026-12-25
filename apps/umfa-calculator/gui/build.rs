use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let module = ["qml/main.qml", "qml/Key.qml", "qml/Txt.qml", "qml/Display.qml", "qml/SumPage.qml", "qml/CodePage.qml", "qml/MoneyPage.qml", "qml/ConvertPage.qml", "qml/ModeSwitch.qml", "qml/Choice.qml"].iter().fold(QmlModule::new("org.umfa.calculator"), |m, file| m.qml_file(file));
    CxxQtBuilder::new_qml_module(module).qt_module("Network").files(["src/backend.rs"]).build();
}
