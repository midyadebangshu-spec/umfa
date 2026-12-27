//! The fields of a form, and filling them in. Scripts in a form are not run, so
//! nothing is worked out for the person: a total has to be typed like the rest.

use super::{shaped::needs_shaping, Area, Pdf};
use glib::translate::ToGlibPtr;
use poppler::ffi;
use std::ffi::{c_char, CStr, CString};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// One line of text
    Line,
    /// Several lines
    Lines,
    Password,
    Tick,
    /// One of a group
    Radio,
    /// A list that drops down
    Drop,
    /// A list that is always open on the page
    List,
}

/// A field that can be filled in
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The file's own number for it
    pub id: i32,
    pub control: Control,
    pub area: Area,
    /// What is written in it, or in a drop-down that may be typed in
    pub text: String,
    /// Ticked
    pub on: bool,
    pub options: Vec<String>,
    /// Which options are chosen
    pub chosen: Vec<usize>,
    /// The most letters it takes, or 0 for any number
    pub most: usize,
    /// A drop-down in which one may also type
    pub typed: bool,
    /// More than one option may be chosen
    pub several: bool,
    /// The form's own words for it
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fill {
    Text(String),
    Tick(bool),
    /// Which of the options
    Choose(Vec<usize>),
}

/// Poppler's text, which is ours to free
unsafe fn taken(text: *mut c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    let words = CStr::from_ptr(text).to_string_lossy().into_owned();
    glib::ffi::g_free(text.cast());
    words
}

/// What `field` is, or nothing for one that is not filled in by hand
unsafe fn read(field: *mut ffi::PopplerFormField, area: Area) -> Option<Field> {
    let mut found = Field { id: ffi::poppler_form_field_get_id(field), control: Control::Line, area, text: String::new(), on: false, options: Vec::new(), chosen: Vec::new(), most: 0, typed: false, several: false, label: String::new() };
    match ffi::poppler_form_field_get_field_type(field) {
        ffi::POPPLER_FORM_FIELD_TEXT => {
            found.control = if ffi::poppler_form_field_text_is_password(field) != 0 {
                Control::Password
            } else if ffi::poppler_form_field_text_get_text_type(field) == ffi::POPPLER_FORM_TEXT_MULTILINE {
                Control::Lines
            } else {
                Control::Line
            };
            // PDF writes a new line as a carriage return
            found.text = taken(ffi::poppler_form_field_text_get_text(field)).replace("\r\n", "\n").replace('\r', "\n");
            found.most = usize::try_from(ffi::poppler_form_field_text_get_max_len(field)).unwrap_or(0);
        }
        ffi::POPPLER_FORM_FIELD_BUTTON => {
            found.control = match ffi::poppler_form_field_button_get_button_type(field) {
                ffi::POPPLER_FORM_BUTTON_CHECK => Control::Tick,
                ffi::POPPLER_FORM_BUTTON_RADIO => Control::Radio,
                // A button to press does something: scripts, sending away
                _ => return None,
            };
            found.on = ffi::poppler_form_field_button_get_state(field) != 0;
        }
        ffi::POPPLER_FORM_FIELD_CHOICE => {
            let drop = ffi::poppler_form_field_choice_get_choice_type(field) == ffi::POPPLER_FORM_CHOICE_COMBO;
            found.control = if drop { Control::Drop } else { Control::List };
            found.typed = drop && ffi::poppler_form_field_choice_is_editable(field) != 0;
            found.several = !drop && ffi::poppler_form_field_choice_can_select_multiple(field) != 0;
            for i in 0..ffi::poppler_form_field_choice_get_n_items(field) {
                found.options.push(taken(ffi::poppler_form_field_choice_get_item(field, i)));
                if ffi::poppler_form_field_choice_is_item_selected(field, i) != 0 {
                    found.chosen.push(i as usize);
                }
            }
            if found.typed {
                found.text = taken(ffi::poppler_form_field_choice_get_text(field));
                if found.text.is_empty() {
                    found.text = found.chosen.first().and_then(|&i| found.options.get(i)).cloned().unwrap_or_default();
                }
            }
        }
        _ => return None,
    }
    found.label = taken(ffi::poppler_form_field_get_alternate_ui_name(field));
    if found.label.is_empty() {
        found.label = taken(ffi::poppler_form_field_get_partial_name(field));
    }
    Some(found)
}

impl Pdf {
    /// Runs `with` over the page's fields that can be changed
    fn each_field(&self, page: usize, mut with: impl FnMut(*mut ffi::PopplerFormField, Field)) {
        let Some(on) = self.page(page) else { return };
        let h = self.size(page).1;
        // SAFETY: the list is Poppler's own, with its fields, and freed once
        // gone through
        unsafe {
            let list = ffi::poppler_page_get_form_field_mapping(on.to_glib_none().0);
            let mut at = list;
            while !at.is_null() {
                let mapping = &*((*at).data as *const ffi::PopplerFormFieldMapping);
                let r = mapping.area;
                let area = Area { x: r.x1.min(r.x2), y: h - r.y1.max(r.y2), w: (r.x2 - r.x1).abs(), h: (r.y2 - r.y1).abs() };
                if ffi::poppler_form_field_is_read_only(mapping.field) == 0 && area.w >= 1.0 && area.h >= 1.0 {
                    if let Some(field) = read(mapping.field, area) {
                        with(mapping.field, field);
                    }
                }
                at = (*at).next;
            }
            ffi::poppler_page_free_form_field_mapping(list);
        }
    }

    /// The fields of a page in the order they are read: by rows, left to right
    pub fn fields(&self, page: usize) -> Vec<Field> {
        let mut found = Vec::new();
        self.each_field(page, |_, field| found.push(field));
        found.sort_by(|a: &Field, b| a.area.y.total_cmp(&b.area.y));
        // Fields side by side are seldom at exactly the same height
        let mut row = (0, f64::MIN);
        let mut rows: Vec<(usize, Field)> = found
            .into_iter()
            .map(|field| {
                if field.area.y > row.1 {
                    row = (row.0 + 1, field.area.y + field.area.h / 2.0);
                }
                (row.0, field)
            })
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.area.x.total_cmp(&b.1.area.x)));
        rows.into_iter().map(|(_, field)| field).collect()
    }

    /// Whether any page has a field to fill in
    pub(super) fn has_fields(&self) -> bool {
        (0..self.pages()).any(|page| {
            let mut any = false;
            self.each_field(page, |_, _| any = true);
            any
        })
    }

    /// A form that only Adobe's programs can show (XFA): all Poppler has of it
    /// is the page that says so
    pub fn unfillable(&self) -> bool {
        !self.fillable && self.page(0).and_then(|p| p.text()).is_some_and(|text| {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            text.contains("Please wait") && text.contains("may not be able to display")
        })
    }

    /// Fills one field. False if it already held that, or cannot
    pub fn fill(&self, page: usize, id: i32, fill: &Fill) -> bool {
        let mut done = false;
        self.each_field(page, |at, field| {
            let mut wrong = false;
            if field.id != id || done {
                return;
            }
            // SAFETY: `at` is alive for as long as this is run for it
            unsafe {
                match (fill, field.control) {
                    (Fill::Text(words), Control::Line | Control::Lines | Control::Password | Control::Drop) => {
                        if field.control == Control::Drop && !field.typed {
                            return;
                        }
                        let most = if field.most == 0 { usize::MAX } else { field.most };
                        let words: String = words.chars().take(most).collect();
                        let Ok(c_words) = CString::new(words.as_str()) else { return };
                        if words == field.text {
                            return;
                        }
                        wrong = needs_shaping(&words);
                        if field.control == Control::Drop {
                            ffi::poppler_form_field_choice_set_text(at, c_words.as_ptr());
                        } else {
                            ffi::poppler_form_field_text_set_text(at, c_words.as_ptr());
                        }
                    }
                    // One of a group is left by choosing another
                    (Fill::Tick(on), Control::Tick) if *on != field.on => ffi::poppler_form_field_button_set_state(at, i32::from(*on)),
                    (Fill::Tick(true), Control::Radio) if !field.on => ffi::poppler_form_field_button_set_state(at, 1),
                    (Fill::Choose(which), Control::Drop | Control::List) => {
                        let mut which: Vec<usize> = which.iter().copied().filter(|&i| i < field.options.len()).collect();
                        which.sort_unstable();
                        which.dedup();
                        if !field.several {
                            which.truncate(1);
                        }
                        if which == field.chosen {
                            return;
                        }
                        // A list box shows all its choices, a drop-down the one
                        wrong = match field.control {
                            Control::List => field.options.iter().any(|o| needs_shaping(o)),
                            _ => which.iter().any(|&i| needs_shaping(&field.options[i])),
                        };
                        ffi::poppler_form_field_choice_unselect_all(at);
                        for i in which {
                            if field.several {
                                ffi::poppler_form_field_choice_toggle_item(at, i as i32);
                            } else {
                                ffi::poppler_form_field_choice_select_item(at, i as i32);
                            }
                        }
                    }
                    _ => return,
                }
            }
            done = true;
            if wrong {
                // SAFETY: as above
                let name = unsafe { taken(ffi::poppler_form_field_get_name(at)) };
                self.misdrawn.borrow_mut().insert(name);
            }
        });
        done
    }
}

#[cfg(test)]
pub(crate) mod tests;
