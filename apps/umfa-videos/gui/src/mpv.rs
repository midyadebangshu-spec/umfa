//! The little of libmpv the player uses, declared here rather than taken from a
//! crate that would have to be downloaded. See mpv/client.h.

use std::ffi::{c_char, c_int, c_void, CStr, CString};

enum Handle {}

#[repr(C)]
struct Event {
    id: c_int,
    error: c_int,
    reply: u64,
    data: *mut c_void,
}

#[repr(C)]
struct EndFile {
    reason: c_int,
    error: c_int,
}

const NONE: c_int = 0;
const END_FILE: c_int = 7;
const FILE_LOADED: c_int = 8;
const ENDED_IN_ERROR: c_int = 4;

extern "C" {
    fn mpv_create() -> *mut Handle;
    fn mpv_initialize(mpv: *mut Handle) -> c_int;
    fn mpv_set_option_string(mpv: *mut Handle, name: *const c_char, value: *const c_char) -> c_int;
    fn mpv_set_property_string(mpv: *mut Handle, name: *const c_char, value: *const c_char) -> c_int;
    fn mpv_get_property_string(mpv: *mut Handle, name: *const c_char) -> *mut c_char;
    fn mpv_free(data: *mut c_void);
    fn mpv_command(mpv: *mut Handle, args: *const *const c_char) -> c_int;
    fn mpv_wait_event(mpv: *mut Handle, timeout: f64) -> *mut Event;
    fn mpv_error_string(error: c_int) -> *const c_char;
}

pub enum Happened {
    Loaded,
    Failed(String),
}

/// One player. It lives as long as the program: the screen draws from it until
/// the very end, so it is never taken down.
pub struct Mpv(*mut Handle);

fn c(text: &[u8]) -> CString {
    // A name with a zero byte in it cannot exist
    CString::new(text).unwrap_or_default()
}

impl Mpv {
    pub fn new(options: &[(&str, &str)]) -> Option<Mpv> {
        // SAFETY: the handle is checked before use, and every string is a CString
        unsafe {
            let mpv = mpv_create();
            if mpv.is_null() {
                return None;
            }
            for (name, value) in options {
                mpv_set_option_string(mpv, c(name.as_bytes()).as_ptr(), c(value.as_bytes()).as_ptr());
            }
            (mpv_initialize(mpv) >= 0).then_some(Mpv(mpv))
        }
    }

    pub fn address(&self) -> u64 {
        self.0 as u64
    }

    pub fn set(&self, name: &str, value: &str) {
        // SAFETY: a live handle and two CStrings
        unsafe { mpv_set_property_string(self.0, c(name.as_bytes()).as_ptr(), c(value.as_bytes()).as_ptr()) };
    }

    pub fn get(&self, name: &str) -> Option<String> {
        // SAFETY: the string is mpv's until freed, and is copied before that
        unsafe {
            let value = mpv_get_property_string(self.0, c(name.as_bytes()).as_ptr());
            if value.is_null() {
                return None;
            }
            let copy = CStr::from_ptr(value).to_string_lossy().into_owned();
            mpv_free(value.cast());
            Some(copy)
        }
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        self.get(name)?.parse().ok()
    }

    pub fn flag(&self, name: &str) -> bool {
        self.get(name).as_deref() == Some("yes")
    }

    pub fn command(&self, args: &[&[u8]]) {
        let strings: Vec<CString> = args.iter().map(|a| c(a)).collect();
        let mut pointers: Vec<*const c_char> = strings.iter().map(|s| s.as_ptr()).collect();
        pointers.push(std::ptr::null());
        // SAFETY: a list of live strings ending in null, as mpv asks
        unsafe { mpv_command(self.0, pointers.as_ptr()) };
    }

    /// What has happened since the last look
    pub fn events(&self) -> Vec<Happened> {
        let mut happened = Vec::new();
        loop {
            // SAFETY: the event is valid until the next call, and only read here
            unsafe {
                let event = &*mpv_wait_event(self.0, 0.0);
                match event.id {
                    NONE => return happened,
                    FILE_LOADED => happened.push(Happened::Loaded),
                    END_FILE => {
                        let end = &*event.data.cast::<EndFile>();
                        if end.reason == ENDED_IN_ERROR {
                            let why = CStr::from_ptr(mpv_error_string(end.error)).to_string_lossy().into_owned();
                            happened.push(Happened::Failed(why));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
