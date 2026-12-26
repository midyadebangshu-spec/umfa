//! Private DNS: website lookups encrypted, to a provider the person picks. Off
//! until then. One choice for the whole computer.
//!
//! It is one file for systemd-resolved, so changing it takes an administrator:
//! `umfa-settings-dns`, run with pkexec, is the only thing here that does.

use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

pub const HELPER: &str = "/usr/bin/umfa-settings-dns";
pub const FILE: &str = "/etc/systemd/resolved.conf.d/umfa-private-dns.conf";
/// A provider's name on its certificate, and its addresses, as it publishes them
const PROVIDERS: [(&str, &str, [&str; 4]); 3] = [
    ("quad9", "dns.quad9.net", ["9.9.9.9", "149.112.112.112", "2620:fe::fe", "2620:fe::9"]),
    ("cloudflare", "cloudflare-dns.com", ["1.1.1.1", "1.0.0.1", "2606:4700:4700::1111", "2606:4700:4700::1001"]),
    // Its default server, which also blocks ads and trackers
    ("adguard", "dns.adguard-dns.com", ["94.140.14.14", "94.140.15.15", "2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"]),
];

/// NextDNS is asked for by the person's own ID, "nextdns:abc123", which goes
/// into the server's name so it applies what they set up on its website
const NEXTDNS: [&str; 4] = ["45.90.28.0", "2a07:a8c0::", "45.90.30.0", "2a07:a8c1::"];
const NEXTDNS_NAME: &str = ".dns.nextdns.io";

/// The ID ends up in a file written as administrator: letters and digits only
fn is_nextdns_id(text: &str) -> bool {
    (4..=16).contains(&text.len()) && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// The name a choice's servers go by, and their addresses
fn servers(choice: &str) -> Option<(String, [&'static str; 4])> {
    if let Some(id) = choice.strip_prefix("nextdns:") {
        return is_nextdns_id(id).then(|| (format!("{id}{NEXTDNS_NAME}"), NEXTDNS));
    }
    PROVIDERS.iter().find(|(known, ..)| *known == choice).map(|(_, name, addresses)| (name.to_string(), *addresses))
}

/// "off", a provider, or "nextdns:" and an ID
pub fn known(choice: &str) -> bool {
    choice == "off" || servers(choice).is_some()
}

/// The file that turns a provider on. None for "off", which is no file at all
pub fn file_for(choice: &str) -> Option<String> {
    let (name, addresses) = servers(choice)?;
    let servers = addresses.map(|address| format!("{address}#{name}")).join(" ");
    // Strict: never quietly unencrypted. "~." sends every lookup here rather than to the network's own server
    Some(format!("# Written by Umfa Settings (Private DNS). Choosing Off there removes this file.\n[Resolve]\nDNS={servers}\nDNSOverTLS=yes\nDomains=~.\n"))
}

/// Which choice the file, if there is one, stands for
pub fn chosen(file: Option<&str>) -> String {
    // Each server is written "address#name"
    for name in file.unwrap_or_default().split('#').skip(1).filter_map(|rest| rest.split_whitespace().next()) {
        if let Some((choice, ..)) = PROVIDERS.iter().find(|(_, known, _)| *known == name) {
            return choice.to_string();
        }
        if let Some(id) = name.strip_suffix(NEXTDNS_NAME).filter(|id| is_nextdns_id(id)) {
            return format!("nextdns:{id}");
        }
    }
    "off".into()
}

/// Null where the helper is not installed, as there is nothing to switch it with
pub fn state() -> Value {
    if !Path::new(HELPER).exists() {
        return Value::Null;
    }
    json!(chosen(fs::read_to_string(FILE).ok().as_deref()))
}

/// What Settings does: asks the helper, which asks for the password
pub fn ask_for(choice: &str) -> Result<(), String> {
    // No time limit: a person is typing
    let done = Command::new("pkexec").args([HELPER, choice]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    match done {
        Ok(status) if status.success() => Ok(()),
        _ => Err("Private DNS was not changed.".into()),
    }
}

fn write(file: &Path, choice: &str) -> Result<(), String> {
    if !known(choice) {
        return Err("Use one of: off, quad9, cloudflare, adguard, nextdns:<ID>".into());
    }
    let failed = |e: std::io::Error| format!("{}: {e}", file.display());
    let Some(text) = file_for(choice) else {
        return match fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(e)),
            _ => Ok(()),
        };
    };
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    // Written beside and moved over, so it is never half there. Only "*.conf" is read
    let new = file.with_extension("new");
    fs::write(&new, text).map_err(failed)?;
    // The service and Settings both have to read it
    fs::set_permissions(&new, fs::Permissions::from_mode(0o644)).map_err(failed)?;
    fs::rename(&new, file).map_err(failed)
}

/// The helper's whole job
pub fn switch(choice: &str) -> Result<(), String> {
    write(Path::new(FILE), choice)?;
    match Command::new("/usr/bin/systemctl").args(["restart", "systemd-resolved"]).status() {
        Ok(status) if status.success() => Ok(()),
        _ => Err("The DNS service did not restart.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calls, Change, Session};

    #[test]
    fn writes_a_strict_file_for_each_provider() {
        for (choice, ..) in PROVIDERS {
            let file = file_for(choice).unwrap();
            assert!(file.contains("\nDNSOverTLS=yes\n") && file.contains("\nDomains=~.\n"));
            assert_eq!(chosen(Some(&file)), choice);
        }
        assert_eq!(file_for("off"), None);
        assert_eq!(chosen(None), "off");
        assert_eq!(chosen(Some("[Resolve]\nDNS=192.168.1.1\n")), "off");
    }

    #[test]
    fn nextdns_takes_an_id_and_nothing_that_could_add_a_line() {
        let file = file_for("nextdns:abc123").unwrap();
        assert!(file.contains("45.90.28.0#abc123.dns.nextdns.io ") && file.contains("2a07:a8c1::#abc123.dns.nextdns.io\n"));
        assert_eq!(chosen(Some(&file)), "nextdns:abc123");
        for bad in ["nextdns", "nextdns:", "nextdns:ab", "nextdns:ABC123", "nextdns:abc 123", "nextdns:abc123\nDNSOverTLS=no", "nextdns:../etc", "nextdns:a.b.c.d"] {
            assert!(!known(bad) && file_for(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn puts_the_file_there_and_takes_it_away() {
        let folder = std::env::temp_dir().join(format!("umfa-dns-test-{}", std::process::id()));
        let file = folder.join("resolved.conf.d/private.conf");
        write(&file, "quad9").unwrap();
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o644);
        assert!(write(&file, "8.8.8.8").is_err());
        assert_eq!(chosen(Some(&fs::read_to_string(&file).unwrap())), "quad9");
        write(&file, "off").unwrap();
        assert!(!file.exists());
        write(&file, "off").unwrap();
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn takes_only_its_own_choices() {
        assert_eq!(Change::parse("dns", "quad9"), Some(Change::PrivateDns("quad9".into())));
        assert_eq!(Change::parse("dns", "9.9.9.9"), None);
        assert_eq!(calls(&Change::PrivateDns("off".into())), [("pkexec", vec![HELPER.to_string(), "off".to_string()])]);
        let mut session = Session::new(Some("all"), None);
        assert_eq!(session.state()["dns"], "off");
        session.change("dns", "cloudflare").unwrap();
        assert_eq!(session.state()["dns"], "cloudflare");
    }

    #[test]
    fn the_boot_test_writes_the_same_file() {
        // The image build sees only apps/, so there is nothing to compare there
        let Ok(script) = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../scripts/boot-private.sh")) else { return };
        for line in file_for("quad9").unwrap().lines().skip(2) {
            let value = line.split_once('=').unwrap().1;
            assert!(script.contains(value), "{line}");
        }
    }
}
