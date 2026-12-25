//! The object the QML screen talks to. The calculator is in `umfa_calculator_core`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, sum)]
        #[qproperty(QString, preview)]
        #[qproperty(QString, problem)]
        #[qproperty(QString, tape)]
        #[qproperty(QString, answer)]
        #[qproperty(QString, code)]
        #[qproperty(QString, units)]
        #[qproperty(bool, degrees)]
        #[qproperty(bool, dark)]
        #[qproperty(bool, calm)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        #[qinvokable]
        fn press(self: Pin<&mut Self>, key: &QString);
        #[qinvokable]
        fn paste(self: Pin<&mut Self>, text: &QString);
        #[qinvokable]
        fn reuse(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        #[cxx_name = "codePress"]
        fn code_press(self: Pin<&mut Self>, key: &QString);
        #[qinvokable]
        #[cxx_name = "codeReuse"]
        fn code_reuse(self: Pin<&mut Self>, index: i32);
        /// A money sum, worked out from its boxes given a line each.
        #[qinvokable]
        fn money(self: &Self, kind: &QString, boxes: &QString) -> QString;
        #[qinvokable]
        fn convert(self: &Self, kind: i32, from: i32, to: i32, typed: &QString) -> QString;
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::json;
// Not aliased as `core`: that would hide Rust's own core crate from the bridge code
use umfa_calculator_core::{converter, finance, grouped, programmer::Programmer, Calculator};
use umfa_quick::kde_setting;

#[derive(Default)]
pub struct BackendRust {
    sum: QString,
    preview: QString,
    problem: QString,
    tape: QString,
    answer: QString,
    code: QString,
    units: QString,
    degrees: bool,
    dark: bool,
    calm: bool,
    calculator: Calculator,
    programmer: Programmer,
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let dark = match std::env::var("UMFA_THEME").as_deref() {
            Ok("light") => false,
            Ok("dark") => true,
            // Umfa starts dark
            _ => kde_setting("kdeglobals", "General", "ColorScheme").is_none_or(|s| s.is_empty() || s.to_lowercase().contains("dark")),
        };
        self.as_mut().set_dark(dark);
        self.as_mut().set_calm(kde_setting("kdeglobals", "KDE", "AnimationDurationFactor").is_some_and(|f| f == "0"));
        self.as_mut().rust_mut().calculator = Calculator::new();
        self.as_mut().show_code();
        // The kinds of measure and their units, which do not change
        let kinds: Vec<_> = converter::KINDS
            .iter()
            .map(|k| json!({ "name": k.name, "start": [k.start.0, k.start.1], "units": k.units.iter().map(|u| json!({ "name": u.0, "symbol": u.1 })).collect::<Vec<_>>() }))
            .collect();
        self.as_mut().set_units(QString::from(&json!(kinds).to_string()));
        self.show();
    }

    fn show(mut self: Pin<&mut Self>) {
        let calculator = &self.rust().calculator;
        let sum = grouped(&calculator.typed);
        let so_far = calculator.so_far();
        // What Ctrl+C takes: the answer if there is one, else what is typed
        let answer = if so_far.is_empty() { calculator.typed.clone() } else { so_far.clone() };
        let problem = calculator.problem.map(|p| p.words()).unwrap_or_default();
        let tape: Vec<_> = calculator.tape.iter().map(|d| json!({ "sum": grouped(&d.sum), "answer": grouped(&d.answer) })).collect();
        let degrees = calculator.degrees;
        self.as_mut().set_sum(QString::from(&sum));
        self.as_mut().set_preview(QString::from(&grouped(&so_far)));
        self.as_mut().set_answer(QString::from(&answer.replace('−', "-")));
        self.as_mut().set_problem(QString::from(problem));
        self.as_mut().set_tape(QString::from(&json!(tape).to_string()));
        self.set_degrees(degrees);
    }

    fn show_code(mut self: Pin<&mut Self>) {
        let programmer = &self.rust().programmer;
        let value = programmer.value();
        let values: Vec<String> = [16, 10, 8, 2].iter().map(|&base| value.map(|v| programmer.written(v, base)).unwrap_or_default()).collect();
        let sum = programmer.sum();
        let preview = value.map(|v| programmer.written(v, programmer.base)).ok().filter(|p| *p != sum).unwrap_or_default();
        // What Ctrl+C takes, without the spaces and commas that are for reading
        let answer = value.map(|v| programmer.written(v, programmer.base).replace([' ', ','], "").replace('−', "-")).unwrap_or_default();
        let tape: Vec<_> = programmer.tape.iter().map(|d| json!({ "sum": d.sum, "answer": d.answer })).collect();
        let code = json!({
            "sum": sum, "preview": preview, "answer": answer, "values": values, "tape": tape,
            "problem": programmer.problem.map(|p| p.words()).unwrap_or_default(),
            "base": programmer.base, "bits": programmer.bits,
        });
        self.as_mut().set_code(QString::from(&code.to_string()));
    }

    pub fn code_press(mut self: Pin<&mut Self>, key: &QString) {
        self.as_mut().rust_mut().programmer.press(&key.to_string());
        self.show_code();
    }

    pub fn code_reuse(mut self: Pin<&mut Self>, index: i32) {
        if let Ok(index) = usize::try_from(index) {
            self.as_mut().rust_mut().programmer.reuse(index);
        }
        self.show_code();
    }

    pub fn money(&self, kind: &QString, boxes: &QString) -> QString {
        let boxes = boxes.to_string();
        let answer = match finance::work_out(&kind.to_string(), &boxes.split('\n').collect::<Vec<_>>()) {
            Ok(lines) => json!({ "lines": lines, "problem": "" }),
            Err(problem) => json!({ "lines": [], "problem": problem }),
        };
        QString::from(&answer.to_string())
    }

    pub fn convert(&self, kind: i32, from: i32, to: i32, typed: &QString) -> QString {
        // A place that does not exist is refused by the converter
        let at = |i: i32| usize::try_from(i).unwrap_or(usize::MAX);
        let (kind, from, to) = (at(kind), at(from), at(to));
        let (result, problem) = match converter::convert(kind, from, to, &typed.to_string()) {
            Ok(result) => (result.unwrap_or_default(), ""),
            Err(problem) => (String::new(), problem),
        };
        QString::from(&json!({ "result": result, "rate": converter::rate(kind, from, to), "problem": problem }).to_string())
    }

    pub fn press(mut self: Pin<&mut Self>, key: &QString) {
        let key = key.to_string();
        let mut this = self.as_mut().rust_mut();
        if key == "angle" {
            this.calculator.degrees = !this.calculator.degrees;
        } else {
            this.calculator.press(&key);
        }
        self.show();
    }

    pub fn paste(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().rust_mut().calculator.paste(&text.to_string());
        self.show();
    }

    pub fn reuse(mut self: Pin<&mut Self>, index: i32) {
        if let Ok(index) = usize::try_from(index) {
            self.as_mut().rust_mut().calculator.reuse(index);
        }
        self.show();
    }
}
