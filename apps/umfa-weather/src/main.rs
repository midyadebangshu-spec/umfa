//! `umfa-weather`, run by the weather widget.
//!
//! * `show` prints the forecast as JSON
//! * `cities` prints the list of cities, for the widget to search
//! * `set <number>` chooses one

use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};
use umfa_weather::{choose, show, Places};

/// The reply's text, or nothing if it could not be had. The address is the only
/// thing sent besides the program's name.
fn fetch(address: &str) -> Option<String> {
    let answer = Command::new("curl")
        .args(["--silent", "--fail", "--proto", "=https", "--compressed", "--max-time", "20", "--max-filesize", "1000000"])
        .args(["--user-agent", "umfa-weather"])
        .arg(address)
        .output()
        .ok()?;
    if !answer.status.success() {
        return None;
    }
    String::from_utf8(answer.stdout).ok()
}

fn main() -> ExitCode {
    let places = Places::of_user();
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["show"] => {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
            println!("{}", show(&places, now, fetch));
        }
        ["cities"] => match std::fs::read_to_string(&places.cities) {
            Ok(list) => print!("{list}"),
            Err(problem) => {
                eprintln!("The list of cities could not be read: {problem}");
                return ExitCode::FAILURE;
            }
        },
        ["set", number] => {
            let done = number.parse().map_err(|_| "Not a city's number".to_string()).and_then(|id| choose(&places, id));
            if let Err(problem) = done {
                eprintln!("{problem}");
                return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("Usage: umfa-weather show | cities | set <number>");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
