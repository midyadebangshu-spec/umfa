//! One sitting with Help: look, fix, look again, and put back.

use crate::{apps, bluetooth, camera, drivers, drives, finish, health, internet, line, media, microphone, open, printer, report, screen, slow, sound, space, startup, updates, Check, Finding};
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
            self.state = C::refresh(&self.state);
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

    /// Takes in what the person picked, and looks at that
    pub fn pick(&mut self, what: &str) {
        self.note = "";
        // A switch leaves the earlier fixes as they are; picking another app or file does not
        if C::LIST.is_empty() {
            self.undo.clear();
        }
        C::pick(&mut self.state, what, !self.made_up);
        self.read();
    }

    /// Does what the finding offers, then checks whether that worked
    pub fn fix(&mut self) {
        // What was offered was true when it was read; read again in case it has changed
        self.read();
        self.note = "";
        if let Some((_, fix)) = self.finding().action {
            self.apply(fix, false);
        }
    }

    /// Does one of the other things offered
    pub fn more(&mut self, at: usize) {
        self.read();
        self.note = "";
        if let Some((_, fix)) = C::more(&self.state).into_iter().nth(at) {
            self.apply(fix, true);
        }
    }

    /// `aside`: not the answer to the finding, so there is nothing to see solved
    fn apply(&mut self, fix: C::Fix, aside: bool) {
        if C::opens(&fix) {
            self.run(&fix);
            return;
        }
        let back = C::undone(&fix, &self.state);
        let ran = self.run(&fix);
        if ran {
            C::ran(&mut self.state, &fix);
        }
        self.read();
        let after = self.finding();
        let still = !after.fine && after.action.as_ref().is_some_and(|a| a.1 == fix);
        self.note = if !ran || (still && !aside) {
            "That did not work. You can save a report on the Overview page and show it to someone."
        } else {
            self.undo.extend(back);
            match (aside, after.fine) {
                (true, _) => C::done(&fix).unwrap_or("Done. See whether it works now."),
                (false, true) => "Fixed.",
                (false, false) => "That part is fixed. There is one more thing.",
            }
        };
    }

    pub fn undo(&mut self) {
        if let Some(fix) = self.undo.pop() {
            let ran = self.run(&fix);
            self.read();
            self.note = if ran { "Put back as it was." } else { "It could not be put back." };
        }
    }

    /// Tries it, for the person to see or hear
    pub fn try_out(&mut self) {
        self.note = if self.made_up { "" } else { C::try_out(&mut self.state) };
    }

    pub fn json(&self) -> Value {
        let finding = self.finding();
        let mut found = finding.json();
        found["checked"] = json!(self.checked);
        found["note"] = json!(self.note);
        found["undo"] = json!(!self.undo.is_empty());
        if let Some(page) = finding.action.as_ref().and_then(|a| C::goto(&a.1)) {
            found["goto"] = json!(page);
        }
        let items = C::items(&self.state);
        if !items.is_empty() {
            found["items"] = json!(items);
            found["list"] = json!(C::LIST);
        }
        let more: Vec<String> = C::more(&self.state).into_iter().map(|m| m.0).collect();
        if !more.is_empty() {
            found["more"] = json!(more);
        }
        if C::browses() {
            found["browse"] = json!(true);
        }
        if let Some((label, saying)) = C::trial(&self.state) {
            found["test"] = json!(label);
            found["testing"] = json!(saying);
        }
        found
    }
}

/// A `Session` of any check
trait Part {
    fn check(&mut self);
    fn fix(&mut self);
    fn undo(&mut self);
    fn try_out(&mut self);
    fn pick(&mut self, what: &str);
    fn more(&mut self, at: usize);
    fn json(&self) -> Value;
}

impl<C: Check> Part for Session<C> {
    fn check(&mut self) {
        Session::check(self)
    }
    fn fix(&mut self) {
        Session::fix(self)
    }
    fn undo(&mut self) {
        Session::undo(self)
    }
    fn try_out(&mut self) {
        Session::try_out(self)
    }
    fn pick(&mut self, what: &str) {
        Session::pick(self, what)
    }
    fn more(&mut self, at: usize) {
        Session::more(self, at)
    }
    fn json(&self) -> Value {
        Session::json(self)
    }
}

/// The checks, in the order they are looked at: the quick ones first
pub const CHECKS: [&str; 16] = ["sound", "microphone", "camera", "bluetooth", "screen", "drives", "apps", "media", "printer", "updates", "health", "startup", "space", "slow", "drivers", "internet"];

pub struct Help {
    made_up: bool,
    parts: Vec<(&'static str, Box<dyn Part>)>,
    space: space::Session,
    /// About the whole app, such as where a report was saved
    said: String,
}

impl Help {
    /// `made_up` names made-up states, "muted,router,full,half"; None looks at this computer
    pub fn new(made_up: Option<&str>) -> Help {
        fn part<C: Check + 'static>(made_up: Option<&str>) -> Box<dyn Part> {
            Box::new(Session::<C>::new(made_up))
        }
        Help {
            made_up: made_up.is_some(),
            parts: vec![
                ("sound", part::<sound::Checks>(made_up)),
                ("internet", part::<internet::Checks>(made_up)),
                ("updates", part::<updates::Checks>(made_up)),
                ("bluetooth", part::<bluetooth::Checks>(made_up)),
                ("printer", part::<printer::Checks>(made_up)),
                ("microphone", part::<microphone::Checks>(made_up)),
                ("camera", part::<camera::Checks>(made_up)),
                ("drives", part::<drives::Checks>(made_up)),
                ("screen", part::<screen::Checks>(made_up)),
                ("slow", part::<slow::Checks>(made_up)),
                ("apps", part::<apps::Checks>(made_up)),
                ("media", part::<media::Checks>(made_up)),
                ("drivers", part::<drivers::Checks>(made_up)),
                ("health", part::<health::Checks>(made_up)),
                ("startup", part::<startup::Checks>(made_up)),
            ],
            space: space::Session::new(made_up),
            said: String::new(),
        }
    }

    /// "check", "check:sound", "fix:internet", "undo:sound", "test:printer",
    /// "pick:apps:<which>", "more:apps:<n>",
    /// "free:bin,cache", "biggest", "show:<file>", "report" or "restore"
    pub fn ask(&mut self, what: &str) {
        self.said.clear();
        let (word, about) = what.split_once(':').unwrap_or((what, ""));
        match (word, about) {
            ("check", "space") => self.space.check(),
            ("check", "") => CHECKS.iter().for_each(|which| self.ask(&format!("check:{which}"))),
            ("check" | "fix" | "undo" | "test", which) => {
                if let Some((_, part)) = self.parts.iter_mut().find(|p| p.0 == which) {
                    match word {
                        "check" => part.check(),
                        "fix" => part.fix(),
                        "undo" => part.undo(),
                        _ => part.try_out(),
                    }
                }
            }
            ("pick" | "more", rest) => {
                let (which, what) = rest.split_once(':').unwrap_or((rest, ""));
                if let Some((_, part)) = self.parts.iter_mut().find(|p| p.0 == which) {
                    match word {
                        "pick" => part.pick(what),
                        _ => what.parse().into_iter().for_each(|at| part.more(at)),
                    }
                }
            }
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
        let mut state = json!({ "space": self.space.json(), "said": self.said });
        for (name, part) in &self.parts {
            state[*name] = part.json();
        }
        state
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

    #[test]
    fn every_check_is_looked_at_and_well_unless_named() {
        let mut help = Help::new(Some(""));
        help.ask("check");
        let state = help.state();
        for name in CHECKS {
            assert!(!state[name].is_null(), "{name}");
            assert!(name == "space" || (state[name]["checked"] == true && state[name]["fine"] == true), "{name}");
        }
        assert_eq!(state["updates"]["goto"], Value::Null);
    }

    #[test]
    fn mends_the_things_that_are_plugged_in() {
        let mut help = Help::new(Some("bt-off,paused,mic-muted,camera-driver,unopened,second-off,no-room"));
        help.ask("check");
        assert_eq!(help.state()["updates"]["goto"], "space");
        for name in ["bluetooth", "printer", "microphone", "camera", "drives", "screen"] {
            help.ask(&format!("fix:{name}"));
            assert_eq!(help.state()[name]["note"], "Fixed.", "{name}");
        }
    }

    #[test]
    fn no_device_name_reaches_the_report() {
        for words in ["paused,bt-away,unopened,camera-busy,second-off,no-mic", "offline,bt-ok,drive-ok,camera-ok,mic-ok"] {
            let mut help = Help::new(Some(words));
            help.ask("check");
            let text = report::text("today", "Umfa", &help.state());
            for name in ["Office", "Headphones,", "Photos", "Web camera"] {
                assert!(!text.contains(name), "{name} in {text}");
            }
        }
    }
}
