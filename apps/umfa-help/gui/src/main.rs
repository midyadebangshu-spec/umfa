mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use umfa_help_core::session::Help;

fn main() {
    // Without a window, for the boot test and for looking from a terminal:
    //   umfa-help --report            says what it finds
    //   umfa-help --fix=internet      also does what that check offers
    //   umfa-help --pick=media:/file  also looks at that file, or app
    //   umfa-help --free=bin,cache    also removes those
    //   umfa-help --save-report       writes the report into Documents
    let words: Vec<String> = std::env::args().skip(1).collect();
    let asks: Vec<String> = words
        .iter()
        .filter_map(|word| match word.split_once('=') {
            Some(("--fix", which)) => Some(format!("fix:{which}")),
            Some(("--pick", what)) => Some(format!("pick:{what}")),
            Some(("--free", keys)) => Some(format!("free:{keys}")),
            _ => (word == "--save-report").then(|| "report".to_string()),
        })
        .collect();
    if !asks.is_empty() || words.iter().any(|word| word == "--report") {
        let mut help = Help::new(std::env::var("UMFA_HELP_SAMPLE").ok().as_deref());
        help.ask("check");
        for ask in &asks {
            help.ask(ask);
        }
        println!("{}", help.state());
        return;
    }
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from("org.umfa.help"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/umfa/help/qml/main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
