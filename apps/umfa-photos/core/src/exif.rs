//! What a photo says about itself, and taking the location out of it. A photo
//! is anyone's file, so every read is checked.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;

/// Enough of a file to find when it was taken
pub const HEAD: u64 = 128 * 1024;
/// Enough to find its size too, past a large colour profile
pub const WHOLE_HEAD: u64 = 2 * 1024 * 1024;
/// Larger than this is not rewritten
const LARGEST: u64 = 300 * 1024 * 1024;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Facts {
    /// As seen, after turning; 0 if not known
    pub width: u32,
    pub height: u32,
    /// Year, month, day, hour, minute, as the camera wrote them
    pub taken: Option<[u32; 5]>,
    pub camera: String,
    /// "1/125 s, f/8, ISO 100"
    pub settings: String,
    /// It says where it was taken
    pub located: bool,
    /// North and east, in degrees
    pub place: Option<(f64, f64)>,
}

/// The TIFF block inside Exif
struct Tiff<'a> {
    bytes: &'a [u8],
    little: bool,
}

#[derive(Clone, Copy)]
struct Entry {
    /// Where the entry itself is
    at: usize,
    tag: u16,
    kind: u16,
    count: usize,
}

impl<'a> Tiff<'a> {
    fn new(bytes: &'a [u8]) -> Option<Tiff<'a>> {
        let little = match bytes.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        Some(Tiff { bytes, little })
    }

    fn two(&self, at: usize) -> Option<u16> {
        let b = self.bytes.get(at..at.checked_add(2)?)?;
        let b = [b[0], b[1]];
        Some(if self.little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
    }

    fn four(&self, at: usize) -> Option<u32> {
        let b = self.bytes.get(at..at.checked_add(4)?)?;
        let b = [b[0], b[1], b[2], b[3]];
        Some(if self.little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) })
    }

    fn list(&self, at: usize) -> Vec<Entry> {
        let count = self.two(at).unwrap_or(0).min(512) as usize;
        (0..count)
            .map_while(|i| {
                let e = at + 2 + i * 12;
                Some(Entry { at: e, tag: self.two(e)?, kind: self.two(e + 2)?, count: self.four(e + 4)? as usize })
            })
            .collect()
    }

    /// Where an entry's value lies, and how long it is: in the entry if it fits
    fn value(&self, e: Entry) -> Option<(usize, usize)> {
        let one = match e.kind {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 => 4,
            5 | 10 | 12 => 8,
            _ => return None,
        };
        let long = e.count.checked_mul(one)?;
        let at = if long <= 4 { e.at + 8 } else { self.four(e.at + 8)? as usize };
        (at.checked_add(long)? <= self.bytes.len()).then_some((at, long))
    }

    fn number(&self, e: Entry) -> Option<u32> {
        match e.kind {
            3 => self.two(e.at + 8).map(u32::from),
            4 => self.four(e.at + 8),
            _ => None,
        }
    }

    fn words(&self, e: Entry) -> String {
        let Some((at, long)) = self.value(e).filter(|_| e.kind == 2) else { return String::new() };
        let text = &self.bytes[at..at + long.min(80)];
        String::from_utf8_lossy(text.split(|b| *b == 0).next().unwrap_or_default()).trim().to_string()
    }

    /// The `i`th fraction of an entry, as its two halves
    fn fraction(&self, e: Entry, i: usize) -> Option<(u32, u32)> {
        let (at, long) = self.value(e)?;
        if e.kind != 5 || (i + 1) * 8 > long {
            return None;
        }
        Some((self.four(at + i * 8)?, self.four(at + i * 8 + 4)?)).filter(|f| f.1 != 0)
    }

    fn degrees(&self, e: Entry) -> Option<f64> {
        let part = |i| self.fraction(e, i).map(|(a, b)| f64::from(a) / f64::from(b));
        Some(part(0)? + part(1)? / 60.0 + part(2)? / 3600.0)
    }
}

/// "2026:12:12 17:42:05"
fn moment(text: &str) -> Option<[u32; 5]> {
    let mut parts = text.split(|c: char| !c.is_ascii_digit()).map(|p| p.parse::<u32>().ok());
    let mut next = || parts.next().flatten();
    let t = [next()?, next()?, next()?, next()?, next()?];
    ((1826..=9999).contains(&t[0]) && (1..=12).contains(&t[1]) && (1..=31).contains(&t[2]) && t[3] < 24 && t[4] < 60).then_some(t)
}

fn read_tiff(bytes: &[u8], facts: &mut Facts) -> u16 {
    let mut turned = 1;
    let Some(tiff) = Tiff::new(bytes) else { return turned };
    let Some(first) = tiff.four(4) else { return turned };
    let (mut make, mut model, mut written, mut taken) = (String::new(), String::new(), None, None);
    let (mut camera_list, mut gps_list) = (None, None);
    for e in tiff.list(first as usize) {
        match e.tag {
            0x0112 => turned = tiff.number(e).filter(|o| (1..=8).contains(o)).unwrap_or(1) as u16,
            0x010F => make = tiff.words(e),
            0x0110 => model = tiff.words(e),
            0x0132 => written = moment(&tiff.words(e)),
            0x8769 => camera_list = tiff.number(e),
            0x8825 => gps_list = tiff.number(e),
            _ => {}
        }
    }
    let (mut speed, mut stop, mut iso) = (None, None, None);
    for e in camera_list.map(|at| tiff.list(at as usize)).unwrap_or_default() {
        match e.tag {
            0x9003 => taken = moment(&tiff.words(e)),
            0x829A => speed = tiff.fraction(e, 0).filter(|f| f.0 != 0),
            0x829D => stop = tiff.fraction(e, 0),
            0x8827 => iso = tiff.number(e),
            _ => {}
        }
    }
    facts.taken = taken.or(written);
    // "Canon" and "Canon EOS 250D" is said once
    let said = make.split_whitespace().next().is_some_and(|m| model.to_lowercase().starts_with(&m.to_lowercase()));
    facts.camera = if said { model } else { format!("{make} {model}").trim().to_string() };
    let speed = speed.map(|(a, b)| if a < b { format!("1/{} s", (f64::from(b) / f64::from(a)).round()) } else { format!("{} s", (f64::from(a) / f64::from(b) * 10.0).round() / 10.0) });
    let stop = stop.map(|(a, b)| format!("f/{}", (f64::from(a) / f64::from(b) * 10.0).round() / 10.0));
    facts.settings = [speed, stop, iso.map(|i| format!("ISO {i}"))].into_iter().flatten().collect::<Vec<_>>().join(", ");

    let gps = gps_list.map(|at| tiff.list(at as usize)).unwrap_or_default();
    let get = |tag| gps.iter().copied().find(|e| e.tag == tag);
    if let (Some(north), Some(east)) = (get(2).and_then(|e| tiff.degrees(e)), get(4).and_then(|e| tiff.degrees(e))) {
        let sign = |tag, minus: &str| if get(tag).is_some_and(|e| tiff.words(e) == minus) { -1.0 } else { 1.0 };
        facts.place = Some((north * sign(1, "S"), east * sign(3, "W")));
        facts.located = true;
    }
    turned
}

fn has(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

/// The blocks of a JPEG before the picture itself: marker, start and whole length
fn blocks(bytes: &[u8]) -> Vec<(u8, usize, usize)> {
    let mut found = Vec::new();
    let mut at = 2;
    while let (Some(0xFF), Some(&marker)) = (bytes.get(at), bytes.get(at + 1)) {
        if marker == 0xFF {
            at += 1;
            continue;
        }
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            at += 2;
            continue;
        }
        let Some(long) = bytes.get(at + 2..at + 4).map(|b| usize::from(u16::from_be_bytes([b[0], b[1]]))) else { break };
        if long < 2 || at + 2 + long > bytes.len() {
            break;
        }
        found.push((marker, at, 2 + long));
        at += 2 + long;
    }
    found
}

fn jpeg(bytes: &[u8], facts: &mut Facts) {
    let mut turned = 1;
    for (marker, at, long) in blocks(bytes) {
        let inside = &bytes[at + 4..at + long];
        match marker {
            0xE1 if inside.starts_with(b"Exif\0\0") => turned = read_tiff(&inside[6..], facts),
            0xE1 if has(inside, b"GPSLatitude") => facts.located = true,
            // The start of the picture says how large it is
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) && inside.len() >= 5 => {
                facts.height = u16::from_be_bytes([inside[1], inside[2]]).into();
                facts.width = u16::from_be_bytes([inside[3], inside[4]]).into();
            }
            _ => {}
        }
    }
    if turned >= 5 {
        std::mem::swap(&mut facts.width, &mut facts.height);
    }
}

pub fn parse(bytes: &[u8]) -> Facts {
    let mut facts = Facts::default();
    let number = |b: &[u8]| b.iter().fold(0u32, |n, x| (n << 8) | u32::from(*x));
    if bytes.starts_with(b"\xFF\xD8") {
        jpeg(bytes, &mut facts);
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() >= 24 {
        facts.width = number(&bytes[16..20]);
        facts.height = number(&bytes[20..24]);
    } else if bytes.starts_with(b"GIF8") && bytes.len() >= 10 {
        facts.width = u16::from_le_bytes([bytes[6], bytes[7]]).into();
        facts.height = u16::from_le_bytes([bytes[8], bytes[9]]).into();
    }
    facts
}

/// The start of a file; nothing if it cannot be read
pub fn head(path: &Path, most: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    if fs::File::open(path).and_then(|f| f.take(most).read_to_end(&mut bytes)).is_err() {
        bytes.clear();
    }
    bytes
}

pub fn read(path: &Path, most: u64) -> Facts {
    parse(&head(path, most))
}

/// What goes along into an edited copy: who took it, when, with what and where.
/// Nothing else, so no small preview of the picture as it was, and no turning
const FIRST: [u16; 5] = [0x010F, 0x0110, 0x0132, 0x013B, 0x8298];
const CAMERA: [u16; 11] = [0x829A, 0x829D, 0x8827, 0x9003, 0x9004, 0x9010, 0x9011, 0x9012, 0x920A, 0xA433, 0xA434];
const PLACE: [u16; 7] = [0, 1, 2, 3, 4, 5, 6];

/// Tag, kind, count and the value as it lay in the file
type Kept = (u16, u16, u32, Vec<u8>);

fn pick(tiff: &Tiff, at: usize, wanted: &[u16]) -> Vec<Kept> {
    let mut kept: Vec<Kept> = tiff
        .list(at)
        .into_iter()
        .filter(|e| wanted.contains(&e.tag))
        .filter_map(|e| {
            let (from, long) = tiff.value(e).filter(|v| v.1 <= 1024)?;
            Some((e.tag, e.kind, e.count as u32, tiff.bytes[from..from + long].to_vec()))
        })
        .collect();
    kept.sort_by_key(|k| k.0);
    kept.dedup_by_key(|k| k.0);
    kept
}

/// One list of a TIFF block, beginning `start` bytes in; long values follow it
fn list_of(little: bool, start: usize, entries: &[Kept]) -> Vec<u8> {
    let two = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let four = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let mut out = two(entries.len() as u16).to_vec();
    let mut after: Vec<u8> = Vec::new();
    let data = start + 2 + entries.len() * 12 + 4;
    for (tag, kind, count, value) in entries {
        out.extend(two(*tag));
        out.extend(two(*kind));
        out.extend(four(*count));
        if value.len() <= 4 {
            out.extend(value);
            out.extend(&[0; 4][value.len()..]);
        } else {
            out.extend(four((data + after.len()) as u32));
            after.extend(value);
            if after.len() % 2 == 1 {
                after.push(0);
            }
        }
    }
    out.extend([0; 4]);
    out.extend(after);
    out
}

/// The Exif block for an edited copy of this JPEG, if it has anything to say
pub fn carried(original: &[u8]) -> Option<Vec<u8>> {
    if !original.starts_with(b"\xFF\xD8") {
        return None;
    }
    let inside = blocks(original).into_iter().filter(|b| b.0 == 0xE1).map(|(_, at, long)| &original[at + 4..at + long]).find(|i| i.starts_with(b"Exif\0\0"))?;
    let tiff = Tiff::new(&inside[6..])?;
    let little = tiff.little;
    let top = tiff.four(4)? as usize;
    let first = pick(&tiff, top, &FIRST);
    let pointed = |tag| tiff.list(top).into_iter().find(|e| e.tag == tag).and_then(|e| tiff.number(e));
    let camera = pointed(0x8769).map(|at| pick(&tiff, at as usize, &CAMERA)).unwrap_or_default();
    let place = pointed(0x8825).map(|at| pick(&tiff, at as usize, &PLACE)).unwrap_or_default();
    if first.is_empty() && camera.is_empty() && place.is_empty() {
        return None;
    }
    let four = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() }.to_vec();
    // The first list with its pointers, whose places are known once it is as long
    // as it will be
    let with = |camera_at: usize, place_at: usize| {
        let mut all = first.clone();
        if !camera.is_empty() {
            all.push((0x8769, 4, 1, four(camera_at as u32)));
        }
        if !place.is_empty() {
            all.push((0x8825, 4, 1, four(place_at as u32)));
        }
        all.sort_by_key(|k| k.0);
        list_of(little, 8, &all)
    };
    let camera_at = 8 + with(0, 0).len();
    let camera_list = if camera.is_empty() { Vec::new() } else { list_of(little, camera_at, &camera) };
    let place_at = camera_at + camera_list.len();
    let mut block: Vec<u8> = b"Exif\0\0".to_vec();
    block.extend(if little { b"II*\0" } else { b"MM\0*" });
    block.extend(four(8));
    block.extend(with(camera_at, place_at));
    block.extend(camera_list);
    if !place.is_empty() {
        block.extend(list_of(little, place_at, &place));
    }
    let long = u16::try_from(block.len() + 2).ok()?;
    let mut out = vec![0xFF, 0xE1];
    out.extend(long.to_be_bytes());
    out.extend(block);
    Some(out)
}

/// A JPEG with that block put in, after its JFIF block if it has one
pub fn with_details(jpeg: &[u8], details: &[u8]) -> Vec<u8> {
    let at = match blocks(jpeg).first() {
        Some(&(0xE0, at, long)) => at + long,
        _ => 2.min(jpeg.len()),
    };
    [&jpeg[..at], details, &jpeg[at..]].concat()
}

/// Blanks the list of places, and takes away the entry that points to it
fn forget_place(tiff: &mut [u8]) {
    let mut blank: Vec<(usize, usize)> = Vec::new();
    let (first, entry) = {
        let Some(read) = Tiff::new(tiff) else { return };
        let Some(first) = read.four(4).map(|f| f as usize) else { return };
        let Some(entry) = read.list(first).into_iter().find(|e| e.tag == 0x8825) else { return };
        if let Some(gps) = read.number(entry).map(|g| g as usize) {
            let list = read.list(gps);
            blank.extend(list.iter().filter_map(|e| read.value(*e)));
            blank.push((gps, 2 + list.len() * 12 + 4));
        }
        (first, entry)
    };
    for (at, long) in blank {
        if let Some(part) = tiff.get_mut(at..at + long) {
            part.fill(0);
        }
    }
    let Some(read) = Tiff::new(tiff) else { return };
    let Some(count) = read.two(first) else { return };
    let little = read.little;
    let end = first + 2 + usize::from(count) * 12 + 4;
    if count == 0 || end > tiff.len() {
        return;
    }
    // The entries after it, and the pointer past them, move up one place
    tiff.copy_within(entry.at + 12..end, entry.at);
    tiff[end - 12..end].fill(0);
    let count = count - 1;
    tiff[first..first + 2].copy_from_slice(&if little { count.to_le_bytes() } else { count.to_be_bytes() });
}

/// The same JPEG without saying where it was taken. The picture, the date and
/// the rest of the details are untouched.
fn without_place(bytes: &[u8]) -> Option<Vec<u8>> {
    if !bytes.starts_with(b"\xFF\xD8") {
        return None;
    }
    let mut out = bytes[..2].to_vec();
    let mut copied = 2;
    for (marker, at, long) in blocks(bytes) {
        out.extend(&bytes[copied..at]);
        copied = at + long;
        let mut block = bytes[at..at + long].to_vec();
        if marker == 0xE1 && block[4..].starts_with(b"Exif\0\0") {
            forget_place(&mut block[10..]);
        } else if marker == 0xE1 && (has(&block, b"GPSLatitude") || has(&block, b"HasExtendedXMP") || has(&block, b"/xmp/extension/")) {
            // The editing notes some programs keep hold the place as well
            continue;
        }
        out.extend(block);
    }
    out.extend(&bytes[copied..]);
    Some(out)
}

pub fn remove_location(path: &Path) -> Result<(), String> {
    const NOT: &str = "The location could not be removed.";
    let path = fs::canonicalize(path).map_err(|_| NOT)?;
    let meta = fs::metadata(&path).map_err(|_| NOT)?;
    if meta.len() > LARGEST {
        return Err("This photo is too large.".into());
    }
    let bytes = fs::read(&path).map_err(|_| NOT)?;
    let clean = without_place(&bytes).ok_or("Only JPEG photos can be changed here. Use Remove Metadata in Files.")?;
    let still = parse(&clean);
    if still.located {
        return Err(NOT.into());
    }
    let folder = path.parent().ok_or(NOT)?;
    let half = folder.join(format!(".umfa-photos-{}.part", std::process::id()));
    let _ = fs::remove_file(&half);
    let written = fs::OpenOptions::new().write(true).create_new(true).open(&half).and_then(|mut file| {
        file.write_all(&clean)?;
        file.set_permissions(meta.permissions())?;
        // It is still the same photo, taken when it was
        file.set_modified(meta.modified()?)?;
        file.sync_all()
    });
    if written.and_then(|()| fs::rename(&half, &path)).is_err() {
        let _ = fs::remove_file(&half);
        return Err("This folder cannot be written to.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test;

    #[test]
    fn reads_what_the_camera_wrote() {
        for little in [true, false] {
            let facts = parse(&test::jpeg(little, 1));
            assert_eq!(facts.taken, Some([2026, 12, 12, 17, 42]));
            assert_eq!(facts.camera, "Canon EOS 250D");
            assert_eq!(facts.settings, "1/125 s, f/8, ISO 100");
            assert_eq!((facts.width, facts.height), (640, 480));
            let (north, east) = facts.place.unwrap();
            assert!((north - 35.5).abs() < 0.001 && (east + 138.25).abs() < 0.001, "{north} {east}");
        }
        // Turned on its side, the width is the other one
        let facts = parse(&test::jpeg(true, 6));
        assert_eq!((facts.width, facts.height), (480, 640));
    }

    #[test]
    fn rubbish_is_not_believed_and_does_not_crash() {
        let good = test::jpeg(true, 1);
        for end in 0..good.len() {
            parse(&good[..end]);
            let _ = without_place(&good[..end]);
        }
        for at in 0..good.len() {
            let mut bad = good.clone();
            bad[at] = 0xFF;
            parse(&bad);
            let _ = without_place(&bad);
        }
        assert_eq!(parse(b"not a picture"), Facts::default());
    }

    #[test]
    fn removes_only_the_location() {
        for little in [true, false] {
            let at = test::folder("place");
            let file = at.join("a.jpg");
            fs::write(&file, test::jpeg(little, 6)).unwrap();
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
            fs::File::options().write(true).open(&file).unwrap().set_modified(when).unwrap();
            let before = parse(&fs::read(&file).unwrap());
            assert!(umfa_metadata_core::inspect(&file).unwrap().found.contains(umfa_metadata_core::LOCATION));

            remove_location(&file).unwrap();

            let after = parse(&fs::read(&file).unwrap());
            assert_eq!(after, Facts { located: false, place: None, ..before });
            let report = umfa_metadata_core::inspect(&file).unwrap();
            assert!(!report.found.contains(umfa_metadata_core::LOCATION), "{report:?}");
            // Not even the numbers are left lying in the file
            let bytes = fs::read(&file).unwrap();
            assert!(!has(&bytes, &test::fraction(little, 35, 1)), "the degrees are still there");
            assert!(!has(&bytes, b"GPSLatitude"));
            assert!(bytes.ends_with(test::PICTURE), "the picture is as it was");
            assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), when);
            assert_eq!(fs::read_dir(&at).unwrap().count(), 1);
            fs::remove_dir_all(at).unwrap();
        }
    }
}
