//! Printing: the file itself is handed to CUPS, which draws it for the printer.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

fn lpstat(argument: &str) -> String {
    Command::new("lpstat").arg(argument).env("LC_ALL", "C").output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// The printers, and which of them is the usual one
pub fn printers() -> (Vec<String>, Option<String>) {
    let all = lpstat("-e").lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    let usual = lpstat("-d").strip_prefix("system default destination:").map(|n| n.trim().to_string());
    (all, usual)
}

/// Is `pages` a list such as "1-3,5" within a file of `count` pages
pub fn page_list(pages: &str, count: usize) -> bool {
    let number = |text: &str| text.trim().parse::<usize>().ok().filter(|n| (1..=count).contains(n));
    pages.split(',').all(|part| match part.split_once('-') {
        Some((from, to)) => matches!((number(from), number(to)), (Some(a), Some(b)) if a <= b),
        None => number(part).is_some(),
    })
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Job {
    pub printer: String,
    pub copies: u32,
    /// "1-3,5"; empty means all
    pub pages: String,
    pub both_sides: bool,
}

/// What `lp` is told
pub fn arguments(job: &Job, title: &str, file: &Path, count: usize) -> Result<Vec<OsString>, String> {
    if job.printer.is_empty() {
        return Err("Choose a printer.".into());
    }
    let pages: String = job.pages.chars().filter(|c| !c.is_whitespace()).collect();
    if !pages.is_empty() && !page_list(&pages, count) {
        return Err(format!("Write the pages like 1-3,5. This file has {count}."));
    }
    let mut said: Vec<OsString> = ["-d", &job.printer, "-n", &job.copies.clamp(1, 99).to_string(), "-t", title, "-o", "print-scaling=fit", "-o"].map(Into::into).into();
    said.push(if job.both_sides { "sides=two-sided-long-edge" } else { "sides=one-sided" }.into());
    if !pages.is_empty() {
        said.extend(["-o".into(), format!("page-ranges={pages}").into()]);
    }
    // After "--", a file name is never read as a choice
    said.extend(["--".into(), file.into()]);
    Ok(said)
}

pub fn send(arguments: &[OsString]) -> Result<(), String> {
    let out = Command::new("lp").args(arguments).env("LC_ALL", "C").output().map_err(|_| "Printing is not set up on this computer.".to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(format!("It could not be printed. {}", why.trim().trim_start_matches("lp: ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_page_lists() {
        for good in ["1", "1-3", "1-3,5", "5,1"] {
            assert!(page_list(good, 5), "{good}");
        }
        for bad in ["", "0", "6", "3-1", "1-", "a", "1,,2", "-2", "1-2-3"] {
            assert!(!page_list(bad, 5), "{bad}");
        }
    }

    #[test]
    fn tells_lp_what_was_chosen() {
        let job = Job { printer: "Office".into(), copies: 2, pages: "1 - 3".into(), both_sides: true };
        let said = arguments(&job, "A letter", Path::new("/tmp/-n.pdf"), 4).unwrap();
        let said: Vec<&str> = said.iter().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(said, ["-d", "Office", "-n", "2", "-t", "A letter", "-o", "print-scaling=fit", "-o", "sides=two-sided-long-edge", "-o", "page-ranges=1-3", "--", "/tmp/-n.pdf"]);
        assert!(arguments(&Job { pages: "9".into(), ..job.clone() }, "t", Path::new("a"), 4).is_err());
        assert!(arguments(&Job { printer: String::new(), ..job }, "t", Path::new("a"), 4).is_err());
    }
}
