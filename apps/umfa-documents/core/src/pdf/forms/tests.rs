use super::*;
use crate::pdf::tests::folder;
use std::path::{Path, PathBuf};

/// Two pages, 200 by 300 points, with one of each kind of field, written by
/// hand: cairo cannot make forms
pub(crate) fn form(at: &Path) -> PathBuf {
    let widget = |page: u32, rect: &str, rest: &str| format!("<< /Type /Annot /Subtype /Widget /F 4 /P {page} 0 R /Rect [{rect}] /DA (/Helv 10 Tf 0 g) {rest} >>");
    let button = "/AP << /N << /Yes 6 0 R /Off 7 0 R >> >> /AS /Off";
    let box_ = "q 0 0 10 10 re f Q";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [8 0 R 9 0 R 10 0 R 11 0 R 12 0 R 15 0 R 16 0 R 17 0 R 18 0 R 19 0 R] /DA (/Helv 0 Tf 0 g) /DR << /Font << /Helv 5 0 R >> >> >> >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Annots [9 0 R 8 0 R 10 0 R 11 0 R 13 0 R 14 0 R 15 0 R 16 0 R 17 0 R 18 0 R] >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Annots [19 0 R] >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
        format!("<< /Type /XObject /Subtype /Form /BBox [0 0 10 10] /Length {} >>\nstream\n{box_}\nendstream", box_.len()),
        "<< /Type /XObject /Subtype /Form /BBox [0 0 10 10] /Length 0 >>\nstream\n\nendstream".to_string(),
        // Two text boxes side by side, listed the wrong way round on the page
        widget(3, "10 260 90 275", "/FT /Tx /T (first) /TU (First name)"),
        widget(3, "100 261 190 276", "/FT /Tx /T (last) /MaxLen 6"),
        widget(3, "10 210 190 250", "/FT /Tx /T (address) /Ff 4096"),
        widget(3, "10 190 20 200", &format!("/FT /Btn /T (agree) /V /Off {button}")),
        "<< /FT /Btn /Ff 49152 /T (size) /V /Off /Kids [13 0 R 14 0 R] >>".to_string(),
        widget(3, "10 170 20 180", &format!("/Parent 12 0 R {button}")),
        widget(3, "40 170 50 180", "/Parent 12 0 R /AS /Off /AP << /N << /Two 6 0 R /Off 7 0 R >> >>"),
        widget(3, "10 140 190 155", "/FT /Ch /Ff 131072 /T (city) /Opt [(Kolkata) (Delhi) (Mumbai)]"),
        widget(3, "10 80 190 130", "/FT /Ch /Ff 2097152 /T (days) /Opt [(Monday) (Tuesday) (Friday)]"),
        widget(3, "10 60 190 75", "/FT /Tx /Ff 1 /T (office) /V (Office use)"),
        widget(3, "10 40 190 55", "/FT /Ch /Ff 393216 /T (state) /Opt [(Assam) (Bihar)]"),
        widget(4, "10 260 190 275", "/FT /Tx /T (more)"),
    ];
    let mut file = b"%PDF-1.7\n".to_vec();
    let mut places = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        places.push(file.len());
        file.extend(format!("{} 0 obj\n{object}\nendobj\n", i + 1).bytes());
    }
    let xref = file.len();
    file.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for place in places {
        file.extend(format!("{place:010} 00000 n \n").bytes());
    }
    file.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).bytes());
    let path = at.join("form.pdf");
    std::fs::write(&path, file).unwrap();
    path
}

fn named<'a>(fields: &'a [Field], label: &str) -> &'a Field {
    fields.iter().find(|f| f.label == label).unwrap_or_else(|| panic!("no {label}"))
}

/// Dark pixels within a field, drawn four pixels to a point
fn ink(pdf: &Pdf, field: &Field) -> usize {
    let picture = pdf.draw(0, 800, 0).unwrap();
    let a = field.area;
    let mut count = 0;
    for y in (a.y * 4.0) as i32..((a.y + a.h) * 4.0) as i32 {
        for x in (a.x * 4.0) as i32..((a.x + a.w) * 4.0) as i32 {
            count += usize::from(picture.pixels[((y * picture.width + x) * 4) as usize] < 128);
        }
    }
    count
}

#[test]
fn lists_the_fields_as_they_are_read() {
    let at = folder("fields");
    let pdf = Pdf::open(&form(&at), None).ok().unwrap();
    assert!(pdf.fillable && !pdf.unfillable());
    let fields = pdf.fields(0);
    use Control::*;
    // Not the one for office use
    assert_eq!(fields.iter().map(|f| f.control).collect::<Vec<_>>(), [Line, Line, Lines, Tick, Radio, Radio, Drop, List, Drop]);
    assert_eq!(fields.iter().take(2).map(|f| f.label.as_str()).collect::<Vec<_>>(), ["First name", "last"]);
    let last = named(&fields, "last");
    assert_eq!((last.most, last.area), (6, Area { x: 100.0, y: 24.0, w: 90.0, h: 15.0 }));
    let (city, days, state) = (named(&fields, "city"), named(&fields, "days"), named(&fields, "state"));
    assert_eq!((city.options.len(), city.typed, city.several), (3, false, false));
    assert_eq!((days.several, state.typed), (true, true));
    assert_eq!(pdf.fields(1).len(), 1);
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn fills_each_kind_and_keeps_it_when_saved() {
    let at = folder("fill");
    let file = form(&at);
    let pdf = Pdf::open(&file, None).ok().unwrap();
    let fields = pdf.fields(0);
    let id = |label: &str| named(&fields, label).id;
    let (first, agree) = (named(&fields, "First name").clone(), named(&fields, "agree").clone());
    let (blank, unticked) = (ink(&pdf, &first), ink(&pdf, &agree));
    let sizes: Vec<i32> = fields.iter().filter(|f| f.control == Control::Radio).map(|f| f.id).collect();

    assert!(pdf.fill(0, first.id, &Fill::Text("Priya".into())));
    assert!(!pdf.fill(0, first.id, &Fill::Text("Priya".into())), "nothing new");
    // No longer than the form takes
    assert!(pdf.fill(0, id("last"), &Fill::Text("Chatterjee".into())));
    assert!(pdf.fill(0, id("address"), &Fill::Text("12 Lake Road\nDarjeeling — ₹ é".into())));
    assert!(pdf.fill(0, agree.id, &Fill::Tick(true)));
    assert!(pdf.fill(0, sizes[0], &Fill::Tick(true)));
    assert!(pdf.fill(0, sizes[1], &Fill::Tick(true)));
    assert!(!pdf.fill(0, sizes[1], &Fill::Tick(false)), "one of a group is not unticked");
    assert!(pdf.fill(0, id("city"), &Fill::Choose(vec![2, 0])));
    assert!(pdf.fill(0, id("days"), &Fill::Choose(vec![2, 0, 9])));
    assert!(pdf.fill(0, id("state"), &Fill::Text("Sikkim".into())));
    assert!(!pdf.fill(0, id("city"), &Fill::Text("Pune".into())), "not typed in");
    assert!(!pdf.fill(1, first.id, &Fill::Text("elsewhere".into())));
    // What is typed and ticked shows on the page
    assert!(ink(&pdf, &first) > blank + 20, "{} {blank}", ink(&pdf, &first));
    assert!(ink(&pdf, &agree) > unticked + 100, "{} {unticked}", ink(&pdf, &agree));

    let to = at.join("filled.pdf");
    pdf.save(&to, &file).unwrap();
    let again = Pdf::open(&to, None).ok().unwrap();
    let fields = again.fields(0);
    assert_eq!(named(&fields, "First name").text, "Priya");
    assert_eq!(named(&fields, "last").text, "Chatte");
    assert_eq!(named(&fields, "address").text, "12 Lake Road\nDarjeeling — ₹ é");
    assert!(named(&fields, "agree").on);
    assert_eq!(fields.iter().filter(|f| f.control == Control::Radio).map(|f| f.on).collect::<Vec<_>>(), [false, true]);
    assert_eq!(named(&fields, "city").chosen, [0]);
    assert_eq!(named(&fields, "days").chosen, [0, 2]);
    assert_eq!(named(&fields, "state").text, "Sikkim");
    assert!(ink(&again, named(&fields, "First name")) > blank + 20);
    // The file it came from is as it was
    assert_eq!(Pdf::open(&file, None).ok().unwrap().fields(0)[0].text, "");
    std::fs::remove_dir_all(at).unwrap();
}

/// Made with the words Adobe puts on the page other programs see; no real XFA
/// form has been tried
#[test]
fn says_when_a_form_is_only_for_adobes_programs() {
    let at = folder("xfa");
    let path = at.join("xfa.pdf");
    let surface = cairo::PdfSurface::new(600.0, 200.0, &path).unwrap();
    let context = cairo::Context::new(&surface).unwrap();
    for (y, words) in [(40.0, "Please wait..."), (80.0, "your PDF viewer may not be able to display this type of document")] {
        context.move_to(20.0, y);
        context.show_text(words).unwrap();
    }
    context.show_page().unwrap();
    drop(context);
    surface.finish();
    assert!(Pdf::open(&path, None).ok().unwrap().unfillable());
    assert!(!Pdf::open(&crate::pdf::tests::sample(&at), None).ok().unwrap().unfillable());
    std::fs::remove_dir_all(at).unwrap();
}

const BENGALI: &str = "প্রিয়া রায়";

#[test]
fn joins_the_letters_of_indian_writing_in_the_saved_file() {
    let at = folder("shaped");
    let file = form(&at);
    let pdf = Pdf::open(&file, None).ok().unwrap();
    let fields = pdf.fields(0);
    let id = |label: &str| named(&fields, label).id;
    assert!(pdf.fill(0, id("agree"), &Fill::Tick(true)));
    assert!(pdf.fill(0, id("First name"), &Fill::Text("Priya".into())));
    assert!(!pdf.misdraws(), "English is left to Poppler");
    assert!(pdf.fill(0, id("First name"), &Fill::Text(BENGALI.into())));
    assert!(pdf.fill(0, id("address"), &Fill::Text("प्रिया शर्मा\n12 Lake Road".into())));
    assert!(pdf.fill(0, id("state"), &Fill::Text("বাংলা".into())));
    assert!(pdf.fill(0, id("last"), &Fill::Text("Roy".into())));
    assert!(pdf.misdraws());

    let to = at.join("filled.pdf");
    pdf.save(&to, &file).unwrap();
    let saved = std::fs::read(&to).unwrap();
    // Nothing of the original is rewritten
    assert!(saved.starts_with(&std::fs::read(&file).unwrap()));
    let doc = lopdf::Document::load_mem(&saved).unwrap();
    let appearance = |title: &str| {
        let widget = doc.objects.values().filter_map(|o| o.as_dict().ok()).find(|d| d.get(b"T").and_then(lopdf::decode_text_string).is_ok_and(|t| t == title)).unwrap();
        let normal = widget.get(b"AP").unwrap().as_dict().unwrap().get(b"N").unwrap().as_reference().unwrap();
        let stream = doc.get_object(normal).unwrap().as_stream().unwrap();
        String::from_utf8_lossy(&stream.decompressed_content().unwrap_or_else(|_| stream.content.clone())).into_owned()
    };
    // Ours are outlines; Poppler's set type
    for title in ["first", "address", "state"] {
        let drawn = appearance(title);
        assert!(drawn.contains("/Tx BMC") && drawn.contains(" c\n") && !drawn.contains("Tj"), "{title}: {drawn:.200}");
    }
    assert!(appearance("last").contains("Tj"));

    let again = Pdf::open(&to, None).ok().unwrap();
    let fields = again.fields(0);
    assert_eq!(named(&fields, "First name").text, BENGALI);
    assert!(named(&fields, "agree").on);
    assert!(ink(&again, named(&fields, "First name")) > 100);
    // Filled further and saved again, what was drawn stays drawn
    assert!(again.fill(0, named(&fields, "last").id, &Fill::Text("Sen".into())));
    let twice = at.join("twice.pdf");
    again.save(&twice, &to).unwrap();
    let pdf = Pdf::open(&twice, None).ok().unwrap();
    let field = named(&pdf.fields(0), "First name").clone();
    assert_eq!(ink(&pdf, &field), ink(&again, &field));
    std::fs::remove_dir_all(at).unwrap();
}

/// Some forms ask each viewer to draw the fields itself, which would throw
/// our drawing away
#[test]
fn a_form_that_asks_to_be_drawn_is_drawn_and_stops_asking() {
    let at = folder("asks");
    let plain = std::fs::read(form(&at)).unwrap();
    // The same length, so that every object stays where the file says it is
    let from = b"/DA (/Helv 0 Tf 0 g) /DR";
    let to = b"/NeedAppearances true/DR";
    let start = plain.windows(from.len()).position(|w| w == from).unwrap();
    let mut asking = plain.clone();
    asking[start..start + from.len()].copy_from_slice(to);
    let file = at.join("asking.pdf");
    std::fs::write(&file, asking).unwrap();

    let pdf = Pdf::open(&file, None).ok().unwrap();
    let fields = pdf.fields(0);
    assert!(pdf.fill(0, named(&fields, "First name").id, &Fill::Text(BENGALI.into())));
    assert!(pdf.fill(0, named(&fields, "last").id, &Fill::Text("Roy".into())));
    let to = at.join("filled.pdf");
    pdf.save(&to, &file).unwrap();
    let doc = lopdf::Document::load_mem(&std::fs::read(&to).unwrap()).unwrap();
    let catalog = doc.catalog().unwrap();
    let acro = doc.dereference(catalog.get(b"AcroForm").unwrap()).unwrap().1.as_dict().unwrap();
    assert_eq!(acro.get(b"NeedAppearances").unwrap().as_bool().unwrap(), false);
    let again = Pdf::open(&to, None).ok().unwrap();
    let fields = again.fields(0);
    assert!(ink(&again, named(&fields, "First name")) > 100 && ink(&again, named(&fields, "last")) > 30);
    std::fs::remove_dir_all(at).unwrap();
}

#[test]
fn an_encrypted_form_is_drawn_too() {
    use lopdf::{Document, EncryptionState, EncryptionVersion, Object, Permissions, StringFormat};
    let at = folder("encrypted");
    let plain = form(&at);
    for password in [None, Some("secret")] {
        let mut doc = Document::load(&plain).unwrap();
        let id = Object::String(vec![7; 16], StringFormat::Hexadecimal);
        doc.trailer.set("ID", vec![id.clone(), id]);
        let user_password = password.unwrap_or("");
        let version = EncryptionVersion::V2 { document: &doc, owner_password: "owner", user_password, key_length: 128, permissions: Permissions::all() };
        let state = EncryptionState::try_from(version).unwrap();
        doc.encrypt(&state).unwrap();
        let file = at.join("encrypted.pdf");
        doc.save(&file).unwrap();

        let pdf = Pdf::open(&file, password).ok().unwrap();
        let fields = pdf.fields(0);
        assert!(pdf.fill(0, named(&fields, "First name").id, &Fill::Text(BENGALI.into())));
        let to = at.join("filled.pdf");
        pdf.save(&to, &file).unwrap();
        let saved = std::fs::read(&to).unwrap();
        // The file it came from, Poppler's update, and ours
        assert_eq!(String::from_utf8_lossy(&saved).matches("%%EOF").count(), 3, "{password:?}");
        let again = Pdf::open(&to, password).ok().unwrap();
        let field = named(&again.fields(0), "First name").clone();
        assert!(field.text == BENGALI && ink(&again, &field) > 100);
        // Still locked
        assert_eq!(Pdf::open(&to, None).is_err(), password.is_some());
    }
    std::fs::remove_dir_all(at).unwrap();
}

/// Right-to-left words sit at the far side of their box, and were once lost
#[test]
fn draws_right_to_left_writing_in_every_line() {
    let at = folder("arabic");
    let file = form(&at);
    let pdf = Pdf::open(&file, None).ok().unwrap();
    let fields = pdf.fields(0);
    assert!(pdf.fill(0, named(&fields, "address").id, &Fill::Text("مرحبا\nمرحبا".into())));
    let to = at.join("filled.pdf");
    pdf.save(&to, &file).unwrap();
    let again = Pdf::open(&to, None).ok().unwrap();
    let whole = named(&again.fields(0), "address").clone();
    let right = Field { area: Area { x: whole.area.x + whole.area.w / 2.0, w: whole.area.w / 2.0, ..whole.area }, ..whole.clone() };
    assert!(ink(&again, &right) > 100, "{}", ink(&again, &right));
    std::fs::remove_dir_all(at).unwrap();
}
