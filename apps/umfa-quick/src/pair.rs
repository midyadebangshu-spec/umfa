//! Pairing a keyboard. The number it wants typed is given only to whoever does the
//! pairing, and KDE's own helper shows nothing for it, so this pairs through BlueZ's
//! `bluetoothctl` and leaves what it hears in a file for the card to read.
//!
//! Nothing is agreed to here: if BlueZ asks a question instead, this gives up, and
//! the device is paired from Bluetooth settings.

use serde_json::json;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Longer than BlueZ itself waits for a keyboard
const PATIENCE: Duration = Duration::from_secs(90);

#[derive(Debug, PartialEq)]
pub enum Heard {
    /// `bluetoothctl` can take the command now
    Ready,
    /// What to type, and how many of its characters have been typed
    Code(String, usize),
    Paired,
    Failed,
    /// It wants a yes, or a PIN from us
    Asks,
}

pub fn is_address(word: &str) -> bool {
    word.len() == 17
        && word.bytes().enumerate().all(|(at, b)| if at % 3 == 2 { b == b':' } else { b.is_ascii_hexdigit() })
}

/// The text without terminal colours, and where bright white began, which is how
/// `bluetoothctl` marks what is still to be typed
fn plain(line: &str) -> (String, Option<usize>) {
    let (mut text, mut bright) = (String::new(), None);
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\x1b' => {
                let order: String = letters.by_ref().take_while(|c| !c.is_ascii_alphabetic()).collect();
                if order == "[1;37" {
                    bright = Some(text.len());
                }
            }
            '\x01' | '\x02' => {}
            _ => text.push(letter),
        }
    }
    (text, bright)
}

/// What one line of `bluetoothctl` means. Only the start of a line counts: a device's
/// name, which anyone nearby can choose, is never taken for an answer
pub fn heard(line: &str) -> Option<Heard> {
    let (text, bright) = plain(line);
    let text = text.trim_end();
    if text.trim_start().ends_with("Agent registered") {
        return Some(Heard::Ready);
    }
    if text.starts_with("Pairing successful") {
        return Some(Heard::Paired);
    }
    if text.starts_with("Failed to pair") || (text.starts_with("Device ") && text.ends_with("not available")) {
        return Some(Heard::Failed);
    }
    let asked = text.strip_prefix("[agent] ")?;
    if asked.ends_with("(yes/no):") || asked.starts_with("Enter PIN") || asked.starts_with("Enter passkey") {
        return Some(Heard::Asks);
    }
    let (kind, code) = asked.split_once(": ")?;
    if !matches!(kind, "Passkey" | "PIN code") || code.is_empty() || code.len() > 16 || !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let before = text.len() - code.len();
    let typed = bright.map_or(0, |at| at.saturating_sub(before).min(code.len()));
    Some(Heard::Code(code.to_string(), typed))
}

fn state_file() -> Result<PathBuf, String> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").ok_or("There is nowhere to keep the pairing code.")?;
    Ok(PathBuf::from(folder).join("umfa-pair.json"))
}

/// Written beside, then moved, so the card never reads half of it
fn tell(file: &PathBuf, address: &str, code: &str, typed: usize) {
    let part = file.with_extension("part");
    if fs::write(&part, json!({ "address": address, "code": code, "typed": typed }).to_string()).is_ok() {
        let _ = fs::rename(&part, file);
    }
}

/// What the pairing under way has heard, `{}` when there is none
pub fn state() -> String {
    state_file().ok().and_then(|f| fs::read_to_string(f).ok()).unwrap_or_else(|| "{}".into())
}

pub fn run(address: &str) -> Result<(), String> {
    if !is_address(address) {
        return Err("That is not a Bluetooth address.".into());
    }
    let file = state_file()?;
    tell(&file, address, "", 0);
    let done = talk(address, &file);
    let _ = fs::remove_file(file);
    done
}

fn talk(address: &str, file: &PathBuf) -> Result<(), String> {
    // It writes each line out as it goes, piped or not
    let mut child = Command::new("bluetoothctl")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Bluetooth's own program is not on this computer.".to_string())?;
    let mut orders = child.stdin.take().ok_or("No way to speak to Bluetooth.")?;
    let mut answers = child.stdout.take().ok_or("No way to hear Bluetooth.")?;
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut piece = [0u8; 512];
        while let Ok(read @ 1..) = answers.read(&mut piece) {
            if send.send(piece[..read].to_vec()).is_err() {
                break;
            }
        }
    });

    let began = Instant::now();
    let mut waiting = Vec::new();
    let mut asked = false;
    let done = 'listen: loop {
        let Some(left) = PATIENCE.checked_sub(began.elapsed()) else { break Err("The device did not answer.") };
        match receive.recv_timeout(left) {
            Ok(piece) => waiting.extend(piece),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break Err("Bluetooth stopped answering."),
        }
        while let Some(end) = waiting.iter().position(|&b| b == b'\n' || b == b'\r') {
            let line: Vec<u8> = waiting.drain(..=end).collect();
            match heard(&String::from_utf8_lossy(&line[..end])) {
                Some(Heard::Ready) if !asked => {
                    asked = true;
                    if writeln!(orders, "pair {address}").is_err() {
                        break 'listen Err("Bluetooth stopped answering.");
                    }
                }
                Some(Heard::Code(code, typed)) => tell(file, address, &code, typed),
                Some(Heard::Paired) => break 'listen Ok(()),
                Some(Heard::Failed) => break 'listen Err("Could not pair."),
                Some(Heard::Asks) => break 'listen Err("This device has to be paired from Bluetooth settings."),
                _ => {}
            }
        }
    };
    let _ = writeln!(orders, "quit");
    drop(orders);
    let _ = child.kill();
    let _ = child.wait();
    done.map_err(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_bluetoothctl_printed() {
        // Lines as bluetoothctl 5.72 wrote them, colours and all
        let line = "\x1b[0;91m[agent]\x1b[0m Passkey: \x1b[1;30m048\x1b[1;37m120";
        assert_eq!(heard(line), Some(Heard::Code("048120".into(), 3)));
        assert_eq!(heard("\x1b[0;91m[agent]\x1b[0m Passkey: \x1b[1;30m\x1b[1;37m048120"), Some(Heard::Code("048120".into(), 0)));
        assert_eq!(heard("\x1b[0;91m[agent]\x1b[0m Passkey: \x1b[1;30m048120\x1b[1;37m"), Some(Heard::Code("048120".into(), 6)));
        assert_eq!(heard("                        "), None);
        assert_eq!(heard("                        Agent registered"), Some(Heard::Ready));
        assert_eq!(heard("Pairing successful"), Some(Heard::Paired));
        assert_eq!(heard("Failed to pair: org.bluez.Error.AuthenticationFailed"), Some(Heard::Failed));
        assert_eq!(heard("Device AA:BB:CC:DD:EE:FF not available"), Some(Heard::Failed));
        assert_eq!(heard("\x1b[1;39m[agent] Confirm passkey 000042 (yes/no): \x1b[0m"), Some(Heard::Asks));
        assert_eq!(heard("\x1b[0;91m[agent]\x1b[0m PIN code: 1234"), Some(Heard::Code("1234".into(), 0)));
    }

    #[test]
    fn a_devices_name_is_never_an_answer() {
        assert_eq!(heard("[NEW] Device AA:BB:CC:DD:EE:FF Pairing successful"), None);
        assert_eq!(heard("[CHG] Device AA:BB:CC:DD:EE:FF Name: [agent] Passkey: 111111"), None);
    }

    #[test]
    fn takes_only_an_address() {
        assert!(is_address("AA:bb:CC:00:11:99"));
        assert!(!is_address("AA:BB:CC:DD:EE"));
        assert!(!is_address("AA:BB:CC:DD:EE:FF; reboot"));
        assert!(!is_address("AA-BB-CC-DD-EE-FF"));
        assert!(!is_address("GG:BB:CC:DD:EE:FF"));
    }
}
