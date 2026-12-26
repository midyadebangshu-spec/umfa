use super::*;
use crate::pdf::tests::{folder, sample};
use crate::pdf::Picture;

/// One 200 by 300 page with "Hello" on it, with `extra` in its page's entry: a
/// turned or a trimmed page, which cairo cannot make. `place` is where the word
/// goes and which way it runs
fn plain(at: &Path, extra: &str, place: &str) {
    let words = format!("BT /F1 24 Tf {place} Tm (Hello) Tj ET");
    let parts = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] {extra} /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>"),
        format!("<< /Length {} >>\nstream\n{words}\nendstream", words.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    let mut file = "%PDF-1.6\n".to_string();
    let mut places = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        places.push(file.len());
        file += &format!("{} 0 obj\n{part}\nendobj\n", i + 1);
    }
    let table = file.len();
    file += &format!("xref\n0 {}\n0000000000 65535 f \n", parts.len() + 1);
    for place in places {
        file += &format!("{place:010} 00000 n \n");
    }
    file += &format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n", parts.len() + 1);
    std::fs::write(at, file).unwrap();
}

/// How many pixels `is` holds for, inside `area` and outside it
fn count(picture: &Picture, pdf: &Pdf, area: Area, is: impl Fn(u8, u8, u8) -> bool) -> (usize, usize) {
    let scale = f64::from(picture.width) / pdf.size(0).0;
    let mut found = (0, 0);
    for (i, p) in picture.pixels.chunks(4).enumerate() {
        if is(p[2], p[1], p[0]) {
            let x = (i % picture.width as usize) as f64 / scale;
            let y = (i / picture.width as usize) as f64 / scale;
            // A little slack at the edges, where colours are smoothed
            let inside = x >= area.x - 3.0 && x <= area.x + area.w + 3.0 && y >= area.y - 3.0 && y <= area.y + area.h + 3.0;
            if inside {
                found.0 += 1;
            } else {
                found.1 += 1;
            }
        }
    }
    found
}

fn yellow(r: u8, g: u8, b: u8) -> bool {
    r > 200 && g > 170 && b < 120
}

fn blue(r: u8, g: u8, b: u8) -> bool {
    b > 160 && r < 90 && g < 140
}

fn red(r: u8, g: u8, b: u8) -> bool {
    r > 180 && g < 90 && b < 90
}

/// Highlights the word, draws a line under it and saves; the marks must be on
/// the word both at once and in the file read again
fn marks_the_word(name: &str, extra: &str, place: &str) {
    let at = folder(name);
    let file = at.join("page.pdf");
    plain(&file, extra, place);
    let pdf = Pdf::open(&file, None).ok().unwrap();
    let word = pdf.find(0, "Hello")[0];
    let shade = Change::Text { page: 0, shade: Shade::Highlight, areas: vec![word], colour: [255, 214, 0] };
    assert!(pdf.change(&shade));
    assert!(pdf.change(&Change::Text { page: 0, shade: Shade::Underline, areas: vec![word], colour: [20, 90, 220] }));
    assert!(word.w > word.h, "{name}: the word reads across, {word:?}");
    let foot = Area { y: word.y + word.h * 0.65, h: word.h * 0.35, ..word };
    let (under, left, right) = (word.y + word.h + 12.0, word.x, word.x + word.w);
    assert!(pdf.change(&Change::Draw { page: 0, points: vec![(left, under), (right, under)], colour: [220, 30, 30] }));
    let line = Area { x: left, y: under - 1.0, w: right - left, h: 2.0 };
    let check = |pdf: &Pdf, when: &str| {
        let picture = pdf.draw(0, (pdf.size(0).0 * 3.0) as i32, 0).unwrap();
        // Poppler rounds a highlight's ends a little past the words
        let rounded = Area { x: word.x - word.h / 3.0, w: word.w + word.h / 1.5, ..word };
        let (on, off) = count(&picture, pdf, rounded, yellow);
        assert!(on > 500 && off == 0, "{name} {when}: highlight {on} on, {off} off the word");
        let (on, off) = count(&picture, pdf, foot, blue);
        assert!(on > 100 && off == 0, "{name} {when}: underline {on} under the word, {off} elsewhere");
        let (on, off) = count(&picture, pdf, line, red);
        assert!(on > 100 && off == 0, "{name} {when}: line {on} on, {off} off");
        // The drawing's ground is clear, not a white or black box
        let gap = Area { x: left, y: word.y + word.h + 3.0, w: right - left, h: 5.0 };
        let (paper, _) = count(&picture, pdf, gap, |r, g, b| r > 250 && g > 250 && b > 250);
        assert!(paper > 500, "{name} {when}: no paper between, {paper}");
    };
    check(&pdf, "at once");
    let saved = at.join("saved.pdf");
    pdf.save(&saved, &file).unwrap();
    check(&Pdf::open(&saved, None).ok().unwrap(), "read again");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn marks_land_on_an_ordinary_page() {
    marks_the_word("ordinary", "", "1 0 0 1 60 230");
}

#[test]
fn marks_land_on_a_turned_page() {
    // The word is laid so that it reads upright once the page is turned
    for (turn, place) in [(90, "0 1 -1 0 60 100"), (180, "-1 0 0 -1 150 60"), (270, "0 -1 1 0 100 200")] {
        marks_the_word(&format!("turned{turn}"), &format!("/Rotate {turn}"), place);
    }
}

#[test]
fn marks_land_on_a_trimmed_page() {
    marks_the_word("trimmed", "/CropBox [30 40 190 290]", "1 0 0 1 60 230");
}

#[test]
fn notes_and_lines_are_listed_reworded_and_erased() {
    let at = folder("listed");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    // Links are annotations too, but not marks
    assert!(pdf.marks(0).is_empty());
    let words = pdf.find(0, "Hello")[0];
    let blank = pdf.draw(0, 400, 0).unwrap();
    for shade in [Shade::Underline, Shade::Strike] {
        assert!(pdf.change(&Change::Text { page: 0, shade, areas: vec![words], colour: [220, 30, 30] }));
    }
    assert!(pdf.change(&Change::Note { page: 0, at: (100.0, 200.0), words: "Ask Priya — ₹500".into(), colour: [255, 214, 0] }));
    let marks = pdf.marks(0);
    assert_eq!(marks.iter().map(|m| m.kind).collect::<Vec<_>>(), ["underline", "strike", "note"]);
    assert!((marks[0].areas[0].x - words.x).abs() < 0.1 && (marks[0].areas[0].y - words.y).abs() < 0.1, "{marks:?}");
    assert_eq!(marks[2].words, "Ask Priya — ₹500");
    assert!(pdf.draw(0, 400, 0).unwrap().pixels != blank.pixels);

    assert!(pdf.change(&Change::Reword { page: 0, mark: marks[2].number, words: "Done".into() }));
    let saved = at.join("saved.pdf");
    pdf.save(&saved, &saved.with_file_name("sample file.pdf")).unwrap();
    let again = Pdf::open(&saved, None).ok().unwrap();
    assert_eq!(again.marks(0)[2].words, "Done");

    for mark in again.marks(0).iter().rev() {
        assert!(again.change(&Change::Erase { page: 0, mark: mark.number }));
    }
    assert!(again.marks(0).is_empty());
    assert!(again.draw(0, 400, 0).unwrap().pixels == blank.pixels);
    assert_eq!(again.links(0).len(), 2, "the links stay");
    assert!(!again.change(&Change::Erase { page: 0, mark: 0 }), "a link is not erased");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn a_drawing_over_the_whole_page_stays_small() {
    let at = folder("size");
    let file = sample(&at);
    let pdf = Pdf::open(&file, None).ok().unwrap();
    assert!(pdf.change(&Change::Draw { page: 0, points: vec![(0.0, 0.0), (200.0, 300.0)], colour: [0, 0, 0] }));
    let before = std::fs::metadata(&file).unwrap().len();
    let saved = at.join("saved.pdf");
    pdf.save(&saved, &file).unwrap();
    let added = std::fs::metadata(&saved).unwrap().len() - before;
    assert!(added < 1_700_000, "{added}");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn saving_leaves_nothing_behind_when_it_cannot() {
    let at = folder("cannot");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    let file = at.join("sample file.pdf");
    assert!(pdf.save(&at.join("no such folder/x.pdf"), &file).is_err());
    // Written over itself, while open
    pdf.change(&Change::Note { page: 1, at: (10.0, 10.0), words: "here".into(), colour: [0, 0, 0] });
    pdf.save(&file, &file).unwrap();
    assert_eq!(Pdf::open(&file, None).ok().unwrap().marks(1).len(), 1);
    assert_eq!(std::fs::read_dir(&at).unwrap().count(), 1);
    std::fs::remove_dir_all(at).unwrap();
}
