mod backend;
mod mpv;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

extern "C" {
    fn umfa_videos_setup();
    fn umfa_videos_mpris_start();
}

fn main() {
    // Qt 6.4 can miscompile the screens in a built app
    std::env::set_var("QML_DISABLE_DISK_CACHE", "1");
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("org.umfa.videos"));
    // After the application, which sets the locale mpv would refuse
    unsafe { umfa_videos_setup() };
    // Media keys and the desktop's media controls
    unsafe { umfa_videos_mpris_start() };
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/videos/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
