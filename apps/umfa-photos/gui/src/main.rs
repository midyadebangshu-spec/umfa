mod backend;
mod codec;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Qt 6.4 can miscompile the screens in a built app
    std::env::set_var("QML_DISABLE_DISK_CACHE", "1");
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("org.umfa.photos"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/photos/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
