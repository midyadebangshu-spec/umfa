//! Marks on a page: highlights and the like, notes, drawings. They are the
//! PDF's own annotations, so other viewers show them too. No name is written
//! into the file.

use super::{Area, Fill, Pdf};
use glib::translate::ToGlibPtr;
use poppler::ffi;
use std::f64::consts::PI;
use std::ffi::{CStr, CString};
use std::io;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// The pen, in points
const PEN: f64 = 2.0;
/// Pixels drawn for each point of a drawing, at most
const FINE: f64 = 2.0;
/// And in all. Poppler stores the picture uncompressed, four bytes a pixel
const PIXELS: f64 = 400_000.0;
/// How big a note's marker is, in points
const NOTE: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shade {
    Highlight,
    Underline,
    Strike,
}

/// One change to the file. Places are in points from the top left of the page
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Text { page: usize, shade: Shade, areas: Vec<Area>, colour: [u8; 3] },
    Note { page: usize, at: (f64, f64), words: String, colour: [u8; 3] },
    Reword { page: usize, mark: usize, words: String },
    Draw { page: usize, points: Vec<(f64, f64)>, colour: [u8; 3] },
    Erase { page: usize, mark: usize },
    /// A form's field, by the file's number for it
    Fill { page: usize, id: i32, fill: Fill },
}

impl Change {
    pub fn page(&self) -> usize {
        match self {
            Change::Text { page, .. } | Change::Note { page, .. } | Change::Reword { page, .. } | Change::Draw { page, .. } | Change::Erase { page, .. } | Change::Fill { page, .. } => *page,
        }
    }
}

/// A mark that is on a page
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// Which it is among all the page's annotations
    pub number: usize,
    /// "highlight", "underline", "strike", "note", "drawing" or "other"
    pub kind: &'static str,
    pub words: String,
    pub areas: Vec<Area>,
}

fn colour_of(colour: [u8; 3]) -> ffi::PopplerColor {
    let wide = |c: u8| u16::from(c) * 257;
    ffi::PopplerColor { red: wide(colour[0]), green: wide(colour[1]), blue: wide(colour[2]) }
}

/// Only what a person marks: never links, form fields or the like
fn kind_of(annot: ffi::PopplerAnnotType) -> Option<&'static str> {
    Some(match annot {
        ffi::POPPLER_ANNOT_HIGHLIGHT => "highlight",
        ffi::POPPLER_ANNOT_UNDERLINE | ffi::POPPLER_ANNOT_SQUIGGLY => "underline",
        ffi::POPPLER_ANNOT_STRIKE_OUT => "strike",
        ffi::POPPLER_ANNOT_TEXT => "note",
        ffi::POPPLER_ANNOT_STAMP | ffi::POPPLER_ANNOT_INK => "drawing",
        ffi::POPPLER_ANNOT_FREE_TEXT | ffi::POPPLER_ANNOT_LINE | ffi::POPPLER_ANNOT_SQUARE | ffi::POPPLER_ANNOT_CIRCLE => "other",
        _ => return None,
    })
}

impl Pdf {
    /// `area` as PDF counts it, from the bottom of the page
    fn upward(&self, page: usize, area: Area) -> ffi::PopplerRectangle {
        let h = self.size(page).1;
        ffi::PopplerRectangle { x1: area.x, y1: h - area.y - area.h, x2: area.x + area.w, y2: h - area.y }
    }

    /// Runs `with` over the page's annotations, numbered as Poppler lists them
    fn annotations(&self, page: usize, mut with: impl FnMut(usize, &ffi::PopplerAnnotMapping)) {
        let Some(on) = self.page(page) else { return };
        // SAFETY: the list is Poppler's own, and freed once gone through
        unsafe {
            let list = ffi::poppler_page_get_annot_mapping(on.to_glib_none().0);
            let mut at = list;
            let mut number = 0;
            while !at.is_null() {
                with(number, &*((*at).data as *const ffi::PopplerAnnotMapping));
                at = (*at).next;
                number += 1;
            }
            ffi::poppler_page_free_annot_mapping(list);
        }
    }

    pub fn marks(&self, page: usize) -> Vec<Mark> {
        let h = self.size(page).1;
        let mut found = Vec::new();
        self.annotations(page, |number, mapping| {
            // SAFETY: `mapping.annot` is alive as long as the list
            unsafe {
                let annot = mapping.annot;
                let Some(kind) = kind_of(ffi::poppler_annot_get_annot_type(annot)) else { return };
                let words = ffi::poppler_annot_get_contents(annot);
                let said = if words.is_null() { String::new() } else { CStr::from_ptr(words).to_string_lossy().into_owned() };
                glib::ffi::g_free(words.cast());
                let r = mapping.area;
                let mut areas = Vec::new();
                if matches!(kind, "highlight" | "underline" | "strike") {
                    // Line by line, rather than the box round them all
                    let quads = ffi::poppler_annot_text_markup_get_quadrilaterals(annot.cast());
                    if !quads.is_null() {
                        let first = (*quads).data as *const ffi::PopplerQuadrilateral;
                        for i in 0..(*quads).len as usize {
                            let q = &*first.add(i);
                            let across = [q.p1.x, q.p2.x, q.p3.x, q.p4.x];
                            let up = [q.p1.y, q.p2.y, q.p3.y, q.p4.y];
                            let (left, right) = (across.iter().copied().fold(f64::MAX, f64::min), across.iter().copied().fold(f64::MIN, f64::max));
                            let (low, high) = (up.iter().copied().fold(f64::MAX, f64::min), up.iter().copied().fold(f64::MIN, f64::max));
                            areas.push(Area { x: left, y: h - high, w: right - left, h: high - low });
                        }
                        glib::ffi::g_array_unref(quads);
                    }
                }
                if areas.is_empty() {
                    areas.push(Area { x: r.x1, y: h - r.y2, w: r.x2 - r.x1, h: r.y2 - r.y1 });
                }
                found.push(Mark { number, kind, words: said, areas });
            }
        });
        found
    }

    /// Makes one change. False if there was nothing to do
    pub fn change(&self, change: &Change) -> bool {
        let page = change.page();
        let Some(on) = self.page(page) else { return false };
        let document: *mut ffi::PopplerDocument = self.document.to_glib_none().0;
        // SAFETY: each new annotation is handed to the page, which keeps its
        // own hold on it, and ours is then let go
        unsafe {
            // A drawing's picture, to attach once the stamp is on the page
            let mut drawing = None;
            let added = match change {
                Change::Fill { id, fill, .. } => return self.fill(page, *id, fill),
                Change::Text { shade, areas, colour, .. } => {
                    let Some(first) = areas.first() else { return false };
                    let mut round = self.upward(page, *first);
                    let quads = glib::ffi::g_array_new(0, 0, size_of::<ffi::PopplerQuadrilateral>() as u32);
                    for area in areas {
                        let r = self.upward(page, *area);
                        round = ffi::PopplerRectangle { x1: round.x1.min(r.x1), y1: round.y1.min(r.y1), x2: round.x2.max(r.x2), y2: round.y2.max(r.y2) };
                        // Top left, top right, bottom left, bottom right
                        let point = |x, y| ffi::PopplerPoint { x, y };
                        let quad = ffi::PopplerQuadrilateral { p1: point(r.x1, r.y2), p2: point(r.x2, r.y2), p3: point(r.x1, r.y1), p4: point(r.x2, r.y1) };
                        glib::ffi::g_array_append_vals(quads, (&raw const quad).cast(), 1);
                    }
                    let make = match shade {
                        Shade::Highlight => ffi::poppler_annot_text_markup_new_highlight,
                        Shade::Underline => ffi::poppler_annot_text_markup_new_underline,
                        Shade::Strike => ffi::poppler_annot_text_markup_new_strikeout,
                    };
                    let annot = make(document, &mut round, quads);
                    glib::ffi::g_array_unref(quads);
                    ffi::poppler_annot_set_color(annot, &mut colour_of(*colour));
                    annot
                }
                Change::Note { at, words, colour, .. } => {
                    let Ok(words) = CString::new(words.as_str()) else { return false };
                    let (w, h) = self.size(page);
                    let area = Area { x: at.0.clamp(0.0, (w - NOTE).max(0.0)), y: at.1.clamp(0.0, (h - NOTE).max(0.0)), w: NOTE, h: NOTE };
                    let annot = ffi::poppler_annot_text_new(document, &mut self.upward(page, area));
                    ffi::poppler_annot_set_contents(annot, words.as_ptr());
                    ffi::poppler_annot_set_color(annot, &mut colour_of(*colour));
                    annot
                }
                Change::Draw { points, colour, .. } => {
                    let Some((area, picture)) = stroke(points, *colour) else { return false };
                    drawing = Some(picture);
                    ffi::poppler_annot_stamp_new(document, &mut self.upward(page, area))
                }
                Change::Reword { mark, words, .. } => {
                    let Ok(words) = CString::new(words.as_str()) else { return false };
                    let mut done = false;
                    self.annotations(page, |number, mapping| {
                        if number == *mark && kind_of(ffi::poppler_annot_get_annot_type(mapping.annot)).is_some() {
                            ffi::poppler_annot_set_contents(mapping.annot, words.as_ptr());
                            done = true;
                        }
                    });
                    return done;
                }
                Change::Erase { mark, .. } => {
                    let mut found: *mut ffi::PopplerAnnot = std::ptr::null_mut();
                    self.annotations(page, |number, mapping| {
                        if number == *mark && kind_of(ffi::poppler_annot_get_annot_type(mapping.annot)).is_some() {
                            found = glib::gobject_ffi::g_object_ref(mapping.annot.cast()).cast();
                        }
                    });
                    if found.is_null() {
                        return false;
                    }
                    ffi::poppler_page_remove_annot(on.to_glib_none().0, found);
                    glib::gobject_ffi::g_object_unref(found.cast());
                    return true;
                }
            };
            // So that it comes out on paper too
            ffi::poppler_annot_set_flags(added, ffi::POPPLER_ANNOT_FLAG_PRINT);
            ffi::poppler_page_add_annot(on.to_glib_none().0, added);
            let mut done = true;
            if let Some(picture) = drawing {
                let mut wrong = std::ptr::null_mut();
                done = ffi::poppler_annot_stamp_set_custom_image(added.cast(), picture.to_raw_none(), &mut wrong) != 0;
                if !done {
                    if !wrong.is_null() {
                        glib::ffi::g_error_free(wrong);
                    }
                    ffi::poppler_page_remove_annot(on.to_glib_none().0, added);
                }
            }
            glib::gobject_ffi::g_object_unref(added.cast());
            if !done {
                return false;
            }
        }
        true
    }

    /// Writes the file with its marks to `to`, which is only replaced once the
    /// whole of it is written. It takes the permissions of `like`
    pub fn save(&self, to: &Path, like: &Path) -> io::Result<()> {
        let to = std::fs::canonicalize(to).unwrap_or_else(|_| std::path::absolute(to).unwrap_or_else(|_| to.into()));
        let (Some(folder), Some(name)) = (to.parent(), to.file_name()) else { return Err(io::ErrorKind::InvalidInput.into()) };
        let half = folder.join(format!(".{}.{}.new", name.to_string_lossy(), std::process::id()));
        let written = (|| {
            // Made first, so that nobody else can read it while it is written
            std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&half)?;
            let address = glib::filename_to_uri(&half, None).map_err(io::Error::other)?;
            self.document.save(&address).map_err(io::Error::other)?;
            self.redraw_fields(&half)?;
            let mode = std::fs::metadata(like)?.permissions().mode() & 0o777;
            std::fs::set_permissions(&half, std::fs::Permissions::from_mode(mode | 0o200))?;
            std::fs::File::open(&half)?.sync_all()?;
            std::fs::rename(&half, &to)
        })();
        if written.is_err() {
            let _ = std::fs::remove_file(&half);
        }
        written
    }
}

impl Pdf {
    /// Whether any field has been filled with writing Poppler draws wrongly
    pub fn misdraws(&self) -> bool {
        !self.misdrawn.borrow().is_empty()
    }

    /// Draws those fields properly in the file just saved at `at`. It is left
    /// as Poppler wrote it if that cannot be done soundly
    fn redraw_fields(&self, at: &Path) -> io::Result<()> {
        if !self.misdraws() {
            return Ok(());
        }
        let plain = std::fs::read(at)?;
        let Some(better) = super::shaped::redraw(plain.clone(), self.password.as_deref(), &self.misdrawn.borrow()) else { return Ok(()) };
        std::fs::write(at, better)?;
        let sound = Pdf::open(at, self.password.as_deref()).is_ok_and(|p| p.pages() == self.pages());
        if !sound {
            std::fs::write(at, plain)?;
        }
        Ok(())
    }
}

/// A pen line on a clear ground, and where on the page it belongs
fn stroke(points: &[(f64, f64)], colour: [u8; 3]) -> Option<(Area, cairo::ImageSurface)> {
    let first = *points.first()?;
    let (mut low, mut high) = (first, first);
    for &(x, y) in points {
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x), high.1.max(y));
    }
    let area = Area { x: low.0 - PEN, y: low.1 - PEN, w: high.0 - low.0 + 2.0 * PEN, h: high.1 - low.1 + 2.0 * PEN };
    // However big the drawing, its picture does not make the file huge
    let fine = FINE.min((PIXELS / (area.w * area.h)).sqrt());
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, (area.w * fine).ceil() as i32, (area.h * fine).ceil() as i32).ok()?;
    {
        let context = cairo::Context::new(&surface).ok()?;
        context.scale(fine, fine);
        context.translate(-area.x, -area.y);
        context.set_source_rgb(f64::from(colour[0]) / 255.0, f64::from(colour[1]) / 255.0, f64::from(colour[2]) / 255.0);
        context.set_line_width(PEN);
        context.set_line_cap(cairo::LineCap::Round);
        context.set_line_join(cairo::LineJoin::Round);
        if points.len() == 1 {
            context.arc(first.0, first.1, PEN / 2.0, 0.0, 2.0 * PI);
            context.fill().ok()?;
        } else {
            context.move_to(first.0, first.1);
            for &(x, y) in &points[1..] {
                context.line_to(x, y);
            }
            context.stroke().ok()?;
        }
    }
    surface.flush();
    Some((area, surface))
}

#[cfg(test)]
mod tests;
