//! With made-up files, in a folder of their own under /tmp. They run the real
//! ffmpeg, poppler and Ghostscript of the computer they run on.

use super::*;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const VIDEO: &str = include_str!("../../cards/video-convert.json");

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("umfa-tools-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    /// Every name in it, hidden ones too: nothing of the engine's may stay
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> =
            fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tool(program: &str, words: &[&str], out: &Path) {
    let done = Command::new(program).args(words).arg(out).output().unwrap();
    assert!(done.status.success(), "{program}: {}", String::from_utf8_lossy(&done.stderr));
}

fn video(out: &Path, seconds: u32) {
    let source = format!("testsrc=duration={seconds}:size=320x240:rate=25");
    tool("ffmpeg", &["-v", "error", "-f", "lavfi", "-i", &source, "-pix_fmt", "yuv420p"], out);
}

fn pdf(out: &Path, pages: usize) {
    let draw = "showpage ".repeat(pages);
    let done = Command::new("gs")
        .args(["-q", "-dBATCH", "-dNOPAUSE", "-sDEVICE=pdfwrite"])
        .arg(format!("-sOutputFile={}", out.display()))
        .args(["-c", &draw])
        .output()
        .unwrap();
    assert!(done.status.success());
}

fn values(list: Vec<(&str, Value)>) -> Values {
    list.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn go(card: &Card, given: Values) -> Result<Done, Failed> {
    let jobs = plan(card, &given).unwrap();
    assert_eq!(jobs.len(), 1);
    run(&jobs[0], &AtomicBool::new(false), |_| {})
}

fn card(program: &str, fields: &str, command: &str, more: &str) -> Result<Card, String> {
    Card::parse(&format!(
        r#"{{"id":"t","name":"T","says":"t","program":"{program}","fields":[{fields}],"command":{command}{more}}}"#
    ))
}

const ONE: &str = r#"{"id":"input","kind":"file"},{"id":"output","kind":"save","name":"{input.name} new.mp4"}"#;
const MANY: &str = r#"{"id":"input","kind":"files"},{"id":"output","kind":"save","name":"joined.pdf"}"#;
const PAGES: &str = r#"{"id":"input","kind":"file"},{"id":"output","kind":"folder","name":"{input.name} pages"}"#;

#[test]
fn cards_that_would_break_the_rules_are_refused() {
    let ok = r#"["-i","{input}","{output}"]"#;
    card("ffmpeg", ONE, ok, "").unwrap();
    for (program, command, why) in [
        ("sh", ok, "not a program"),
        ("rm", ok, "not a program"),
        ("ffmpeg", r#"["-i","{input}","{nothing}","{output}"]"#, "no field"),
        ("ffmpeg", r#"["-i","https://example.org/a","{input}","{output}"]"#, "-i must"),
        ("ffmpeg", r#"["-protocol_whitelist","all","-i","{input}","{output}"]"#, "engine's"),
        ("ffmpeg", r#"["-y","-i","{input}","{output}"]"#, "engine's"),
        ("gs", r#"["-dNOSAFER","{input}","{output}"]"#, "engine's"),
        ("ffmpeg", r#"["-i","{input}"]"#, "never names the result"),
        ("ffmpeg", r#"["{output}","-i"]"#, "-i must"),
    ] {
        let said = card(program, ONE, command, "").unwrap_err();
        assert!(said.contains(why), "{command}: {said}");
    }
    assert!(card("ffmpeg", r#"{"id":"input","kind":"file"}"#, r#"["-i","{input}"]"#, "").is_err());
    assert!(card("pdfunite", MANY, r#"["x{input}","{output}"]"#, "").is_err());
    let (good, bad) = cards(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../cards"));
    assert_eq!((good.len(), bad), (1, Vec::<String>::new()));
}

#[test]
fn a_file_name_stays_one_word() {
    let folder = Folder::new("words");
    let nasty = folder.path("-rf $(touch pwned); {output} 'q'.mp4");
    fs::write(&nasty, "x").unwrap();
    let card = Card::parse(VIDEO).unwrap();
    let given = values(vec![("input", Value::Path(nasty.clone())), ("silent", Value::Tick(true))]);
    let job = &plan(&card, &given).unwrap()[0];
    let expected: Vec<OsString> = [
        "-nostdin", "-protocol_whitelist", "file", "-i", nasty.to_str().unwrap(), "-c:v", "libx264", "-crf", "23",
        "-c:a", "aac", "-an", "out.mp4",
    ]
    .iter()
    .map(Into::into)
    .collect();
    assert_eq!(job.args, expected);
    assert!(shown(job).starts_with("ffmpeg -nostdin -protocol_whitelist file -i '/"));
    assert!(shown(job).contains(r"'\''q'\''.mp4'"));
    assert_eq!(job.output, folder.path("-rf $(touch pwned); {output} 'q' converted.mp4"));
}

#[test]
fn what_was_typed_is_checked() {
    assert_eq!(plan::seconds("90"), Some(90.0));
    assert_eq!(plan::seconds("1:30"), Some(90.0));
    assert_eq!(plan::seconds("1:02:03.5"), Some(3723.5));
    for bad in ["", "1:75", "a", "-3", "1::2", "1:2:3:4", "1.5:00", "inf"] {
        assert_eq!(plan::seconds(bad), None, "{bad}");
    }
    let folder = Folder::new("typed");
    fs::write(folder.path("a.mp4"), "x").unwrap();
    let card = Card::parse(VIDEO).unwrap();
    for quality in ["50", "best", "23; rm -rf /"] {
        let given = values(vec![("input", Value::Path(folder.path("a.mp4"))), ("quality", Value::Text(quality.into()))]);
        assert!(plan(&card, &given).is_err(), "{quality}");
    }
    assert!(plan(&card, &values(vec![("input", Value::Path("a.mp4".into()))])).is_err());
    assert!(plan(&card, &Values::new()).is_err());
}

#[test]
fn a_video_is_converted_and_nothing_else_is_left() {
    let folder = Folder::new("convert");
    let input = folder.path("Tom's holiday: 100% %d.mp4");
    video(&input, 2);
    let card = Card::parse(VIDEO).unwrap();
    let jobs = plan(&card, &values(vec![("input", Value::Path(input.clone()))])).unwrap();
    let mut done = Vec::new();
    let result = run(&jobs[0], &AtomicBool::new(false), |part| done.push(part)).unwrap();
    let output = folder.path("Tom's holiday: 100% %d converted.mp4");
    assert_eq!(result, Done::Saved(output.clone()));
    assert!(fs::metadata(&output).unwrap().len() > 0);
    assert_eq!(folder.names(), ["Tom's holiday: 100% %d converted.mp4", "Tom's holiday: 100% %d.mp4"]);
    assert_eq!(done.last(), Some(&1.0));
}

#[test]
fn nothing_is_written_over() {
    let folder = Folder::new("over");
    let input = folder.path("a.mp4");
    video(&input, 1);
    let card = Card::parse(VIDEO).unwrap();
    let given = values(vec![("input", Value::Path(input.clone()))]);
    let jobs = plan(&card, &given).unwrap();
    // It appears after the screen looked
    fs::write(folder.path("a converted.mp4"), "mine").unwrap();
    assert!(run(&jobs[0], &AtomicBool::new(false), |_| {}).is_err());
    assert_eq!(fs::read_to_string(folder.path("a converted.mp4")).unwrap(), "mine");
    // Looking again, another name is offered
    assert_eq!(plan(&card, &given).unwrap()[0].output, folder.path("a converted 2.mp4"));
    let chosen = values(vec![("input", Value::Path(input.clone())), ("output", Value::Path(input))]);
    assert!(plan(&card, &chosen).is_err());
    assert_eq!(folder.names(), ["a converted.mp4", "a.mp4"]);
}

#[test]
fn a_damaged_file_leaves_nothing() {
    let folder = Folder::new("damaged");
    fs::write(folder.path("a.mp4"), "not a video").unwrap();
    let card = Card::parse(VIDEO).unwrap();
    let failed = go(&card, values(vec![("input", Value::Path(folder.path("a.mp4")))])).unwrap_err();
    assert!(failed.says.contains("damaged"), "{} / {}", failed.says, failed.details);
    assert!(!failed.details.is_empty());
    assert_eq!(folder.names(), ["a.mp4"]);
}

#[test]
fn cancel_stops_and_leaves_nothing() {
    let folder = Folder::new("cancel");
    let input = folder.path("long.mp4");
    let source = "testsrc=duration=60:size=1280x720:rate=30";
    tool("ffmpeg", &["-v", "error", "-f", "lavfi", "-i", source, "-c:v", "mpeg4"], &input);
    let card = Card::parse(VIDEO).unwrap();
    let jobs = plan(&card, &values(vec![("input", Value::Path(input))])).unwrap();
    let cancel = AtomicBool::new(false);
    let result = thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(700));
            cancel.store(true, Ordering::Relaxed);
        });
        run(&jobs[0], &cancel, |_| {}).unwrap()
    });
    assert_eq!(result, Done::Cancelled);
    assert_eq!(folder.names(), ["long.mp4"]);
}

#[test]
fn pdfs_are_joined_split_and_turned_into_pictures() {
    let folder = Folder::new("pdf");
    pdf(&folder.path("one.pdf"), 1);
    pdf(&folder.path("two $x.pdf"), 2);
    let join = card("pdfunite", MANY, r#"["{input}","{output}"]"#, "").unwrap();
    let both = Value::Paths(vec![folder.path("one.pdf"), folder.path("two $x.pdf")]);
    assert_eq!(go(&join, values(vec![("input", both)])).unwrap(), Done::Saved(folder.path("joined.pdf")));

    let split = card("pdfseparate", PAGES, r#"["{input}","{output}/page-%d.pdf"]"#, "").unwrap();
    let joined = values(vec![("input", Value::Path(folder.path("joined.pdf")))]);
    let job = &plan(&split, &joined).unwrap()[0];
    assert!(shown(job).starts_with("mkdir "), "{}", shown(job));
    assert_eq!(go(&split, joined.clone()).unwrap(), Done::Saved(folder.path("joined pages")));
    let mut pages: Vec<_> = fs::read_dir(folder.path("joined pages")).unwrap().map(|e| e.unwrap().file_name()).collect();
    pages.sort();
    assert_eq!(pages, ["page-1.pdf", "page-2.pdf", "page-3.pdf"]);

    let paint = card("pdftoppm", PAGES, r#"["-png","-r","30","{input}","{output}/page"]"#, "").unwrap();
    let given = values(vec![("input", Value::Path(folder.path("one.pdf")))]);
    assert_eq!(go(&paint, given).unwrap(), Done::Saved(folder.path("one pages")));
    assert_eq!(fs::read_dir(folder.path("one pages")).unwrap().count(), 1);
    assert_eq!(folder.names(), ["joined pages", "joined.pdf", "one pages", "one.pdf", "two $x.pdf"]);
}

#[test]
fn a_result_that_is_not_smaller_is_not_kept() {
    let folder = Folder::new("shrink");
    pdf(&folder.path("small.pdf"), 1);
    let fields = r#"{"id":"input","kind":"file"},{"id":"output","kind":"save","name":"{input.name} smaller.pdf"}"#;
    let command = r#"["-q","-dBATCH","-dNOPAUSE","-sDEVICE=pdfwrite","-dPDFSETTINGS=/prepress","-sOutputFile={output}","{input}"]"#;
    let shrink = card("gs", fields, command, r#","must_shrink":true"#).unwrap();
    // A file already as small as it gets: write it out once by the same command
    let given = values(vec![("input", Value::Path(folder.path("small.pdf")))]);
    let first = go(&shrink, given).unwrap();
    let input = match first {
        Done::Saved(path) => path,
        _ => folder.path("small.pdf"),
    };
    let size = fs::metadata(&input).unwrap().len();
    let again = go(&shrink, values(vec![("input", Value::Path(input.clone()))])).unwrap();
    match again {
        Done::NotSmaller => {}
        Done::Saved(path) => assert!(fs::metadata(path).unwrap().len() < size),
        Done::Cancelled => panic!("cancelled"),
    }
    assert!(folder.names().iter().all(|n| !n.starts_with('.')));
}

#[test]
fn each_file_gets_its_own_job_and_name() {
    let folder = Folder::new("each");
    for name in ["photo %03d.jpg", "b.jpg"] {
        let source = "color=c=red:size=64x48";
        let made = folder.path("made.jpg");
        tool("ffmpeg", &["-v", "error", "-f", "lavfi", "-i", source, "-frames:v", "1", "-y"], &made);
        fs::rename(made, folder.path(name)).unwrap();
    }
    let fields = r#"{"id":"input","kind":"files"},{"id":"output","kind":"save","name":"small.jpg"}"#;
    let small = card("ffmpeg", fields, r#"["-i","{input}","-vf","scale=32:-2","{output}"]"#, r#","each":true"#).unwrap();
    let both = Value::Paths(vec![folder.path("photo %03d.jpg"), folder.path("b.jpg")]);
    let jobs = plan(&small, &values(vec![("input", both)])).unwrap();
    // The two would have the same name: the second gets another
    assert_eq!(jobs.len(), 2);
    for job in &jobs {
        run(job, &AtomicBool::new(false), |_| {}).unwrap_or_else(|f| panic!("{}: {}", f.says, f.details));
    }
    assert_eq!(folder.names(), ["b.jpg", "photo %03d.jpg", "small 2.jpg", "small.jpg"]);
}
