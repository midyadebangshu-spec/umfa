//! Made-up photos for the tests

use std::path::PathBuf;

pub fn folder(name: &str) -> PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let at = std::env::temp_dir().join(format!("umfa-photos-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at
}

/// Stands for the picture itself
pub const PICTURE: &[u8] = b"\xFF\xDA\x00\x02 the picture \xFF\xD9";

pub fn fraction(little: bool, a: u32, b: u32) -> Vec<u8> {
    [a, b].iter().flat_map(|n| if little { n.to_le_bytes() } else { n.to_be_bytes() }).collect()
}

/// A JPEG with a camera, a date, settings and a place
pub fn jpeg(little: bool, turned: u16) -> Vec<u8> {
    let two = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() }.to_vec();
    let four = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() }.to_vec();
    // Each list is (tag, kind, count, value); values longer than four bytes go
    // after the list, in order
    let list = |start: usize, entries: &[(u16, u16, u32, Vec<u8>)]| {
        let mut out = two(entries.len() as u16);
        let mut after: Vec<u8> = Vec::new();
        let data = start + 2 + entries.len() * 12 + 4;
        for (tag, kind, count, value) in entries {
            out.extend(two(*tag));
            out.extend(two(*kind));
            out.extend(four(*count));
            if value.len() <= 4 {
                out.extend(value);
                out.extend(vec![0; 4 - value.len()]);
            } else {
                out.extend(four((data + after.len()) as u32));
                after.extend(value);
            }
        }
        out.extend(four(0));
        out.extend(after);
        out
    };
    let first = |camera: u32, gps: u32| {
        vec![
            (0x010F, 2, 6, b"Canon\0".to_vec()),
            (0x0110, 2, 15, b"Canon EOS 250D\0".to_vec()),
            (0x0112, 3, 1, two(turned)),
            (0x8769, 4, 1, four(camera)),
            (0x8825, 4, 1, four(gps)),
            (0x0132, 2, 20, b"2026:12:20 09:00:00\0".to_vec()),
        ]
    };
    let camera = [
        (0x829A, 5, 1, fraction(little, 1, 125)),
        (0x829D, 5, 1, fraction(little, 80, 10)),
        (0x8827, 3, 1, two(100)),
        (0x9003, 2, 20, b"2026:12:12 17:42:05\0".to_vec()),
    ];
    let angle = |d, m, s| [fraction(little, d, 1), fraction(little, m, 1), fraction(little, s, 1)].concat();
    let gps = [
        (1, 2, 2, b"N\0".to_vec()),
        (2, 5, 3, angle(35, 30, 0)),
        (3, 2, 2, b"W\0".to_vec()),
        (4, 5, 3, angle(138, 15, 0)),
    ];
    let one = list(8, &first(0, 0)).len();
    let two_ = list(8 + one, &camera).len();
    let mut tiff = if little { b"II*\0".to_vec() } else { b"MM\0*".to_vec() };
    tiff.extend(four(8));
    tiff.extend(list(8, &first((8 + one) as u32, (8 + one + two_) as u32)));
    tiff.extend(list(8 + one, &camera));
    tiff.extend(list(8 + one + two_, &gps));

    let block = |marker: u8, inside: &[u8]| {
        let mut out = vec![0xFF, marker];
        out.extend((inside.len() as u16 + 2).to_be_bytes());
        out.extend(inside);
        out
    };
    let mut out = vec![0xFF, 0xD8];
    out.extend(block(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"));
    out.extend(block(0xE1, &[b"Exif\0\0".to_vec(), tiff].concat()));
    out.extend(block(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x exif:GPSLatitude=\"35,30N\"/>"));
    out.extend(block(0xC0, &[8, 0x01, 0xE0, 0x02, 0x80, 1, 1, 0x11, 0]));
    out.extend(PICTURE);
    out
}
