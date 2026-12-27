//! The printer: is printing running, is one set up, and what stops it. Printer
//! names are shown on the screen only; they stay out of titles and stop names,
//! which go into the report.

use crate::space::HELPER;
use crate::{line, run_all, settings, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

const TEST_PAGES: [&str; 2] = ["/usr/share/cups/data/default-testpage.pdf", "/usr/share/cups/data/testprint"];

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Printer {
    pub name: String,
    pub paused: bool,
    pub refusing: bool,
    /// What CUPS says about it, in its own words
    pub message: String,
    /// CUPS's short reasons, such as "media-empty-error"
    pub reasons: String,
    pub default: bool,
    /// Pages waiting for it
    pub waiting: usize,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Printing {
    pub running: bool,
    pub printers: Vec<Printer>,
}

/// What `lpstat -l -p`, `-a`, `-d` and `-o` say, put together
pub fn parse(printers: &str, accepting: &str, default: &str, jobs: &str) -> Vec<Printer> {
    let mut found: Vec<Printer> = Vec::new();
    let mut said = false;
    for row in printers.lines() {
        if let Some(rest) = row.strip_prefix("printer ") {
            let Some(name) = rest.split_whitespace().next() else { continue };
            found.push(Printer { name: name.to_string(), paused: rest[name.len()..].trim_start().starts_with("disabled"), ..Printer::default() });
            said = false;
        } else if let (Some(printer), Some(detail)) = (found.last_mut(), row.strip_prefix('\t')) {
            // Its own words, if it has any, come right after its name, before the list of settings
            if let Some(reasons) = detail.strip_prefix("Alerts:") {
                printer.reasons = reasons.trim().to_string();
            } else if !said && !detail.starts_with("Form mounted:") {
                printer.message = detail.trim().to_string();
            }
            said = true;
        }
    }
    let default = default.rsplit(':').next().unwrap_or("").trim();
    for printer in &mut found {
        printer.default = printer.name == default;
        printer.refusing = accepting.lines().any(|row| row.strip_prefix(&printer.name).is_some_and(|rest| rest.starts_with(" not accepting")));
        // A job's row starts with the printer's name and its number
        printer.waiting = jobs.lines().filter(|row| row.split_whitespace().next().and_then(|job| job.rsplit_once('-')).is_some_and(|(to, _)| to == printer.name)).count();
    }
    // A name that could be taken for an option is never passed to a program
    found.retain(|p| !p.name.starts_with('-'));
    found
}

pub fn read() -> Printing {
    // Not asked anything else first: asking would start the service and hide that it had stopped
    let running = ask("lpstat", &["-r"]).is_some_and(|said| said.contains("is running"));
    if !running {
        return Printing::default();
    }
    let said = |words: &[&str]| ask("lpstat", words).unwrap_or_default();
    Printing { running, printers: parse(&said(&["-l", "-p"]), &said(&["-a"]), &said(&["-d"]), &said(&["-o"])) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Start,
    Resume(String),
    Pause(String),
    Accept(String),
    Refuse(String),
    Cancel(String),
    /// KDE's printer page, to add or change one
    Setup,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Start => vec![line(&["pkexec", HELPER, "start-printing"])],
            Fix::Resume(name) => vec![line(&["cupsenable", name])],
            Fix::Pause(name) => vec![line(&["cupsdisable", name])],
            Fix::Accept(name) => vec![line(&["cupsaccept", name])],
            Fix::Refuse(name) => vec![line(&["cupsreject", name])],
            Fix::Cancel(name) => vec![line(&["cancel", "-a", name])],
            Fix::Setup => Vec::new(),
        }
    }
}

const QUEUE: usize = 1;
const PRINTER: usize = 2;

fn way(at: Option<(usize, &str, &str)>) -> Vec<Value> {
    crate::way(&[("computer", "This computer", "Fine"), ("update", "Printing", "Running"), ("printer", "Printer", "Ready"), ("done", "Paper", "Should come out")], at)
}

/// What a printer itself reports: title, stop words, what to do
fn complaint(printer: &Printer) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    let says = format!("{} {}", printer.reasons, printer.message).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| says.contains(w));
    Some(if has(&["media-empty", "out of paper"]) {
        ("The printer is out of paper", "No paper", &["Put paper in the tray.", "Press the printer's OK or resume button if it has one."])
    } else if has(&["media-jam", "paper jam"]) {
        ("Paper is stuck in the printer", "Paper stuck", &["Switch the printer off.", "Open its covers and pull the stuck paper out gently.", "Switch it on again."])
    } else if has(&["toner-empty", "marker-supply-empty", "out of ink", "out of toner"]) {
        ("The printer is out of ink or toner", "No ink", &["Fit a new cartridge.", "Check again."])
    } else if has(&["cover-open", "door-open"]) {
        ("A cover on the printer is open", "Cover open", &["Close every cover and tray.", "Check again."])
    } else if has(&["offline", "not responding", "unable to locate", "unplugged", "turned off", "not connected", "unreachable"]) {
        ("The printer cannot be reached", "Not answering", &["Check that the printer is switched on.", "By cable? Unplug it and plug it in again.", "By Wi-Fi? Check it is on the same network as this computer."])
    } else if has(&["filter", "driver"]) {
        ("The printer's driver is not working", "Driver problem", &["Open the printer settings and remove this printer.", "Add it again, and pick the suggested driver."])
    } else {
        return None;
    })
}

/// The printer to talk about: the usual one, unless another is the one in trouble
fn chosen(printers: &[Printer]) -> Option<&Printer> {
    let troubled = |p: &&Printer| p.paused || p.refusing || p.waiting > 0 || complaint(p).is_some();
    let usual = printers.iter().find(|p| p.default).or_else(|| printers.first())?;
    Some(if troubled(&usual) { usual } else { printers.iter().find(troubled).unwrap_or(usual) })
}

pub fn diagnose(now: &Printing) -> Finding {
    if !now.running {
        return Finding::wrong("Printing has stopped", "The part of the system that prints is not working.", "Starting it asks for your password.", way(Some((QUEUE, "Printing", "Stopped"))))
            .with("Start printing", Fix::Start);
    }
    let Some(printer) = chosen(&now.printers) else {
        return Finding::absent("No printer is set up", "There is nothing to check yet.", "Switch the printer on, connect it by cable or to the same Wi-Fi, then add it.").with("Add a printer", Fix::Setup);
    };
    let name = &printer.name;
    // Trouble the printer itself reports comes first: resuming would not help
    if let Some((title, how, steps)) = complaint(printer) {
        let found = Finding::wrong(title, &format!("{name} reports this."), "", way(Some((PRINTER, "Printer", how)))).steps(steps);
        return match (printer.paused, printer.waiting) {
            // CUPS pauses a printer that failed; once it is put right it has to be resumed
            (true, _) => found.with("Resume printing", Fix::Resume(name.clone())),
            (false, 0) => found.with("Printer settings", Fix::Setup),
            _ => found.with("Cancel the waiting pages", Fix::Cancel(name.clone())),
        };
    }
    if printer.paused {
        let why = if printer.message.is_empty() { "Nothing will print until it is resumed." } else { &printer.message };
        return Finding::wrong("The printer is paused", &format!("{name} is paused."), why, way(Some((PRINTER, "Printer", "Paused")))).with("Resume printing", Fix::Resume(name.clone()));
    }
    if printer.refusing {
        return Finding::wrong("The printer is not taking new pages", &format!("{name} has been told to refuse them."), "Umfa can let it take them again.", way(Some((QUEUE, "Printing", "Refusing"))))
            .with("Take pages again", Fix::Accept(name.clone()));
    }
    if printer.waiting > 0 {
        let pages = if printer.waiting == 1 { "1 document is".to_string() } else { format!("{} documents are", printer.waiting) };
        return Finding::wrong("Documents are waiting to print", &format!("{pages} waiting for {name}."), "Printing right now? Wait a moment. Nothing coming out? Cancel them and print again.",
                              way(Some((PRINTER, "Printer", "Waiting")))).with("Cancel the waiting pages", Fix::Cancel(name.clone())).maybe();
    }
    Finding::fine("The printer looks ready", &format!("{name} is ready."), "Print a test page to be sure.", way(None)).with("Printer settings", Fix::Setup)
}

pub fn sample(which: &str) -> Option<Printing> {
    let ready = Printer { name: "Office".into(), default: true, ..Printer::default() };
    let with = |printer: Printer| Printing { running: true, printers: vec![printer] };
    Some(match which {
        "cups-stopped" => Printing::default(),
        "no-printer" => Printing { running: true, printers: Vec::new() },
        "paused" => with(Printer { paused: true, waiting: 1, ..ready }),
        "offline" => with(Printer { message: "Unplugged or turned off".into(), waiting: 2, ..ready }),
        "no-paper" => with(Printer { reasons: "media-empty-error".into(), waiting: 1, ..ready }),
        "waiting" => with(Printer { waiting: 3, ..ready }),
        "printer-ok" => with(ready),
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Printing;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Printing> {
        sample(which)
    }

    fn well() -> Printing {
        sample("printer-ok").unwrap_or_default()
    }

    fn read() -> Printing {
        read()
    }

    fn diagnose(now: &Printing) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        if *fix == Fix::Setup {
            return settings("kcm_printer_manager");
        }
        let done = run_all(&fix.commands(), Duration::from_secs(120));
        std::thread::sleep(Duration::from_millis(1500));
        done
    }

    fn undone(fix: &Fix, _: &Printing) -> Option<Fix> {
        match fix {
            Fix::Resume(name) => Some(Fix::Pause(name.clone())),
            Fix::Accept(name) => Some(Fix::Refuse(name.clone())),
            _ => None,
        }
    }

    fn pretend(now: &mut Printing, fix: &Fix) {
        if *fix == Fix::Start {
            *now = Self::well();
        }
        for printer in &mut now.printers {
            match fix {
                Fix::Resume(_) => {
                    *printer = Printer { paused: false, waiting: 0, message: String::new(), reasons: String::new(), ..printer.clone() };
                }
                Fix::Pause(_) => printer.paused = true,
                Fix::Accept(_) => printer.refusing = false,
                Fix::Refuse(_) => printer.refusing = true,
                Fix::Cancel(_) => printer.waiting = 0,
                _ => {}
            }
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::Setup
    }

    fn trial(now: &Printing) -> Option<(&'static str, &'static str)> {
        let finding = diagnose(now);
        (finding.fine && !finding.absent).then_some(("Print a test page", "Sending a page…"))
    }

    fn try_out(now: &mut Printing) -> &'static str {
        let Some(printer) = chosen(&now.printers) else { return "" };
        let sent = TEST_PAGES.iter().find(|page| std::path::Path::new(page).exists()).is_some_and(|page| run_all(&[line(&["lp", "-d", &printer.name, page])], Duration::from_secs(30)));
        if sent { "A test page was sent. Did it come out?" } else { "The test page could not be sent." }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_lpstat_says() {
        let printers = "printer Office disabled since Wed 29 Jan 2025 10:33:37 -\n\tUnplugged or turned off\n\tForm mounted:\n\tContent types: any\n\tAlerts: offline-report\nprinter Den is idle.  enabled since Wed\n\tAlerts: none\n";
        let driverless = parse("printer X disabled since Wed -\n\tFile \"/usr/lib/cups/filter/x\" not available: No such file or directory\n\tForm mounted:\n\tAlerts: paused cups-missing-filter-warning\n", "", "", "");
        assert!(driverless[0].message.starts_with("File ") && complaint(&driverless[0]).is_some_and(|c| c.1 == "Driver problem"));
        let found = parse(printers, "Office accepting requests since Wed\nDen not accepting requests since Wed -\n", "system default destination: Den\n", "Office-12  someone  1024  Wed\n");
        assert_eq!(found[0], Printer { name: "Office".into(), paused: true, message: "Unplugged or turned off".into(), reasons: "offline-report".into(), waiting: 1, ..Printer::default() });
        assert!(found[1].default && found[1].refusing && !found[1].paused);
        // The usual printer refuses pages, so it is the one talked about
        assert_eq!(chosen(&found).map(|p| p.name.as_str()), Some("Den"));
    }

    #[test]
    fn keeps_the_printers_name_out_of_the_report() {
        for which in ["paused", "offline", "no-paper", "waiting", "printer-ok"] {
            let found = diagnose(&sample(which).unwrap());
            assert!(!found.title.contains("Office") && !format!("{:?}{:?}", found.stops.iter().map(|s| &s[1]).collect::<Vec<_>>(), found.steps).contains("Office"), "{which}");
        }
        assert!(diagnose(&sample("no-printer").unwrap()).absent);
        assert_eq!(diagnose(&sample("cups-stopped").unwrap()).action.map(|a| a.1), Some(Fix::Start));
    }
}
