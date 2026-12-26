//! A sum or a change of units, typed into the box and answered there.

use umfa_calculator_core::{converter, evaluate, grouped, written};

#[derive(Debug, PartialEq)]
pub struct Answer {
    /// As shown: "408", "3.106855961 mi"
    pub shown: String,
    /// What was asked, written properly: "24 × 18"
    pub asked: String,
    /// The number alone, for copying
    pub copy: String,
}

pub fn answer(typed: &str) -> Option<Answer> {
    let typed = typed.trim().to_lowercase();
    let typed = typed.trim_end_matches(['=', ' ']);
    conversion(typed).or_else(|| sum(typed))
}

/// A date is a date, not two subtractions
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split(['-', '/', '.']).collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) && parts.iter().any(|p| p.len() == 4)
}

fn sum(typed: &str) -> Option<Answer> {
    if is_date(typed) || !typed.chars().any(|c| c.is_ascii_digit() || c == 'π') {
        return None;
    }
    let text = typed.replace(" of ", "×").replace("sqrt(", "√(").replace("pi", "π").replace([' ', ','], "");
    // "24x18" multiplies
    let letters: Vec<char> = text.chars().collect();
    let text: String = letters
        .iter()
        .enumerate()
        .map(|(i, &c)| match c {
            '*' => '×',
            '/' => '÷',
            '-' => '−',
            'x' if i > 0 && letters[i - 1].is_ascii_digit() && letters.get(i + 1).is_some_and(|n| n.is_ascii_digit()) => '×',
            c => c,
        })
        .collect();
    // A number on its own, a name of a file and the like are not sums
    let working = text.trim_start_matches('−');
    if !working.contains(['+', '−', '×', '÷', '^', '%', '!', '(', 'π']) {
        return None;
    }
    let value = written(evaluate(&text, true).ok()?);
    let asked = text.chars().fold(String::new(), |mut out, c| {
        match c {
            '+' | '−' | '×' | '÷' if !out.is_empty() && !out.ends_with(['(', ' ']) => out.extend([' ', c, ' ']),
            c => out.push(c),
        }
        out
    });
    Some(Answer { shown: grouped(&value), asked, copy: value.replace('−', "-") })
}

/// The unit a word means: its place among the kinds and their units
fn units(word: &str) -> Vec<(usize, usize)> {
    let word = match word {
        "c" | "°c" | "celcius" | "centigrade" => "celsius",
        "f" | "°f" => "fahrenheit",
        "lbs" => "lb",
        "kph" | "kmph" => "km/h",
        "hr" | "hrs" => "h",
        "sec" | "secs" => "s",
        "mins" => "min",
        "kgs" => "kg",
        "foot" => "feet",
        "inch" => "inches",
        other => other,
    };
    let american = |name: &str| name.replace("metre", "meter").replace("litre", "liter");
    let mut found = Vec::new();
    for (k, kind) in converter::KINDS.iter().enumerate() {
        for (u, unit) in kind.units.iter().enumerate() {
            let (name, symbol) = (unit.0.to_lowercase(), unit.1.to_lowercase());
            let plain = name.split(" (").next().unwrap_or(&name).to_string();
            let meant = [plain.clone(), american(&plain)];
            if word == symbol || word == name || meant.iter().any(|m| word == m || m.strip_suffix('s') == Some(word)) {
                found.push((k, u));
            }
        }
    }
    found
}

/// "5 km in miles", "72f to c"
fn conversion(typed: &str) -> Option<Answer> {
    for between in [" in ", " to ", " as ", " into "] {
        // Every place, overlapping ones too: in "12 in in cm" the second " in " is the one
        for at in (0..typed.len()).filter(|&at| typed.as_bytes()[at..].starts_with(between.as_bytes())) {
            let (left, right) = (typed[..at].trim(), typed[at + between.len()..].trim());
            let end = left.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | ' '))).unwrap_or(left.len());
            let (number, unit) = left.split_at(end);
            let (number, unit) = (number.replace([' ', ','], ""), unit.trim());
            if number.parse::<f64>().is_err() || unit.is_empty() {
                continue;
            }
            for (kind, from) in units(unit) {
                let Some(&(_, to)) = units(right).iter().find(|other| other.0 == kind) else { continue };
                let Ok(Some(result)) = converter::convert(kind, from, to, &number) else { continue };
                let symbol = |u: usize| converter::KINDS[kind].units[u].1;
                return Some(Answer {
                    shown: format!("{result} {}", symbol(to)),
                    asked: format!("{number} {} in {}", symbol(from), symbol(to)),
                    copy: result.replace(',', "").replace('−', "-"),
                });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(typed: &str) -> Option<String> {
        answer(typed).map(|a| a.shown)
    }

    #[test]
    fn works_out_sums() {
        assert_eq!(said("24*18"), Some("432".into()));
        assert_eq!(said("24 x 18 ="), Some("432".into()));
        assert_eq!(said("1200 / 8 + 5"), Some("155".into()));
        assert_eq!(said("15% of 80"), Some("12".into()));
        assert_eq!(said("sqrt(144)"), Some("12".into()));
        assert_eq!(answer("3-10").map(|a| (a.asked, a.copy)), Some(("3 − 10".into(), "-7".into())));
    }

    #[test]
    fn leaves_words_numbers_and_dates_alone() {
        for typed in ["firefox", "2026", "2026-12-26", "26/12/2026", "e", "windows 11", "mp3", "-5", "5/0", "report (2)"] {
            assert_eq!(said(typed), None, "{typed}");
        }
    }

    #[test]
    fn changes_units() {
        assert_eq!(said("5 km in miles"), Some("3.106855961 mi".into()));
        assert_eq!(said("100f to c"), Some("37.77777778 °C".into()));
        assert_eq!(said("2 kilograms in lbs"), Some("4.409245244 lb".into()));
        assert_eq!(said("3 gb to mb"), Some("3,000 MB".into()));
        assert_eq!(said("12 in in cm"), Some("30.48 cm".into()));
        assert_eq!(said("1 liter as ml"), Some("1,000 mL".into()));
        assert_eq!(said("5 km in kg"), None);
        assert_eq!(said("5 apples in miles"), None);
    }
}
