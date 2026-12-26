use super::*;
use crate::pdf::tests::{folder, sample};

const WORDS: ((f64, f64), (f64, f64)) = ((0.0, 34.0 / 300.0), (1.0, 36.0 / 300.0));

fn highlight() -> Making {
    Making::Text { shade: Shade::Highlight, from: WORDS.0, to: WORDS.1 }
}

fn kinds(session: &Session, page: usize) -> Vec<String> {
    session.marks(page).as_array().unwrap().iter().map(|m| m["kind"].as_str().unwrap().to_string()).collect()
}

#[test]
fn marks_are_made_undone_and_saved_to_a_copy() {
    let at = folder("marking");
    let file = sample(&at);
    let before = std::fs::read(&file).unwrap();
    let mut session = Session::new(None, at.clone());
    session.open(file.clone());
    let drawn = session.picture(0, 100, false).unwrap();
    let other = session.picture(1, 100, false).unwrap();

    assert!(session.mark(0, highlight(), "#ffd600"));
    assert!(!drawn.exists() && other.exists(), "only the marked page is drawn again");
    assert!(session.mark(0, Making::Note { at: (0.5, 0.5), words: "a note".into() }, "#ffd600"));
    assert!(session.mark(1, Making::Draw { points: vec![(0.1, 0.5), (0.4, 0.6)] }, "#dc1e1e"));
    // Nothing under the drag, nothing marked
    assert!(!session.mark(0, Making::Text { shade: Shade::Strike, from: (0.0, 0.9), to: (1.0, 0.92) }, "#000000"));
    assert_eq!(kinds(&session, 0), ["highlight", "note"]);
    assert_eq!((session.view()["changed"].as_bool(), session.view()["askWhere"].as_bool()), (Some(true), Some(true)));

    assert_eq!(session.undo(), Some(1));
    assert_eq!((kinds(&session, 1).len(), kinds(&session, 0).len()), (0, 2));
    let note = session.marks(0)[1]["number"].as_u64().unwrap() as usize;
    assert!(session.mark(0, Making::Erase { mark: note }, ""));
    assert_eq!(kinds(&session, 0), ["highlight"]);
    assert_eq!(session.undo(), Some(0));
    assert_eq!(session.marks(0)[1]["words"], "a note");

    assert!(session.save(false));
    assert_eq!(session.view()["name"], "sample file (marked).pdf");
    assert_eq!(session.view()["said"], "Saved as sample file (marked).pdf.");
    assert_eq!((session.view()["changed"].as_bool(), session.view()["askWhere"].as_bool()), (Some(false), Some(false)));
    assert_eq!(std::fs::read(&file).unwrap(), before, "the original is as it was");
    assert_eq!(session.undo(), None, "what is saved stays");

    // Marked and saved again, over the copy
    assert!(session.mark(2, highlight(), "#7ed957"));
    assert_eq!(session.undo(), Some(2));
    assert_eq!(kinds(&session, 0), ["highlight", "note"], "undoing starts from the saved copy");
    assert!(session.mark(2, highlight(), "#7ed957"));
    assert!(session.save(true));
    let mut again = Session::new(None, at.clone());
    again.open(at.join("sample file (marked).pdf"));
    assert_eq!((kinds(&again, 0).len(), kinds(&again, 2).len()), (2, 1));
    // The next copy does not land on the first
    assert!(again.save(false));
    assert_eq!(again.view()["name"], "sample file (marked 2).pdf");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_turned_view_marks_the_same_words() {
    let at = folder("turnedview");
    let mut session = Session::new(None, at.clone());
    session.open(sample(&at));
    session.turn();
    let across = Making::Text { shade: Shade::Highlight, from: (1.0 - 34.0 / 300.0, 0.0), to: (1.0 - 36.0 / 300.0, 1.0) };
    assert!(session.mark(1, across, "#ffd600"));
    let marks = session.marks(1);
    let area = marks[0]["at"][0].as_array().unwrap();
    // Down the right side, as the words now run
    assert!(area[0].as_f64().unwrap() > 0.8 && area[3].as_f64().unwrap() > area[2].as_f64().unwrap(), "{marks}");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_folder_that_cannot_be_written_sends_the_copy_elsewhere() {
    use std::os::unix::fs::PermissionsExt;
    let at = folder("locked-folder");
    let shut = at.join("shut");
    std::fs::create_dir(&shut).unwrap();
    let file = sample(&at);
    std::fs::rename(&file, shut.join("letter.pdf")).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o500)).unwrap();
    // An administrator can write there all the same, as the image build does
    if std::fs::write(shut.join("probe"), "").is_ok() {
        std::fs::remove_dir_all(at).unwrap();
        return;
    }
    let mut session = Session::new(None, at.clone());
    session.spare = at.join("Documents");
    session.open(shut.join("letter.pdf"));
    assert!(session.mark(0, highlight(), "#ffd600"));
    assert!(!session.save(true));
    assert_eq!(session.view()["changed"], true, "the marks are kept");
    assert!(session.save(false));
    assert!(at.join("Documents/letter (marked).pdf").is_file());
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::remove_dir_all(at).unwrap();
}

/// Ghostscript makes the locked file
#[test]
#[ignore]
fn a_locked_file_stays_locked_when_saved() {
    let at = folder("locked-save");
    let plain = sample(&at);
    let locked = at.join("locked.pdf");
    let made = std::process::Command::new("gs")
        .args(["-q", "-dNOPAUSE", "-dBATCH", "-sDEVICE=pdfwrite", "-sOwnerPassword=owner", "-sUserPassword=secret", "-dEncryptionR=3", "-dKeyLength=128"])
        .arg(format!("-sOutputFile={}", locked.display()))
        .arg(plain)
        .status()
        .unwrap();
    assert!(made.success());
    let mut session = Session::new(None, at.clone());
    session.open(locked);
    session.unlock("secret");
    assert!(session.mark(0, Making::Note { at: (0.5, 0.5), words: "kept".into() }, "#ffd600"));
    assert_eq!(session.undo(), Some(0));
    assert!(session.mark(0, Making::Note { at: (0.5, 0.5), words: "kept".into() }, "#ffd600"));
    assert!(session.save(false));
    let copy = at.join("locked (marked).pdf");
    assert_eq!(Pdf::open(&copy, None).err(), Some(crate::pdf::Refused::Password));
    let pdf = Pdf::open(&copy, Some("secret")).ok().unwrap();
    assert_eq!(pdf.marks(0)[0].words, "kept");
    std::fs::remove_dir_all(at).unwrap();
}
