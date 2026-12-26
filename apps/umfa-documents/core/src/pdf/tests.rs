use super::*;
use std::path::PathBuf;
use std::process::Command;

/// A folder of its own for one test
pub(crate) fn folder(test: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("umfa-documents-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at
}

/// Three pages, 200 by 300 points: words near the top of the first, a link to
/// the web and one to the third page, and a table of contents
pub(crate) fn sample(at: &Path) -> PathBuf {
    let path = at.join("sample file.pdf");
    let surface = cairo::PdfSurface::new(200.0, 300.0, &path).unwrap();
    let context = cairo::Context::new(&surface).unwrap();
    context.set_font_size(16.0);
    for page in 1..=3 {
        context.set_source_rgb(0.0, 0.0, 0.0);
        context.move_to(20.0, 40.0);
        context.show_text(&format!("Hello page {page}")).unwrap();
        if page == 1 {
            for (y, to) in [(100.0, "uri='https://example.org/'"), (140.0, "page=3 pos=[0 0]"), (180.0, "uri='file:///etc/passwd'")] {
                context.tag_begin("Link", to);
                context.move_to(20.0, y);
                context.show_text("follow me").unwrap();
                context.tag_end("Link");
            }
        }
        context.show_page().unwrap();
    }
    let first = surface.add_outline(0, "Start", "page=1 pos=[0 0]", cairo::PdfOutline::OPEN).unwrap();
    surface.add_outline(first, "The end", "page=3 pos=[0 0]", cairo::PdfOutline::OPEN).unwrap();
    drop(context);
    surface.finish();
    path
}

#[test]
fn opens_and_says_why_not() {
    let at = folder("open");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    assert_eq!((pdf.pages(), pdf.size(0), pdf.protected), (3, (200.0, 300.0), false));
    std::fs::write(at.join("notes.pdf"), "not a PDF").unwrap();
    assert_eq!(Pdf::open(&at.join("notes.pdf"), None).err(), Some(Refused::Broken));
    assert_eq!(Pdf::open(&at.join("none.pdf"), None).err(), Some(Refused::Gone));
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn draws_a_page_either_way_up() {
    let at = folder("draw");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    // Where is there ink: the words are in the upper part of the page
    let ink = |picture: &Picture| {
        let at = picture.pixels.chunks(4).enumerate().filter(|(_, p)| p[0] < 100);
        let points: Vec<(i32, i32)> = at.map(|(i, _)| (i as i32 % picture.width, i as i32 / picture.width)).collect();
        let n = points.len() as i32;
        (points.iter().map(|p| p.0).sum::<i32>() / n, points.iter().map(|p| p.1).sum::<i32>() / n)
    };
    let upright = pdf.draw(1, 400, 0).unwrap();
    assert_eq!((upright.width, upright.height, upright.pixels.len()), (400, 600, 400 * 600 * 4));
    let (x, y) = ink(&upright);
    assert!(x < 200 && y < 120, "{x},{y}");
    // Turned right, the top of the page is on the right
    let right = pdf.draw(1, 600, 1).unwrap();
    assert_eq!((right.width, right.height), (600, 400));
    assert!(ink(&right).0 > 480, "{:?}", ink(&right));
    assert!(ink(&pdf.draw(1, 400, 2).unwrap()).1 > 480);
    assert!(ink(&pdf.draw(1, 600, 3).unwrap()).0 < 120);
    upright.save(&at.join("page.bmp")).unwrap();
    assert_eq!(std::fs::metadata(at.join("page.bmp")).unwrap().len(), 54 + 400 * 600 * 4);
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn finds_and_selects_where_the_words_are() {
    let at = folder("find");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    let found = pdf.find(1, "PAGE");
    assert_eq!(found.len(), 1);
    // The words stand on a line 40 points down
    assert!(found[0].y > 20.0 && found[0].y < 35.0 && found[0].y + found[0].h > 38.0 && found[0].x > 50.0, "{:?}", found[0]);
    assert!(pdf.find(1, "absent").is_empty());
    let (text, shaded) = pdf.select(1, (0.0, 34.0), (200.0, 36.0));
    assert_eq!(text.trim(), "Hello page 2");
    assert!(!shaded.is_empty() && shaded[0].y > 15.0 && shaded[0].y < 40.0, "{shaded:?}");
    assert_eq!(pdf.select(1, (0.0, 250.0), (200.0, 260.0)).0, "");
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn follows_links_and_contents_but_never_to_a_file() {
    let at = folder("links");
    let pdf = Pdf::open(&sample(&at), None).ok().unwrap();
    let mut links = pdf.links(0);
    links.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    assert_eq!(links.iter().map(|l| l.1.clone()).collect::<Vec<_>>(), [Target::Web("https://example.org/".into()), Target::Page(2)]);
    assert!(links[0].0.y > 80.0 && links[0].0.y < 100.0, "{:?}", links[0].0);
    let headings = pdf.contents();
    assert_eq!(
        headings.iter().map(|h| (h.title.as_str(), h.level, h.page)).collect::<Vec<_>>(),
        [("Start", 0, Some(0)), ("The end", 1, Some(2))]
    );
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn turning_and_back_again() {
    let (size, area) = ((200.0, 300.0), Area { x: 10.0, y: 20.0, w: 30.0, h: 5.0 });
    assert_eq!(turned(area, size, 1), Area { x: 275.0, y: 10.0, w: 5.0, h: 30.0 });
    for turns in 0..4 {
        let t = turned(area, size, turns);
        // Both ends of the turned area come back to ends of the first
        let back = [unturned((t.x, t.y), size, turns), unturned((t.x + t.w, t.y + t.h), size, turns)];
        let (x, y) = (back[0].0.min(back[1].0), back[0].1.min(back[1].1));
        assert_eq!((x, y), (area.x, area.y), "{turns}");
    }
}

/// Ghostscript makes the locked file
#[test]
#[ignore]
fn asks_for_the_password_and_prints_a_copy_without_it() {
    let at = folder("locked");
    let plain = sample(&at);
    let locked = at.join("locked.pdf");
    let made = Command::new("gs")
        .args(["-q", "-dNOPAUSE", "-dBATCH", "-sDEVICE=pdfwrite", "-sOwnerPassword=owner", "-sUserPassword=secret", "-dEncryptionR=3", "-dKeyLength=128"])
        .arg(format!("-sOutputFile={}", locked.display()))
        .arg(plain)
        .status()
        .unwrap();
    assert!(made.success());
    assert_eq!(Pdf::open(&locked, None).err(), Some(Refused::Password));
    assert_eq!(Pdf::open(&locked, Some("wrong")).err(), Some(Refused::Password));
    let pdf = Pdf::open(&locked, Some("secret")).ok().unwrap();
    assert!(pdf.protected);
    pdf.copy_for_printing(&at.join("copy.pdf")).unwrap();
    let copy = Pdf::open(&at.join("copy.pdf"), None).ok().unwrap();
    assert_eq!((copy.pages(), copy.find(2, "page").len()), (3, 1));
    std::fs::remove_dir_all(at).unwrap();
}
