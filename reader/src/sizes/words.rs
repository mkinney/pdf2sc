//! What a text of a drawing says: a size, a hole with its depth, a thread, a chamfer, or a number that nobody can read for sure.
//! A pattern takes the whole text or nothing: what is left over goes into the words of the size, and asks.
//! Provenance: port of `readRun`, `parts`, `cut`, `among` and `markOf` in `web/page/read-words.js`, of this repository.

use super::Unit;
use super::bores::bored;
use super::brackets::Bracket;
use super::dates::is_date;
use super::doubt::{Doubt, Word};
use super::letters::{readable, strange, tidy, upper};
use super::measure::{BEHIND, NUMBER, SIGN, UNIT, ZERO, limits_form, size};
use super::note_units::in_one_unit;
use super::pattern::{Found, patterns};
use super::reading::{About, Reading, Sort};
use super::run::Run;
use super::sound::unguess;
use super::sums::steps;
use super::synonyms::{is_name, plain};
use super::threads::{CUT, threads};
use super::twice::{beside as told, in_unit, rounded, second, square};
use super::whole::{chamfer, of_note};
use super::works::work_of;

patterns! {
    DEPTH = new(r" ?(?:↧ ?(?<a>{NUMBER})(?: ?{UNIT})?|[X×]? ?(?<b>{NUMBER})(?: ?{UNIT})? ?(?:DEEP|DP\.?|DEPTH))(?<more> (?:MIN|MAX)\.?)?$");
    CHAMFER = new(r"^(?:\d{{1,3}} ?[X×] ?)?(?:{NUMBER} ?[X×] ?{NUMBER} ?°|\d*[./,]\d+ ?[X×] ?{NUMBER})(?: .*)?$|CHAM");
    /// The number at one of these words is the diameter of a hole; not of a tool, a bar or a depth.
    HOLE = new(r"(?<![A-Z-])(?<!\bTAP ){CUT}(?: ?(?:AND|&|\+) ?{CUT})*(?! ?(?:RODS?|BUSH|JIG|POINT|TIP|BITS?|SIZE|DEPTH|DEEP|LENGTH|STOP))");
    /// One hole, named as such, and no count before it: 6mm HOLE, HOLE 1/4.
    ONE_HOLE = new(r"(?<![A-Z-])(?<!\d )HOLE(?![A-Z-])");
    /// The depth behind a thread.
    DEEP = new(r"(?<=.)[ ,]*(?:↧ ?{NUMBER}|(?:[X×] ?| ){NUMBER} ?(?:DEEP|DP\.?|DEPTH))$");
    /// A hole that a screw goes through: the thread is the one of the screw.
    CLEARANCE = new(r"^(?:(?<n>\d{{1,3}})(?: ?[X×]| (?:PLACES?|PLCS?)\.?| (?=CLEARANCE HOLES)),? ?)?CLEARANCE(?: HOLES?)?(?: FOR)? (?<a>.+)$|^(?<b>.+?) CLEARANCE(?: HOLES?)?(?:[ ,]+(?<behind>THRU(?: ALL)?|\(?\d{{1,3}} ?(?:[X×]|PLACES?\b|PLCS?\b\.?|HOLES?\b)\)?|\(\d{{1,3}}\)))?$");
    /// A size among other words: DRILL .213, .256 TO PIN, .7500 (.745).
    AMONG = new(r#"^(?<before>[A-Z][A-Z .]{{1,24}} )?(?<size>(?:\d{{1,3}} ?[X×] ?)?{SIGN}? ?{NUMBER}(?: ?{})?(?: ?(?:°(?: ?\d+ ?')?|"|(?:MM|INCH|IN)(?![A-Z]))(?!\d))?)(?<words>[ ,;(+/±*-].{{0,50}})?$"#, limits_form());
    /// What can stand beside a size as a text of its own: a tolerance, a count, a word such as TYP or a fit.
    APART = new(r"^\(?({}|[+-] ?(?=[\d ]*[.,/]){NUMBER}|\+ ?\d+)( ?(?:°|{UNIT}))?\)?$", limits_form());
    /// 4 THRU HOLES says how many; 10 THRU HOLE is one hole and its size.
    TIMES = new(r"^\(?(\d{{1,3}}) ?(?:[X×]|PLACES?|PLCS?\.?|HOLES?|THRU HOLES)\)?$");
    /// R10 alone is a radius and M6 a thread, no fit.
    WORD = new(r"^(?!S?R ?\d|M\d)\(?(?:(?:{BEHIND})(?![A-Z])[ ,]*)+\)?$");
    /// How many, and no size: 4 HOLES EQ SP.
    MANY = new(r"^\(?\d{{1,3}} ?(?:HOLES?|PLACES?|PLCS?)(?![A-Z])\D*$");
    BORED = new(r"^(?:\d{{1,3}} ?[X×] ?)?[⌴⌵]");
    IN_SQUARE = new(r"^\[ ?([^\[\]]*?) ?\]$");
    NO_LETTERS = new(r"^[^A-Za-z]{{2,20}}$");
    LAST_X = new(r" ?[Xx×]$");
    BLANKS = new(r"\s+");
    LEAD_SIGN = new(r"^([+-]) ");
    WHOLE = new(r"^Ø?\d+$");
    /// 2 DRILL 3/8 is not 2 3/8 (#45).
    ENDS_SPLIT = new(r"[/⁄]$");
    ENDS_NUMBER = new(r"\d[ -]*$");
    BEGINS_FRACTION = new(r"^(?:\d+ ?)?[/⁄]");
    FIRST_DIGIT = new(r"[\d.,]");
    /// Some CAD fonts have the sign Ø at the place of the letter n, and then the file says n3.10 (#126).
    LETTER = new(r"^(\(?(?:\d{{1,3}} ?[Xx×] ?)?)n ?(?=[.,]?\d)");
    BEGINS_LETTER = new(r"^\(?n\d");
    MAYBE_FIT = new(r"^\(?n");
    /// The limits of a fit n, also in brackets: both are more than 0, since its lower one is 5 D^0.34 or more. Source: ISO
    /// 286-1:1988, formulae for the fundamental deviations. So n20 ±0.1 and n20 +0.1 0 are no fits (#197).
    FIT_LIMITS = new(r" ?[(\[]? ?\+(?!.*(?:[-±]|{ZERO})).*$");
    /// A sign for a diameter that is a text of its own, or stands at the end of one: 4X Ø.
    ENDS_ROUND = new(r"(?:^|[ (Xx×])Ø$");
}

/// Does the text begin with a number, also one that is only a fraction in one letter (#197)?
pub fn is_number(text: &str) -> bool {
    tidy(text).starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','))
}

/// Is the text the sign for a diameter, and the next one its number?
pub fn sign_before(text: &str, next: &str) -> bool {
    is_number(next) && ENDS_ROUND.is(&tidy(text))
}

/// n9 can be a fit beside its size. With no number near it (`lone`), `read_run` takes it for a Ø9 whose sign is the letter n in
/// the file (#126).
pub fn lone_letters(runs: &mut [Run]) {
    let beside = |r: &Run, o: &Run| {
        o.has_digit()
            && !BEGINS_LETTER.is(&o.text)
            && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999
            && (o.x0 - r.x1).max(r.x0 - o.x1) < 2.0 * r.size
            && (o.y - r.y).abs() < 2.5 * r.size
    };
    for i in 0..runs.len() {
        let r = &runs[i];
        let mut others = runs[..i].iter().chain(&runs[i + 1..]);
        if BEGINS_LETTER.is(&r.text) && !others.any(|o| beside(r, o)) {
            runs[i].lone = true;
        }
    }
}

/// What a text of its own says about the size beside it.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Tolerance(String),
    Count(u32),
    Word(String),
}

pub fn mark_of(text: &str) -> Option<Mark> {
    let up = upper(&tidy(text));
    if let Some(found) = APART.find(&up) {
        let limits = found.group(1).unwrap_or_default();
        let sign = |f: &Found| f.group(1).unwrap_or_default();
        let unit = found.group(2).unwrap_or_default();
        return Some(Mark::Tolerance(LEAD_SIGN.replaced(&limits, sign) + &unit));
    }
    let times = TIMES.find(&up).and_then(|t| t.group(1)?.parse().ok());
    if let Some(n) = times.filter(|n| *n > 0) {
        return Some(Mark::Count(n));
    }
    WORD.is(&up).then(|| Mark::Word(tidy(text)))
}

pub fn unread(text: &str) -> Vec<Reading> {
    if text.chars().count() > 40 {
        return Vec::new();
    }
    let mut read = Reading::nothing(text, true, Doubt::Unread(text.into()));
    read.word(text);
    vec![read]
}

/// The two limits that the run has above each other, as one text.
pub fn beside(r: &Run) -> String {
    let both = r.limits.as_ref().or(r.pair.as_ref());
    both.map_or(String::new(), |b| b.join(" "))
}

fn together(a: &str, b: &str) -> String {
    let all = [a, b].into_iter().filter(|t| !t.is_empty());
    all.collect::<Vec<_>>().join(", ")
}

fn part(text: &str, from: usize, to: usize) -> String {
    text.chars().take(to).skip(from).collect()
}

/// A size with one word such as DRILL or REAM in it, and nothing else that is not known: the diameter of a hole. A person looks when
/// the number can be another one.
fn cut(r: &Run, text: &str, unit: Option<Unit>) -> Option<Reading> {
    let mut found = HOLE.all(&upper(text));
    if found.is_empty() {
        found = ONE_HOLE.all(&upper(text));
    }
    let [word] = &found[..] else { return None };
    let long = text.chars().count();
    let left = part(text, 0, word.start()).trim().to_string();
    let right = part(text, word.end(), long);
    let right = right.trim_start_matches([' ', ':', ',']);
    if ENDS_SPLIT.is(&left) || (ENDS_NUMBER.is(&left) && BEGINS_FRACTION.is(right)) {
        return None;
    }
    let rest = BLANKS.replaced(&format!("{left} {right}"), |_| " ".into());
    let rest = rest.trim_matches([' ', ':', ',', '-']);
    let mut main = size(r, rest, unit).filter(|_| !MANY.is(&upper(rest)))?;
    // DRILL says more than THRU: it is a hole at any line, and a whole number can be the one of a drill. HOLE does not.
    if !ONE_HOLE.is(&word.all()) {
        unguess(&mut main);
    }
    let of_hole = matches!(main.sort, Sort::Length | Sort::Diameter);
    main.value.filter(|_| of_hole)?;
    let said = part(text, word.start(), word.end());
    if main.sort == Sort::Length {
        // 7 DRILL can also be the number of a drill, or how many; HOLE 1 also the name of a hole, in mm too.
        if WHOLE.is(&main.text) && (unit != Some(Unit::Mm) || ONE_HOLE.is(&word.all())) {
            main.doubt(Doubt::ByWord(said.clone()));
            main.doubt(Doubt::DrillNumber);
        }
    }
    if main.sort == Sort::Length {
        main.text.insert(0, 'Ø');
    }
    main.sort = Sort::Diameter;
    main.signed = true;
    main.words.insert(0, said);
    Some(main)
}

/// The number counts only when it stands at a line of the drawing; else the text is a note.
fn among(r: &Run, text: &str, unit: Option<Unit>) -> Option<Reading> {
    let m = AMONG.find(&upper(text))?;
    let around = ["before", "words"].map(|n| m.span_of(n));
    let words: Vec<String> = around
        .into_iter()
        .flatten()
        .map(|(a, b)| part(text, a, b).trim().to_string())
        .collect();
    if words.is_empty() {
        return None;
    }
    let (from, to) = m.span_of("size")?;
    let mut read = size(r, &part(text, from, to), unit)?;
    let named = words.iter().all(|w| is_name(w));
    let words = words.join(" ... ");
    // .25 THK is a length with its name.
    if !named {
        read.doubt(Doubt::Among(words.clone()));
    }
    read.word(words);
    read.loose = true;
    Some(read)
}

/// The size of a hole with what follows it: Ø9 ↧12. Limits belong to the number that they stand at: to the depth when its number
/// stands before them, else to the hole (#47).
fn with_depth(r: &Run, text: &str, unit: Option<Unit>, head: &str) -> Option<Vec<Reading>> {
    let depth = DEPTH.find(&upper(text))?;
    let limits = beside(r);
    let known = text.starts_with(head);
    let number = FIRST_DIGIT.find(&depth.all()).map_or(0, |d| d.start());
    let its = limits.is_empty() || !known || depth.start() + number < head.chars().count();
    let own = part(text, depth.start(), usize::MAX);
    let deep = together(own.trim(), if its { &limits } else { "" });
    let mut out = Vec::new();
    if depth.start() > 0 {
        let mut bare = r.clone();
        if its {
            (bare.limits, bare.pair) = (None, None);
        }
        let before = LAST_X.without(&part(text, 0, depth.start()));
        let hole = cut(&bare, &before, unit).or_else(|| size(&bare, &before, unit));
        let Some(hole) = hole else {
            return Some(unread(&together(text, &limits)));
        };
        out.push(hole);
    }
    let mut note = Reading::new(Sort::Note(About::Depth), deep);
    // .75 MIN: the hole can be deeper.
    let limit = depth.named("more").map(|m| match m.contains("MIN") {
        true => Word::AtLeast,
        false => Word::AtMost,
    });
    note.doubts.extend(limit.map(Doubt::Word));
    out.push(note);
    if !limits.is_empty() && !known {
        for read in &mut out {
            read.doubt(Doubt::HoleOrDepth(limits.clone()));
        }
    }
    Some(out)
}

/// The thread of a screw that goes through a hole.
fn clearance(up: &str, text: &str) -> Option<Reading> {
    let m = CLEARANCE.find(up)?;
    let thread = m.named("a").or_else(|| m.named("b"))?;
    let times = m.named("n").map(|n| format!("{n}X"));
    let all = times.into_iter().chain([thread]).chain(m.named("behind"));
    let screw = threads(&all.collect::<Vec<_>>().join(" "))?;
    let mut read = Reading::new(Sort::Note(About::Other), text);
    read.count = screw.count;
    read.doubt(Doubt::Clearance);
    for doubt in screw.doubts {
        if Some(&doubt) != screw.range.as_ref() {
            read.doubt(doubt);
        }
    }
    Some(read)
}

/// `head`: the part of the text that stands before the limits of the run, when it has some.
fn parts(r: &Run, text: &str, unit: Option<Unit>, head: &str) -> Vec<Reading> {
    let up = upper(text);
    let limits = beside(r);
    if limits.is_empty() {
        if let Some(read) = clearance(&up, text) {
            return vec![read];
        }
        // Its depth is a part of the note, and no count: M6 X 12 DEEP, M6 ↧12.
        if let Some(thread) = threads(&DEEP.without(&up)) {
            return vec![of_note(text, thread)];
        }
    }
    if let Some(read) = steps(r, &up, unit) {
        return vec![read];
    }
    if CHAMFER.is(&up) {
        return vec![chamfer(&up, together(text, &limits))];
    }
    if BORED.is(&up) {
        return bored(r, text, unit, head);
    }
    if let Some(reads) = with_depth(r, text, unit, head) {
        return reads;
    }
    let one = || {
        cut(r, text, unit)
            .or_else(|| size(r, text, unit))
            .or_else(|| among(r, text, unit))
    };
    let one = if MANY.is(&up) { None } else { one() };
    one.map_or_else(|| unread(&together(text, &limits)), |read| vec![read])
}

/// The readings of a run: one, or a hole and its depth; nothing when it is no size.
pub fn read_run(r: &Run, unit: Option<Unit>) -> Vec<Reading> {
    let whole = r.after.as_ref().map(|a| format!("{} {a}", r.text));
    let whole = tidy(whole.as_ref().unwrap_or(&r.text));
    if let Some((own, note)) = in_one_unit(r, &whole, unit) {
        let mut reads = read_run(&own, unit);
        note.tell(&mut reads);
        return reads;
    }
    let said = plain(&whole);
    if is_date(&said) || work_of(&said).is_some() {
        return Vec::new();
    }
    let both = if beside(r).is_empty() {
        in_unit(&said, unit)
    } else {
        said
    };
    if r.limits.is_none() && r.pair.is_none() && !r.lone && mark_of(&both).is_some() {
        return Vec::new();
    }
    let said = plain(&tidy(&r.text));
    // n6 near another number is a fit, also with its limits (`lone_letters`).
    let fit = || {
        let limits = r.limits.as_ref().map_or(String::new(), |l| l.join(" "));
        let all = tidy(&format!("{said} {limits}"));
        !r.lone && MAYBE_FIT.is(&said) && mark_of(&FIT_LIMITS.without(&all)).is_some()
    };
    if LETTER.is(&said) && !fit() {
        let sign = |f: &Found| f.group(1).unwrap_or_default() + "Ø";
        let own = Run {
            text: LETTER.replaced(&said, sign),
            ..r.clone()
        };
        let mut reads = read_run(&own, unit);
        if let Some(main) = reads.first_mut().filter(|m| m.sort == Sort::Diameter) {
            main.letter = true;
            main.told.push(format!("The file has the letter n before this number: {said}. Some fonts have the sign Ø there, so it is read as a diameter."));
        }
        return reads;
    }
    let (left, inside) = square(&both);
    let first = |f: &Found| f.group(1).unwrap_or_default();
    let without = |s: &str| {
        if inside.is_empty() {
            IN_SQUARE.replaced(s, first)
        } else {
            inside
                .iter()
                .fold(s.to_string(), |t, x| t.replacen(x, "", 1))
        }
    };
    let text = if inside.is_empty() {
        without(&both)
    } else {
        left
    };
    if !text.contains(|c: char| c.is_ascii_digit()) || text.chars().count() > 80 {
        return Vec::new();
    }
    if strange(&text) {
        let known = NO_LETTERS.is(&text);
        let nothing = || Reading::nothing(&readable(&text), false, Doubt::Strange);
        return known.then(nothing).into_iter().collect();
    }
    let round = if inside.is_empty() {
        rounded(r, &text, unit)
    } else {
        None
    };
    let mut reads = match round {
        Some(read) => vec![read],
        None => parts(r, &text, unit, &without(&said)),
    };
    if let Some(main) = reads.first_mut().filter(|m| m.is_size()) {
        if let Some(other) = &r.second {
            told(main, r, other, unit);
        } else if !inside.is_empty() {
            second(main, &inside, unit);
        } else if text != both {
            main.doubt(Doubt::SquareBrackets);
        }
    }
    reads
}

/// The same with what the brackets say that are drawn around the run.
pub fn read_drawn(r: &Run, unit: Option<Unit>) -> Vec<Reading> {
    let mut reads = read_run(r, unit);
    for read in &mut reads {
        match r.bracket {
            Some(Bracket::Both) if read.is_size() => read.reference = true,
            Some(_) => read.doubt(Doubt::Bracket),
            None => {}
        }
    }
    reads
}
