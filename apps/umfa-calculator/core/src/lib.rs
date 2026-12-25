//! The calculator itself: what a key does to what is typed, what it comes to,
//! and how a number is written. The screen holds none of this.
//!
//! What is typed is kept as it is shown: digits and "." with + − × ÷ ^ % ! ( ),
//! the names π, e, and "sin(", "cos(", "tan(", "ln(", "log(", "√(".

pub mod converter;
pub mod finance;
pub mod programmer;

use std::f64::consts::{E, PI};

const FUNCTIONS: [&str; 6] = ["sin(", "cos(", "tan(", "ln(", "log(", "√("];
const LONGEST: usize = 200;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Problem {
    /// Not finished, or not sense
    Unfinished,
    DividedByZero,
    /// No real number answers it, or it is too large to hold
    NoAnswer,
}

impl Problem {
    pub fn words(self) -> &'static str {
        match self {
            Problem::Unfinished => "Finish the sum first",
            Problem::DividedByZero => "Cannot divide by zero",
            Problem::NoAnswer => "No answer for that",
        }
    }
}

// ---------------------------------------------------------------- working it out

struct Reading<'a> {
    rest: &'a str,
    degrees: bool,
    depth: u32,
}

#[derive(Clone, Copy)]
struct Term {
    value: f64,
    /// Written as "n%": added to or taken from a sum, it is n% of that sum
    percent: bool,
}

impl<'a> Reading<'a> {
    fn take(&mut self, sign: &str) -> bool {
        match self.rest.strip_prefix(sign) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn sum(&mut self) -> Result<f64, Problem> {
        let mut total = self.product()?.value;
        loop {
            let sign = if self.take("+") {
                1.0
            } else if self.take("−") {
                -1.0
            } else {
                return Ok(total);
            };
            let next = self.product()?;
            total += sign * if next.percent { total * next.value } else { next.value };
        }
    }

    fn product(&mut self) -> Result<Term, Problem> {
        let mut total = self.signed()?;
        loop {
            let next = if self.take("×") {
                self.signed()?.value
            } else if self.take("÷") {
                let by = self.signed()?.value;
                if by == 0.0 {
                    return Err(Problem::DividedByZero);
                }
                1.0 / by
            } else if self.rest.starts_with(['(', 'π', 'e', '√', 's', 'c', 't', 'l']) {
                // "2π" and "3(4+1)" multiply
                self.signed()?.value
            } else {
                return Ok(total);
            };
            total = Term { value: total.value * next, percent: false };
        }
    }

    /// A minus in front binds less tightly than a power: −3^2 is −9
    fn signed(&mut self) -> Result<Term, Problem> {
        if self.take("−") {
            let term = self.signed()?;
            return Ok(Term { value: -term.value, ..term });
        }
        self.power()
    }

    fn power(&mut self) -> Result<Term, Problem> {
        let base = self.marked()?;
        if !self.take("^") {
            return Ok(base);
        }
        self.deeper()?;
        let by = self.signed()?.value;
        self.depth -= 1;
        Ok(Term { value: base.value.powf(by), percent: false })
    }

    /// A value and what is written after it
    fn marked(&mut self) -> Result<Term, Problem> {
        let mut term = Term { value: self.value()?, percent: false };
        loop {
            if self.take("!") {
                term.value = factorial(term.value)?;
            } else if self.take("%") {
                term = Term { value: term.value / 100.0, percent: true };
            } else {
                return Ok(term);
            }
        }
    }

    fn deeper(&mut self) -> Result<(), Problem> {
        self.depth += 1;
        (self.depth < 64).then_some(()).ok_or(Problem::NoAnswer)
    }

    /// Up to the closing bracket; one left open at the very end is closed
    fn bracketed(&mut self) -> Result<f64, Problem> {
        self.deeper()?;
        let value = self.sum()?;
        self.depth -= 1;
        if !self.take(")") && !self.rest.is_empty() {
            return Err(Problem::Unfinished);
        }
        Ok(value)
    }

    fn value(&mut self) -> Result<f64, Problem> {
        if self.take("(") {
            return self.bracketed();
        }
        if self.take("π") {
            return Ok(PI);
        }
        if self.take("e") {
            return Ok(E);
        }
        for name in FUNCTIONS {
            if self.take(name) {
                let inside = self.bracketed()?;
                let turn = if self.degrees { inside.to_radians() } else { inside };
                return Ok(match name {
                    "sin(" => turn.sin(),
                    "cos(" => turn.cos(),
                    // Straight up has no tangent, though a computer finds a huge one
                    "tan(" if turn.cos().abs() < 1e-12 => return Err(Problem::NoAnswer),
                    "tan(" => turn.tan(),
                    "ln(" => inside.ln(),
                    "log(" => inside.log10(),
                    _ => inside.sqrt(),
                });
            }
        }
        // Digits, a point, and an exponent as a very large answer is written
        let digits = |text: &str| text.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(text.len());
        let mut end = digits(self.rest);
        if end == 0 {
            return Err(Problem::Unfinished);
        }
        if let Some(exponent) = self.rest[end..].strip_prefix('E') {
            let sign = if exponent.starts_with('-') { 1 } else { 0 };
            end += 1 + sign + digits(&exponent[sign..]);
        }
        let (number, rest) = self.rest.split_at(end);
        self.rest = rest;
        number.parse().map_err(|_| Problem::Unfinished)
    }
}

fn factorial(n: f64) -> Result<f64, Problem> {
    if n < 0.0 || n.fract() != 0.0 || n > 170.0 {
        return Err(Problem::NoAnswer);
    }
    Ok((1..=n as u32).map(f64::from).product())
}

/// What the typed sum comes to
pub fn evaluate(typed: &str, degrees: bool) -> Result<f64, Problem> {
    let mut reading = Reading { rest: typed, degrees, depth: 0 };
    let value = reading.sum()?;
    if !reading.rest.is_empty() {
        return Err(Problem::Unfinished);
    }
    if !value.is_finite() {
        return Err(Problem::NoAnswer);
    }
    Ok(value)
}

// ---------------------------------------------------------------- writing numbers

/// A number as it can be typed again: twelve figures, so that 0.1+0.2 is 0.3
pub fn written(value: f64) -> String {
    let rounded: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    // What is left of rounding where the answer is nothing, as sin 180°
    if rounded == 0.0 || rounded.abs() < 1e-14 {
        return "0".into();
    }
    let size = rounded.abs();
    let text = if !(1e-9..1e15).contains(&size) {
        let text = format!("{rounded:e}");
        text.replace('e', "E")
    } else {
        format!("{rounded}")
    };
    text.replace('-', "−").replace("E−", "E-")
}

/// The same with commas between thousands, for reading
pub fn grouped(typed: &str) -> String {
    let mut shown = String::new();
    let mut rest = typed;
    while !rest.is_empty() {
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if end == 0 {
            let c = rest.chars().next().unwrap_or_default();
            shown.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        // Figures after a point or in an exponent are left alone
        let plain = shown.ends_with(['.', 'E', '-']);
        for (i, digit) in rest[..end].chars().enumerate() {
            if !plain && i > 0 && (end - i) % 3 == 0 {
                shown.push(',');
            }
            shown.push(digit);
        }
        rest = &rest[end..];
    }
    shown
}

// ---------------------------------------------------------------- typing

fn is_operator(c: char) -> bool {
    matches!(c, '+' | '−' | '×' | '÷' | '^')
}

/// A value has just been completed, so an operator may follow
fn ends_a_value(typed: &str) -> bool {
    typed.ends_with(|c: char| c.is_ascii_digit() || matches!(c, ')' | '%' | '!' | 'π' | 'e' | '.'))
}

fn open_brackets(typed: &str) -> usize {
    typed.matches('(').count().saturating_sub(typed.matches(')').count())
}

/// The number being typed: the digits and point at the end
fn last_number(typed: &str) -> &str {
    let start = typed.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + typed[i..].chars().next().map_or(1, char::len_utf8));
    &typed[start..]
}

/// What is typed after one more key. A key that would make nonsense does nothing
pub fn press(typed: &str, key: &str) -> String {
    let unchanged = typed.to_string();
    if typed.chars().count() >= LONGEST && key != "back" && key != "clear" {
        return unchanged;
    }
    let after_value = ends_a_value(typed);
    let mut next = typed.to_string();
    match key {
        "clear" => next.clear(),
        "back" => match FUNCTIONS.iter().find(|f| typed.ends_with(**f)) {
            Some(function) => next.truncate(typed.len() - function.len()),
            None => {
                next.pop();
            }
        },
        "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
            if typed.ends_with([')', '%', '!', 'π', 'e']) {
                next.push('×');
            }
            // No "007": a lone zero gives way
            if last_number(&next) == "0" {
                next.pop();
            }
            next.push_str(key);
        }
        "." => {
            if last_number(typed).contains('.') {
                return unchanged;
            }
            if typed.ends_with([')', '%', '!', 'π', 'e']) {
                next.push('×');
            }
            if last_number(&next).is_empty() {
                next.push('0');
            }
            next.push('.');
        }
        "+" | "−" | "×" | "÷" | "^" => {
            // A minus may also begin a number, after × ÷ ^ or an opening bracket
            let starts_one = key == "−" && (typed.is_empty() || typed.ends_with(['×', '÷', '^', '(']));
            if !after_value && !starts_one {
                while next.ends_with(is_operator) {
                    next.pop();
                }
                if !ends_a_value(&next) && !(key == "−") {
                    return unchanged;
                }
            }
            next.push_str(key);
        }
        "%" | "!" => {
            if !after_value {
                return unchanged;
            }
            next.push_str(key);
        }
        "( )" => {
            if after_value && open_brackets(typed) > 0 {
                next.push(')');
            } else {
                next.push('(');
            }
        }
        "(" => next.push('('),
        ")" => {
            if !after_value || open_brackets(typed) == 0 {
                return unchanged;
            }
            next.push(')');
        }
        "π" | "e" => next.push_str(key),
        _ => match FUNCTIONS.iter().find(|f| f.strip_suffix('(') == Some(key)) {
            Some(function) => next.push_str(function),
            None => return unchanged,
        },
    }
    next
}

// ---------------------------------------------------------------- the calculator

/// A sum that was finished, and what it came to
#[derive(Debug, PartialEq, Clone)]
pub struct Done {
    pub sum: String,
    pub answer: String,
}

/// What is typed and what has been worked out. Nothing is kept after closing
#[derive(Default)]
pub struct Calculator {
    pub typed: String,
    pub tape: Vec<Done>,
    pub degrees: bool,
    pub problem: Option<Problem>,
    /// What is typed is the last answer: a digit starts afresh, an operator goes on
    answered: bool,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator { degrees: true, ..Default::default() }
    }

    pub fn press(&mut self, key: &str) {
        self.problem = None;
        if key == "=" {
            return self.equals();
        }
        let afresh = self.answered && !matches!(key, "+" | "−" | "×" | "÷" | "^" | "%" | "!" | "back");
        let from = if afresh { "" } else { &self.typed };
        let next = press(from, key);
        // A key that did nothing leaves the answer standing
        if next != from {
            self.typed = next;
            self.answered = false;
        }
    }

    fn equals(&mut self) {
        if self.answered || self.typed.is_empty() {
            return;
        }
        match evaluate(&self.typed, self.degrees) {
            Ok(value) => {
                let answer = written(value);
                // A lone number is not worth a line
                if answer != self.typed {
                    self.tape.push(Done { sum: self.typed.clone(), answer: answer.clone() });
                }
                if self.tape.len() > 50 {
                    self.tape.remove(0);
                }
                self.typed = answer;
                self.answered = true;
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    /// What it comes to so far, shown under the sum while it is typed
    pub fn so_far(&self) -> String {
        let only_a_number = self.typed.trim_start_matches('−').chars().all(|c| c.is_ascii_digit() || c == '.');
        if self.answered || only_a_number {
            return String::new();
        }
        evaluate(&self.typed, self.degrees).map(written).unwrap_or_default()
    }

    /// Text from the clipboard, typed in as far as it makes sense
    pub fn paste(&mut self, text: &str) {
        for c in text.chars().take(LONGEST) {
            let key = match c {
                '-' | '−' => "−".to_string(),
                '*' | 'x' | 'X' | '×' => "×".to_string(),
                '/' | '÷' => "÷".to_string(),
                '0'..='9' | '.' | '+' | '^' | '%' | '!' | '(' | ')' | 'π' => c.to_string(),
                // Commas between thousands, spaces, currency signs
                _ => continue,
            };
            self.press(&key);
        }
    }

    /// An earlier answer, put where a number can go
    pub fn reuse(&mut self, index: usize) {
        let Some(done) = self.tape.get(index) else { return };
        let answer = done.answer.clone();
        let wrapped = if answer.starts_with('−') { format!("({answer})") } else { answer.clone() };
        self.problem = None;
        if self.answered || self.typed.is_empty() {
            self.typed = answer;
        } else if self.typed.ends_with(is_operator) || self.typed.ends_with('(') {
            self.typed.push_str(&wrapped);
        } else {
            self.typed.push('×');
            self.typed.push_str(&wrapped);
        }
        self.answered = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comes_to(typed: &str) -> String {
        evaluate(typed, true).map(written).unwrap_or_else(|p| p.words().into())
    }

    #[test]
    fn works_in_the_usual_order() {
        for (typed, answer) in [
            ("2+3×4", "14"), ("(2+3)×4", "20"), ("10−4−3", "3"), ("12÷4×3", "9"),
            ("2^3^2", "512"), ("−3^2", "−9"), ("2^−1", "0.5"), ("0.1+0.2", "0.3"),
            ("2π", "6.28318530718"), ("3(4+1", "15"), ("5!", "120"), ("√(16)+1", "5"),
            ("sin(30)", "0.5"), ("sin(180)", "0"), ("log(1000)", "3"), ("ln(e)", "1"),
        ] {
            assert_eq!(comes_to(typed), answer, "{typed}");
        }
    }

    #[test]
    fn a_percent_is_of_what_it_is_added_to() {
        assert_eq!(comes_to("200+10%"), "220");
        assert_eq!(comes_to("200−10%"), "180");
        assert_eq!(comes_to("200×10%"), "20");
        assert_eq!(comes_to("50%"), "0.5");
    }

    #[test]
    fn says_what_is_wrong() {
        assert_eq!(evaluate("1÷0", true), Err(Problem::DividedByZero));
        assert_eq!(evaluate("2+", true), Err(Problem::Unfinished));
        assert_eq!(evaluate("2)3", true), Err(Problem::Unfinished));
        for typed in ["√(−1)", "tan(90)", "171!", "10^400"] {
            assert_eq!(evaluate(typed, true), Err(Problem::NoAnswer), "{typed}");
        }
        // Brackets without end are refused, not followed
        assert_eq!(evaluate(&"(".repeat(5000), true), Err(Problem::NoAnswer));
    }

    #[test]
    fn writes_numbers_so_they_can_be_read_back() {
        assert_eq!(written(1e20), "1E20");
        assert_eq!(comes_to(&written(1e20)), "1E20");
        assert_eq!(comes_to(&written(2.5e-12)), "2.5E-12");
        assert_eq!(grouped("1234567.891+1000"), "1,234,567.891+1,000");
    }

    #[test]
    fn keys_never_make_nonsense() {
        let type_in = |keys: &[&str]| keys.iter().fold(String::new(), |typed, key| press(&typed, key));
        assert_eq!(type_in(&["0", "0", "7"]), "7");
        assert_eq!(type_in(&["1", ".", ".", "5"]), "1.5");
        assert_eq!(type_in(&["×", "2", "+", "÷", "3"]), "2÷3");
        assert_eq!(type_in(&["5", "×", "−", "2"]), "5×−2");
        assert_eq!(type_in(&["5", "×", "−", "+", "2"]), "5+2");
        assert_eq!(type_in(&["( )", "1", "+", "2", "( )", "4"]), "(1+2)×4");
        assert_eq!(type_in(&["9", "sin", "back"]), "9");
    }

    #[test]
    fn goes_on_from_an_answer_or_starts_again() {
        let mut calculator = Calculator::new();
        for key in ["6", "×", "7", "="] {
            calculator.press(key);
        }
        assert_eq!(calculator.typed, "42");
        calculator.press("+");
        calculator.press("1");
        assert_eq!(calculator.so_far(), "43");
        calculator.press("=");
        calculator.press("9");
        assert_eq!(calculator.typed, "9");
        calculator.press("+");
        calculator.reuse(0);
        assert_eq!(calculator.typed, "9+42");
        assert_eq!(calculator.tape.len(), 2);
    }

    #[test]
    fn takes_what_is_pasted() {
        let mut calculator = Calculator::new();
        calculator.paste("Rs 1,250.50 * 2 - (10/4)");
        assert_eq!(calculator.typed, "1250.50×2−(10÷4)");
        assert_eq!(calculator.so_far(), "2498.5");
    }
}
