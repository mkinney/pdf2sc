//! A whole text that is one size: its sign, its number, its tolerance, how often it is there and what stands behind it. What is
//! left over is a doubt or a word of its name, and nothing is dropped.
//! Provenance: port of `size` and `SIZE` in `web/page/read-words.js`, of this repository.

use super::Unit;
use super::doubt::{Doubt, Word};
use super::letters::{tidy, upper};
use super::one_side::{ONE, one_side};
use super::pattern::{Found, patterns};
use super::reading::{Either, Reading, Sort};
use super::run::Run;
use super::sound;
use super::turned::turned;
use super::value::{self, Tolerance, plain};

pub const NUMBER: &str =
    r"(?:\d+[ -]\d+ ?[/⁄] ?\d+|\d+ ?[/⁄] ?\d+|\d+[.,]\d+(?:[.,]\d+)?|\d+\.?|[.,]\d+)";
pub const SIGN: &str = r"(?:Ø|SØ|SR|R|DIA\.?|□)";
/// Of two limits only a 0 needs no sign. It is a number of its own: 60 +0.1 is not 6 with 0 +0.1.
pub const ZERO: &str = r"(?<![\d.,])0(?:[.,]0*)?(?![\d.,])";
pub const UNIT: &str = r#"(?:MM|INCH|IN\.?|")"#;
pub const BEHIND: &str = r"DIA\.?|RAD\.?|R|THRU(?: ALL)?|TYP\.?|REF\.?|MAX\.?|MIN\.?|BSC\.?|BASIC|HOLES?|PLACES?|PLCS?\.?|EQ\.? ?SP\.?|EQUALLY SPACED|[A-HJ-NP-Z]{1,2}\d{1,2}|B\.?C\.?";

/// ±0.1, +0.1 -0.05, +0.1 0 or 0 -0.1, with the parts above put in.
pub fn limits_form() -> String {
    format!(
        r"(?:± ?{NUMBER}|[+-] ?{NUMBER} ?/? ?[+-] ?{NUMBER}|[+-] ?{NUMBER}(?: ?/ ?| ){ZERO}|{ZERO}(?: ?/ ?| )[+-] ?{NUMBER})"
    )
}

fn size_form() -> String {
    let limits = limits_form();
    // (4) 8 DIA, as people write it at home (#301): how many, in brackets before the size.
    let count = r"(?:(?:\((?<many>\d{1,2})\)(?= ?[Ø.\d])|(?<count>\d{1,3}) ?(?:[X×](?= ?[Ø.\dRS□(])|(?:HOLES?|PLACES?|PLCS?\.?)(?= ))) ?)?";
    let degree = r#"(?<degree> ?(?:°|DEG\.?)(?: ?\d+ ?')?(?: ?\d+ ?")?)?"#;
    let times = r"(?: ?\(?(?<![\d.,])(?<times>\d{1,3}) ?(?:X|PLACES?|PLCS?\.?|HOLES?)\)?)?";
    let front = format!(r"^{count}(?<sign>{SIGN})? ?(?<number>{NUMBER}){degree}(?<unit> ?{UNIT})?");
    let middle = format!(r"(?:(?<tolerance>{limits})|(?<one>{ONE}))?(?<tail> ?(?:°|{UNIT}))?");
    let end = format!(
        r"(?<bevel> ?[X×] ?{NUMBER} ?°)?(?<behind>(?: ?,? ?(?:{BEHIND})(?![A-Z]))*){times}$"
    );
    format!("{front} ?{middle}{end}")
}

patterns! {
    SIZE = new("{}", size_form());
    ROUND = new(r"Ø|DIA");
    RADIUS_BEHIND = new(r"\bR(?:AD\.?)?(?![A-Z])");
    NO_RADIUS = new(r"REF|THRU|[A-Z]\d+");
    DEGREE = new(r" ?°");
    DEG = new(r"DEG\.?");
    SLASH = new(r" ?[/⁄] ?");
    MIXED = new(r"-(?=\d+/)");
    /// 100-25-10 is no size with two limits: they need a sign each, or a blank between them.
    CHAIN = new(r"^(?:-[\d.,]+-|\+[\d.,]+\+)[\d.,]+$");
    MAYBE_THOUSAND = new(r"^\d{{1,3}},\d{{3}}$");
    /// The parts of a tolerance: how it is written with single blanks.
    FIRST_SIGN = new(r"^([+-]) ?");
    LIMIT_SLASH = new(r" ?/ ?(?=[+-])");
    NEXT_SIGN = new(r"([\d.,]) ?([+-]) ?");
    SAID_BY_KIND = any_case(r"\b(?:DIA|RAD|R|REF)\b\.?");
    TYPICAL = any_case(r"\bTYP(?:ICAL)?\b");
    /// How often: TYP says no more when a number says it too.
    COUNTED = any_case(r"\b(?:TYP(?:ICAL)?|HOLES?|PLACES?|PLCS?)\b\.?");
    COUNT_WORD = new(r"HOLES?|PLACES?|PLCS?");
    FIT = new(r"(?:^|[ ,\d])[A-HJ-NP-Z]{{1,2}}\d{{1,2}}");
    BOLT_CIRCLE = new(r"B\.?C\b");
    BASIC = new(r"BSC|BASIC");
    TIMES_X = new(r"^\d+ ?[X×]");
    TIMES_CLOSE = new(r"^\d+[X×] ");
}

/// The unit that stands at a number, by its letters.
pub fn unit_of(own: &str) -> Option<Unit> {
    let mm = upper(own).contains("MM");
    (!own.is_empty()).then_some(if mm { Unit::Mm } else { Unit::Inch })
}

fn sort_of(angle: bool, sign: &str, behind: &str) -> Sort {
    let radius = sign.ends_with('R') || RADIUS_BEHIND.is(&behind.replace("REF", ""));
    if angle {
        Sort::Angle
    } else if ROUND.is(&format!("{sign}{behind}")) {
        Sort::Diameter
    } else if radius {
        Sort::Radius
    } else {
        Sort::Length
    }
}

/// The text of a size without its tolerance: "Ø9 mm", `1.5"`, 45°30'.
fn text_of(sort: Sort, number: &str, degree: &str, own: &str) -> String {
    let sign = match sort {
        Sort::Diameter => "Ø",
        Sort::Radius => "R",
        _ => "",
    };
    if sort == Sort::Angle {
        let degree = DEG.replaced(&degree.replace(' ', ""), |_| "°".into());
        return format!("{number}{degree}");
    }
    let own = own.trim_start_matches(' ');
    let gap = if own.starts_with(['M', 'I']) { " " } else { "" };
    format!("{sign}{number}{gap}{}", own.to_lowercase())
}

/// How a tolerance is written with one blank between its limits.
fn written(text: &str) -> String {
    let first = |f: &Found| f.group(1).unwrap_or_default();
    let s = FIRST_SIGN.replaced(text, first);
    let s = LIMIT_SLASH.replaced(&s, |_| " ".into());
    NEXT_SIGN.replaced(&s, |f| {
        format!("{} {}", first(f), f.group(2).unwrap_or_default())
    })
}

/// Two limits above each other: the upper one is the size, the lower one its tolerance.
fn from_pair([a, b]: &[String; 2]) -> Option<Tolerance> {
    let digits = |s: &str| s.split_once(['.', ',']).map_or(0, |(_, p)| p.len());
    let most = digits(a).max(digits(b)).min(12);
    let differ = plain(b)? - plain(a)?;
    let exact: f64 = format!("{differ:.most$}").parse().ok()?;
    Some(Tolerance {
        upper: exact.max(0.0),
        lower: exact.min(0.0),
    })
}

/// The words behind a number that change what it means.
fn meaning(read: &mut Reading, rest: &str) {
    let up = upper(rest);
    if FIT.is(&up) {
        read.doubt(Doubt::Fit(rest.into()));
    }
    let words = [
        (up.contains("TYP"), Word::Typical),
        (up.contains("MAX"), Word::AtMost),
        (up.contains("MIN"), Word::AtLeast),
        (BASIC.is(&up), Word::Basic),
        (up.contains("EQ"), Word::Spaced),
        (BOLT_CIRCLE.is(&up), Word::BoltCircle),
    ];
    for (_, word) in words.into_iter().filter(|w| w.0) {
        read.doubt(Doubt::Word(word));
    }
}

fn slice(text: &str, span: Option<(usize, usize)>) -> String {
    let (from, to) = span.unwrap_or((0, 0));
    text.chars().skip(from).take(to - from).collect()
}

/// `unit`: that of the drawing. The limits of the run belong to this number.
pub fn size(r: &Run, whole: &str, unit: Option<Unit>) -> Option<Reading> {
    let bare = whole.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
    let inner = bare.unwrap_or(whole);
    let up = upper(inner);
    let Some(m) = SIZE.find(&up) else {
        return turned(r, whole, unit);
    };
    let part = |name: &str| m.named(name).unwrap_or_default();
    let (sign, behind, tail) = (part("sign"), part("behind"), part("tail"));
    let own = m.named("unit").unwrap_or_else(|| DEGREE.without(&tail));
    let degree = m
        .named("degree")
        .or(tail.contains('°').then(|| "°".into()))
        .unwrap_or_default();
    let angle = !degree.is_empty();
    let number = SLASH.replaced(&part("number"), |_| "/".into());
    let number = MIXED.replaced(&number, |_| " ".into());
    let sort = sort_of(angle, &sign, &behind);
    let mut read = Reading::new(sort, text_of(sort, &number, &degree, &own));
    if MAYBE_THOUSAND.is(&number) && !number.starts_with("0,") {
        // 1,250 can be two numbers: a person says which.
        read.others = vec![number.replace(',', "."), number.replace(',', "")];
    }
    let signs = format!("{sign}{behind}");
    if ROUND.is(&signs) && format!("{sign}{}", NO_RADIUS.without(&behind)).contains('R') {
        read.doubt(Doubt::TwoSigns);
        read.word(inner);
    }
    read.unit = unit_of(own.trim());
    let value = match (read.unit, unit) {
        _ if angle => value::angle(&read.text),
        (Some(own), Some(set)) if own != set => {
            read.doubt(Doubt::OtherUnit(own));
            Err(String::new())
        }
        _ => value::value(&number),
    };
    read.value = value
        .map_err(|why| {
            if !why.is_empty() {
                read.doubt(Doubt::NoValue(why));
            }
        })
        .ok();
    let is_whole = read_tolerance(&mut read, r, &m, inner, &number, unit);
    is_whole.then_some(())?;
    // What stands behind the number, in the letters of the drawing: h7 is another fit than H7.
    let said = slice(inner, m.span_of("behind"));
    let count = m.named("count").or_else(|| m.named("many"));
    let times = m.named("times");
    let mut rest = SAID_BY_KIND.without(&said);
    if count.is_some() || times.is_some() {
        if TYPICAL.is(&rest) {
            read.told
                .push("TYP: it counts for all places of its number of times.".into());
        }
        rest = COUNTED.without(&rest);
    }
    let rest: Vec<&str> = rest.split(' ').filter(|w| !w.is_empty()).collect();
    let rest = rest.join(" ");
    let rest = rest.trim_matches([' ', ',']);
    read.word(rest);
    meaning(&mut read, rest);
    if sign.starts_with('□') {
        read.doubt(Doubt::Word(Word::Square));
        read.word("square");
    }
    if sign.starts_with('S') {
        read.doubt(Doubt::Word(Word::Ball));
        read.word("ball");
    }
    counts(&mut read, count.as_deref(), times.as_deref(), &behind);
    let by_x = count.is_some() && TIMES_X.is(&up);
    if by_x && sort == Sort::Length && !sign.starts_with('□') && m.named("bevel").is_none() {
        read.either = Some(Either {
            n: count.and_then(|c| c.parse().ok()).unwrap_or(1),
            apart: !TIMES_CLOSE.is(&up),
            number: number.clone(),
        });
    }
    read.reference = bare.is_some() || behind.contains("REF");
    read.signed = !sign.is_empty() || sort != Sort::Length;
    sound::check(&mut read, whole, inner, &number, &behind, unit);
    Some(read)
}

fn counts(read: &mut Reading, count: Option<&str>, times: Option<&str>, behind: &str) {
    if COUNT_WORD.is(behind) && count.is_none() && times.is_none() {
        read.doubt(Doubt::Count(String::new()));
    }
    let n: u32 = count.or(times).map_or(1, |n| n.parse().unwrap_or(0));
    if n < 1 || (count.is_some() && times.is_some()) {
        let both: Vec<&str> = count.into_iter().chain(times).collect();
        let both = both.join(", ");
        read.word(format!("{both} times?"));
        read.doubt(Doubt::Count(both));
    }
    read.count = n.max(1);
    read.counted = count.is_some() || times.is_some();
}

/// Limits of its own come first. False: what stands behind the number is no part of a size, such as 1.01-1.03.
fn read_tolerance(
    read: &mut Reading,
    r: &Run,
    m: &Found,
    inner: &str,
    number: &str,
    unit: Option<Unit>,
) -> bool {
    let stacked = r.limits.is_some() || r.pair.is_some();
    if !stacked && sound::is_glued(&m.named("tolerance").unwrap_or_default()) {
        return false;
    }
    let one = m.named("one");
    let inch = read.sort != Sort::Angle && unit.or(read.unit) == Some(Unit::Inch);
    let alone = one.as_deref().filter(|_| !stacked);
    let side = alone.and_then(|one| one_side(number, read.value, one, inch));
    let mut limits = match &r.limits {
        Some([a, b]) => tidy(&format!("{a} {b}"))
            .replace("+ ", "+")
            .replace("- ", "-"),
        None => written(&m.named("tolerance").unwrap_or_default()),
    };
    if (alone.is_some() && side.is_none())
        || (m.named("bevel").is_some() && limits.is_empty() && side.is_none())
    {
        return false;
    }
    let tail = m.named("tail").unwrap_or_default();
    // 30° ±.5 mm: no angle has such limits, so its words ask (#301).
    if read.sort == Sort::Angle && !tail.is_empty() && !tail.contains('°') {
        return false;
    }
    let mut parsed = value::tolerance(&limits, None);
    if CHAIN.is(&m.named("tolerance").unwrap_or_default()) {
        parsed = None;
    }
    if let Some(side) = side {
        parsed = side.tolerance;
        read.one_side = one.clone();
        limits = one.clone().unwrap_or_default();
        if side.sure {
            read.told.push(side.said);
        } else {
            read.doubt(Doubt::OneLimit(format!(
                "{} Look whether that is meant.",
                side.said
            )));
        }
    }
    let at_number = m.named("unit").unwrap_or_default();
    let other_unit = !at_number.is_empty() && !tail.is_empty() && read.sort != Sort::Angle;
    if other_unit && at_number.contains("MM") != tail.contains("MM") {
        parsed = None;
        limits += &tail;
    }
    if let Some(more) = m.named("tolerance").or(one).filter(|_| stacked) {
        read.doubt(Doubt::MoreTolerances(more.trim().into()));
        read.word(more.trim());
    }
    if m.named("bevel").is_some() {
        let bevel = slice(inner, m.span_of("bevel")).trim().to_string();
        read.word(bevel.clone());
        read.doubt(Doubt::Chamfer(bevel));
    }
    if let Some(pair) = r.pair.as_ref().filter(|_| read.value.is_some()) {
        parsed = from_pair(pair);
        limits = pair.join(" / ");
        let [a, b] = pair.clone();
        read.doubt(Doubt::TwoLimits(a, b));
    }
    read.tolerance = parsed.filter(|_| read.value.is_some());
    sound::limits(read, &limits);
    if !limits.is_empty() && (parsed.is_none() || read.value.is_none()) {
        read.word(limits.clone());
        read.doubt(Doubt::Tolerance(limits));
    }
    true
}
