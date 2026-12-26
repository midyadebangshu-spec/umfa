mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Qt 6.4 can miscompile the screens in a built app
    std::env::set_var("QML_DISABLE_DISK_CACHE", "1");
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("org.umfa.documents"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/documents/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
    // Drawn pages show what the document says, so none are left behind
    let _ = std::fs::remove_dir_all(backend::pictures());
}
