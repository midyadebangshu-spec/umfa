use super::*;
use crate::office::test_zip;
use crate::photo::chunk;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("umfa-metadata-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn segment(marker: u8, data: &[u8]) -> Vec<u8> {
    let mut s = vec![0xFF, marker];
    s.extend((data.len() as u16 + 2).to_be_bytes());
    s.extend(data);
    s
}

/// Big-endian Exif: orientation 6, a maker, and a pointer to a GPS list
fn exif() -> Vec<u8> {
    let mut t = b"MM\0*\0\0\0\x08\0\x03".to_vec();
    t.extend(b"\x01\x12\0\x03\0\0\0\x01\0\x06\0\0");
    t.extend(b"\x01\x0F\0\x02\0\0\0\x04Abc\0");
    t.extend(b"\x88\x25\0\x04\0\0\0\x01\0\0\0\x32");
    t.extend(b"\0\0\0\0\0\0");
    t
}

fn photo() -> Vec<u8> {
    let mut j = vec![0xFF, 0xD8];
    j.extend(segment(0xE0, b"JFIF\0\x01\x02\0\0\x01\0\x01\0\0"));
    j.extend(segment(0xE1, &[b"Exif\0\0".to_vec(), exif()].concat()));
    j.extend(segment(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x exif:GPSLatitude='22'/>"));
    j.extend(segment(0xE2, b"ICC_PROFILE\0colours"));
    j.extend(segment(0xFE, b"at home"));
    j.extend(segment(0xDB, b"tables"));
    j.extend(segment(0xDA, b"scan"));
    j.extend(b"\x12\xFF\0\x34\xFF\xD3\x56");
    j.extend(b"\xFF\xD9");
    j.extend(b"a video of the room");
    j
}

fn contains(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

#[test]
fn a_photo_loses_its_details_and_keeps_its_picture() {
    let mut report = Report::default();
    let out = photo::jpeg(&photo(), &mut report).unwrap();
    for told in [LOCATION, CAMERA, EDITING, NOTES, HIDDEN] {
        assert!(report.found.contains(told), "{told}");
    }
    for gone in [&b"Abc"[..], b"GPS", b"at home", b"a video"] {
        assert!(!contains(&out, gone));
    }
    for kept in [&b"JFIF"[..], b"colours", b"tables", b"\x12\xFF\0\x34\xFF\xD3\x56\xFF\xD9"] {
        assert!(contains(&out, kept));
    }
    assert!(out.ends_with(b"\xFF\xD9"));
    // Which way up is kept, and saying only that is not a detail
    assert!(contains(&out, b"Exif\0\0II"));
    let mut again = Report::default();
    assert_eq!(photo::jpeg(&out, &mut again).unwrap(), out);
    assert!(again.found.is_empty(), "{again:?}");
}

#[test]
fn png_text_and_exif_go() {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &[0; 13]));
    png.extend(chunk(b"tEXt", b"Author\0Me"));
    png.extend(chunk(b"eXIf", &exif()));
    png.extend(chunk(b"gAMA", &[0; 4]));
    png.extend(chunk(b"IDAT", b"dots"));
    png.extend(chunk(b"IEND", &[]));
    png.extend(b"what was cropped off");
    let mut report = Report::default();
    let out = photo::png(&png, &mut report).unwrap();
    assert!(report.found.contains(NOTES) && report.found.contains(LOCATION) && report.found.contains(HIDDEN));
    assert!(!contains(&out, b"Author") && !contains(&out, b"cropped"));
    assert!(contains(&out, b"gAMA") && contains(&out, b"dots") && contains(&out, b"eXIf"));
    let mut again = Report::default();
    photo::png(&out, &mut again).unwrap();
    assert!(again.found.is_empty(), "{again:?}");
}

fn webp() -> Vec<u8> {
    let mut body = b"WEBP".to_vec();
    for (name, data) in [(&b"VP8X"[..], vec![0x0C, 0, 0, 0, 0, 0, 0, 0, 0, 0]), (b"VP8 ", b"dot".to_vec()), (b"EXIF", exif()), (b"XMP ", b"me".to_vec())] {
        body.extend(name);
        body.extend((data.len() as u32).to_le_bytes());
        body.extend(&data);
        body.resize(body.len() + data.len() % 2, 0);
    }
    [b"RIFF".to_vec(), (body.len() as u32).to_le_bytes().to_vec(), body].concat()
}

#[test]
fn webp_loses_exif_and_xmp() {
    let mut report = Report::default();
    let out = photo::webp(&webp(), &mut report).unwrap();
    assert!(report.found.contains(LOCATION) && report.found.contains(EDITING));
    assert!(!contains(&out, b"Abc") && !contains(&out, b"XMP "));
    assert_eq!(u32::from_le_bytes(out[4..8].try_into().unwrap()) as usize, out.len() - 8);
    // Exif is still listed, for which way up; editing details are not
    assert_eq!(out[20], 0x08);
    let mut again = Report::default();
    photo::webp(&out, &mut again).unwrap();
    assert!(again.found.is_empty(), "{again:?}");
}

fn boxed(name: &[u8], data: &[u8]) -> Vec<u8> {
    [(data.len() as u32 + 8).to_be_bytes().to_vec(), name.to_vec(), data.to_vec()].concat()
}

fn film() -> Vec<u8> {
    let times = boxed(b"mvhd", &[[0, 0, 0, 0], [1, 2, 3, 4], [5, 6, 7, 8], [0, 0, 3, 232]].concat());
    let place = boxed(b"udta", &boxed(b"\xA9xyz", b"+22.57+088.36/"));
    let track = boxed(b"trak", &boxed(b"meta", b"com.apple.quicktime.make Phone"));
    [boxed(b"ftyp", b"isom"), boxed(b"mdat", b"picture and sound"), boxed(b"moov", &[times, place, track].concat())].concat()
}

#[test]
fn a_video_is_blanked_without_moving() {
    let folder = scratch("video");
    let path = folder.join("clip.mp4");
    fs::write(&path, film()).unwrap();
    let report = inspect(&path).unwrap();
    for told in [LOCATION, CAMERA, DATE] {
        assert!(report.found.contains(told), "{told}");
    }
    let copy = clean(&path, false).unwrap();
    let out = fs::read(&copy).unwrap();
    assert_eq!(out.len(), film().len());
    assert!(!contains(&out, b"+22.57") && !contains(&out, b"Phone") && !contains(&out, &[1, 2, 3, 4, 5, 6, 7, 8]));
    assert!(contains(&out, b"picture and sound") && contains(&out, &[0, 0, 3, 232]));
    assert_eq!(fs::read(&path).unwrap(), film(), "the original is left alone");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_mp3_loses_its_tags() {
    let mut song = b"ID3\x04\0\0\0\0\0\x05TITLE".to_vec();
    song.extend(b"\xFF\xFBsound");
    song.extend([b"TAG".to_vec(), vec![b'x'; 125]].concat());
    let mut report = Report::default();
    assert_eq!(mp3(&song, &mut report), b"\xFF\xFBsound");
    assert!(report.found.contains(TAGS));
}

#[test]
fn a_document_loses_its_author() {
    let zipped = test_zip::make(&[("mimetype", b"application/vnd.oasis.opendocument.text"), ("meta.xml", b"<m>Debu</m>"), ("content.xml", b"<c>letter</c>")]);
    let mut report = Report::default();
    let out = office::clean(&zipped, &mut report).unwrap();
    assert!(report.found.contains(AUTHOR) && !report.stays.is_empty());
    assert!(!contains(&out, b"Debu") && contains(&out, b"<c>letter</c>"));
    // ODF wants this first and unpacked, so that the file can be told by its start
    assert_eq!(&out[30..38], b"mimetype");
    let mut again = Report::default();
    assert_eq!(office::clean(&out, &mut again).unwrap(), out);
    assert!(again.found.is_empty());
}

#[test]
fn copies_never_take_a_name_that_is_used() {
    let folder = scratch("names");
    let path = folder.join("me.jpg");
    fs::write(&path, photo()).unwrap();
    assert_eq!(clean(&path, false).unwrap(), folder.join("me (clean).jpg"));
    assert_eq!(clean(&path, false).unwrap(), folder.join("me (clean 2).jpg"));
    assert_eq!(fs::read(&path).unwrap(), photo());
    // Replacing changes the original and leaves no working file behind
    assert_eq!(clean(&path, true).unwrap(), fs::canonicalize(&path).unwrap());
    assert!(inspect(&path).unwrap().found.is_empty());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 3);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn documents_and_songs_can_be_replaced_too() {
    let folder = scratch("replace");
    let mut song = b"ID3\x04\0\0\0\0\0\x05TITLE".to_vec();
    song.extend(b"\xFF\xFBsound and more");
    for (name, data) in [("a.odt", test_zip::make(&[("meta.xml", b"<m>Debu</m>")])), ("b.mp3", song)] {
        let path = folder.join(name);
        fs::write(&path, data).unwrap();
        clean(&path, true).unwrap();
        assert!(inspect(&path).unwrap().found.is_empty(), "{name}");
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn what_cannot_be_understood_is_refused_and_nothing_is_written() {
    let folder = scratch("odd");
    for (name, data) in [("a.pdf", &b"%PDF-1.7"[..]), ("b.jpg", b"\xFF\xD8\xFF\xE1\xFF\xFF"), ("c.mp4", b"\0\0\0\x0Cftypisom")] {
        fs::write(folder.join(name), data).unwrap();
        assert!(clean(&folder.join(name), false).is_err(), "{name}");
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 3);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn cut_off_files_never_crash() {
    let zipped = test_zip::make(&[("meta.xml", b"<m/>")]);
    let film = film();
    for data in [photo(), webp(), zipped, film] {
        for length in 0..data.len() {
            let cut = &data[..length];
            let mut report = Report::default();
            let _ = photo::jpeg(cut, &mut report);
            let _ = photo::png(cut, &mut report);
            let _ = photo::webp(cut, &mut report);
            let _ = office::clean(cut, &mut report);
            let _ = video::scan(&mut std::io::Cursor::new(cut));
            let _ = mp3(cut, &mut report);
        }
    }
}
