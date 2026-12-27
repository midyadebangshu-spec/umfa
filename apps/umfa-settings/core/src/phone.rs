//! Phones paired through KDE Connect: who is there, and pairing, ringing and
//! sending. Asked over D-Bus, whose answers do not change with the language.

use serde_json::{json, Map, Value};
use umfa_quick::ask;

const SERVICE: &str = "org.kde.kdeconnect";
const ROOT: &str = "/modules/kdeconnect";
const DAEMON: &str = "org.kde.kdeconnect.daemon";
const DEVICE: &str = "org.kde.kdeconnect.device";
/// Whether we have asked to pair, and whether the other has
const PAIRING: [&str; 2] = ["isPairRequested", "isPairRequestedByPeer"];

/// An id goes into a D-Bus path, so nothing else is let through
pub fn is_id(id: &str) -> bool {
    (16..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn path(id: &str) -> String {
    format!("{ROOT}/devices/{id}")
}

/// The first thing in `busctl --json=short call`, here a list of id and name
fn names(said: &str) -> Option<Map<String, Value>> {
    serde_json::from_str::<Value>(said).ok()?["data"][0].as_object().cloned()
}

/// `busctl --json=short get-property` writes one value to a line
fn values(said: &str) -> Vec<Value> {
    said.lines().filter_map(|line| Some(serde_json::from_str::<Value>(line).ok()?["data"].clone())).collect()
}

/// The pairing code, written as text or, by older KDE Connect, as bytes
fn code(said: &Value) -> String {
    let text = match said {
        Value::Array(bytes) => bytes.iter().filter_map(|b| Some(u8::try_from(b.as_u64()?).ok()? as char)).collect(),
        other => other.as_str().unwrap_or_default().to_string(),
    };
    if text.len() <= 64 && text.chars().all(|c| c.is_ascii_alphanumeric()) {
        text
    } else {
        String::new()
    }
}

/// The code both screens show. A property in newer KDE Connect, only a method before
fn key(device: &str) -> String {
    let get = ["--user", "--timeout=2", "--json=short", "get-property", SERVICE, device, DEVICE, "verificationKey"];
    let call = ["--user", "--timeout=2", "--json=short", "call", SERVICE, device, DEVICE, "verificationKey"];
    ask("busctl", &get)
        .and_then(|said| values(&said).into_iter().next())
        .or_else(|| Some(serde_json::from_str::<Value>(&ask("busctl", &call)?).ok()?["data"][0].clone()))
        .map(|said| code(&said))
        .unwrap_or_default()
}

/// Asked, asking and, while either is so, the code
fn pairing(id: &str) -> Vec<Value> {
    let device = path(id);
    let mut arguments = vec!["--user", "--timeout=2", "--json=short", "get-property", SERVICE, device.as_str(), DEVICE];
    arguments.extend(PAIRING);
    let mut found = ask("busctl", &arguments).map(|said| values(&said)).unwrap_or_default();
    if found.iter().any(|flag| flag.as_bool() == Some(true)) {
        found.push(json!(key(&device)));
    }
    found
}

fn known(only_reachable: bool, only_paired: bool) -> Option<Map<String, Value>> {
    let truth = |yes: bool| if yes { "true" } else { "false" };
    let said = ask("busctl", &["--user", "--timeout=2", "--json=short", "call", SERVICE, ROOT, DAEMON, "deviceNames", "bb", truth(only_reachable), truth(only_paired)])?;
    names(&said)
}

/// The list the page shows: paired ones first, then by name. One that is
/// neither paired nor in reach is left out
pub fn list(
    all: &Map<String, Value>,
    paired: &Map<String, Value>,
    reachable: &Map<String, Value>,
    pairing: impl Fn(&str) -> Vec<Value>,
) -> Vec<Value> {
    let mut found: Vec<(bool, String, Value)> = all
        .iter()
        .filter(|(id, _)| is_id(id) && (paired.contains_key(*id) || reachable.contains_key(*id)))
        .map(|(id, name)| {
            let name = name.as_str().unwrap_or_default().to_string();
            let (is_paired, is_reachable) = (paired.contains_key(id), reachable.contains_key(id));
            // Only a device that is being paired, or could be, has more to say
            let more = if is_paired { Vec::new() } else { pairing(id) };
            let flag = |at: usize| more.get(at).and_then(Value::as_bool).unwrap_or(false);
            let device = json!({
                "id": id, "name": name, "paired": is_paired, "reachable": is_reachable,
                "asked": flag(0), "asking": flag(1),
                "key": more.get(2).and_then(Value::as_str).unwrap_or_default(),
            });
            (!is_paired, name.to_lowercase(), device)
        })
        .collect();
    found.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    found.into_iter().map(|(.., device)| device).collect()
}

/// Null where KDE Connect is not there or does not answer
pub fn state() -> Value {
    let Some((all, paired, reachable)) = known(false, false).and_then(|all| Some((all, known(false, true)?, known(true, false)?))) else {
        return Value::Null;
    };
    json!(list(&all, &paired, &reachable, pairing))
}

type Call = (&'static str, Vec<String>);

/// What to run for "search", "pair", "accept", "cancel", "unpair", "ring" or
/// "send"; `files` is one address to a line. None for anything else
pub fn calls(what: &str, id: &str, files: &str) -> Option<Vec<Call>> {
    let call = |program: &'static str, arguments: &[&str]| (program, arguments.iter().map(|a| a.to_string()).collect::<Vec<_>>());
    if what == "search" {
        return Some(vec![call("kdeconnect-cli", &["--refresh"])]);
    }
    if !is_id(id) {
        return None;
    }
    let device = path(id);
    let tell = |method: &str| vec![call("busctl", &["--user", "--timeout=2", "call", SERVICE, &device, DEVICE, method])];
    Some(match what {
        "pair" => tell("requestPairing"),
        "accept" => tell("acceptPairing"),
        "cancel" => tell("cancelPairing"),
        "unpair" => tell("unpair"),
        "ring" => vec![call("kdeconnect-cli", &["--device", id, "--ring"])],
        "send" => {
            let files: Vec<&str> = files.lines().collect();
            // Only files of this computer, as the file chooser names them
            if files.is_empty() || !files.iter().all(|f| f.starts_with("file://")) {
                return None;
            }
            files.into_iter().map(|file| call("kdeconnect-cli", &["--device", id, "--share", file])).collect()
        }
        _ => return None,
    })
}

/// What to say when it has been done, if anything
pub fn done(what: &str, files: &str) -> Option<String> {
    match what {
        "ring" => Some("Ringing.".into()),
        "send" => Some(match files.lines().count() {
            1 => "Sending the file.".into(),
            many => format!("Sending {many} files."),
        }),
        _ => None,
    }
}

pub fn run(what: &str, id: &str, files: &str) -> Result<(), String> {
    for (program, arguments) in calls(what, id, files).ok_or("That cannot be done.")? {
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        ask(program, &arguments).ok_or("The phone did not take that. Is it still on the same Wi-Fi?")?;
    }
    Ok(())
}

/// One phone paired and here, and one close by that is not yet
pub fn sample() -> Value {
    json!([
        { "id": "sample_0000000000000001", "name": "My phone", "paired": true, "reachable": true, "asked": false, "asking": false, "key": "" },
        { "id": "sample_0000000000000002", "name": "Tablet", "paired": false, "reachable": true, "asked": false, "asking": false, "key": "" },
    ])
}

/// The same changes, made to the sample only
pub fn pretend(phones: &mut Value, what: &str, id: &str) {
    let Some(all) = phones.as_array_mut() else { return };
    for phone in all.iter_mut().filter(|phone| phone["id"] == id) {
        match what {
            "pair" => (phone["asked"], phone["key"]) = (json!(true), json!("4F2A91C7")),
            "cancel" => (phone["asked"], phone["asking"], phone["key"]) = (json!(false), json!(false), json!("")),
            "accept" => (phone["paired"], phone["asking"]) = (json!(true), json!(false)),
            "unpair" => phone["paired"] = json!(false),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccc";

    #[test]
    fn reads_what_busctl_writes() {
        let all = names(&format!(r#"{{"type":"a{{ss}}","data":[{{"{A}":"Asha's phone","{B}":"Tablet","{C}":"Old phone"}}]}}"#)).unwrap();
        let paired = names(&format!(r#"{{"type":"a{{ss}}","data":[{{"{A}":"Asha's phone"}}]}}"#)).unwrap();
        let reachable = names(&format!(r#"{{"type":"a{{ss}}","data":[{{"{B}":"Tablet"}}]}}"#)).unwrap();
        let said = "{\"type\":\"b\",\"data\":false}\n{\"type\":\"b\",\"data\":true}\n{\"type\":\"s\",\"data\":\"4F2A\"}\n";
        let found = list(&all, &paired, &reachable, |_| values(said));
        // The old phone is neither paired nor in reach
        assert_eq!(found.len(), 2);
        assert_eq!(found[0]["name"], "Asha's phone");
        assert_eq!((&found[0]["paired"], &found[0]["reachable"], &found[0]["asking"]), (&json!(true), &json!(false), &json!(false)));
        assert_eq!((&found[1]["asked"], &found[1]["asking"], &found[1]["key"]), (&json!(false), &json!(true), &json!("4F2A")));
    }

    #[test]
    fn takes_the_code_as_text_or_bytes() {
        assert_eq!(code(&json!("4F2A91C7")), "4F2A91C7");
        assert_eq!(code(&json!([52, 70, 50, 65])), "4F2A");
        assert_eq!(code(&json!([0, 1, 2])), "");
        assert_eq!(code(&Value::Null), "");
    }

    #[test]
    fn runs_only_what_it_should() {
        let line = |what: &str, files: &str| {
            calls(what, A, files).map(|all| all.into_iter().map(|(p, a)| format!("{p} {}", a.join(" "))).collect::<Vec<_>>())
        };
        assert!(line("pair", "").unwrap()[0].ends_with(&format!("/modules/kdeconnect/devices/{A} org.kde.kdeconnect.device requestPairing")));
        assert_eq!(line("ring", "").unwrap(), [format!("kdeconnect-cli --device {A} --ring")]);
        assert_eq!(line("send", "file:///home/a/one.jpg\nfile:///home/a/two%20b.pdf").unwrap().len(), 2);
        assert!(line("send", "").is_none() && line("send", "https://example.org/x").is_none() && line("rm", "").is_none());
        assert!(calls("pair", "../../x", "").is_none() && calls("ring", "--help", "").is_none());
        assert_eq!(done("send", "file:///a\nfile:///b").as_deref(), Some("Sending 2 files."));
    }
}
