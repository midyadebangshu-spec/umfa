//! JPEG, PNG and WebP. The picture itself is copied as it is. Colour profiles
//! stay, and so does which way up the picture goes: without it, many photos
//! from a phone would turn on their side.

use crate::*;

/// What an Exif block says
#[derive(Default)]
struct Exif {
    /// 1 to 8; 1 is upright
    orientation: u16,
}

/// Exif is a small TIFF file: a list of numbered entries, some pointing at
/// further lists. Every read is checked, as the file is anyone's.
fn exif(tiff: &[u8], report: &mut Report) -> Exif {
    let mut said = Exif { orientation: 1 };
    let little = match tiff.get(..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => {
            report.found.insert(OTHER);
            return said;
        }
    };
    let two = |at: usize| tiff.get(at..at + 2).map(|b| if little { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) });
    let four = |at: usize| {
        tiff.get(at..at + 4).map(|b| {
            let b = [b[0], b[1], b[2], b[3]];
            if little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
        })
    };
    let Some(first) = four(4).map(|at| at as usize) else {
        report.found.insert(OTHER);
        return said;
    };
    let count = two(first).unwrap_or(0).min(512) as usize;
    for i in 0..count {
        let entry = first + 2 + i * 12;
        let Some(tag) = two(entry) else { break };
        match tag {
            0x0112 => said.orientation = two(entry + 8).filter(|o| (1..=8).contains(o)).unwrap_or(1),
            0x8825 => {
                report.found.insert(LOCATION);
            }
            0x010F | 0x0110 => {
                report.found.insert(CAMERA);
            }
            0x0132 => {
                report.found.insert(DATE);
            }
            0x013B | 0x8298 | 0x010E => {
                report.found.insert(NAMES);
            }
            // The list of camera settings, which holds when it was taken
            0x8769 => {
                report.found.insert(DATE);
                report.found.insert(OTHER);
            }
            _ => {
                report.found.insert(OTHER);
            }
        }
    }
    // A second list is a small copy of the picture, which can still show what
    // was cropped away
    if four(first + 2 + count * 12).is_some_and(|next| next != 0) {
        report.found.insert(PREVIEW);
    }
    said
}

/// An Exif block that says only which way up
fn only_orientation(orientation: u16) -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    tiff.extend(orientation.to_le_bytes());
    tiff.extend([0; 6]);
    tiff
}

fn has(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

fn editing(block: &[u8], report: &mut Report) {
    report.found.insert(EDITING);
    if has(block, b"GPSLatitude") {
        report.found.insert(LOCATION);
    }
}

fn after_the_end(rest: &[u8], report: &mut Report) {
    // Some cameras pad with zeros; that says nothing
    if rest.iter().any(|b| *b != 0) {
        report.found.insert(HIDDEN);
    }
}

pub fn jpeg(bytes: &[u8], report: &mut Report) -> Option<Vec<u8>> {
    let mut head: Vec<u8> = Vec::new(); // JFIF, which must come first
    let mut body: Vec<u8> = Vec::new();
    let mut orientation = 1;
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        while *bytes.get(at + 1)? == 0xFF {
            at += 1;
        }
        let marker = bytes[at + 1];
        if marker == 0xD9 {
            body.extend([0xFF, 0xD9]);
            after_the_end(&bytes[at + 2..], report);
            break;
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            body.extend([0xFF, marker]);
            at += 2;
            continue;
        }
        let long = usize::from(u16::from_be_bytes([*bytes.get(at + 2)?, *bytes.get(at + 3)?]));
        if long < 2 {
            return None;
        }
        let segment = bytes.get(at..at + 2 + long)?;
        let inside = &segment[4..];
        at += 2 + long;
        match marker {
            0xDA => {
                // The picture data runs to the next marker
                let mut end = at;
                while end + 1 < bytes.len() && !(bytes[end] == 0xFF && !matches!(bytes[end + 1], 0x00 | 0xFF | 0xD0..=0xD7)) {
                    end += 1;
                }
                body.extend(segment);
                if end + 1 >= bytes.len() {
                    // Cut short, with no end marker: keep what there is
                    body.extend(&bytes[at..]);
                    break;
                }
                body.extend(&bytes[at..end]);
                at = end;
            }
            0xE0 if inside.starts_with(b"JFIF\0") => head.extend(segment),
            0xE2 if inside.starts_with(b"ICC_PROFILE\0") => body.extend(segment),
            // How Adobe stored the colours
            0xEE => body.extend(segment),
            0xE1 if inside.starts_with(b"Exif\0\0") => {
                let said = exif(&inside[6..], report);
                if said.orientation != 1 {
                    orientation = said.orientation;
                }
            }
            0xE1 => editing(inside, report),
            0xED => {
                report.found.insert(NAMES);
            }
            0xFE => {
                report.found.insert(NOTES);
            }
            0xE0..=0xEF => {
                report.found.insert(OTHER);
            }
            _ => body.extend(segment),
        }
    }
    let mut out = vec![0xFF, 0xD8];
    out.extend(head);
    if orientation != 1 {
        let tiff = only_orientation(orientation);
        out.extend([0xFF, 0xE1]);
        out.extend((tiff.len() as u16 + 8).to_be_bytes());
        out.extend(b"Exif\0\0");
        out.extend(tiff);
    }
    out.extend(body);
    Some(out)
}

pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |c, _| if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 })
    })
}

pub fn chunk(name: &[u8], data: &[u8]) -> Vec<u8> {
    let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
    chunk.extend(name);
    chunk.extend(data);
    let check = crc32(&chunk[4..]);
    chunk.extend(check.to_be_bytes());
    chunk
}

/// The extra chunks that change how the picture looks or moves
const SHOWN: [&[u8]; 14] = [b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"sBIT", b"pHYs", b"bKGD", b"tRNS", b"hIST", b"cICP", b"sPLT", b"acTL", b"fcTL", b"fdAT"];

pub fn png(bytes: &[u8], report: &mut Report) -> Option<Vec<u8>> {
    let mut out = bytes.get(..8)?.to_vec();
    let mut at = 8;
    loop {
        let long = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize;
        let whole = bytes.get(at..at.checked_add(long)?.checked_add(12)?)?;
        let name = &whole[4..8];
        let data = &whole[8..8 + long];
        at += whole.len();
        // A capital first letter marks a chunk the picture cannot do without
        if name[0].is_ascii_uppercase() || SHOWN.contains(&name) {
            out.extend(whole);
        } else if name == b"eXIf" {
            let said = exif(data, report);
            if said.orientation != 1 {
                out.extend(chunk(b"eXIf", &only_orientation(said.orientation)));
            }
        } else if name == b"tIME" {
            report.found.insert(DATE);
        } else if data.starts_with(b"XML:com.adobe.xmp") {
            editing(data, report);
        } else if name == b"tEXt" || name == b"zTXt" || name == b"iTXt" {
            report.found.insert(NOTES);
        } else {
            report.found.insert(OTHER);
        }
        if name == b"IEND" {
            after_the_end(&bytes[at..], report);
            return Some(out);
        }
    }
}

pub fn webp(bytes: &[u8], report: &mut Report) -> Option<Vec<u8>> {
    let size = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
    let inside = bytes.get(..size.checked_add(8)?)?;
    after_the_end(&bytes[inside.len()..], report);
    let mut chunks: Vec<(&[u8], Vec<u8>)> = Vec::new();
    let mut orientation = 1;
    let mut at = 12;
    while at + 8 <= inside.len() {
        let name = &inside[at..at + 4];
        let long = u32::from_le_bytes(inside[at + 4..at + 8].try_into().ok()?) as usize;
        let data = inside.get(at + 8..at.checked_add(8)?.checked_add(long)?)?;
        at += 8 + long + long % 2;
        match name {
            b"VP8 " | b"VP8L" | b"VP8X" | b"ALPH" | b"ANIM" | b"ANMF" | b"ICCP" => chunks.push((name, data.to_vec())),
            b"EXIF" => {
                let said = exif(data.strip_prefix(b"Exif\0\0").unwrap_or(data), report);
                if said.orientation != 1 {
                    orientation = said.orientation;
                }
            }
            b"XMP " => editing(data, report),
            _ => {
                report.found.insert(OTHER);
            }
        }
    }
    // The header lists what follows: no editing details, and Exif only for
    // which way up
    if let Some((_, header)) = chunks.iter_mut().find(|c| c.0 == b"VP8X") {
        let flags = header.first_mut()?;
        *flags &= !0x0C;
        if orientation != 1 {
            *flags |= 0x08;
            chunks.push((b"EXIF", only_orientation(orientation)));
        }
    }
    let mut out = b"RIFF\0\0\0\0WEBP".to_vec();
    for (name, data) in chunks {
        out.extend(name);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(&data);
        if data.len() % 2 == 1 {
            out.push(0);
        }
    }
    let size = (out.len() as u32 - 8).to_le_bytes();
    out[4..8].copy_from_slice(&size);
    Some(out)
}
