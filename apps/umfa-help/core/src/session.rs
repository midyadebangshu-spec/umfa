//! One sitting with Help: look, fix, look again, and put back.

use crate::{finish, internet, line, open, report, sound, space, updates, Check, Finding};
use serde_json::{json, Value};
use std::time::Duration;

/// One of the checks that show a path
pub struct Session<C: Check> {
    /// Looking at a made-up state, so this computer is left alone
    made_up: bool,
    pub state: C::State,
    /// What puts each fix back, newest last
    undo: Vec<C::Fix>,
    /// What the last press did, in a few words
    note: &'static str,
    checked: bool,
}

impl<C: Check> Session<C> {
    pub fn new(made_up: Option<&str>) -> Session<C> {
        let state = made_up.map(|words| words.split(',').find_map(C::sample).unwrap_or_else(C::well));
        Session { made_up: made_up.is_some(), state: state.unwrap_or_default(), undo: Vec::new(), note: "", checked: false }
    }

    fn read(&mut self) {
        if !self.made_up {
            self.state = C::read();
        }
        self.checked = true;
    }

    fn run(&mut self, fix: &C::Fix) -> bool {
        if self.made_up {
            C::pretend(&mut self.state, fix);
            true
        } else {
            C::run(fix)
        }
    }

    pub fn finding(&self) -> Finding<C::Fix> {
        C::diagnose(&self.state)
    }

    /// Looks again, changing nothing
    pub fn check(&mut self) {
        self.note = "";
        self.read();
    }

    /// Does what the finding offers, then checks whether that worked
    pub fn fix(&mut self) {
        // What was offered was true when it was read; read again in case it has changed
        self.read();
        self.note = "";
        let Some((_, fix)) = self.finding().action else { return };
        if C::opens(&fix) {
            self.run(&fix);
            return;
        }
        let back = C::undone(&fix, &self.state);
        let ran = self.run(&fix);
        self.read();
        let after = self.finding();
        let still = !after.fine && after.action.as_ref().is_some_and(|a| a.1 == fix);
        self.note = if !ran || still {
            "That did not work. You can save a report on the Overview page and show it to someone."
        } else {
            self.undo.extend(back);
            if after.fine { "Fixed." } else { "That part is fixed. There is one more thing." }
        };
    }

    pub fn undo(&mut self) {
        if let Some(fix) = self.undo.pop() {
            let ran = self.run(&fix);
            self.read();
            self.note = if ran { "Put back as it was." } else { "It could not be put back." };
        }
    }

    pub fn json(&self) -> Value {
        let mut found = self.finding().json();
        found["checked"] = json!(self.checked);
        found["note"] = json!(self.note);
        found["undo"] = json!(!self.undo.is_empty());
        found
    }
}

impl Session<sound::Checks> {
    pub fn can_test(&self) -> bool {
        self.state.running && self.state.output().is_some()
    }

    pub fn test(&mut self) {
        self.note = match self.made_up {
            true => "",
            false if sound::play_test() => "Did you hear it?",
            false => "The test sound could not be played.",
        };
    }
}

/// The checks, in the order they are looked at: the quick ones first
pub const CHECKS: [&str; 4] = ["sound", "updates", "space", "internet"];

pub struct Help {
    made_up: bool,
    pub sound: Session<sound::Checks>,
    pub internet: Session<internet::Checks>,
    pub updates: Session<updates::Checks>,
    pub space: space::Session,
    /// About the whole app, such as where a report was saved
    said: String,
}

impl Help {
    /// `made_up` names made-up states, "muted,router,full,half"; None looks at this computer
    pub fn new(made_up: Option<&str>) -> Help {
        Help {
            made_up: made_up.is_some(),
            sound: Session::new(made_up),
            internet: Session::new(made_up),
            updates: Session::new(made_up),
            space: space::Session::new(made_up),
            said: String::new(),
        }
    }

    /// "check:sound", "fix:internet", "undo:sound", "test", "free:bin,cache",
    /// "biggest", "show:<file>", "report" or "restore"
    pub fn ask(&mut self, what: &str) {
        self.said.clear();
        let (word, about) = what.split_once(':').unwrap_or((what, ""));
        match (word, about) {
            ("check", "sound") => self.sound.check(),
            ("check", "internet") => self.internet.check(),
            ("check", "updates") => self.updates.check(),
            ("check", "space") => self.space.check(),
            ("check", "") => CHECKS.iter().for_each(|which| self.ask(&format!("check:{which}"))),
            ("fix", "sound") => self.sound.fix(),
            ("fix", "internet") => self.internet.fix(),
            ("fix", "updates") => self.updates.fix(),
            ("undo", "sound") => self.sound.undo(),
            ("undo", "internet") => self.internet.undo(),
            ("test", _) => self.sound.test(),
            ("free", keys) => self.space.free(&keys.split(',').collect::<Vec<_>>()),
            ("biggest", _) => self.space.find_biggest(),
            ("show", path) => self.space.show(path),
            ("report", _) => self.save_report(),
            // Restore is an app of its own
            ("restore", _) if !self.made_up => {
                open(&["umfa-restore"]);
            }
            _ => {}
        }
    }

    fn save_report(&mut self) {
        let state = self.state();
        CHECKS.iter().filter(|which| state[**which]["checked"] != true).for_each(|which| self.ask(&format!("check:{which}")));
        if self.made_up {
            self.said = "Saved in Documents.".into();
            return;
        }
        let said = |program: &str, words: &[&str]| finish(program, &line(words), Duration::from_secs(5)).map(|d| d.1.trim().to_string()).unwrap_or_default();
        let system = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let system = system.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("").trim_matches('"').to_string();
        let system = format!("{system}, kernel {}", said("uname", &["-r"]));
        let text = report::text(&said("date", &["+%Y-%m-%d %H:%M"]), &system, &self.state());
        let folder = space::folder("DOCUMENTS", "Documents");
        let name = format!("Umfa Help report {}.txt", said("date", &["+%Y-%m-%d %H-%M-%S"]));
        self.said = match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(folder.join(&name), text)) {
            Ok(()) => format!("Saved in Documents as \"{name}\"."),
            Err(_) => "The report could not be saved.".into(),
        };
    }

    pub fn state(&self) -> Value {
        let mut sound = self.sound.json();
        sound["test"] = json!(self.sound.can_test());
        let mut updates = self.updates.json();
        // The one button that leads to another page
        if self.updates.finding().action.is_some_and(|a| a.1 == updates::Fix::MakeRoom) {
            updates["goto"] = json!("space");
        }
        json!({ "sound": sound, "internet": self.internet.json(), "updates": updates, "space": self.space.json(), "said": self.said })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said<C: Check>(session: &Session<C>) -> (bool, &'static str) {
        (session.finding().fine, session.note)
    }

    #[test]
    fn fixes_checks_and_puts_back() {
        let mut session = Session::<sound::Checks>::new(Some("muted"));
        session.check();
        assert_eq!(said(&session), (false, ""));
        session.fix();
        assert_eq!(said(&session), (true, "Fixed."));
        assert_eq!(session.json()["undo"], true);
        session.undo();
        assert_eq!(said(&session), (false, "Put back as it was."));
        assert_eq!(session.json()["undo"], false);
    }

    #[test]
    fn does_nothing_when_nothing_is_offered() {
        let mut session = Session::<sound::Checks>::new(Some("nothing"));
        session.fix();
        assert_eq!(said(&session), (false, ""));
        assert_eq!(session.json()["undo"], false);
    }

    #[test]
    fn each_check_takes_its_own_word_from_the_made_up_list() {
        let mut help = Help::new(Some("muted,wifi-off,full,half"));
        help.ask("check");
        let state = help.state();
        assert_eq!(state["sound"]["title"], "Sound is turned off");
        assert_eq!(state["internet"]["action"], "Turn Wi-Fi on");
        assert_eq!(state["updates"]["action"], "Finish the update");
        assert_eq!(state["space"]["title"], "Your disk is nearly full");
        for fix in ["fix:sound", "fix:internet", "fix:updates"] {
            help.ask(fix);
        }
        let state = help.state();
        assert!(["sound", "internet", "updates"].iter().all(|c| state[c]["fine"] == true && state[c]["note"] == "Fixed."));
    }
}
