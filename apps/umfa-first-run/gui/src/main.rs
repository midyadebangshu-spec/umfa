mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    let force = std::env::args().any(|a| a == "--force");
    if !force && !umfa_first_run_core::should_show() {
        return;
    }
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/firstrun/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
