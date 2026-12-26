//! Private addresses: a made-up hardware (MAC) address for the Wi-Fi networks
//! someone chooses. Every network is off until then.

use crate::field;
use serde_json::{json, Value};
use umfa_quick::ask;

/// What a network is given when switched on; switching off clears the same settings
const SETTINGS: [(&str, &str); 4] = [
    // The same made-up address on every visit, so sign-in pages still know the computer
    ("802-11-wireless.cloned-mac-address", "stable-ssid"),
    // The computer's name is not told to the router
    ("ipv4.dhcp-send-hostname", "no"),
    ("ipv6.dhcp-send-hostname", "no"),
    // The other ID a router is given, on networks with IPv6
    ("ipv6.dhcp-duid", "stable-uuid"),
];

/// Is this how NetworkManager writes the ID of a saved network?
pub fn is_id(text: &str) -> bool {
    text.len() == 36 && text.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// `nmcli -t` puts a '\' before every ':' and '\' inside a value
fn unescape(text: &str) -> String {
    let mut plain = String::new();
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        plain.extend(if letter == '\\' { letters.next() } else { Some(letter) });
    }
    plain
}

/// The saved Wi-Fi networks in `nmcli -t -f UUID,TYPE,NAME connection show`
pub fn wifi_in(list: &str) -> Vec<(String, String)> {
    list.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, ':');
            let (id, kind, name) = (parts.next()?, parts.next()?, parts.next()?);
            (kind == "802-11-wireless" && is_id(id)).then(|| (id.to_string(), unescape(name)))
        })
        .collect()
}

/// The networks this computer joins, and whether each has a private address.
/// `details` is what `connection show` says of them, one after another
pub fn networks_in(saved: &[(String, String)], details: &str) -> Vec<Value> {
    let mut found: Vec<Value> = details
        .split("connection.uuid:")
        .skip(1)
        .filter_map(|block| {
            let id = block.lines().next()?;
            let (_, name) = saved.iter().find(|(known, _)| known == id)?;
            // A hotspot this computer makes is not a network it joins
            if field(block, "802-11-wireless.mode") == Some("ap") {
                return None;
            }
            let address = field(block, "802-11-wireless.cloned-mac-address").unwrap_or_default();
            let on = !matches!(address, "" | "preserve" | "permanent");
            Some(json!({ "id": id, "name": name, "on": on }))
        })
        .collect();
    found.sort_by_key(|n| n["name"].as_str().unwrap_or_default().to_lowercase());
    found
}

/// Null where NetworkManager cannot be asked
pub fn state() -> Value {
    let Some(list) = ask("nmcli", &["-t", "-f", "UUID,TYPE,NAME", "connection", "show"]) else { return Value::Null };
    let saved = wifi_in(&list);
    if saved.is_empty() {
        return json!([]);
    }
    // All of them in one go: this is read every few seconds
    let mut words = vec!["-t", "-f", "connection.uuid,802-11-wireless.mode,802-11-wireless.cloned-mac-address", "connection", "show"];
    for (id, _) in &saved {
        words.extend(["uuid", id.as_str()]);
    }
    ask("nmcli", &words).map_or(Value::Null, |details| json!(networks_in(&saved, &details)))
}

/// What `nmcli` is told, to switch one network on or off
pub fn arguments(id: &str, on: bool) -> Vec<String> {
    let mut words: Vec<String> = ["connection", "modify", "uuid", id].map(String::from).to_vec();
    for (setting, value) in SETTINGS {
        // An empty value puts a setting back to how it was
        words.extend([setting.to_string(), if on { value } else { "" }.to_string()]);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Change, Session};

    const HOME: &str = "11111111-2222-3333-4444-555555555555";
    const CAFE: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    const SPOT: &str = "99999999-2222-3333-4444-555555555555";

    #[test]
    fn finds_the_wifi_among_what_is_saved() {
        let list = format!("{HOME}:802-11-wireless:Flat 3\\: upstairs\nbbbb:802-11-wireless:no\n{CAFE}:802-3-ethernet:Wired\n");
        assert_eq!(wifi_in(&list), [(HOME.to_string(), "Flat 3: upstairs".to_string())]);
    }

    #[test]
    fn says_which_are_private_and_leaves_out_hotspots() {
        let saved = [(HOME, "home"), (CAFE, "Cafe"), (SPOT, "My hotspot")].map(|(a, b)| (a.to_string(), b.to_string()));
        let block = |id: &str, mode: &str, address: &str| {
            format!("connection.uuid:{id}\n802-11-wireless.mode:{mode}\n802-11-wireless.cloned-mac-address:{address}\n\n")
        };
        let said = block(HOME, "infrastructure", "") + &block(CAFE, "infrastructure", "stable-ssid") + &block(SPOT, "ap", "");
        assert_eq!(
            json!(networks_in(&saved, &said)),
            json!([{ "id": CAFE, "name": "Cafe", "on": true }, { "id": HOME, "name": "home", "on": false }])
        );
    }

    #[test]
    fn switches_one_saved_network_and_nothing_else() {
        assert_eq!(Change::parse(&format!("addresses:{HOME}"), "on"), Some(Change::PrivateAddress(HOME.into(), true)));
        for (key, value) in [("addresses:home", "on"), ("addresses:", "on"), (&format!("addresses:{HOME}"), "yes")] {
            assert_eq!(Change::parse(key, value), None, "{key} {value}");
        }
        let on = arguments(HOME, true).join(" ");
        assert!(on.starts_with(&format!("connection modify uuid {HOME} 802-11-wireless.cloned-mac-address stable-ssid ")));
        let off = arguments(HOME, false);
        assert_eq!(off.len(), 12);
        assert_eq!(off.iter().filter(|w| w.is_empty()).count(), 4);
    }

    #[test]
    fn the_boot_test_switches_it_the_same_way() {
        // The image build sees only apps/, so there is nothing to compare there
        let Ok(script) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../scripts/boot-private.sh")) else { return };
        for (setting, value) in SETTINGS {
            assert!(script.contains(&format!("{setting} {value}")), "{setting}");
        }
    }

    #[test]
    fn the_preview_keeps_what_was_switched() {
        let mut session = Session::new(Some("all"), None);
        let first = session.state()["addresses"][0].clone();
        assert_eq!(first["on"], false);
        session.change(&format!("addresses:{}", first["id"].as_str().unwrap()), "on").unwrap();
        assert_eq!(session.state()["addresses"][0]["on"], true);
    }
}
