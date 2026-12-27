//! What apt did, from its own log, to say what a restore point came before.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// "2026-12-26 10:42:07"
    pub date: String,
    pub installed: Vec<String>,
    pub upgraded: Vec<String>,
    pub removed: Vec<String>,
}

/// Names from a line such as `a:amd64 (1.0, automatic), b:all (2, 3)`
fn names(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut name = String::new();
    for c in line.chars().chain([',']) {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                let short = name.trim().split(':').next().unwrap_or("").to_string();
                if !short.is_empty() {
                    found.push(short);
                }
                name.clear();
            }
            _ if depth == 0 => name.push(c),
            _ => {}
        }
    }
    found
}

pub fn parse(log: &str) -> Vec<Change> {
    let mut changes = Vec::new();
    for block in log.split("\n\n") {
        let mut change = Change { date: String::new(), installed: vec![], upgraded: vec![], removed: vec![] };
        for line in block.lines() {
            let Some((key, value)) = line.split_once(':') else { continue };
            let value = value.trim();
            match key {
                // apt writes two spaces between the day and the time
                "Start-Date" => change.date = value.split_whitespace().collect::<Vec<_>>().join(" "),
                "Install" => change.installed = names(value),
                "Upgrade" => change.upgraded = names(value),
                "Remove" | "Purge" => change.removed.extend(names(value)),
                _ => {}
            }
        }
        if !change.date.is_empty() {
            changes.push(change);
        }
    }
    changes
}

pub fn read() -> Vec<Change> {
    std::fs::read_to_string("/var/log/apt/history.log").map(|log| parse(&log)).unwrap_or_default()
}

/// Seconds, good for comparing two times of the same clock
pub(crate) fn seconds(date: &str) -> Option<i64> {
    let mut parts = date.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse::<i64>());
    let mut next = || parts.next()?.ok();
    let (y, m, d, h, min, s) = (next()?, next()?, next()?, next()?, next()?, next()?);
    let y = if m <= 2 { y - 1 } else { y };
    let day_of_era = (y.rem_euclid(400)) * 365 + y.rem_euclid(400) / 4 - y.rem_euclid(400) / 100
        + (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some((y.div_euclid(400) * 146_097 + day_of_era) * 86_400 + h * 3600 + min * 60 + s)
}

fn some(names: &[String]) -> String {
    let shown: Vec<&str> = names.iter().take(3).map(String::as_str).collect();
    match names.len() - shown.len() {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

/// A title and a line of detail for the snapshot taken just before a change.
/// apt notes its start a moment before or after Snapper takes the picture.
pub fn describe(changes: &[Change], taken: &str) -> (String, String) {
    let found = seconds(taken).and_then(|at| {
        changes
            .iter()
            .filter_map(|c| Some((seconds(&c.date)? - at, c)))
            .filter(|(apart, _)| apart.abs() <= 90)
            .min_by_key(|(apart, _)| apart.abs())
            .map(|(_, c)| c)
    });
    match found {
        Some(c) if !c.upgraded.is_empty() => ("Before an update".into(), some(&c.upgraded)),
        Some(c) if !c.installed.is_empty() => ("Before installing".into(), some(&c.installed)),
        Some(c) if !c.removed.is_empty() => ("Before removing".into(), some(&c.removed)),
        _ => ("Before a change to the system".into(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\nStart-Date: 2026-12-21  10:00:02\nCommandline: apt-get upgrade\n\
Upgrade: firefox:amd64 (1.0, 2.0), vim:amd64 (1, 2), curl:amd64 (1, 2), tar:amd64 (1, 2)\nEnd-Date: 2026-12-21  10:01:00\n\n\
Start-Date: 2026-12-22  08:00:00\nInstall: gimp:amd64 (3.0), libgegl:amd64 (1, automatic)\nEnd-Date: 2026-12-22  08:01:00\n";

    #[test]
    fn a_point_is_named_after_what_followed_it() {
        let changes = parse(LOG);
        assert_eq!(describe(&changes, "2026-12-21 10:00:00"), ("Before an update".into(), "firefox, vim, curl and 1 more".into()));
        assert_eq!(describe(&changes, "2026-12-22 08:00:00"), ("Before installing".into(), "gimp, libgegl".into()));
        assert_eq!(describe(&changes, "2026-12-23 08:00:00").0, "Before a change to the system");
    }

    #[test]
    fn times_are_compared_across_a_month_end() {
        assert_eq!(seconds("2026-03-01 00:00:05").unwrap() - seconds("2026-02-28 23:59:55").unwrap(), 10);
        assert_eq!(seconds("2027-01-01 00:00:00").unwrap() - seconds("2026-12-31 23:59:59").unwrap(), 1);
    }
}
