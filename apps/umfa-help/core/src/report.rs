//! "Save a report": what each check found, as a text file the person can show
//! to someone. No names of networks, files, devices or people go into it.

use serde_json::Value;

/// One check's part: its title, where its path breaks, and what was suggested
fn part(name: &str, found: &Value) -> String {
    let mut text = format!("{name}: {}\n", found["title"].as_str().unwrap_or(""));
    let stops: Vec<String> = found["stops"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|stop| {
            let state = match stop[3].as_str() {
                Some("ok") => "ok",
                Some("bad") => "broken here",
                _ => "not reached",
            };
            format!("{}: {state}", stop[1].as_str().unwrap_or(""))
        })
        .collect();
    if !stops.is_empty() {
        text += &format!("  {}\n", stops.join(", "));
    }
    for step in found["steps"].as_array().into_iter().flatten() {
        text += &format!("  Suggested: {}\n", step.as_str().unwrap_or(""));
    }
    text
}

pub fn text(when: &str, system: &str, state: &Value) -> String {
    let disk = &state["space"];
    let mut text = format!("Umfa Help report, {when}\nSystem: {system}\n\n");
    text += &part("Sound", &state["sound"]);
    text += &part("Internet", &state["internet"]);
    text += &format!("Disk space: {} ({})\n", disk["title"].as_str().unwrap_or(""), disk["head"].as_str().unwrap_or(""));
    for (name, key) in [("Updates", "updates"), ("Bluetooth", "bluetooth"), ("Printer", "printer"), ("Microphone", "microphone"), ("Camera", "camera"), ("USB drive", "drives"), ("Screen", "screen"), ("Speed", "slow"), ("App", "apps"), ("Video or sound file", "media"), ("Drivers", "drivers"), ("Health", "health"), ("Startup", "startup")] {
        // An app or a file nobody chose has nothing to tell
        if ["apps", "media"].contains(&key) && state[key]["absent"] == true {
            continue;
        }
        text += &part(name, &state[key]);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_names_out() {
        let found = json!({ "title": "No internet", "head": "Joined to Secret Net", "stops": [["wifi", "Wi-Fi", "Joined to Secret Net", "ok"], ["router", "Router", "x", "bad"]], "steps": ["Restart the router."] });
        let report = text("today", "Umfa", &json!({ "internet": found, "space": { "title": "There is room", "head": "1 GB free" } }));
        assert!(!report.contains("Secret"));
        assert!(report.contains("Wi-Fi: ok, Router: broken here"));
        assert!(report.contains("Suggested: Restart the router."));
        assert!(!text("today", "Umfa", &json!({ "apps": { "title": "Which app will not open?", "absent": true } })).contains("App:"));
    }
}
