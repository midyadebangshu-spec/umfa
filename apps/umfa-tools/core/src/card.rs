//! A card, and what a card may not do.

use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Where cards come from. Nothing from the home folder or a download
pub const CARDS: &str = "/usr/share/umfa/cards";

/// The programs a card may name. Each is run from /usr/bin, whatever PATH says
pub const PROGRAMS: [&str; 5] = ["ffmpeg", "pdfunite", "pdfseparate", "pdftoppm", "gs"];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub says: String,
    pub program: String,
    /// The kinds of file a right click offers the card for
    #[serde(default)]
    pub opens: Vec<String>,
    pub fields: Vec<Field>,
    /// Words, not a line: no shell ever reads them
    pub command: Vec<String>,
    /// "ffmpeg": the program says how far it is
    #[serde(default)]
    pub progress: Option<String>,
    /// Run once for every file
    #[serde(default)]
    pub each: bool,
    /// The two time fields between which a piece is cut, for the progress bar
    #[serde(default)]
    pub span: Option<[String; 2]>,
    /// Keep the result only if it is smaller than the file it came from
    #[serde(default)]
    pub must_shrink: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Field {
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    File,
    Files,
    Choice {
        options: Vec<Choice>,
        #[serde(default)]
        value: usize,
    },
    Slider {
        from: i64,
        to: i64,
        value: i64,
        /// What the two ends mean, in plain words
        #[serde(default)]
        ends: Option<[String; 2]>,
    },
    Tick {
        words: Vec<String>,
        #[serde(default)]
        value: bool,
    },
    Number {
        min: f64,
        max: f64,
        #[serde(default)]
        value: Option<f64>,
    },
    Time {
        #[serde(default)]
        value: Option<String>,
    },
    /// The file the job makes
    Save { name: String },
    /// A new folder the job fills, for a job with several results
    Folder { name: String },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub label: String,
    pub words: Vec<String>,
}

/// A piece of a word of the command: text as it is, or a field's place
#[derive(Debug, PartialEq)]
pub enum Piece<'a> {
    Text(&'a str),
    Field(&'a str),
}

/// `-sOutputFile={output}` is text and then a field. Braces around anything that
/// is not a field's name stay as they are
pub fn pieces(word: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let (mut done, mut from) = (0, 0);
    while let Some(open) = word[from..].find('{').map(|at| at + from) {
        from = open + 1;
        let Some(close) = word[from..].find('}').map(|at| at + from) else { break };
        if !is_id(&word[from..close]) {
            continue;
        }
        if open > done {
            out.push(Piece::Text(&word[done..open]));
        }
        out.push(Piece::Field(&word[from..close]));
        (done, from) = (close + 1, close + 1);
    }
    if done < word.len() {
        out.push(Piece::Text(&word[done..]));
    }
    out
}

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Words the engine sets itself, or that would undo what it sets
fn forbidden(program: &str) -> &'static [&'static str] {
    match program {
        "ffmpeg" => &["-protocol_whitelist", "-nostdin", "-y", "-progress"],
        "gs" => &["-dNOSAFER", "-dDELAYSAFER"],
        _ => &[],
    }
}

impl Card {
    pub fn parse(json: &str) -> Result<Card, String> {
        let card: Card = serde_json::from_str(json).map_err(|e| e.to_string())?;
        card.check()?;
        Ok(card)
    }

    pub fn field(&self, id: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.id == id)
    }

    /// The field that names the result, its name's pattern, and whether it is a folder
    pub fn output(&self) -> Option<(&Field, &str, bool)> {
        self.fields.iter().find_map(|f| match &f.kind {
            Kind::Save { name } => Some((f, name.as_str(), false)),
            Kind::Folder { name } => Some((f, name.as_str(), true)),
            _ => None,
        })
    }

    fn check(&self) -> Result<(), String> {
        let bad = |why: String| Err(format!("card {}: {why}", self.id));
        if !is_id(&self.id.replace('-', "_")) {
            return bad("its id is not a plain name".into());
        }
        if !PROGRAMS.contains(&self.program.as_str()) {
            return bad(format!("{} is not a program a card may run", self.program));
        }
        for (at, field) in self.fields.iter().enumerate() {
            if !is_id(&field.id) || self.fields[..at].iter().any(|f| f.id == field.id) {
                return bad(format!("the field id '{}' is not usable", field.id));
            }
            match &field.kind {
                Kind::Choice { options, value } if *value >= options.len() => {
                    return bad(format!("{} starts on an option it lacks", field.id));
                }
                Kind::Save { name } | Kind::Folder { name } if name.contains('/') || name.starts_with('.') => {
                    return bad("a result's name is a name, not a path".into());
                }
                _ => {}
            }
        }
        let outputs = self.fields.iter().filter(|f| matches!(f.kind, Kind::Save { .. } | Kind::Folder { .. })).count();
        if outputs != 1 {
            return bad("it needs exactly one field for the result".into());
        }
        let inputs = self.fields.iter().filter(|f| matches!(f.kind, Kind::File | Kind::Files)).count();
        if inputs != 1 {
            return bad("it needs exactly one field for the file or files".into());
        }
        let (output, _, folder) = self.output().expect("counted above");
        if self.each && (folder || !self.fields.iter().any(|f| matches!(f.kind, Kind::Files))) {
            return bad("'each' needs a files field and a file as the result".into());
        }
        if self.must_shrink && folder {
            return bad("only a single file can be compared for size".into());
        }
        if let Some(span) = &self.span {
            if span.iter().any(|id| !matches!(self.field(id).map(|f| &f.kind), Some(Kind::Time { .. }))) {
                return bad("'span' names two time fields".into());
            }
        }

        let mut uses_output = false;
        for word in &self.command {
            for piece in pieces(word) {
                let Piece::Field(id) = piece else { continue };
                let Some(field) = self.field(id) else {
                    return bad(format!("the command names no field '{id}'"));
                };
                uses_output |= field.id == output.id;
                // These become several words, or none: only a whole word can
                let whole = word.len() == id.len() + 2;
                let many = match &field.kind {
                    Kind::Files => !self.each,
                    Kind::Tick { .. } => true,
                    Kind::Choice { options, .. } => options.iter().any(|o| o.words.len() != 1),
                    _ => false,
                };
                if many && !whole {
                    return bad(format!("{{{id}}} must be a word of its own"));
                }
            }
        }
        if !uses_output {
            return bad("the command never names the result".into());
        }

        let extra = self.fields.iter().flat_map(|f| match &f.kind {
            Kind::Choice { options, .. } => options.iter().flat_map(|o| o.words.iter()).collect(),
            Kind::Tick { words, .. } => words.iter().collect::<Vec<_>>(),
            _ => Vec::new(),
        });
        for word in self.command.iter().chain(extra) {
            if forbidden(&self.program).contains(&word.as_str()) {
                return bad(format!("{word} is the engine's to set"));
            }
        }
        // Each input of ffmpeg is a file the person chose: no address, no device
        if self.program == "ffmpeg" {
            for (at, word) in self.command.iter().enumerate() {
                if word != "-i" {
                    continue;
                }
                let next = self.command.get(at + 1).map(|w| pieces(w));
                // Several files after one -i would be read as results
                let chosen = matches!(next.as_deref(), Some([Piece::Field(id)])
                    if matches!(self.field(id).map(|f| &f.kind), Some(Kind::File))
                        || (self.each && matches!(self.field(id).map(|f| &f.kind), Some(Kind::Files))));
                if !chosen {
                    return bad("-i must be followed by the file field, for one file".into());
                }
            }
        }
        Ok(())
    }
}

/// The cards in a folder, by name. A card that cannot be used is left out, and why is said
pub fn cards(folder: &Path) -> (Vec<Card>, Vec<String>) {
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        match fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| Card::parse(&text)) {
            Ok(card) => good.push(card),
            Err(why) => bad.push(format!("{}: {why}", path.display())),
        }
    }
    good.sort_by(|a, b| a.name.cmp(&b.name));
    (good, bad)
}
