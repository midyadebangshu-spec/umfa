//! umfa-quick status
//! umfa-quick glance                       only Wi-Fi, Bluetooth and battery
//! umfa-quick set <what> <value>
//! umfa-quick pair <address>              a keyboard, whose code has to be typed
//! umfa-quick pair state                  what that pairing has heard
//! umfa-quick phone search
//! umfa-quick phone <pair|accept|cancel|ring> <id>
//! umfa-quick phone send <id> <file address>...
//! umfa-quick open <page>
//! umfa-quick watch <folder> [--sample]   for preview.sh

use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};
use umfa_quick::{apply, glance, page, pair, phone, pretend, pretend_phone, sample, status, Change};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["status"] => {
            println!("{}", status());
            Ok(())
        }
        ["glance"] => {
            println!("{}", glance());
            Ok(())
        }
        ["set", key, value] => match Change::parse(key, value) {
            Some(change) => apply(change),
            None => Err("Unknown setting or value.".into()),
        },
        ["open", what] => open(what),
        ["pair", "state"] => {
            println!("{}", pair::state());
            Ok(())
        }
        ["pair", address] => pair::run(address),
        ["phone", what] => phone::run(what, "", ""),
        ["phone", what, id, files @ ..] => phone::run(what, id, &files.join("\n")),
        ["watch", folder] => watch(Path::new(folder), false),
        ["watch", folder, "--sample"] => watch(Path::new(folder), true),
        _ => Err("usage: umfa-quick status | glance | set <what> <value> | open <page>".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn open(what: &str) -> Result<(), String> {
    let (program, arguments) = page(what).ok_or("No such page.")?;
    Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|_| format!("{program} is not on this computer."))
}

/// This computer's status, with samples where it has nothing to show. Returns
/// the places that are samples.
fn filled(all_sample: bool, pretended: &Value) -> (Value, Vec<String>) {
    let mut state = if all_sample { json!({}) } else { status() };
    let mut samples = Vec::new();
    for (place, value) in pretended.as_object().into_iter().flatten() {
        if state[place].is_null() {
            state[place] = value.clone();
            samples.push(place.clone());
        }
    }
    (state, samples)
}

/// The requests still worth carrying out: a slider's older values are overtaken
fn latest(lines: &[String]) -> Vec<&str> {
    let key = |line: &str| line.split_whitespace().next().map(str::to_string);
    lines
        .iter()
        .enumerate()
        .filter(|(at, line)| {
            let slider = matches!(key(line).as_deref(), Some("volume" | "brightness"));
            !slider || !lines[at + 1..].iter().any(|later| key(later) == key(line))
        })
        .map(|(_, line)| line.as_str())
        .collect()
}

/// The preview has no way to run programs: it leaves a file for each request and
/// reads the status from another. Ends when the folder is removed.
fn watch(folder: &Path, all_sample: bool) -> Result<(), String> {
    let mut pretended = sample();
    let mut last = Instant::now() - Duration::from_secs(60);
    // Which places are samples is settled once
    let samples = filled(all_sample, &pretended).1;
    let mut owed = false;
    while folder.is_dir() {
        let mut requests: Vec<_> = fs::read_dir(folder)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("ask-")))
            .collect();
        requests.sort();
        let mut lines = Vec::new();
        for request in requests {
            let text = fs::read_to_string(&request).unwrap_or_default();
            // Still being written: this one and those after it wait for next time
            let Some(line) = text.strip_suffix('\n') else { break };
            lines.push(line.to_string());
            let _ = fs::remove_file(&request);
        }
        for line in latest(&lines) {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["open", what] => println!("would open: {what}"),
                ["phone", what, rest @ ..] => {
                    let id = rest.first().copied().unwrap_or_default();
                    if samples.iter().any(|s| s == "phone") {
                        pretend_phone(&mut pretended, what, id);
                        println!("sample only: phone {what} {id}");
                    } else if let Err(why) = phone::run(what, id, "") {
                        println!("phone {what}: {why}");
                    }
                }
                [key, value] => {
                    let Some(change) = Change::parse(key, value) else { continue };
                    if samples.iter().any(|s| s == umfa_quick::place(change)) {
                        pretend(&mut pretended, change);
                        println!("sample only: {key} {value}");
                    } else if let Err(why) = apply(change) {
                        println!("{key} {value}: {why}");
                    } else {
                        println!("done: {key} {value}");
                    }
                }
                _ => {}
            }
        }
        // Reading the system takes a while, so not in the middle of a drag: once it
        // pauses, and every second anyway
        let busy = !lines.is_empty();
        owed |= busy;
        if (owed && !busy) || last.elapsed() > Duration::from_secs(1) {
            owed = false;
            let (state, _) = filled(all_sample, &pretended);
            // Written beside, then moved, so the panel never reads half of it
            let part = folder.join("status.part");
            if fs::write(&part, state.to_string()).is_ok() {
                let _ = fs::rename(&part, folder.join("status.json"));
            }
            last = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_only_the_newest_value_of_a_slider() {
        let lines: Vec<String> = ["volume 10", "mute on", "volume 20", "brightness 5", "volume 30"].map(String::from).into();
        assert_eq!(super::latest(&lines), ["mute on", "brightness 5", "volume 30"]);
    }
}
