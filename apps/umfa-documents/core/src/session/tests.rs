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
