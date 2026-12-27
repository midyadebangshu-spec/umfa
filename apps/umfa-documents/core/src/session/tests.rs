use super::*;
use crate::pdf::tests::{folder, sample};

#[test]
fn a_file_is_read_turned_searched_and_left() {
    let at = folder("session");
    let file = sample(&at);
    let recent = at.join("recent.json");
    let mut session = Session::new(Some(recent.clone()), at.clone());
    session.open(file.clone());
    let view = session.view();
    assert_eq!((view["name"].as_str(), view["pages"].as_array().unwrap().len()), (Some("sample file.pdf"), 3));
    assert_eq!(view["contents"][1]["page"], 2);
    let first = session.picture(0, 100, false).unwrap();
    assert!(first.is_file());
    assert!(session.links(0).as_array().unwrap().iter().any(|l| l["page"] == 2));

    session.find("hello");
    let mut found = Vec::new();
    while session.finding() {
        let (page, areas) = session.find_step().unwrap();
        found.push((page, areas.as_array().unwrap().len()));
    }
    // "Hello" is once on each page
    assert_eq!(found, [(0, 1), (1, 1), (2, 1)]);

    let (text, shaded) = session.select(1, (0.0, 34.0 / 300.0), (1.0, 36.0 / 300.0));
    assert_eq!((text.trim(), shaded.as_array().unwrap().is_empty()), ("Hello page 2", false));
    session.turn();
    assert_eq!(session.view()["pages"][0], json!([300.0, 200.0]));
    assert!(!first.exists(), "pictures of the page the other way up are let go");
    // The same words, now running down the right side
    let (text, _) = session.select(1, (1.0 - 34.0 / 300.0, 0.0), (1.0 - 36.0 / 300.0, 1.0));
    assert_eq!(text.trim(), "Hello page 2");

    session.reading(2);
    let mut again = Session::new(Some(recent), at.clone());
    assert_eq!(again.view()["recent"][0]["name"], "sample file.pdf");
    again.open(file);
    assert_eq!(again.view()["start"], 2);
    again.open(at.join("missing.pdf"));
    assert_eq!((again.view()["said"].as_str(), again.view()["name"].as_str()), (Some("That file is no longer there."), Some("sample file.pdf")));
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn keeps_only_a_few_drawn_pages() {
    let at = folder("kept");
    let mut session = Session::new(None, at.clone());
    session.open(sample(&at));
    let first = session.picture(0, 40, false).unwrap();
    let second = session.picture(0, 41, false).unwrap();
    for width in 2..PAGES_KEPT as i32 {
        session.picture(0, 40 + width, false).unwrap();
    }
    // Asked for again, it is the one let go of last
    assert_eq!(session.picture(0, 40, false).unwrap(), first);
    session.picture(1, 40, false).unwrap();
    assert!(first.exists() && !second.exists());
    // Drawn a second time, it has a new name, so a screen reads it afresh
    assert_ne!(session.picture(0, 41, false).unwrap(), second);
    for width in 0..5 {
        session.picture(2, 40 + width, false).unwrap();
    }
    let bitmaps = std::fs::read_dir(&at).unwrap().filter(|f| f.as_ref().unwrap().path().extension().is_some_and(|e| e == "bmp")).count();
    assert_eq!(bitmaps, PAGES_KEPT);
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_form_is_filled_gone_through_undone_and_saved() {
    use crate::pdf::tests::folder;
    use crate::pdf::Fill;
    let at = folder("filling");
    let mut session = Session::new(None, at.clone());
    session.open(crate::pdf::forms_sample(&at));
    assert_eq!(session.view()["form"], true);

    // Tab goes along the rows, on to the next page and round again
    let mut from = None;
    let mut seen = Vec::new();
    for _ in 0..11 {
        let (page, field) = session.next_field(from, true, 0).unwrap();
        from = Some((page, field["id"].as_i64().unwrap() as i32));
        seen.push((page, field["label"].as_str().unwrap().to_string()));
    }
    assert_eq!(seen[0], (0, "First name".into()));
    assert_eq!((seen[9].clone(), seen[10].clone()), ((1, "more".into()), (0, "First name".into())));
    let (page, field) = session.next_field(Some((0, field_id(&session, "First name"))), false, 0).unwrap();
    assert_eq!((page, field["label"].as_str()), (1, Some("more")));

    let drawn = session.picture(0, 100, false).unwrap();
    let id = field_id(&session, "First name");
    assert!(session.mark(0, Making::Fill { id, fill: Fill::Text("Priya".into()) }, ""));
    assert!(!drawn.exists() && session.last_is_fill());
    assert_eq!(session.view()["changed"], true);
    assert!(!session.mark(0, Making::Fill { id, fill: Fill::Text("Priya".into()) }, ""));
    assert!(session.mark(0, Making::Fill { id, fill: Fill::Text("Priya S".into()) }, ""));
    assert_eq!(session.undo(), Some(0));
    assert_eq!(session.fields(0)[0]["text"], "Priya");

    assert!(session.save(false));
    assert_eq!(session.view()["name"], "form (filled).pdf");
    assert_eq!(session.view()["changed"], false);
    assert_eq!(session.fields(0)[0]["text"], "Priya");

    // Turned right, what was at the top is at the right
    session.turn();
    let place = session.fields(0)[0]["at"].clone();
    assert!(place[0].as_f64().unwrap() > 0.8 && place[2].as_f64().unwrap() < 0.1, "{place}");
    std::fs::remove_dir_all(at).unwrap();
}

fn field_id(session: &Session, label: &str) -> i32 {
    session.fields(0).as_array().unwrap().iter().find(|f| f["label"] == label).unwrap()["id"].as_i64().unwrap() as i32
}

/// The screen is drawn from the file as it would be saved, while a field holds
/// writing that Poppler would draw wrongly
#[test]
fn indian_writing_is_drawn_joined_before_and_after_saving() {
    use crate::pdf::tests::folder;
    use crate::pdf::Fill;
    let at = folder("joined");
    let mut session = Session::new(None, at.clone());
    session.open(crate::pdf::forms_sample(&at));
    let id = field_id(&session, "First name");
    let drawn = |session: &mut Session| std::fs::read(session.picture(0, 400, false).unwrap()).unwrap();
    let blank = drawn(&mut session);

    assert!(session.mark(0, Making::Fill { id, fill: Fill::Text("প্রিয়া".into()) }, ""));
    assert!(session.shown.is_some());
    let joined = drawn(&mut session);
    assert!(joined != blank);

    assert_eq!(session.undo(), Some(0));
    assert!(session.shown.is_none());
    assert!(drawn(&mut session) == blank);

    assert!(session.mark(0, Making::Fill { id, fill: Fill::Text("প্রিয়া".into()) }, ""));
    assert!(session.save(false));
    assert!(session.shown.is_none());
    assert_eq!(session.fields(0)[0]["text"], "প্রিয়া");
    // A new drawing, from the file, the same as before saving
    session.turns = 0;
    session.forget_pictures();
    assert!(drawn(&mut session) == joined);
    std::fs::remove_dir_all(at).unwrap();
}
