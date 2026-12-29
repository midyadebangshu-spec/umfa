//! From a card and what the person chose, to the words of each command.
//! Every value goes into its own word, once: a file named `$(…)` or `{output}`
//! stays a file name.

use crate::card::{pieces, Card, Kind, Piece};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum Value {
    /// A file field's file, or where to save
    Path(PathBuf),
    Paths(Vec<PathBuf>),
    /// Which option of a choice
    Pick(usize),
    /// What was typed in a number or time field, or where a slider stands
    Text(String),
    Tick(bool),
}

pub type Values = HashMap<String, Value>;

/// One run of a program
#[derive(Debug, Clone)]
pub struct Job {
    pub program: String,
    /// The result is named as the program sees it: relative, inside the new
    /// folder it works in (`run`)
    pub(crate) args: Vec<OsString>,
    /// The same words with the real place of the result, to show
    pub(crate) real: Vec<OsString>,
    pub inputs: Vec<PathBuf>,
    pub output: PathBuf,
    pub(crate) folder: bool,
    /// The program's name for the result
    pub(crate) made: OsString,
    pub(crate) progress: bool,
    /// Seconds of the piece cut, when the job cuts one
    pub(crate) length: Option<f64>,
    pub(crate) must_shrink: bool,
}

/// The name a result gets beside the file it comes from
pub fn suggest(card: &Card, input: &Path) -> PathBuf {
    let Some((_, pattern, _)) = card.output() else { return input.into() };
    let mut name = OsString::new();
    for (at, part) in pattern.split("{input.name}").enumerate() {
        if at > 0 {
            name.push(input.file_stem().unwrap_or_default());
        }
        for (n, rest) in part.split("{input.ext}").enumerate() {
            if n > 0 {
                name.push(input.extension().unwrap_or_default());
            }
            name.push(rest);
        }
    }
    input.with_file_name(name)
}

/// `path`, or "name 2.ext", "name 3.ext", … when it is taken
pub fn free_name(path: &Path) -> PathBuf {
    free_beside(path, &[])
}

fn free_beside(path: &Path, spoken_for: &[PathBuf]) -> PathBuf {
    let taken = |p: &Path| p.symlink_metadata().is_ok() || spoken_for.iter().any(|s| s == p);
    if !taken(path) {
        return path.into();
    }
    (2..)
        .map(|n| {
            let mut name = path.file_stem().unwrap_or_default().to_os_string();
            name.push(format!(" {n}"));
            if let Some(ext) = path.extension() {
                name.push(".");
                name.push(ext);
            }
            path.with_file_name(name)
        })
        .find(|p| !taken(p))
        .expect("some number is free")
}

fn check_input(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err(format!("{} is not a full path", path.display()));
    }
    if !path.is_file() {
        return Err(format!("{} is not there", path.display()));
    }
    Ok(())
}

/// The jobs the card makes of these values: one, or one a file
pub fn plan(card: &Card, values: &Values) -> Result<Vec<Job>, String> {
    let input = card.fields.iter().find(|f| matches!(f.kind, Kind::File | Kind::Files)).expect("checked on loading");
    let files = match values.get(&input.id) {
        Some(Value::Path(path)) => vec![path.clone()],
        Some(Value::Paths(paths)) if !paths.is_empty() => paths.clone(),
        _ => return Err("Choose a file first".into()),
    };
    if matches!(input.kind, Kind::File) && files.len() > 1 {
        return Err("This job takes one file".into());
    }
    files.iter().try_for_each(|f| check_input(f))?;
    let (output, _, folder) = card.output().expect("checked on loading");

    let mut jobs: Vec<Job> = Vec::new();
    let runs: Vec<Vec<PathBuf>> = if card.each { files.into_iter().map(|f| vec![f]).collect() } else { vec![files] };
    for inputs in runs {
        let target = match values.get(&output.id) {
            // Many files get many names, each beside its own file
            Some(Value::Path(path)) if !card.each => path.clone(),
            _ => {
                let taken: Vec<PathBuf> = jobs.iter().map(|j| j.output.clone()).collect();
                free_beside(&suggest(card, &inputs[0]), &taken)
            }
        };
        if !target.is_absolute() || target.file_name().is_none() {
            return Err("Choose where to save it".into());
        }
        if !target.parent().is_some_and(Path::is_dir) {
            return Err("The folder to save in is not there".into());
        }
        if target.symlink_metadata().is_ok() {
            return Err(format!("{} is there already", target.display()));
        }
        let made = if folder {
            OsString::from(".")
        } else {
            let mut made = OsString::from("out");
            if let Some(ext) = target.extension() {
                made.push(".");
                made.push(ext);
            }
            made
        };
        let fill = |result: &OsStr| words(card, values, &inputs, &output.id, result);
        jobs.push(Job {
            program: card.program.clone(),
            args: fill(&made)?,
            real: fill(if folder { OsStr::new(".") } else { target.as_os_str() })?,
            length: length(card, values)?,
            inputs,
            output: target,
            folder,
            made,
            progress: card.progress.as_deref() == Some("ffmpeg") && card.program == "ffmpeg",
            must_shrink: card.must_shrink,
        });
    }
    Ok(jobs)
}

/// The command's words, filled in
fn words(card: &Card, values: &Values, inputs: &[PathBuf], output: &str, result: &OsStr) -> Result<Vec<OsString>, String> {
    let ffmpeg = card.program == "ffmpeg";
    let mut words: Vec<OsString> = Vec::new();
    // Nothing is waited for, and nothing is fetched
    if ffmpeg {
        words.push("-nostdin".into());
    }
    if card.program == "gs" {
        words.push("-dSAFER".into());
    }
    for word in &card.command {
        if ffmpeg && word == "-i" {
            words.extend(["-protocol_whitelist".into(), "file".into()]);
            if inputs.first().is_some_and(|i| reads_as_pattern(i)) {
                words.extend(["-pattern_type".into(), "none".into()]);
            }
        }
        let parts = pieces(word);
        // A field alone in its word may give several words, or none
        if let [Piece::Field(id)] = parts[..] {
            if id != output {
                words.extend(value(card, values, inputs, id)?);
                continue;
            }
        }
        let mut filled = OsString::new();
        for part in parts {
            match part {
                Piece::Text(text) => filled.push(text),
                Piece::Field(id) if id == output => filled.push(result),
                Piece::Field(id) => value(card, values, inputs, id)?.iter().for_each(|w| filled.push(w)),
            }
        }
        words.push(filled);
    }
    Ok(words)
}

/// ffmpeg reads "photo %03d.jpg" as a row of numbered pictures unless told not
/// to. Only its picture reader knows the option that tells it
fn reads_as_pattern(input: &Path) -> bool {
    let picture = input.extension().and_then(OsStr::to_str).is_some_and(|e| {
        ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"].contains(&e.to_ascii_lowercase().as_str())
    });
    picture && input.to_string_lossy().contains('%')
}

/// What one field puts into the command
fn value(card: &Card, values: &Values, inputs: &[PathBuf], id: &str) -> Result<Vec<OsString>, String> {
    let field = card.field(id).expect("checked on loading");
    let given = values.get(id);
    let label = if field.label.is_empty() { &field.id } else { &field.label };
    let typed = match given {
        Some(Value::Text(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
        _ => None,
    };
    Ok(match &field.kind {
        Kind::File | Kind::Files => inputs.iter().map(|p| p.clone().into_os_string()).collect(),
        Kind::Choice { options, value } => {
            let pick = if let Some(Value::Pick(n)) = given { *n } else { *value };
            let option = options.get(pick).ok_or_else(|| format!("{label}: no such choice"))?;
            option.words.iter().map(Into::into).collect()
        }
        Kind::Tick { words, value } => {
            let on = if let Some(Value::Tick(on)) = given { *on } else { *value };
            if on { words.iter().map(Into::into).collect() } else { Vec::new() }
        }
        Kind::Slider { from, to, value, .. } => {
            let at = match typed {
                Some(text) => text.parse::<i64>().map_err(|_| format!("{label}: {text} is not a number"))?,
                None => *value,
            };
            // A slider may run downwards: a lower crf is a better picture
            if at < *from.min(to) || at > *from.max(to) {
                return Err(format!("{label}: {at} is off the slider"));
            }
            vec![at.to_string().into()]
        }
        Kind::Number { min, max, value } => {
            let number = match typed {
                Some(text) => text.parse::<f64>().map_err(|_| format!("{label}: {text} is not a number"))?,
                None => value.ok_or_else(|| format!("{label}: type a number"))?,
            };
            if !(number >= *min && number <= *max) {
                return Err(format!("{label}: choose from {min} to {max}"));
            }
            vec![number.to_string().into()]
        }
        Kind::Time { value } => {
            let text = typed.or_else(|| value.clone()).ok_or_else(|| format!("{label}: type a time"))?;
            vec![seconds(&text).ok_or_else(|| format!("{label}: {text} is not a time such as 1:30"))?.to_string().into()]
        }
        Kind::Save { .. } | Kind::Folder { .. } => unreachable!("the result is filled in by the caller"),
    })
}

/// "90", "1:30" or "1:02:03.5", in seconds
pub(crate) fn seconds(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let mut total = 0.0;
    for (at, part) in parts.iter().enumerate() {
        let last = at == parts.len() - 1;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit() || (last && b == b'.')) {
            return None;
        }
        let number: f64 = part.parse().ok()?;
        if at > 0 && number >= 60.0 {
            return None;
        }
        total = total * 60.0 + number;
    }
    total.is_finite().then_some(total)
}

fn length(card: &Card, values: &Values) -> Result<Option<f64>, String> {
    let Some([from, to]) = &card.span else { return Ok(None) };
    let at = |id: &str| -> Result<f64, String> {
        let words = value(card, values, &[], id)?;
        Ok(words.first().and_then(|w| w.to_str()).and_then(|w| w.parse().ok()).unwrap_or(0.0))
    };
    let length = at(to)? - at(from)?;
    if length <= 0.0 {
        return Err("The end must come after the start".into());
    }
    Ok(Some(length))
}

/// A word as it must be typed in a terminal
fn quoted(word: &OsStr) -> String {
    let word = word.to_string_lossy();
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.into_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The command as the screen shows it, to read or to copy
pub fn shown(job: &Job) -> String {
    let mut line = String::new();
    if job.folder {
        let folder = quoted(job.output.as_os_str());
        line = format!("mkdir {folder} && cd {folder} && ");
    }
    line.push_str(&job.program);
    for word in &job.real {
        line.push(' ');
        line.push_str(&quoted(word));
    }
    line
}
