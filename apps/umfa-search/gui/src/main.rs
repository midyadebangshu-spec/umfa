mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Already open: nothing to do
    let Some(_only) = umfa_search_core::single_instance() else { return };
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("org.umfa.search"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/search/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
