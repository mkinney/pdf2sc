//! The rows of the table: texts, and what each must mean. It is read here and nowhere in the reader.
//! Provenance: original code; the format is in README.md beside it.

use std::fmt;

/// Where a text stands, seen from the ones before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    First,
    /// One row lower or higher, below or above all before it.
    Below,
    Above,
    /// In the same row, a little away.
    Behind,
    /// Two limits behind the first text: the upper one, and the lower one.
    Over,
    Under,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sheet {
    Inch,
    Mm,
    Unknown,
}

impl fmt::Display for Sheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Inch => "inch",
            Self::Mm => "mm",
            Self::Unknown => "?",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Taken,
    Marked,
    Asked,
    Ignored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Length,
    Diameter,
    Radius,
    Angle,
    /// A diameter, a radius or a length: the form says which by its sign.
    Any,
    /// A depth alone.
    Depth,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    pub kind: Kind,
    /// More than one: the text can mean each of them.
    pub values: Vec<f64>,
    pub count: u32,
    pub tolerance: Option<[f64; 2]>,
    pub depth: Option<f64>,
    pub through: bool,
    pub reference: bool,
    pub basic: bool,
    /// "counterbore" or "countersink", and its angle.
    pub bore: Option<&'static str>,
    pub at: Option<f64>,
    pub unit: Option<Sheet>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Size(Feature),
    Thread {
        name: String,
        count: u32,
        depth: Option<f64>,
    },
    Chamfer {
        numbers: Vec<f64>,
        count: u32,
    },
    /// A general tolerance: its name, such as places3 or angles, and its limits.
    Rule(String, [f64; 2]),
    Standard(String),
    /// Each size without a tolerance is a basic one: no general tolerance holds.
    PlainBasic,
    Unit(Sheet),
    Scale(f64, f64),
}

#[derive(Clone, Debug)]
pub struct Row {
    pub texts: Vec<(Place, String)>,
    pub sheet: Sheet,
    pub what: String,
    /// None: nobody can say it, a "?" in the table. Empty: it means nothing about a size.
    pub means: Option<Vec<Fact>>,
    pub answer: Answer,
    pub why: String,
    /// The file and the line that it comes from.
    pub from: String,
}

impl Row {
    /// The texts as they stand in the table.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (place, text) in &self.texts {
            out += match place {
                Place::First => "",
                Place::Below => " // below ",
                Place::Above => " // above ",
                Place::Behind => " // behind ",
                Place::Over => " // over ",
                Place::Under => " // under ",
            };
            out += text;
        }
        out
    }
}

/// A decimal number, a fraction or a mixed one. This is a parser of its own: the judge shares no code with the reader.
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if let Some((whole, part)) = text.split_once([' ', '-']).filter(|(w, _)| !w.is_empty()) {
        return Some(number(whole)? + number(part).filter(|_| part.contains('/'))?);
    }
    match text.split_once('/') {
        Some((top, bottom)) => {
            Some(top.trim().parse::<f64>().ok()? / bottom.trim().parse::<f64>().ok()?)
        }
        None => text.parse().ok(),
    }
}

fn texts(field: &str) -> Result<Vec<(Place, String)>, String> {
    let mut out = Vec::new();
    for (i, part) in field.split(" // ").enumerate() {
        if i == 0 {
            out.push((Place::First, part.trim().to_string()));
            continue;
        }
        let (word, text) = part
            .trim()
            .split_once(' ')
            .ok_or("a place without a text")?;
        let place = match word {
            "below" => Place::Below,
            "above" => Place::Above,
            "behind" => Place::Behind,
            "over" => Place::Over,
            "under" => Place::Under,
            _ => return Err(format!("no such place: {word}")),
        };
        out.push((place, text.trim().to_string()));
    }
    Ok(out)
}

struct Words<'a>(std::iter::Peekable<std::str::SplitWhitespace<'a>>);

impl Words<'_> {
    fn number(&mut self) -> Result<f64, String> {
        let word = self.0.next().ok_or("a number is missing")?;
        number(word).ok_or(format!("{word} is no number"))
    }

    fn two(&mut self) -> Result<[f64; 2], String> {
        Ok([self.number()?, self.number()?])
    }
}

fn feature(words: &mut Words) -> Result<Feature, String> {
    let mut out = Feature {
        kind: Kind::Depth,
        values: Vec::new(),
        count: 1,
        tolerance: None,
        depth: None,
        through: false,
        reference: false,
        basic: false,
        bore: None,
        at: None,
        unit: None,
    };
    while let Some(word) = words.0.next() {
        let kind = match word {
            "len" => Some(Kind::Length),
            "dia" => Some(Kind::Diameter),
            "rad" => Some(Kind::Radius),
            "ang" => Some(Kind::Angle),
            "any" => Some(Kind::Any),
            _ => None,
        };
        if let Some(kind) = kind {
            out.kind = kind;
            out.values.push(words.number()?);
            continue;
        }
        match word {
            "or" => out.values.push(words.number()?),
            "tol" => out.tolerance = Some(words.two()?),
            "deep" => out.depth = Some(words.number()?),
            "at" => out.at = Some(words.number()?),
            "through" => out.through = true,
            "ref" => out.reference = true,
            "basic" => out.basic = true,
            "cbore" => out.bore = Some("counterbore"),
            "csk" => out.bore = Some("countersink"),
            "mm" => out.unit = Some(Sheet::Mm),
            "inch" => out.unit = Some(Sheet::Inch),
            _ => out.count = count(word).ok_or(format!("no such word: {word}"))?,
        }
    }
    Ok(out)
}

/// x4
fn count(word: &str) -> Option<u32> {
    word.strip_prefix('x')?.parse().ok()
}

/// The name of a thread can have a blank in it, 1 1/4-7: it goes on up to a word of ours.
fn thread(words: &mut Words) -> Result<Fact, String> {
    let (mut name, mut n, mut depth) = (Vec::new(), 1, None);
    while let Some(word) = words.0.next() {
        if word == "deep" {
            depth = Some(words.number()?);
        } else if let Some(c) = count(word) {
            n = c;
        } else {
            name.push(word);
        }
    }
    let name = name.join(" ");
    Ok(Fact::Thread {
        name,
        count: n,
        depth,
    })
}

fn chamfer(words: &mut Words) -> Result<Fact, String> {
    let (mut numbers, mut n) = (Vec::new(), 1);
    for word in words.0.by_ref() {
        match count(word) {
            Some(c) => n = c,
            None => numbers.push(number(word).ok_or(format!("{word} is no number"))?),
        }
    }
    Ok(Fact::Chamfer { numbers, count: n })
}

fn fact(text: &str) -> Result<Fact, String> {
    let mut words = Words(text.split_whitespace().peekable());
    let first = *words.0.peek().ok_or("a meaning is missing")?;
    let rule = ["places", "fractions", "decimals", "angles", "all"];
    if rule.iter().any(|r| first.starts_with(r)) {
        words.0.next();
        return Ok(Fact::Rule(first.into(), words.two()?));
    }
    if first == "plain-basic" {
        return Ok(Fact::PlainBasic);
    }
    if !["thread", "chamfer", "standard", "unit", "scale"].contains(&first) {
        return Ok(Fact::Size(feature(&mut words)?));
    }
    words.0.next();
    match first {
        "thread" => thread(&mut words),
        "chamfer" => chamfer(&mut words),
        "standard" => Ok(Fact::Standard(
            words.0.next().unwrap_or_default().to_string(),
        )),
        "unit" => match words.0.next() {
            Some("mm") => Ok(Fact::Unit(Sheet::Mm)),
            Some("inch") => Ok(Fact::Unit(Sheet::Inch)),
            _ => Err("unit mm or unit inch".into()),
        },
        _ => {
            let said = words.0.next().and_then(|w| w.split_once(':'));
            let (of, to) = said.ok_or("a scale such as 1:2")?;
            let read = |n: &str| number(n).ok_or(format!("{n} is no number"));
            Ok(Fact::Scale(read(of)?, read(to)?))
        }
    }
}

/// One line with its six columns.
pub fn row(line: &str, from: &str) -> Result<Row, String> {
    let columns: Vec<&str> = line.split('|').map(str::trim).collect();
    let [text, unit, what, means, answer, why] = columns[..] else {
        return Err(format!("{} columns, and 6 are needed", columns.len()));
    };
    let facts: Result<Vec<Fact>, String> = match means {
        "?" | "-" => Ok(Vec::new()),
        _ => means.split(" + ").map(fact).collect(),
    };
    let answer = match answer {
        "taken" => Answer::Taken,
        "marked" => Answer::Marked,
        "asked" => Answer::Asked,
        "ignored" => Answer::Ignored,
        _ => return Err(format!("no such answer: {answer}")),
    };
    if why.is_empty() {
        return Err("no reason".into());
    }
    if (means == "-") != (answer == Answer::Ignored) || (means == "?" && answer != Answer::Asked) {
        return Err("\"-\" goes with ignored, and \"?\" with asked".into());
    }
    Ok(Row {
        texts: texts(text)?,
        sheet: match unit {
            "inch" => Sheet::Inch,
            "mm" => Sheet::Mm,
            "?" => Sheet::Unknown,
            _ => return Err(format!("no such unit: {unit}")),
        },
        what: what.into(),
        means: (means != "?").then_some(facts?),
        answer,
        why: why.into(),
        from: from.into(),
    })
}

/// The lines of a file that say something, with their numbers.
pub fn lines(file: &str) -> impl Iterator<Item = (usize, &str)> {
    let all = file.lines().enumerate().map(|(i, l)| (i + 1, l));
    all.filter(|(_, l)| !l.trim().is_empty() && !l.starts_with("# "))
}
