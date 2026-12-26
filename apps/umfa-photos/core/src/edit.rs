//! Cutting a photo and putting it right. The original is never written over: an
//! edit is saved as a copy beside it.

use crate::exif;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// What was asked for. Turning comes first, then mirroring, then cutting; the
/// sliders run from -100 to 100, and 0 leaves the photo as it was
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    /// Quarter turns to the right
    pub turn: u8,
    pub mirror: bool,
    /// Left, top, width and height of what is kept, as parts of the whole
    pub crop: [f64; 4],
    pub light: i32,
    pub contrast: i32,
    pub colour: i32,
    pub warmth: i32,
    pub sharpness: i32,
}

impl Default for Edit {
    fn default() -> Self {
        Edit { turn: 0, mirror: false, crop: [0.0, 0.0, 1.0, 1.0], light: 0, contrast: 0, colour: 0, warmth: 0, sharpness: 0 }
    }
}

impl Edit {
    /// As the screen says it; anything missing or out of range is left alone
    pub fn from_json(v: &Value) -> Edit {
        let slider = |name: &str| v[name].as_f64().filter(|n| n.is_finite()).map_or(0, |n| n.round().clamp(-100.0, 100.0) as i32);
        let part = |i: usize, or: f64| v["crop"][i].as_f64().filter(|n| n.is_finite()).unwrap_or(or).clamp(0.0, 1.0);
        let (x, y) = (part(0, 0.0), part(1, 0.0));
        Edit {
            turn: (v["turn"].as_i64().unwrap_or(0).rem_euclid(4)) as u8,
            mirror: v["mirror"].as_bool().unwrap_or(false),
            crop: [x, y, part(2, 1.0).min(1.0 - x), part(3, 1.0).min(1.0 - y)],
            light: slider("light"),
            contrast: slider("contrast"),
            colour: slider("colour"),
            warmth: slider("warmth"),
            sharpness: slider("sharpness"),
        }
    }

    pub fn is_nothing(&self) -> bool {
        *self == Edit::default()
    }
}

/// Four bytes a dot: red, green, blue, cover
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Turns, mirrors and cuts
fn shape(from: &Picture, edit: &Edit) -> Picture {
    let (w, h) = (from.width as usize, from.height as usize);
    let (wide, high) = if edit.turn % 2 == 1 { (h, w) } else { (w, h) };
    let cut = |start: f64, long: f64, whole: usize| {
        let at = ((start * whole as f64).round() as usize).min(whole.saturating_sub(1));
        (at, ((long * whole as f64).round() as usize).clamp(1, whole - at))
    };
    let (left, width) = cut(edit.crop[0], edit.crop[2], wide);
    let (top, height) = cut(edit.crop[1], edit.crop[3], high);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in top..top + height {
        for x in left..left + width {
            let x = if edit.mirror { wide - 1 - x } else { x };
            let (sx, sy) = match edit.turn % 4 {
                1 => (y, h - 1 - x),
                2 => (w - 1 - x, h - 1 - y),
                3 => (w - 1 - y, x),
                _ => (x, y),
            };
            let at = (sy * w + sx) * 4;
            rgba.extend_from_slice(&from.rgba[at..at + 4]);
        }
    }
    Picture { width: width as u32, height: height as u32, rgba }
}

/// The longer side of what the editor shows while the sliders move
const SHOWN: u32 = 1600;

/// How far off a dot's neighbours are: further in a large photo, so that the
/// copy looks as it did on screen. `longest` is the whole photo's
fn reach(longest: u32) -> usize {
    ((longest + SHOWN / 2) / SHOWN).max(1) as usize
}

/// Each dot against its four neighbours; a negative amount softens
fn sharpen(p: &mut Picture, sharpness: i32, step: usize) {
    if sharpness == 0 {
        return;
    }
    let s = sharpness as f32 / 100.0;
    let amount = if s > 0.0 { s * 0.6 } else { s * 0.2 };
    let (w, h) = (p.width as usize, p.height as usize);
    let before = p.rgba.clone();
    for y in 0..h {
        for x in 0..w {
            let at = |x: usize, y: usize| (y * w + x) * 4;
            let around = [at(x.saturating_sub(step), y), at((x + step).min(w - 1), y), at(x, y.saturating_sub(step)), at(x, (y + step).min(h - 1))];
            let here = at(x, y);
            for c in 0..3 {
                let own = f32::from(before[here + c]);
                let others: f32 = around.iter().map(|n| f32::from(before[n + c])).sum();
                p.rgba[here + c] = (own + amount * (4.0 * own - others)).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Warmth, light, contrast and colour, in that order. `adjust.frag` does the
/// same sums for what is seen while the sliders move: keep the two alike
fn tone(p: &mut Picture, edit: &Edit) {
    if edit.light == 0 && edit.contrast == 0 && edit.colour == 0 && edit.warmth == 0 {
        return;
    }
    let part = |n: i32| n as f32 / 100.0;
    let (warmth, contrast, colour) = (part(edit.warmth), part(edit.contrast), part(edit.colour));
    // A curve rather than an addition, so that black and white stay
    let power = 2f32.powf(-part(edit.light) * 0.8);
    let table: Vec<[f32; 256]> = [1.0 + 0.2 * warmth, 1.0, 1.0 - 0.2 * warmth]
        .iter()
        .map(|by| {
            let mut t = [0.0; 256];
            for (i, out) in t.iter_mut().enumerate() {
                let v = (i as f32 / 255.0 * by).clamp(0.0, 1.0).powf(power);
                *out = (v - 0.5) * (1.0 + 0.6 * contrast) + 0.5;
            }
            t
        })
        .collect();
    for dot in p.rgba.chunks_exact_mut(4) {
        let c = [table[0][dot[0] as usize], table[1][dot[1] as usize], table[2][dot[2] as usize]];
        let grey = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for (out, v) in dot.iter_mut().zip(c) {
            *out = ((grey + (v - grey) * (1.0 + colour)).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}

pub fn apply(from: &Picture, edit: &Edit) -> Picture {
    let mut out = shape(from, edit);
    sharpen(&mut out, edit.sharpness, reach(from.width.max(from.height)));
    tone(&mut out, edit);
    out
}

fn ending(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase()
}

/// A moving picture would lose its movement, and a drawing its lines
pub fn can_edit(path: &Path) -> bool {
    !matches!(ending(path).as_str(), "gif" | "svg")
}

fn is_jpeg(path: &Path) -> bool {
    matches!(ending(path).as_str(), "jpg" | "jpeg")
}

/// A JPEG stays one. Others are JPEG if nothing shows through them and they
/// were packed tightly to begin with, and PNG otherwise
fn kind(source: &Path, picture: &Picture) -> &'static str {
    let photo = matches!(ending(source).as_str(), "heic" | "heif" | "avif" | "webp" | "tif" | "tiff");
    if is_jpeg(source) || (photo && picture.rgba.chunks_exact(4).all(|d| d[3] == 255)) {
        "jpg"
    } else {
        "png"
    }
}

/// "name (edited).jpg", or with a number: the first that is free
pub fn copy_name(source: &Path, kind: &str) -> PathBuf {
    let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // An edit of an edit does not collect the words
    let stem = stem.split(" (edited").next().unwrap_or_default();
    let stem: String = stem.chars().take(60).collect();
    (1..)
        .map(|n| if n == 1 { format!("{stem} (edited).{kind}") } else { format!("{stem} (edited {n}).{kind}") })
        .map(|name| source.with_file_name(name))
        .find(|path| fs::symlink_metadata(path).is_err())
        .expect("some number is free")
}

/// Reads with `load`, edits, and writes a copy with `write`. Returns where
pub fn save_copy(
    source: &Path,
    edit: &Edit,
    load: impl FnOnce(&Path) -> Option<Picture>,
    write: impl FnOnce(&Picture, &Path, &str) -> bool,
) -> Result<PathBuf, String> {
    const NOT: &str = "The copy could not be saved. This folder may not be writable, or the disk full.";
    if !can_edit(source) {
        return Err("This kind of picture cannot be edited.".into());
    }
    let meta = fs::metadata(source).map_err(|_| "That photo is no longer there.")?;
    let whole = load(source)
        .filter(|p| p.width > 0 && p.height > 0 && p.rgba.len() == p.width as usize * p.height as usize * 4)
        .ok_or("This photo cannot be edited on this computer.")?;
    let edited = apply(&whole, edit);
    drop(whole);
    let kind = kind(source, &edited);
    let folder = source.parent().ok_or(NOT)?;
    let half = folder.join(format!(".umfa-photos-{}.part", std::process::id()));
    let _ = fs::remove_file(&half);
    let done = (|| {
        if !write(&edited, &half, kind) {
            return Err(NOT);
        }
        // The date, the camera and the place go along; nothing else does, as
        // the small preview inside a photo would still show what was cut away
        if kind == "jpg" && is_jpeg(source) {
            let original = exif::head(source, exif::WHOLE_HEAD);
            if let Some(details) = exif::carried(&original) {
                let written = fs::read(&half).map_err(|_| NOT)?;
                fs::write(&half, exif::with_details(&written, &details)).map_err(|_| NOT)?;
            }
        }
        fs::set_permissions(&half, meta.permissions()).map_err(|_| NOT)?;
        let name = copy_name(source, kind);
        // A link fails where something already is. USB sticks have no links
        if fs::hard_link(&half, &name).is_err() {
            if fs::symlink_metadata(&name).is_ok() {
                return Err(NOT);
            }
            fs::rename(&half, &name).map_err(|_| NOT)?;
        }
        Ok(name)
    })();
    let _ = fs::remove_file(&half);
    done.map_err(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test;
    use serde_json::json;

    /// 3 wide, 2 high; the red of each dot is its number
    fn six() -> Picture {
        Picture { width: 3, height: 2, rgba: (0..6).flat_map(|n| [n * 10, 100, 100, 255]).collect() }
    }

    fn reds(p: &Picture) -> (u32, u32, Vec<u8>) {
        (p.width, p.height, p.rgba.chunks(4).map(|d| d[0] / 10).collect())
    }

    #[test]
    fn turns_mirrors_and_cuts() {
        let go = |turn, mirror, crop| reds(&apply(&six(), &Edit { turn, mirror, crop, ..Edit::default() }));
        let all = [0.0, 0.0, 1.0, 1.0];
        assert_eq!(go(0, false, all), (3, 2, vec![0, 1, 2, 3, 4, 5]));
        assert_eq!(go(1, false, all), (2, 3, vec![3, 0, 4, 1, 5, 2]));
        assert_eq!(go(2, false, all), (3, 2, vec![5, 4, 3, 2, 1, 0]));
        assert_eq!(go(3, false, all), (2, 3, vec![2, 5, 1, 4, 0, 3]));
        assert_eq!(go(0, true, all), (3, 2, vec![2, 1, 0, 5, 4, 3]));
        assert_eq!(go(1, true, all), (2, 3, vec![0, 3, 1, 4, 2, 5]));
        assert_eq!(go(0, false, [1.0 / 3.0, 0.5, 2.0 / 3.0, 0.5]), (2, 1, vec![4, 5]));
        // Nothing asked for still leaves a dot
        assert_eq!(go(0, false, [1.0, 1.0, 0.0, 0.0]), (1, 1, vec![5]));
    }

    #[test]
    fn the_sliders_move_the_right_way() {
        let dot = |edit: Value, rgb: [u8; 3]| {
            let p = Picture { width: 1, height: 1, rgba: vec![rgb[0], rgb[1], rgb[2], 9] };
            apply(&p, &Edit::from_json(&edit)).rgba
        };
        let was = [180, 120, 60];
        assert_eq!(dot(json!({}), was), [180, 120, 60, 9]);
        assert!(dot(json!({"light": 50}), was)[1] > 120 && dot(json!({"light": -50}), was)[1] < 120);
        assert_eq!(dot(json!({"light": 100}), [0, 255, 0])[..3], [0, 255, 0], "black and white stay");
        let more = dot(json!({"contrast": 50}), was);
        assert!(more[0] > 180 && more[2] < 60);
        let grey = dot(json!({"colour": -100}), was);
        assert!(grey[0] == grey[1] && grey[1] == grey[2]);
        let warm = dot(json!({"warmth": 50}), was);
        assert!(warm[0] > 180 && warm[1] == 120 && warm[2] < 60);
    }

    #[test]
    fn sharpening_reaches_as_far_as_it_did_on_screen() {
        assert_eq!([48, 1600, 2399, 2400, 6000].map(reach), [1, 1, 1, 2, 4]);
    }

    #[test]
    fn a_wild_request_is_reined_in() {
        let edit = Edit::from_json(&json!({"turn": -1, "crop": [0.5, -3, 9, "x"], "light": 1e30, "mirror": 4}));
        assert_eq!(edit, Edit { turn: 3, crop: [0.5, 0.0, 0.5, 1.0], light: 100, ..Edit::default() });
        assert!(Edit::from_json(&json!(null)).is_nothing());
    }

    #[test]
    fn a_copy_is_saved_beside_the_original() {
        let at = test::folder("copy");
        let source = at.join("one.jpg");
        let original = test::jpeg(true, 6);
        fs::write(&source, &original).unwrap();
        // Stands for Qt: a JPEG with nothing but a JFIF block and a size
        let plain = b"\xFF\xD8\xFF\xE0\x00\x04JF\xFF\xC0\x00\x0B\x08\x00\x02\x00\x03\x01\x01\x11\x00\xFF\xDA\x00\x02\xFF\xD9";
        let save = || save_copy(&source, &Edit { light: 10, ..Edit::default() }, |_| Some(six()), |_, to, _| fs::write(to, plain).is_ok());
        let first = save().unwrap();
        assert_eq!(first, at.join("one (edited).jpg"));
        assert_eq!(save().unwrap(), at.join("one (edited 2).jpg"));
        assert_eq!(copy_name(&first, "jpg"), at.join("one (edited 3).jpg"));
        assert_eq!(fs::read(&source).unwrap(), original, "the original is as it was");
        let (was, now) = (exif::parse(&original), exif::parse(&fs::read(&first).unwrap()));
        assert_eq!((now.taken, &now.camera, &now.settings, now.place), (was.taken, &was.camera, &was.settings, was.place));
        // The new size, and no turning left to do
        assert_eq!((now.width, now.height), (3, 2));
        assert_eq!(fs::read_dir(&at).unwrap().count(), 3, "nothing half written is left");
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn says_why_not() {
        let at = test::folder("not");
        let gif = at.join("a.gif");
        fs::write(&gif, "x").unwrap();
        assert!(save_copy(&gif, &Edit::default(), |_| Some(six()), |_, _, _| true).is_err());
        let png = at.join("a.png");
        fs::write(&png, "x").unwrap();
        assert!(save_copy(&png, &Edit::default(), |_| None, |_, _, _| true).is_err());
        assert!(save_copy(&png, &Edit::default(), |_| Some(six()), |_, to, _| fs::write(to, "half").is_ok() && false).is_err());
        assert_eq!(fs::read_dir(&at).unwrap().count(), 2, "nothing half written is left");
        fs::remove_dir_all(at).unwrap();
    }
}
