//! Word, Excel, PowerPoint and OpenDocument files are zip folders. The files
//! inside that describe the document are swapped for empty ones; everything
//! else is carried over still packed.

use crate::photo::{chunk, crc32};
use crate::*;

const CORE: &[u8] = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/"/>"#;
const APP: &[u8] = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"/>"#;
const CUSTOM: &[u8] = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties"/>"#;
const ODF: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" office:version="1.3"><office:meta/></office:document-meta>"#;

/// One white pixel
fn blank_picture() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]));
    // A zlib stream holding the two bytes of one row, not squeezed
    png.extend(chunk(b"IDAT", &[0x78, 0x01, 0x01, 0x02, 0x00, 0xFD, 0xFF, 0x00, 0xFF, 0x01, 0x01, 0x01, 0x00]));
    png.extend(chunk(b"IEND", &[]));
    png
}

/// What goes in the place of a file that describes, and what that file told
fn swap(name: &[u8]) -> Option<(Vec<u8>, &'static str)> {
    Some(match name {
        b"docProps/core.xml" => (CORE.to_vec(), AUTHOR),
        b"docProps/app.xml" => (APP.to_vec(), PROGRAM),
        b"docProps/custom.xml" => (CUSTOM.to_vec(), FIELDS),
        b"meta.xml" => (ODF.to_vec(), AUTHOR),
        b"Thumbnails/thumbnail.png" | b"docProps/thumbnail.png" => (blank_picture(), PREVIEW),
        name if name.starts_with(b"docProps/thumbnail.") => (Vec::new(), PREVIEW),
        _ => return None,
    })
}

struct Entry<'a> {
    name: &'a [u8],
    /// Only the mark that the name is UTF-8 is kept
    flags: u16,
    method: u16,
    crc: u32,
    size: u32,
    packed: &'a [u8],
}

fn two(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn four(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The files in a zip, by the list at its end. Very large zips (zip64) and
/// locked ones are not taken on.
fn entries(bytes: &[u8]) -> Option<Vec<Entry<'_>>> {
    let last = bytes.len().checked_sub(22)?;
    let end = (last.saturating_sub(65_535)..=last).rev().find(|&at| bytes[at..].starts_with(b"PK\x05\x06"))?;
    let count = two(bytes, end + 10)?;
    let mut at = four(bytes, end + 16)? as usize;
    let mut entries = Vec::new();
    for _ in 0..count {
        if !bytes.get(at..)?.starts_with(b"PK\x01\x02") {
            return None;
        }
        let flags = two(bytes, at + 8)?;
        let packed = four(bytes, at + 20)? as usize;
        let size = four(bytes, at + 24)?;
        let long = usize::from(two(bytes, at + 28)?);
        let local = four(bytes, at + 42)? as usize;
        if flags & 1 != 0 || !bytes.get(local..)?.starts_with(b"PK\x03\x04") {
            return None;
        }
        let data = local + 30 + usize::from(two(bytes, local + 26)?) + usize::from(two(bytes, local + 28)?);
        entries.push(Entry {
            name: bytes.get(at + 46..at + 46 + long)?,
            flags: flags & 0x0800,
            method: two(bytes, at + 10)?,
            crc: four(bytes, at + 16)?,
            size,
            packed: bytes.get(data..data.checked_add(packed)?)?,
        });
        at += 46 + long + usize::from(two(bytes, at + 30)?) + usize::from(two(bytes, at + 32)?);
    }
    Some(entries)
}

/// A zip of these files, with no times, owners or comments
fn zip(entries: &[Entry]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for e in entries {
        let at = out.len() as u32;
        // Version needed, flags, method, time, date (1 January 1980), then sizes
        let mut common = Vec::new();
        for n in [20, e.flags, e.method, 0, 0x21] {
            common.extend(u16::to_le_bytes(n));
        }
        for n in [e.crc, e.packed.len() as u32, e.size] {
            common.extend(u32::to_le_bytes(n));
        }
        common.extend((e.name.len() as u16).to_le_bytes());
        common.extend([0, 0]);

        out.extend(b"PK\x03\x04");
        out.extend(&common);
        out.extend(e.name);
        out.extend(e.packed);

        list.extend(b"PK\x01\x02");
        list.extend(20u16.to_le_bytes());
        list.extend(&common);
        list.extend([0; 10]); // comment, disk and attributes
        list.extend(at.to_le_bytes());
        list.extend(e.name);
    }
    let at = out.len() as u32;
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    out
}

pub fn clean(bytes: &[u8], report: &mut Report) -> Option<Vec<u8>> {
    let old = entries(bytes)?;
    let swapped: Vec<Option<Vec<u8>>> = old
        .iter()
        .map(|e| {
            swap(e.name).map(|(empty, told)| {
                // Already the empty one: nothing to tell
                if !(e.method == 0 && e.packed == empty) {
                    report.found.insert(told);
                }
                empty
            })
        })
        .collect();
    if old.iter().any(|e| e.name.ends_with(b".xml") && e.name.windows(8).any(|w| w == b"comments")) {
        report.stays.insert("Comments in this document still show who wrote them");
    }
    report.stays.insert("Tracked changes, and anything typed in the document, stay");
    let new: Vec<Entry> = old
        .into_iter()
        .zip(&swapped)
        .map(|(e, swapped)| match swapped {
            Some(data) => Entry { method: 0, crc: crc32(data), size: data.len() as u32, packed: data, ..e },
            None => e,
        })
        .collect();
    Some(zip(&new))
}

#[cfg(test)]
pub mod test_zip {
    /// A zip of stored files, as a test needs one
    pub fn make(files: &[(&str, &[u8])]) -> Vec<u8> {
        let entries: Vec<_> = files
            .iter()
            .map(|(name, data)| super::Entry {
                name: name.as_bytes(),
                flags: 0,
                method: 0,
                crc: super::crc32(data),
                size: data.len() as u32,
                packed: data,
            })
            .collect();
        super::zip(&entries)
    }
}
