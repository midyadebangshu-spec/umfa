//! Poppler draws a field one letter at a time, which breaks writing whose
//! letters join or move: Bengali, Hindi, Arabic and the like. What it saves in
//! the field is right; only the drawing is not. Here such fields are drawn again
//! with Pango, as outlines, and the drawing added to the end of the saved file.

use lopdf::{decode_text_string, dictionary, Dictionary, Document, IncrementalDocument, LoadOptions, Object, ObjectId, Stream};
use std::collections::BTreeSet;
use std::fmt::Write;

/// Whether `text` has writing that cannot be set one letter after another
pub fn needs_shaping(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(u32::from(c),
            0x0300..=0x036F     // accents written after their letter
            | 0x0590..=0x08FF   // Hebrew, Arabic, Syriac, Thaana
            | 0x0900..=0x109F   // India's scripts, Sinhala, Thai, Tibetan, Burmese
            | 0x1780..=0x17FF   // Khmer
            | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)
    })
}

/// A value the dictionary has, or one above it in the form
fn inherited<'a>(doc: &'a Document, mut at: &'a Dictionary, key: &[u8]) -> Option<&'a Object> {
    for _ in 0..32 {
        if let Ok(value) = at.get(key) {
            return doc.dereference(value).ok().map(|v| v.1);
        }
        at = doc.dereference(at.get(b"Parent").ok()?).ok()?.1.as_dict().ok()?;
    }
    None
}

/// The field's name in full, as Poppler gives it
fn full_name<'a>(doc: &'a Document, mut at: &'a Dictionary) -> String {
    let mut parts = Vec::new();
    for _ in 0..32 {
        if let Some(part) = at.get(b"T").ok().and_then(|t| decode_text_string(t).ok()) {
            parts.push(part);
        }
        let Some(up) = at.get(b"Parent").ok().and_then(|p| doc.dereference(p).ok()).and_then(|p| p.1.as_dict().ok()) else { break };
        at = up;
    }
    parts.reverse();
    parts.join(".")
}

fn number(object: &Object) -> f64 {
    object.as_float_f64().unwrap_or(0.0)
}

/// One field's box on a page that is written in
struct Written {
    widget: ObjectId,
    name: String,
    /// What it shows: one string, or for a list box its choices
    lines: Vec<String>,
    /// Which choices of a list box are picked, and the first shown
    picked: Vec<usize>,
    from: usize,
    list: bool,
    tall: bool,
}

/// The choices of a field, as shown, each with what is saved for it
fn options(doc: &Document, widget: &Dictionary) -> Vec<(String, String)> {
    let Some(Ok(list)) = inherited(doc, widget, b"Opt").map(Object::as_array) else { return Vec::new() };
    let text = |o: &Object| doc.dereference(o).ok().and_then(|o| decode_text_string(o.1).ok()).unwrap_or_default();
    list.iter()
        .map(|item| match doc.dereference(item).map(|i| i.1) {
            Ok(Object::Array(pair)) if pair.len() == 2 => (text(&pair[0]), text(&pair[1])),
            _ => (text(item), text(item)),
        })
        .collect()
}

fn written(doc: &Document, id: ObjectId) -> Option<Written> {
    let widget = doc.get_dictionary(id).ok()?;
    if widget.get(b"Subtype").and_then(Object::as_name).ok()? != b"Widget" {
        return None;
    }
    let flags = inherited(doc, widget, b"Ff").and_then(|f| f.as_i64().ok()).unwrap_or(0);
    let bit = |n: u32| flags & (1 << (n - 1)) != 0;
    let value = inherited(doc, widget, b"V");
    let mut found = Written { widget: id, name: full_name(doc, widget), lines: Vec::new(), picked: Vec::new(), from: 0, list: false, tall: false };
    match inherited(doc, widget, b"FT")?.as_name().ok()? {
        // Not a password, which shows as stars
        b"Tx" if !bit(14) => {
            found.tall = bit(13);
            let words = value.and_then(|v| decode_text_string(v).ok()).unwrap_or_default();
            found.lines = vec![words.replace("\r\n", "\n").replace('\r', "\n")];
        }
        b"Ch" => {
            let options = options(doc, widget);
            let saved: Vec<String> = match value {
                Some(Object::Array(all)) => all.iter().filter_map(|v| decode_text_string(v).ok()).collect(),
                Some(one) => decode_text_string(one).ok().into_iter().collect(),
                None => Vec::new(),
            };
            // A drop-down
            if bit(18) {
                let words = saved.first().cloned().unwrap_or_default();
                let shown = options.iter().find(|o| o.0 == words).map(|o| o.1.clone()).unwrap_or(words);
                found.lines = vec![shown];
            } else {
                found.list = true;
                found.picked = (0..options.len()).filter(|&i| saved.contains(&options[i].0)).collect();
                found.from = inherited(doc, widget, b"TI").and_then(|t| t.as_i64().ok()).map(|t| t.max(0) as usize).unwrap_or(0);
                found.lines = options.into_iter().map(|o| o.1).collect();
            }
        }
        _ => return None,
    }
    Some(found)
}

/// Turns words into outlines, in PDF's own path drawing
struct Pen {
    context: cairo::Context,
    layout: pango::Layout,
}

impl Pen {
    fn new() -> Option<Pen> {
        // With no edges: Pango leaves out right-to-left words that fall outside
        let surface = cairo::RecordingSurface::create(cairo::Content::ColorAlpha, None).ok()?;
        let context = cairo::Context::new(&surface).ok()?;
        let layout = pangocairo::functions::create_layout(&context);
        // Shapes as they are, not moved to suit a screen's pixels
        let mut font = cairo::FontOptions::new().ok()?;
        font.set_hint_metrics(cairo::HintMetrics::Off);
        font.set_hint_style(cairo::HintStyle::None);
        pangocairo::functions::context_set_font_options(&layout.context(), Some(&font));
        layout.context_changed();
        Some(Pen { context, layout })
    }

    /// Sets `words` at `size`; returns how wide and high they are
    fn set(&self, words: &str, size: f64) -> (f64, f64) {
        let mut font = pango::FontDescription::new();
        font.set_family("Sans");
        font.set_absolute_size(size * f64::from(pango::SCALE));
        self.layout.set_font_description(Some(&font));
        self.layout.set_text(words);
        let (w, h) = self.layout.size();
        (f64::from(w) / f64::from(pango::SCALE), f64::from(h) / f64::from(pango::SCALE))
    }

    /// Adds what is set, its top left at `x`, `y` from the top of the box
    fn outline(&self, out: &mut String, x: f64, y: f64, high: f64) {
        self.context.new_path();
        self.context.move_to(x, y);
        pangocairo::functions::layout_path(&self.context, &self.layout);
        let Ok(path) = self.context.copy_path() else { return };
        for part in path.iter() {
            let _ = match part {
                cairo::PathSegment::MoveTo((x, y)) => writeln!(out, "{x:.2} {:.2} m", high - y),
                cairo::PathSegment::LineTo((x, y)) => writeln!(out, "{x:.2} {:.2} l", high - y),
                cairo::PathSegment::CurveTo(a, b, c) => writeln!(out, "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", a.0, high - a.1, b.0, high - b.1, c.0, high - c.1),
                cairo::PathSegment::ClosePath => writeln!(out, "h"),
            };
        }
        out.push_str("f\n");
    }
}

/// The colour the form asks for, as PDF writes it, and the size
fn style(appearance: &str) -> (String, f64) {
    let words: Vec<&str> = appearance.split_whitespace().collect();
    let mut colour = "0 g".to_string();
    let mut size = 0.0;
    for (at, word) in words.iter().enumerate() {
        let take = match *word {
            "g" => 1,
            "rg" => 3,
            "k" => 4,
            "Tf" if at > 0 => {
                size = words[at - 1].parse().unwrap_or(0.0);
                continue;
            }
            _ => continue,
        };
        if let Some(numbers) = at.checked_sub(take).map(|from| &words[from..at]).filter(|n| n.iter().all(|n| n.parse::<f64>().is_ok())) {
            colour = format!("{} {word}", numbers.join(" "));
        }
    }
    (colour, size)
}

/// What goes inside a box `w` by `h`
fn drawing(pen: &Pen, field: &Written, w: f64, h: f64, appearance: &str, align: i64) -> String {
    let (colour, asked) = style(appearance);
    let mut out = format!("q\n1 1 {:.2} {:.2} re W n\n{colour}\n", (w - 2.0).max(0.0), (h - 2.0).max(0.0));
    let across = |wide: f64| match align {
        1 => (w - wide) / 2.0,
        2 => w - wide - 2.0,
        _ => 2.0,
    };
    pen.layout.set_width(-1);
    if field.list {
        let size = if asked > 0.0 { asked } else { 10.0 };
        let step = size * 1.25;
        for (row, i) in (field.from..field.lines.len()).enumerate() {
            let top = 1.0 + row as f64 * step;
            if top >= h {
                break;
            }
            let wide = pen.set(&field.lines[i], size).0;
            if field.picked.contains(&i) {
                let _ = write!(out, "0 g 1 {:.2} {:.2} {step:.2} re f\n1 g\n", h - top - step, w - 2.0);
                pen.outline(&mut out, across(wide), top, h);
                let _ = writeln!(out, "{colour}");
            } else {
                pen.outline(&mut out, across(wide), top, h);
            }
        }
    } else {
        let words = field.lines.first().map(String::as_str).unwrap_or("");
        let mut size = if asked > 0.0 {
            asked
        } else if field.tall {
            10.0
        } else {
            (h * 0.65).clamp(4.0, 12.0)
        };
        if field.tall {
            pen.layout.set_width(((w - 4.0).max(1.0) * f64::from(pango::SCALE)) as i32);
            pen.layout.set_wrap(pango::WrapMode::WordChar);
            pen.layout.set_alignment(match align {
                1 => pango::Alignment::Center,
                2 => pango::Alignment::Right,
                _ => pango::Alignment::Left,
            });
        }
        let (mut wide, mut high) = pen.set(words, size);
        // A size the form leaves open is made to fit. These letters stand taller
        // than the form's own, so a box of several lines may go a little smaller
        // than asked rather than lose its last line
        let smallest = if asked <= 0.0 { 4.0 } else if field.tall { asked * 0.7 } else { asked };
        while size > smallest && (high > h - 2.0 || (asked <= 0.0 && !field.tall && wide > w - 4.0)) {
            size = (size - 0.5).max(smallest);
            (wide, high) = pen.set(words, size);
        }
        let (x, y) = if field.tall { (2.0, 2.0) } else { (across(wide).max(2.0), (h - high) / 2.0) };
        pen.outline(&mut out, x, y, h);
    }
    out.push_str("Q\n");
    out
}

/// `drawing` in place of the writing in an appearance, keeping the box's own
/// background and border
fn splice(old: &[u8], drawing: &str) -> Vec<u8> {
    let find = |what: &[u8]| old.windows(what.len()).position(|w| w == what);
    let start = find(b"/Tx BMC");
    let end = old.windows(3).rposition(|w| w == b"EMC");
    match (start, end) {
        (Some(start), Some(end)) if end > start => [&old[..start + 7], b"\n", drawing.as_bytes(), &old[end..]].concat(),
        _ => format!("/Tx BMC\n{drawing}EMC\n").into_bytes(),
    }
}

/// Draws one field into the update
fn redraw_one(file: &mut IncrementalDocument, pen: &Pen, field: &Written) -> Option<()> {
    let doc = file.get_prev_documents();
    let widget = doc.get_dictionary(field.widget).ok()?;
    let form = doc.catalog().ok()?.get(b"AcroForm").ok().and_then(|f| doc.dereference(f).ok()).and_then(|f| f.1.as_dict().ok());
    let from_form = |key: &[u8]| inherited(doc, widget, key).or_else(|| form.and_then(|f| f.get(key).ok()));
    let appearance = from_form(b"DA").and_then(|d| d.as_str().ok()).map(|d| String::from_utf8_lossy(d).into_owned()).unwrap_or_default();
    let align = from_form(b"Q").and_then(|q| q.as_i64().ok()).unwrap_or(0);

    let normal = widget.get(b"AP").ok().and_then(|a| doc.dereference(a).ok()).and_then(|a| a.1.as_dict().ok()).and_then(|a| a.get(b"N").ok()).and_then(|n| n.as_reference().ok());
    let stream = normal.and_then(|id| doc.get_object(id).ok()).and_then(|o| o.as_stream().ok());
    let box_of = |d: &Dictionary, key: &[u8]| -> Option<(f64, f64)> {
        let r = d.get(key).ok()?.as_array().ok()?;
        (r.len() == 4).then(|| ((number(&r[2]) - number(&r[0])).abs(), (number(&r[3]) - number(&r[1])).abs()))
    };
    match (normal, stream) {
        (Some(id), Some(stream)) => {
            let (w, h) = box_of(&stream.dict, b"BBox")?;
            let old = if stream.dict.has(b"Filter") { stream.decompressed_content().ok()? } else { stream.content.clone() };
            let new = splice(&old, &drawing(pen, field, w, h, &appearance, align));
            let mut stream = stream.clone();
            stream.set_plain_content(new);
            let _ = stream.compress();
            file.new_document.set_object(id, stream);
        }
        // A box never drawn
        _ => {
            let (w, h) = box_of(widget, b"Rect")?;
            let content = splice(b"", &drawing(pen, field, w, h, &appearance, align));
            let box_ = vec![0.into(), 0.into(), Object::Real(w), Object::Real(h)];
            let mut stream = Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => box_ }, content);
            let _ = stream.compress();
            let id = file.new_document.add_object(stream);
            file.opt_clone_object_to_new_document(field.widget).ok()?;
            let widget = file.new_document.get_object_mut(field.widget).ok()?.as_dict_mut().ok()?;
            widget.set("AP", dictionary! { "N" => Object::Reference(id) });
        }
    }
    Some(())
}

/// The whole file with the fields of `names` that need it drawn again, or
/// nothing if none does
pub(super) fn redraw(bytes: Vec<u8>, password: Option<&str>, names: &BTreeSet<String>) -> Option<Vec<u8>> {
    let options = LoadOptions { password: password.map(String::from), ..Default::default() };
    let doc = Document::load_mem_with_options(&bytes, options).ok()?;
    let all: Vec<Written> = doc
        .page_iter()
        .filter_map(|page| doc.get_dictionary(page).ok()?.get(b"Annots").ok().and_then(|a| doc.dereference(a).ok()).and_then(|a| a.1.as_array().ok()))
        .flatten()
        .filter_map(|annot| written(&doc, annot.as_reference().ok()?))
        .collect();
    let wrong = |field: &Written| field.lines.iter().any(|l| needs_shaping(l));
    if !all.iter().any(|f| names.contains(&f.name) && wrong(f)) {
        return None;
    }
    // A form that asks each viewer to draw its fields would have ours thrown
    // away, so every field with something in it is drawn and the asking ended
    let catalog = doc.trailer.get(b"Root").and_then(Object::as_reference).ok()?;
    let form = doc.catalog().ok()?.get(b"AcroForm").ok()?;
    let (form_id, form) = doc.dereference(form).ok()?;
    let form = form.as_dict().ok()?.clone();
    let asks = form.get(b"NeedAppearances").and_then(Object::as_bool).unwrap_or(false);

    let pen = Pen::new()?;
    let mut file = IncrementalDocument::create_from(bytes, doc);
    for field in &all {
        let drawn = if asks { field.lines.iter().any(|l| !l.is_empty()) } else { names.contains(&field.name) && wrong(field) };
        if drawn {
            redraw_one(&mut file, &pen, field)?;
        }
    }
    if asks {
        let mut form = form;
        form.set("NeedAppearances", false);
        match form_id {
            Some(id) => file.new_document.set_object(id, form),
            None => {
                file.opt_clone_object_to_new_document(catalog).ok()?;
                file.new_document.get_object_mut(catalog).ok()?.as_dict_mut().ok()?.set("AcroForm", form);
            }
        }
    }
    let mut out = Vec::new();
    file.save_to(&mut out).ok()?;
    Some(out)
}
