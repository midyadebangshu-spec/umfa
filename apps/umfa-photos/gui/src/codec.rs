//! Picture files, through cpp/codec.cpp

use std::ffi::{c_char, c_int, c_void, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use umfa_photos_core::edit::Picture;

extern "C" {
    fn umfa_photos_load(path: *const c_char, into: *mut c_void, take: extern "C" fn(*mut c_void, *const u8, c_int, c_int, c_int)) -> bool;
    fn umfa_photos_save(rgba: *const u8, width: c_int, height: c_int, path: *const c_char, format: *const c_char) -> bool;
}

/// Copies the rows out, without what Qt puts between them
extern "C" fn take(into: *mut c_void, bits: *const u8, width: c_int, height: c_int, stride: c_int) {
    // Safety: `into` is the picture `load` made below, and Qt keeps the bits
    // until this returns
    unsafe {
        let picture = &mut *into.cast::<Picture>();
        let (width, height, stride) = (width as usize, height as usize, stride as usize);
        picture.width = width as u32;
        picture.height = height as u32;
        picture.rgba.reserve_exact(width * height * 4);
        for y in 0..height {
            picture.rgba.extend_from_slice(std::slice::from_raw_parts(bits.add(y * stride), width * 4));
        }
    }
}

fn name(path: &Path) -> Option<CString> {
    CString::new(path.as_os_str().as_bytes()).ok()
}

pub fn load(path: &Path) -> Option<Picture> {
    let path = name(path)?;
    let mut picture = Picture { width: 0, height: 0, rgba: Vec::new() };
    // Safety: the name is a C string, and `take` is given this picture
    let read = unsafe { umfa_photos_load(path.as_ptr(), std::ptr::from_mut(&mut picture).cast(), take) };
    read.then_some(picture)
}

pub fn save(picture: &Picture, path: &Path, kind: &str) -> bool {
    let (Some(path), Ok(kind)) = (name(path), CString::new(kind)) else { return false };
    if picture.rgba.len() != picture.width as usize * picture.height as usize * 4 {
        return false;
    }
    // Safety: the length was checked against the size just above
    unsafe { umfa_photos_save(picture.rgba.as_ptr(), picture.width as c_int, picture.height as c_int, path.as_ptr(), kind.as_ptr()) }
}
