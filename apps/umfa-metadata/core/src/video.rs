//! MP4, MOV and M4A. A file is a tree of boxes. The ones that describe it are
//! turned into empty space of the same size, so that nothing else moves and the
//! picture and sound are still found where the file says they are.

use crate::*;
use std::io::{Read, Seek, SeekFrom};

pub struct Patch {
    pub at: u64,
    pub bytes: Vec<u8>,
}

/// More than this in one box of descriptions is not a real video
const LARGEST_BOX: u64 = 256 * 1024 * 1024;

fn has(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

fn tells(inside: &[u8], report: &mut Report) {
    let mut any = false;
    for (mark, what) in [
        (&b"\xA9xyz"[..], LOCATION),
        (b"location", LOCATION),
        (b"loci", LOCATION),
        (b"\xA9mak", CAMERA),
        (b"\xA9mod", CAMERA),
        (b".make", CAMERA),
        (b".model", CAMERA),
        (b"com.android", CAMERA),
        (b"creationdate", DATE),
        (b"\xA9day", DATE),
        (b"\xA9nam", TAGS),
        (b"\xA9ART", TAGS),
        (b"\xA9cmt", NOTES),
    ] {
        if has(inside, mark) {
            report.found.insert(what);
            any = true;
        }
    }
    if !any && inside.iter().any(|b| *b != 0) {
        report.found.insert(OTHER);
    }
}

/// The size, the header's length and the name of the box starting `bytes`,
/// with `rest` bytes left in what holds it
fn header(bytes: &[u8], rest: u64) -> Option<(u64, u64, [u8; 4])> {
    let size = u64::from(u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?));
    let name = bytes.get(4..8)?.try_into().ok()?;
    let (size, head) = match size {
        0 => (rest, 8),
        1 => (u64::from_be_bytes(bytes.get(8..16)?.try_into().ok()?), 16),
        size => (size, 8),
    };
    (size >= head && size <= rest).then_some((size, head, name))
}

/// Blank what describes, inside one box's contents
fn walk(inside: &mut [u8], depth: u8, report: &mut Report) -> Option<()> {
    let mut at = 0;
    while inside.len() - at >= 8 {
        let (size, head, name) = header(&inside[at..], (inside.len() - at) as u64)?;
        let (size, head) = (size as usize, head as usize);
        let (start, end) = (at + head, at + size);
        match &name {
            b"udta" | b"meta" | b"uuid" => {
                tells(&inside[start..end], report);
                inside[at + 4..at + 8].copy_from_slice(b"free");
                inside[start..end].fill(0);
            }
            b"mvhd" | b"tkhd" | b"mdhd" => {
                // When it was made and changed
                let long = if inside.get(start) == Some(&1) { 16 } else { 8 };
                let times = inside.get_mut(start + 4..start + 4 + long)?;
                if times.iter().any(|b| *b != 0) {
                    report.found.insert(DATE);
                    times.fill(0);
                }
            }
            // A track of data beside picture and sound, such as a GPS trail
            b"hdlr" if inside.get(start + 8..start + 12) == Some(b"meta") => {
                report.stays.insert("A hidden data track, which can hold a GPS trail, stays in this video");
            }
            b"trak" | b"mdia" | b"minf" if depth < 8 => walk(&mut inside[start..end], depth + 1, report)?,
            _ => {}
        }
        at = end;
    }
    Some(())
}

pub fn scan(file: &mut (impl Read + Seek)) -> Option<(Vec<Patch>, Report)> {
    let whole = file.seek(SeekFrom::End(0)).ok()?;
    let (mut patches, mut report) = (Vec::new(), Report::default());
    let mut at = 0;
    let mut described = false;
    while whole - at >= 8 {
        let mut start = [0; 16];
        file.seek(SeekFrom::Start(at)).ok()?;
        let have = (whole - at).min(16) as usize;
        file.read_exact(&mut start[..have]).ok()?;
        let (size, head, name) = header(&start[..have], whole - at)?;
        if matches!(&name, b"moov" | b"meta" | b"uuid") {
            if size > LARGEST_BOX {
                return None;
            }
            let mut inside = vec![0; (size - head) as usize];
            file.seek(SeekFrom::Start(at + head)).ok()?;
            file.read_exact(&mut inside).ok()?;
            let before = inside.clone();
            if &name == b"moov" {
                described = true;
                walk(&mut inside, 0, &mut report)?;
            } else {
                tells(&inside, &mut report);
                inside.fill(0);
                patches.push(Patch { at: at + 4, bytes: b"free".to_vec() });
            }
            if inside != before {
                patches.push(Patch { at: at + head, bytes: inside });
            }
        }
        at += size;
    }
    // Without the list of what is in it, this is not a video that plays
    described.then_some((patches, report))
}
