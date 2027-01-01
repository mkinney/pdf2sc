//! The door to the reader: the texts of a row are put on an empty sheet, and for each fact of the row the reader's answer is
//! brought into one plain form. What is known about the whole sheet comes from one function, `sheet_facts`; the thickness, a
//! count and which sizes there are have none, and the smallest function that there is is asked: docs/sheet-facts.md.
//! Provenance: original code.

use crate::row::{Fact as Fact_, Place, Row, Unit, number};
use pdf2sc_reader::sizes::{self, Doubt, Fact, For, GeneralSaid, Meaning, ScaleSaid, SheetFacts};
use pdf2sc_reader::sizes::{Size, Sure, meaning, sheet_facts};
use pdf2sc_reader::{Page, Refusal, Text};

/// The sheet, the height of the letters, the width of one, and the way from one row to the next, in points.
const SHEET: [f64; 2] = [1200.0, 900.0];
const HIGH: f64 = 10.0;
const WIDE: f64 = 6.0;
const ROW: f64 = 14.0;

pub struct Read {
    pub meaning: Meaning,
    /// What the one function of the reader says about the sheet.
    facts: SheetFacts,
}

/// What the reader says to one fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Got {
    /// What the row says. `true`: without a mark.
    Same(bool),
    /// Something else.
    Other(bool),
    /// A question, and no value.
    Asked,
    /// It says nothing about it.
    Nothing,
}

pub struct Answer {
    pub got: Got,
    /// In words, for the person who looks why a row is red.
    pub read: String,
}

fn answer(got: Got, read: impl Into<String>) -> Answer {
    Answer {
        got,
        read: read.into(),
    }
}

/// Each group at a place of its own, far from the others and not in a row or a column with them.
fn placed(row: &Row) -> Vec<Text> {
    let mut out = Vec::new();
    for (i, group) in row.texts.iter().enumerate() {
        let (column, line) = ((i % 3) as f64, (i / 3) as f64);
        let (x, y) = (
            120.0 + 340.0 * column + 23.0 * line,
            140.0 + 190.0 * line + 47.0 * column,
        );
        let (mut top, mut low, mut end) = (y, y, x);
        for (place, text) in group {
            let width = WIDE * text.chars().count() as f64;
            let at = match place {
                Place::First => [x, y],
                Place::Below => [x, low + ROW],
                Place::Above => [x, top - ROW],
                Place::Behind => [end + 1.2 * HIGH, y],
            };
            match place {
                Place::First | Place::Behind => end = at[0] + width,
                Place::Below => low = at[1],
                Place::Above => top = at[1],
            }
            out.push(Text {
                text: text.clone(),
                at,
                along: [1.0, 0.0],
                width,
                height: HIGH,
                unsure: false,
                parts: Vec::new(),
                by_shape: Vec::new(),
                unclear: Vec::new(),
            });
        }
    }
    out
}

pub fn read(row: &Row) -> Result<Read, Refusal> {
    let texts = placed(row);
    let mut page = Page::default();
    (page.width, page.height) = (SHEET[0], SHEET[1]);
    page.texts = texts.clone();
    // No unit is given: the sheet has to say it.
    let meaning = meaning(texts, None)?;
    Ok(Read {
        facts: sheet_facts(&page, &meaning.sizes),
        meaning,
    })
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(1.0)
}

/// Without a drawing no size stands at a line: this doubt is none of the text.
fn is_plain(s: &Size) -> bool {
    s.doubts.iter().all(|d| *d == Doubt::NotJoined)
}

fn taken(read: &Read) -> Vec<(&Size, bool)> {
    let all = read.meaning.sizes.sizes.iter();
    all.map(|s| (s, is_plain(s))).collect()
}

/// The sizes, each with whether it has no mark. A number among other words is a size only at a line, and then with a mark.
fn all_sizes(read: &Read) -> Vec<(&Size, bool)> {
    let loose = read.meaning.loose.iter().map(|s| (s, false));
    taken(read).into_iter().chain(loose).collect()
}

fn shown(sizes: &[(&Size, bool)]) -> String {
    let one = |(s, plain): &(&Size, bool)| {
        let value = s.value.map_or("no value".into(), |v| v.to_string());
        let doubts: Vec<_> = s
            .doubts
            .iter()
            .filter(|d| **d != Doubt::NotJoined)
            .collect();
        let mark = match (*plain, doubts.is_empty()) {
            (true, _) => String::new(),
            (false, true) => {
                ", a number among words: a size only at a line, and then marked".into()
            }
            (false, false) => format!(", marked {doubts:?}"),
        };
        format!("{:?} \"{}\" = {value} x{}{mark}", s.kind, s.text, s.count)
    };
    match sizes.is_empty() {
        true => "no size".into(),
        false => sizes.iter().map(one).collect::<Vec<_>>().join("; "),
    }
}

/// A fact of `sheet_facts` in the form of the judge. `same`: is its value the one that the row wants?
fn of_fact<T>(fact: &Fact<T>, same: impl Fn(&T) -> bool, said: String) -> Answer {
    let said = format!("{said}: {} {:?}", fact.why, fact.by);
    let got = match (&fact.value, fact.sure) {
        (Some(v), Sure::Sure) if same(v) => Got::Same(true),
        (Some(v), _) if same(v) => Got::Same(false),
        (Some(_), sure) => Got::Other(sure == Sure::Sure),
        (None, Sure::Unsaid) => Got::Nothing,
        (None, _) => Got::Asked,
    };
    answer(got, said)
}

fn unit(read: &Read, want: Option<Unit>) -> Answer {
    let fact = &read.facts.unit;
    let ours = |u: sizes::Unit| match u {
        sizes::Unit::Mm => Unit::Mm,
        sizes::Unit::Inch => Unit::Inch,
    };
    let said = fact.value.map_or("no unit".to_string(), |v| {
        format!("{} ({:?})", v.unit, v.kind)
    });
    of_fact(fact, |v| want == Some(ours(v.unit)), said)
}

fn scale(read: &Read, want: &Fact_) -> Answer {
    let fact = &read.facts.scale;
    let said = match fact.value {
        Some(ScaleSaid::Ratio([paper, part])) => format!("{paper}:{part}"),
        Some(ScaleSaid::NotToScale) => "not to scale".into(),
        None => "no scale".into(),
    };
    let views: Vec<String> = read.facts.views.iter().flat_map(|v| v.by.clone()).collect();
    let said = format!("{said}, at single views {views:?}");
    let is_same = |v: &ScaleSaid| match (v, want) {
        (ScaleSaid::Ratio([paper, part]), Fact_::Scale(Some([a, b]))) => same(paper * b, part * a),
        (ScaleSaid::NotToScale, Fact_::NoScale) => true,
        _ => false,
    };
    of_fact(fact, is_same, said)
}

/// No word and no symbol: the views have to be tried both ways (RULES 109), which is a question that texts cannot answer.
fn projection(read: &Read, want: Option<&str>) -> Answer {
    let fact = &read.facts.projection;
    let said = fact.value.map_or("no projection", |v| v.name());
    let out = of_fact(fact, |v| want == Some(v.name()), said.into());
    match out.got {
        Got::Nothing => answer(Got::Asked, out.read),
        _ => out,
    }
}

/// The reader has no word for a thickness. It can only hand on a length; one length alone needs no choice, more than one do.
fn thick(read: &Read, want: &Fact_) -> Answer {
    // What is not the thickness does harm only as a size that is taken, as in the table of single texts.
    let all = match want {
        Fact_::NoThick => taken(read),
        _ => all_sizes(read),
    };
    let lengths: Vec<_> = all
        .iter()
        .filter(|(s, _)| s.kind == sizes::Kind::Length)
        .copied()
        .collect();
    let said = shown(&lengths);
    let valued: Vec<_> = lengths.iter().filter(|(s, _)| s.value.is_some()).collect();
    let got = match (want, &valued[..]) {
        (_, []) if !lengths.is_empty() => Got::Asked,
        (Fact_::NoThick, []) => Got::Same(true),
        (_, []) => Got::Nothing,
        (Fact_::Thick(Some(v)), [(s, plain)]) if s.value.is_some_and(|is| same(is, *v)) => {
            Got::Same(*plain)
        }
        (Fact_::NoThick | Fact_::Thick(_), [(_, plain)]) => Got::Other(*plain),
        (Fact_::NoThick, more) => Got::Other(more.iter().any(|(_, plain)| *plain)),
        _ => {
            return answer(
                Got::Asked,
                format!("{said}: several lengths, and none is named as the thickness"),
            );
        }
    };
    answer(got, said)
}

fn rule_for(name: &str) -> Option<For> {
    Some(match name {
        "all" => For::All,
        "decimals" => For::Decimals(None),
        "fractions" => For::Fractions,
        "angles" => For::Angles,
        places => For::Decimals(Some(places.strip_prefix("places")?.parse().ok()?)),
    })
}

fn tolerance(read: &Read, want: &Fact_) -> Answer {
    let fact = &read.facts.tolerance;
    let rules = |g: &GeneralSaid| -> Vec<String> {
        let all = g.rules.iter();
        all.map(|r| format!("{:?} +{} {}", r.of, r.tolerance.upper, r.tolerance.lower))
            .collect()
    };
    let said = fact.value.as_ref().map_or("no rule".to_string(), |g| {
        format!("rules [{}], standard {:?}", rules(g).join("; "), g.standard)
    });
    let close = |name: &str| name.replace([' ', '-'], "").to_uppercase();
    // None: the reader has no rule for these sizes, which is nothing said about them.
    let found = |g: &GeneralSaid| match want {
        Fact_::Tol(name, [upper, lower]) => {
            let of = rule_for(name)
                .unwrap_or_else(|| panic!("\"{name}\" is no kind of general tolerance"));
            let rule = g.rules.iter().find(|r| r.of == of);
            rule.map(|r| same(r.tolerance.upper, *upper) && same(r.tolerance.lower, *lower))
        }
        Fact_::Standard(name) => {
            let standard = g.standard.as_ref();
            standard.map(|s| close(s).contains(&close(name)))
        }
        _ => Some(false),
    };
    match fact.value.as_ref().map(found) {
        Some(None) if fact.sure == Sure::Asked => answer(Got::Asked, said),
        Some(None) => answer(Got::Nothing, said),
        Some(Some(is_same)) => of_fact(fact, |_| is_same, said),
        None => of_fact(fact, |_| false, said),
    }
}

fn count(read: &Read, want: Option<u32>, of: &str) -> Answer {
    let all = all_sizes(read);
    let notes = &read.meaning.sizes.notes;
    let value = number(of);
    let sizes = all
        .iter()
        .filter(|(s, _)| value.is_some_and(|v| s.value.is_some_and(|is| same(is, v))));
    let mut found: Vec<(u32, bool, bool)> = sizes
        .map(|(s, plain)| (s.count, s.counted, *plain))
        .collect();
    if value.is_none() {
        let named = notes
            .iter()
            .filter(|n| n.text.to_uppercase().contains(&of.to_uppercase()));
        found.extend(named.map(|n| (n.count, n.count > 1, n.doubts.is_empty())));
    }
    let note_texts: Vec<String> = notes
        .iter()
        .map(|n| format!("\"{}\" x{}", n.text, n.count))
        .collect();
    let said = format!("{}; notes [{}]", shown(&all), note_texts.join("; "));
    let plain_of = |some: &[&(u32, bool, bool)]| some.iter().any(|f| f.2);
    let right: Vec<_> = found.iter().filter(|f| Some(f.0) == want).collect();
    let got = match want {
        _ if found.is_empty() && all.iter().any(|(s, _)| s.value.is_none()) => Got::Asked,
        _ if found.is_empty() => Got::Nothing,
        Some(_) if !right.is_empty() => Got::Same(plain_of(&right)),
        _ => Got::Other(plain_of(&found.iter().collect::<Vec<_>>())),
    };
    answer(got, said)
}

fn parts(read: &Read, several: bool) -> Answer {
    let fact = &read.facts.parts;
    let said = match fact.value {
        Some(v) if v.several => "several parts",
        _ => "one part",
    };
    // No sign at all of a second part is nothing said, where the row wants several.
    match (several, fact.value) {
        (true, Some(v)) if !v.several => answer(Got::Nothing, "no sign of several parts"),
        _ => of_fact(fact, |v| v.several == several, said.into()),
    }
}

fn sheets(read: &Read, want: Option<u32>) -> Answer {
    let fact = &read.facts.sheets;
    let said = fact.value.map_or("no count".to_string(), |v| {
        let at_least = if v.at_least { " at least" } else { "" };
        format!("sheet {:?} of {}{at_least}", v.this, v.of)
    });
    of_fact(fact, |v| want == Some(v.of), said)
}

/// These sizes and no others: the worst that is found counts.
fn only(read: &Read, want: &[f64]) -> Answer {
    let all = taken(read);
    let mut open = want.to_vec();
    let (mut silent, mut marked, mut asked) = (false, false, false);
    for (s, plain) in &all {
        let wanted = s.value.and_then(|v| open.iter().position(|w| same(*w, v)));
        match (s.value, wanted) {
            (None, _) => asked = true,
            (Some(_), Some(at)) => {
                open.remove(at);
                marked |= !plain;
            }
            (Some(_), None) if *plain => silent = true,
            (Some(_), None) => marked = true,
        }
    }
    let got = match (silent, marked, asked, open.is_empty()) {
        (true, ..) => Got::Other(true),
        (_, true, ..) => Got::Same(false),
        (_, _, true, _) => Got::Asked,
        (.., false) => Got::Nothing,
        (.., true) => Got::Same(true),
    };
    answer(got, shown(&all))
}

pub fn answer_to(read: &Read, fact: &Fact_) -> Answer {
    match fact {
        Fact_::Unit(want) => unit(read, *want),
        Fact_::Scale(_) | Fact_::NoScale => scale(read, fact),
        Fact_::Projection(want) => projection(read, want.as_deref()),
        Fact_::Thick(_) | Fact_::NoThick => thick(read, fact),
        Fact_::Tol(..) | Fact_::Standard(_) | Fact_::NoTol => tolerance(read, fact),
        Fact_::Count(want, of) => count(read, *want, of.trim_start_matches(['Ø', 'R'])),
        Fact_::Parts(several) => parts(read, *several),
        Fact_::Sheets(want) => sheets(read, *want),
        Fact_::Sizes(want) => only(read, want),
    }
}
