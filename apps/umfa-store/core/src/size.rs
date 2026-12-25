//! How big apps are. Sizes are bytes; 0 means unknown.

use std::process::Command;

/// "485 MB", counted in thousands as Flatpak does. Empty when unknown
pub fn words(bytes: u64) -> String {
    match bytes {
        0 => String::new(),
        b if b < 1_000_000 => format!("{} KB", b.div_ceil(1000)),
        b if b < 1_000_000_000 => format!("{:.0} MB", b as f64 / 1e6),
        b => format!("{:.1} GB", b as f64 / 1e9),
    }
}

fn plain(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && name.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
}

fn ask(program: &str, arguments: &[&str]) -> String {
    Command::new(program).args(arguments).env("LC_ALL", "C").output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// The files apt would fetch: their bytes, and the packages they are
fn fetches(list: &str) -> (u64, Vec<String>) {
    let mut download = 0;
    let mut names = Vec::new();
    for line in list.lines().filter(|l| l.starts_with('\'')) {
        let mut fields = line.split_whitespace().skip(1);
        let (Some(file), Some(size)) = (fields.next(), fields.next()) else { continue };
        download += size.parse::<u64>().unwrap_or(0);
        names.extend(file.split('_').next().filter(|n| plain(n)).map(String::from));
    }
    (download, names)
}

/// The sum of a field of `apt-cache show`
fn total(shown: &str, field: &str) -> u64 {
    shown.lines().filter_map(|l| l.strip_prefix(field)?.trim().parse::<u64>().ok()).sum()
}

/// What installing a package takes, with everything it needs: the download and
/// the space. apt works this out without a password and without fetching
pub fn of_package(name: &str) -> (u64, u64) {
    if !plain(name) {
        return (0, 0);
    }
    let (mut download, mut names) = fetches(&ask("apt-get", &["install", "--print-uris", "-qq", "-y", "--", name]));
    // Already fetched, or apt cannot work it out: the package alone
    let alone = names.is_empty();
    if alone {
        names = vec![name.to_string()];
    }
    let mut arguments = vec!["show", "--no-all-versions", "--"];
    arguments.extend(names.iter().map(String::as_str));
    let shown = ask("apt-cache", &arguments);
    if alone {
        download = total(&shown, "Size:");
    }
    (download, total(&shown, "Installed-Size:") * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_sizes_as_people_do() {
        assert_eq!(words(0), "");
        assert_eq!(words(1), "1 KB");
        assert_eq!(words(26_293 * 1024), "27 MB");
        assert_eq!(words(1_130_000_000), "1.1 GB");
    }

    #[test]
    fn reads_what_apt_would_fetch() {
        let (bytes, names) = fetches("'http://e/a.deb' liba_1.0_amd64.deb 100 MD5Sum:x\nReading...\n'http://e/b.deb' b_2%3a1_all.deb 50 SHA:y\n");
        assert_eq!((bytes, names), (150, vec!["liba".to_string(), "b".to_string()]));
        assert_eq!(total("Package: a\nInstalled-Size: 4\nSize: 9\n\nInstalled-Size: 6\n", "Installed-Size:"), 10);
    }
}
