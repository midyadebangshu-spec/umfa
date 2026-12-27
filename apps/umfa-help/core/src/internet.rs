//! No internet: follow the way from this computer to Wi-Fi or cable, router and
//! internet, stop at the first place that does not work, and fix what can be
//! fixed from here.
//!
//! This is the one check that has to reach outside. It asks NetworkManager to do
//! the connectivity check Ubuntu already does (connectivity-check.ubuntu.com).
//! Only when that fails, it also knocks once on 9.9.9.9 (Quad9) to tell a name
//! that cannot be looked up from a line that is down. Nothing about the person
//! is sent.

use crate::{finish, line, open, run_all, Check};
use serde_json::Value;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc::channel;
use std::time::Duration;
use umfa_quick::ask;
use umfa_settings_core::dns;

type Finding = crate::Finding<Fix>;

const CHECKED_AT: &str = "connectivity-check.ubuntu.com";
const BY_NUMBER: &str = "9.9.9.9:443";

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Device {
    pub name: String,
    pub wifi: bool,
    pub connected: bool,
    /// The connection's name: for Wi-Fi, the network's
    pub connection: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Internet {
    /// Every radio is switched off in software
    pub airplane: bool,
    /// A switch on the computer holds the Wi-Fi off
    pub switch_off: bool,
    pub networking: bool,
    pub wifi_on: bool,
    pub devices: Vec<Device>,
    pub address: bool,
    pub router: Option<String>,
    pub router_answers: bool,
    /// The saved Wi-Fi network used last
    pub saved: Option<String>,
    pub portal: bool,
    pub names: bool,
    pub reached: bool,
    /// "off", or who Private DNS asks
    pub private_dns: String,
}

impl Internet {
    /// The connection in use: cable before Wi-Fi
    fn link(&self) -> Option<&Device> {
        self.devices.iter().filter(|d| d.connected).min_by_key(|d| d.wifi)
    }

    fn has_wifi(&self) -> bool {
        self.devices.iter().any(|d| d.wifi)
    }
}

/// A line of `nmcli -t`, where a colon inside a name is written "\:"
fn fields(text: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => found.last_mut().unwrap().extend(letters.next()),
            ':' => found.push(String::new()),
            _ => found.last_mut().unwrap().push(letter),
        }
    }
    found
}

/// `nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device`
pub fn devices(text: &str) -> Vec<Device> {
    text.lines()
        .map(fields)
        .filter(|f| f.len() >= 4 && matches!(f[1].as_str(), "wifi" | "ethernet" | "gsm"))
        .map(|f| Device {
            name: f[0].clone(),
            wifi: f[1] == "wifi",
            // "connected (externally)" is something else's doing, such as a virtual machine's
            connected: f[2].starts_with("connected") && !f[2].contains("externally"),
            connection: f[3].clone(),
        })
        .collect()
}

/// `rfkill -n --output TYPE,SOFT,HARD`: (all switched off in software, Wi-Fi held off by a switch)
pub fn radios(text: &str) -> (bool, bool) {
    let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split_whitespace().collect()).filter(|r: &Vec<&str>| r.len() == 3).collect();
    (!rows.is_empty() && rows.iter().all(|r| r[1] == "blocked"), rows.iter().any(|r| r[0] == "wlan" && r[2] == "blocked"))
}

/// `nmcli -t -f IP4.ADDRESS,IP4.GATEWAY,IP6.ADDRESS,IP6.GATEWAY device show`: (has an address, the router's)
pub fn addresses(text: &str) -> (bool, Option<String>) {
    let mut address = false;
    let mut router = None;
    for row in text.lines().map(fields) {
        // Only the key's colon separates: the colons of an IPv6 address are written "\:"
        let [key, value] = &row[..] else { continue };
        // 169.254 and fe80 are what a computer gives itself when no router answers
        if key.contains("ADDRESS") && !value.is_empty() && !value.starts_with("169.254.") && !value.starts_with("fe80") {
            address = true;
        }
        if key.ends_with("GATEWAY") && !value.is_empty() && value != "--" && router.is_none() {
            router = Some(value.clone());
        }
    }
    (address, router)
}

/// The saved Wi-Fi network used last, from `nmcli -t -f UUID,TYPE,TIMESTAMP connection show`
pub fn last_used(text: &str) -> Option<String> {
    text.lines()
        .map(fields)
        .filter(|f| f.len() >= 3 && f[1] == "802-11-wireless")
        .filter_map(|f| Some((f[2].parse::<u64>().ok().filter(|t| *t > 0)?, f[0].clone())))
        .max()
        .map(|(_, uuid)| uuid)
}

/// Can a name be turned into an address, within a few seconds
fn look_up(name: &'static str) -> Option<SocketAddr> {
    let (send, answer) = channel();
    std::thread::spawn(move || send.send((name, 80).to_socket_addrs().ok().and_then(|mut a| a.next())));
    answer.recv_timeout(Duration::from_secs(4)).ok().flatten()
}

fn answers(at: SocketAddr) -> bool {
    TcpStream::connect_timeout(&at, Duration::from_secs(3)).is_ok()
}

pub fn read() -> Internet {
    let nmcli = |words: &[&str]| ask("nmcli", words).unwrap_or_default();
    let mut net = Internet { networking: nmcli(&["networking"]).trim() != "disabled", ..Internet::default() };
    net.wifi_on = nmcli(&["-t", "-f", "WIFI", "radio"]).trim() == "enabled";
    (net.airplane, net.switch_off) = radios(&ask("rfkill", &["-n", "--output", "TYPE,SOFT,HARD"]).unwrap_or_default());
    net.devices = devices(&nmcli(&["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device"]));
    net.saved = last_used(&nmcli(&["-t", "-f", "UUID,TYPE,TIMESTAMP", "connection", "show"]));
    net.private_dns = dns::chosen(std::fs::read_to_string(dns::FILE).ok().as_deref());
    if let Some(name) = net.link().map(|d| d.name.clone()) {
        (net.address, net.router) = addresses(&nmcli(&["-t", "-f", "IP4.ADDRESS,IP4.GATEWAY,IP6.ADDRESS,IP6.GATEWAY", "device", "show", &name]));
        let said = finish("nmcli", &line(&["-t", "networking", "connectivity", "check"]), Duration::from_secs(12)).map(|done| done.1).unwrap_or_default();
        match said.trim() {
            "full" => (net.names, net.reached) = (true, true),
            "portal" => net.portal = true,
            _ => {
                let found = look_up(CHECKED_AT);
                net.names = found.is_some();
                // The check's server may be the one that is down, so a second place must fail too
                net.reached = found.is_some_and(answers) || BY_NUMBER.parse().is_ok_and(answers);
                if !net.reached {
                    net.router_answers = net.router.as_deref().is_some_and(|router| finish("ping", &line(&["-c", "1", "-W", "2", router]), Duration::from_secs(4)).is_some_and(|done| done.0));
                }
            }
        }
    }
    net
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    RadiosOn,
    RadiosOff,
    WifiOn,
    WifiOff,
    NetworkingOn,
    NetworkingOff,
    /// Join the saved network with this id
    Join(String),
    /// Connect this device again
    Reconnect(String),
    /// "off", or who to ask
    PrivateDns(String),
    SignIn,
    Networks,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::RadiosOn => vec![line(&["rfkill", "unblock", "all"]), line(&["nmcli", "radio", "all", "on"])],
            Fix::RadiosOff => vec![line(&["nmcli", "radio", "all", "off"])],
            Fix::WifiOn => vec![line(&["nmcli", "radio", "wifi", "on"])],
            Fix::WifiOff => vec![line(&["nmcli", "radio", "wifi", "off"])],
            Fix::NetworkingOn => vec![line(&["nmcli", "networking", "on"])],
            Fix::NetworkingOff => vec![line(&["nmcli", "networking", "off"])],
            Fix::Join(id) => vec![line(&["nmcli", "--wait", "20", "connection", "up", "uuid", id])],
            Fix::Reconnect(device) => vec![line(&["nmcli", "--wait", "20", "device", "connect", device])],
            Fix::PrivateDns(choice) => vec![line(&["pkexec", dns::HELPER, choice])],
            Fix::SignIn => vec![line(&["xdg-open", &format!("http://{CHECKED_AT}/")])],
            Fix::Networks => vec![line(&["umfa-settings", "--page=network"])],
        }
    }
}

const UNPLUG: &[&str] = &["Unplug the router and wait half a minute.", "Plug it in again and wait two minutes.", "Still nothing? Call your internet company."];

/// The way to the internet, broken at place `at` with words `how`
fn way(net: &Internet, broken: Option<(usize, &str)>) -> Vec<Value> {
    let cable = net.link().is_some_and(|d| !d.wifi) || !net.has_wifi();
    let (picture, name) = if cable { ("computer", "Cable") } else { ("wifi", "Wi-Fi") };
    let joined = match net.link() {
        Some(d) if d.wifi => format!("Joined to {}", d.connection),
        _ => "Plugged in".to_string(),
    };
    let stops = [("computer", "This computer", "Fine"), (picture, name, joined.as_str()), ("router", "Router", "Answering"), ("internet", "Internet", "Reached")];
    crate::way(&stops, broken.map(|(at, how)| (at, stops[at].1, how)))
}

pub fn diagnose(net: &Internet) -> Finding {
    // Whatever else is switched off, if the internet answers there is nothing to mend
    if net.link().is_some() && net.reached && net.names && !net.portal {
        let how = if net.link().is_some_and(|d| d.wifi) { "You are online over Wi-Fi." } else { "You are online over a cable." };
        return Finding::fine("The internet is working", how, "A website still not opening is likely that website's own trouble.", way(net, None));
    }
    if net.link().is_none() {
        if net.airplane {
            return Finding::wrong("No internet", "Airplane mode is on.", "It switches off Wi-Fi and Bluetooth.", way(net, Some((1, "Airplane mode")))).with("Turn airplane mode off", Fix::RadiosOn);
        }
        if !net.networking {
            return Finding::wrong("No internet", "Networking is switched off.", "Umfa can switch it on.", way(net, Some((1, "Off")))).with("Switch networking on", Fix::NetworkingOn);
        }
        if !net.has_wifi() {
            return Finding::wrong("No internet", "No cable is connected.", "Umfa cannot fix this from here. Try these:", way(net, Some((1, "Not plugged in"))))
                .steps(&["Plug the network cable into the computer and the router.", "If it is plugged in, try another cable or another socket on the router."]);
        }
        if net.switch_off {
            return Finding::wrong("No internet", "A switch on the computer has turned Wi-Fi off.", "Umfa cannot press it for you.", way(net, Some((1, "Switched off"))))
                .steps(&["Look for a Wi-Fi switch on the side of the computer, or a key with an aerial on it."]);
        }
        if !net.wifi_on {
            return Finding::wrong("No internet", "Wi-Fi is off.", "Umfa can switch it on.", way(net, Some((1, "Off")))).with("Turn Wi-Fi on", Fix::WifiOn);
        }
        let stops = way(net, Some((1, "Not joined")));
        return match &net.saved {
            Some(id) => Finding::wrong("No internet", "Wi-Fi is on, but not joined to a network.", "Umfa can join the one you used last. If you are away from it, choose another from the bar below.", stops)
                .with("Join again", Fix::Join(id.clone())),
            None => Finding::wrong("No internet", "Wi-Fi is on, but not joined to a network.", "Pick your network and type its password.", stops).with("Choose a network", Fix::Networks),
        };
    }
    let device = net.link().map(|d| d.name.clone()).unwrap_or_default();
    if net.portal {
        return Finding::wrong("This network wants you to sign in", "Hotels and cafés often do this.", "A page opens in your browser. Follow it, then check again.", way(net, Some((3, "Wants a sign-in"))))
            .with("Open the sign-in page", Fix::SignIn);
    }
    if !net.address {
        return Finding::wrong("No internet", "The router gave this computer no address.", "Connecting again often helps.", way(net, Some((2, "No address"))))
            .with("Connect again", Fix::Reconnect(device))
            .steps(UNPLUG);
    }
    if net.reached && !net.names {
        let stops = way(net, Some((3, "Names not found")));
        if net.private_dns != "off" {
            return Finding::wrong("Websites cannot be found", "Private DNS is not answering here.", "Some networks block it. You can switch it on again later in Settings. This asks for your password.", stops)
                .with("Turn Private DNS off", Fix::PrivateDns("off".into()));
        }
        return Finding::wrong("Websites cannot be found", "The internet is there, but names are not looked up.", "Connecting again often helps.", stops)
            .with("Connect again", Fix::Reconnect(device))
            .steps(UNPLUG);
    }
    if !net.router_answers {
        return Finding::wrong("No internet", "The router is not answering.", "Connecting again often helps. If not, restart the router.", way(net, Some((2, "Not answering"))))
            .with("Connect again", Fix::Reconnect(device))
            .steps(UNPLUG);
    }
    Finding::wrong("No internet", "Your router is not getting the internet. This computer is fine.", "Umfa cannot fix this from here. Try these:", way(net, Some((3, "Not reached")))).steps(UNPLUG)
}

/// Made-up states, so the screens can be seen without touching this computer's network
pub fn sample(which: &str) -> Option<Internet> {
    let wifi = |connected| Device { name: "wlan0".into(), wifi: true, connected, connection: if connected { "Home".into() } else { String::new() } };
    let fine = Internet {
        networking: true, wifi_on: true, devices: vec![wifi(true)], address: true, router: Some("192.168.1.1".into()), router_answers: true,
        saved: Some("made-up".into()), names: true, reached: true, private_dns: "off".into(), ..Internet::default()
    };
    let off = Internet { devices: vec![wifi(false)], address: false, router: None, router_answers: false, names: false, reached: false, ..fine.clone() };
    Some(match which {
        "online" => fine,
        "airplane" => Internet { airplane: true, wifi_on: false, ..off },
        "wifi-off" => Internet { wifi_on: false, ..off },
        "unjoined" => off,
        "cable" => Internet { devices: vec![Device { name: "eth0".into(), ..Device::default() }], ..off },
        "address" => Internet { address: false, names: false, reached: false, ..fine },
        "router" => Internet { router_answers: false, names: false, reached: false, ..fine },
        "isp" => Internet { names: false, reached: false, ..fine },
        "dns" => Internet { names: false, private_dns: "quad9".into(), ..fine },
        "portal" => Internet { portal: true, reached: false, ..fine },
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Internet;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Internet> {
        sample(which)
    }

    fn well() -> Internet {
        sample("online").unwrap_or_default()
    }

    fn read() -> Internet {
        read()
    }

    fn diagnose(net: &Internet) -> Finding {
        diagnose(net)
    }

    fn run(fix: &Fix) -> bool {
        if Self::opens(fix) {
            return fix.commands().iter().all(|words| open(&words.iter().map(String::as_str).collect::<Vec<_>>()));
        }
        // Long enough for a password to be typed
        let done = run_all(&fix.commands(), Duration::from_secs(if matches!(fix, Fix::PrivateDns(_)) { 180 } else { 30 }));
        // A network takes a while to come up
        std::thread::sleep(Duration::from_secs(4));
        done
    }

    fn undone(fix: &Fix, before: &Internet) -> Option<Fix> {
        match fix {
            Fix::RadiosOn => Some(Fix::RadiosOff),
            Fix::WifiOn => Some(Fix::WifiOff),
            Fix::NetworkingOn => Some(Fix::NetworkingOff),
            Fix::PrivateDns(_) => Some(Fix::PrivateDns(before.private_dns.clone())),
            _ => None,
        }
    }

    fn opens(fix: &Fix) -> bool {
        matches!(fix, Fix::SignIn | Fix::Networks)
    }

    fn pretend(net: &mut Internet, fix: &Fix) {
        match fix {
            Fix::RadiosOff => *net = Self::sample("airplane").unwrap_or_default(),
            Fix::WifiOff => *net = Self::sample("wifi-off").unwrap_or_default(),
            Fix::NetworkingOff => *net = Internet { networking: false, ..Self::sample("unjoined").unwrap_or_default() },
            Fix::PrivateDns(choice) if choice != "off" => *net = Self::sample("dns").unwrap_or_default(),
            Fix::SignIn | Fix::Networks => {}
            _ => *net = Self::well(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nmcli_and_rfkill() {
        let found = devices("wlan0:wifi:connected:Flat 4\\: upstairs\neth0:ethernet:unavailable:\nlo:loopback:connected (externally):lo\nvirbr0:bridge:connected (externally):virbr0\n");
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].connected, found[0].connection.as_str()), (true, "Flat 4: upstairs"));
        assert!(!found[1].connected && !found[1].wifi);
        assert_eq!(radios("wlan blocked unblocked\nbluetooth blocked unblocked\n"), (true, false));
        assert_eq!(radios("wlan unblocked blocked\nbluetooth unblocked unblocked\n"), (false, true));
        assert_eq!(radios(""), (false, false));
    }

    #[test]
    fn knows_a_real_address_from_one_the_computer_gave_itself() {
        assert_eq!(addresses("IP4.ADDRESS[1]:192.168.1.5/24\nIP4.GATEWAY:192.168.1.1\nIP6.ADDRESS[1]:fe80\\:\\:1/64\nIP6.GATEWAY:\n"), (true, Some("192.168.1.1".into())));
        assert_eq!(addresses("IP4.ADDRESS[1]:169.254.3.4/16\nIP4.GATEWAY:\nIP6.ADDRESS[1]:fe80\\:\\:1/64\n"), (false, None));
    }

    #[test]
    fn joins_the_network_used_last() {
        let saved = "a:802-11-wireless:100\nb:802-11-wireless:300\nc:802-3-ethernet:900\nd:802-11-wireless:0\n";
        assert_eq!(last_used(saved).as_deref(), Some("b"));
        assert_eq!(last_used("d:802-11-wireless:0\n"), None);
    }

    #[test]
    fn stops_at_the_first_thing_in_the_way() {
        let action = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(action("airplane"), Some(Fix::RadiosOn));
        assert_eq!(action("wifi-off"), Some(Fix::WifiOn));
        assert_eq!(action("unjoined"), Some(Fix::Join("made-up".into())));
        assert_eq!(action("address"), Some(Fix::Reconnect("wlan0".into())));
        assert_eq!(action("router"), Some(Fix::Reconnect("wlan0".into())));
        assert_eq!(action("dns"), Some(Fix::PrivateDns("off".into())));
        assert_eq!(action("portal"), Some(Fix::SignIn));
        // Nothing to press: it is the line or the cable
        assert_eq!(action("isp"), None);
        assert_eq!(action("cable"), None);
        assert!(diagnose(&sample("online").unwrap()).fine);
        assert!(!diagnose(&sample("isp").unwrap()).steps.is_empty());
    }

    #[test]
    fn a_cable_that_works_makes_airplane_mode_no_problem() {
        let cable = Device { name: "eth0".into(), connected: true, ..Device::default() };
        let net = Internet { airplane: true, wifi_on: false, devices: vec![cable], ..sample("online").unwrap() };
        assert!(diagnose(&net).fine);
    }

    #[test]
    fn puts_private_dns_back_as_it_was() {
        let before = sample("dns").unwrap();
        assert_eq!(Checks::undone(&Fix::PrivateDns("off".into()), &before), Some(Fix::PrivateDns("quad9".into())));
        assert_eq!(Fix::PrivateDns("off".into()).commands()[0], line(&["pkexec", "/usr/bin/umfa-settings-dns", "off"]));
    }
}
