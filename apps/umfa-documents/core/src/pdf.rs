//! One open PDF. Places are in points from the top left of the page as it is
//! stored; turning the view is worked out here, so the screens need not know.

mod forms;
mod marks;
mod shaped;
pub use forms::{Control, Field, Fill};
pub use marks::{Change, Mark, Shade};

use poppler::ffi;
use glib::translate::ToGlibPtr;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::CStr;
use std::f64::consts::PI;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `area` of a page `size` big, after `turns` quarter turns to the right
pub fn turned(area: Area, size: (f64, f64), turns: u8) -> Area {
    let ((w, h), Area { x, y, w: aw, h: ah }) = (size, area);
    match turns % 4 {
        1 => Area { x: h - y - ah, y: x, w: ah, h: aw },
        2 => Area { x: w - x - aw, y: h - y - ah, w: aw, h: ah },
        3 => Area { x: y, y: w - x - aw, w: ah, h: aw },
        _ => area,
    }
}

/// The place on the stored page that is at `point` on the turned one
pub fn unturned(point: (f64, f64), size: (f64, f64), turns: u8) -> (f64, f64) {
    let ((x, y), (w, h)) = (point, size);
    match turns % 4 {
        1 => (y, h - x),
        2 => (w - x, h - y),
        3 => (w - y, x),
        _ => point,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A page, from 0
    Page(usize),
    /// An address on the web, or to write to
    Web(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Heading {
    pub title: String,
    pub level: u8,
    pub page: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Needs a password, or the one given is wrong
    Password,
    Gone,
    Broken,
}

/// A page drawn, four bytes a pixel: blue, green, red, unused
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

impl Picture {
    /// As a BMP file, which Qt reads and which takes no time to write
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let size = self.pixels.len() as u32;
        let mut head = Vec::with_capacity(54);
        head.extend(b"BM");
        for number in [54 + size, 0, 54, 40, self.width as u32, -self.height as u32] {
            head.extend(number.to_le_bytes());
        }
        head.extend(1u16.to_le_bytes());
        head.extend(32u16.to_le_bytes());
        for number in [0, size, 2835, 2835, 0, 0u32] {
            head.extend(number.to_le_bytes());
        }
        let mut file = std::fs::File::create(path)?;
        file.write_all(&head)?;
        file.write_all(&self.pixels)
    }
}

/// Only these are opened from a document: nothing on this computer is run
fn safe_address(address: &str) -> bool {
    let low = address.to_ascii_lowercase();
    ["https://", "http://", "mailto:"].iter().any(|start| low.starts_with(start))
}

pub struct Pdf {
    document: poppler::Document,
    sizes: Vec<(f64, f64)>,
    /// It took a password to open
    pub protected: bool,
    /// It is a form with something to fill in
    pub fillable: bool,
    password: Option<String>,
    /// Fields filled with writing that Poppler draws wrongly, by name
    misdrawn: RefCell<BTreeSet<String>>,
}

impl Pdf {
    pub fn open(path: &Path, password: Option<&str>) -> Result<Pdf, Refused> {
        if !path.is_file() {
            return Err(Refused::Gone);
        }
        let full = std::path::absolute(path).map_err(|_| Refused::Gone)?;
        let address = glib::filename_to_uri(full, None).map_err(|_| Refused::Gone)?;
        let document = poppler::Document::from_file(&address, password).map_err(|e| match e.kind::<poppler::Error>() {
            Some(poppler::Error::Encrypted) => Refused::Password,
            _ => Refused::Broken,
        })?;
        let sizes: Vec<(f64, f64)> = (0..document.n_pages()).map(|i| document.page(i).map(|p| p.size()).unwrap_or((595.0, 842.0))).collect();
        if sizes.is_empty() {
            return Err(Refused::Broken);
        }
        let mut pdf = Pdf { document, sizes, protected: password.is_some(), fillable: false, password: password.map(String::from), misdrawn: Default::default() };
        pdf.fillable = pdf.has_fields();
        Ok(pdf)
    }

    pub fn pages(&self) -> usize {
        self.sizes.len()
    }

    /// In points, as stored
    pub fn size(&self, page: usize) -> (f64, f64) {
        self.sizes.get(page).copied().unwrap_or((595.0, 842.0))
    }

    fn page(&self, page: usize) -> Option<poppler::Page> {
        self.document.page(i32::try_from(page).ok()?)
    }

    /// The page `width` pixels across, after `turns` quarter turns
    pub fn draw(&self, page: usize, width: i32, turns: u8) -> Option<Picture> {
        let (w, h) = self.size(page);
        let across = if turns % 2 == 1 { h } else { w };
        let down = if turns % 2 == 1 { w } else { h };
        let scale = f64::from(width) / across;
        let height = ((down * scale).round() as i32).clamp(1, 8000);
        let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, width, height).ok()?;
        {
            let context = cairo::Context::new(&surface).ok()?;
            context.set_source_rgb(1.0, 1.0, 1.0);
            context.paint().ok()?;
            let (x, y, angle) = match turns % 4 {
                1 => (width, 0, PI / 2.0),
                2 => (width, height, PI),
                3 => (0, height, -PI / 2.0),
                _ => (0, 0, 0.0),
            };
            context.translate(x.into(), y.into());
            context.rotate(angle);
            context.scale(scale, scale);
            self.page(page)?.render(&context);
        }
        surface.flush();
        let pixels = surface.data().ok()?.to_vec();
        Some(Picture { width, height, pixels })
    }

    /// Where `term` is on a page, whatever its capitals
    pub fn find(&self, page: usize, term: &str) -> Vec<Area> {
        let Some(found) = self.page(page) else { return Vec::new() };
        let h = self.size(page).1;
        // Poppler counts these from the bottom of the page
        found.find_text(term).iter().map(|r| Area { x: r.x1(), y: h - r.y2(), w: r.x2() - r.x1(), h: r.y2() - r.y1() }).collect()
    }

    /// The text from one point to another, and where to shade it
    pub fn select(&self, page: usize, from: (f64, f64), to: (f64, f64)) -> (String, Vec<Area>) {
        /// The shading comes in whole units, so it is asked for larger
        const FINER: f64 = 4.0;
        let Some(on) = self.page(page) else { return Default::default() };
        let mut span = poppler::Rectangle::new();
        span.set_x1(from.0);
        span.set_y1(from.1);
        span.set_x2(to.0);
        span.set_y2(to.1);
        let text = on.selected_text(poppler::SelectionStyle::Glyph, &mut span).map(|t| t.to_string()).unwrap_or_default();
        let areas: Vec<Area> = on
            .selected_region(FINER, poppler::SelectionStyle::Glyph, &mut span)
            .map(|region| {
                (0..region.num_rectangles())
                    .map(|i| region.rectangle(i))
                    .map(|r| Area { x: f64::from(r.x()) / FINER, y: f64::from(r.y()) / FINER, w: f64::from(r.width()) / FINER, h: f64::from(r.height()) / FINER })
                    .collect()
            })
            .unwrap_or_default();
        // Dragged over blank paper below the text, Poppler gives the last line
        let (high, low) = (from.1.min(to.1), from.1.max(to.1));
        if !areas.iter().any(|a| a.y <= low && a.y + a.h >= high) {
            return Default::default();
        }
        (text, areas)
    }

    /// Where a link or a heading leads. `action` must be one of Poppler's
    unsafe fn target(&self, action: *const ffi::PopplerAction) -> Option<Target> {
        if action.is_null() {
            return None;
        }
        match (*action).type_ {
            ffi::POPPLER_ACTION_GOTO_DEST => {
                let dest = (*action).goto_dest.dest;
                if dest.is_null() {
                    return None;
                }
                let number = if (*dest).type_ == ffi::POPPLER_DEST_NAMED && !(*dest).named_dest.is_null() {
                    let name = CStr::from_ptr((*dest).named_dest).to_string_lossy();
                    let found = self.document.find_dest(&name)?;
                    let raw: *const ffi::PopplerDest = found.to_glib_none().0;
                    (*raw).page_num
                } else {
                    (*dest).page_num
                };
                // Counted from 1
                let page = usize::try_from(number).ok()?.checked_sub(1)?;
                (page < self.pages()).then_some(Target::Page(page))
            }
            ffi::POPPLER_ACTION_URI => {
                let address = (*action).uri.uri;
                if address.is_null() {
                    return None;
                }
                let address = CStr::from_ptr(address).to_string_lossy().into_owned();
                safe_address(&address).then_some(Target::Web(address))
            }
            // Scripts, programs to start and the like are left alone
            _ => None,
        }
    }

    pub fn links(&self, page: usize) -> Vec<(Area, Target)> {
        let Some(on) = self.page(page) else { return Vec::new() };
        let h = self.size(page).1;
        on.link_mapping()
            .iter()
            .filter_map(|mapping| {
                let raw: *const ffi::PopplerLinkMapping = mapping.to_glib_none().0;
                // SAFETY: Poppler's own structure, alive as long as `mapping`
                unsafe {
                    let r = (*raw).area;
                    let area = Area { x: r.x1, y: h - r.y2, w: r.x2 - r.x1, h: r.y2 - r.y1 };
                    Some((area, self.target((*raw).action)?))
                }
            })
            .collect()
    }

    /// The file's own table of contents, where it has one
    pub fn contents(&self) -> Vec<Heading> {
        let mut found = Vec::new();
        // SAFETY: the iterator is freed once walked; Poppler gives none for a
        // file without contents
        unsafe {
            let top = ffi::poppler_index_iter_new(self.document.to_glib_none().0);
            if !top.is_null() {
                self.walk(top, 0, &mut found);
                ffi::poppler_index_iter_free(top);
            }
        }
        found
    }

    unsafe fn walk(&self, at: *mut ffi::PopplerIndexIter, level: u8, found: &mut Vec<Heading>) {
        /// A damaged or hostile file cannot make the list endless
        const MOST: usize = 2000;
        loop {
            let action = ffi::poppler_index_iter_get_action(at);
            if !action.is_null() {
                let title = (*action).any.title;
                if !title.is_null() && found.len() < MOST {
                    let title = CStr::from_ptr(title).to_string_lossy().trim().to_string();
                    let page = match self.target(action) {
                        Some(Target::Page(page)) => Some(page),
                        _ => None,
                    };
                    found.push(Heading { title, level, page });
                }
                ffi::poppler_action_free(action);
            }
            let below = ffi::poppler_index_iter_get_child(at);
            if !below.is_null() {
                if level < 8 && found.len() < MOST {
                    self.walk(below, level + 1, found);
                }
                ffi::poppler_index_iter_free(below);
            }
            if ffi::poppler_index_iter_next(at) == 0 {
                return;
            }
        }
    }

    /// A copy without the password, for the printing system, which has none
    pub fn copy_for_printing(&self, to: &Path) -> Result<(), cairo::Error> {
        let (w, h) = self.size(0);
        let surface = cairo::PdfSurface::new(w, h, to)?;
        for page in 0..self.pages() {
            let (w, h) = self.size(page);
            surface.set_size(w, h)?;
            let context = cairo::Context::new(&surface)?;
            if let Some(page) = self.page(page) {
                page.render_for_printing(&context);
            }
            context.show_page()?;
        }
        surface.finish();
        surface.status()
    }
}

#[cfg(test)]
pub(crate) use forms::tests::form as forms_sample;
#[cfg(test)]
pub(crate) mod tests;
