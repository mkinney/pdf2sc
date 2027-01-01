//! Compares what the reader sees in a row with what the table wants. The worst is a wrong thing without a mark.
//! Provenance: original code. It shares no code with the reader.

use crate::seen::{Level, Seen, Thing, What, numbers, unit_of};
use crate::table::{Answer, Fact, Feature, Kind, Row};
use pdf2sc_reader::sizes::{For, General};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// A wrong value or a wrong kind, or a part that got lost, or a guess: and nothing says so. The worst.
    Unmarked,
    /// It has a mark that it should not have, or it is wrong and marked.
    Marked,
    /// A question about something that is clear, or that says nothing about a size.
    Asked,
    /// Listed as a note that nothing was made from, though it says something.
    Lost,
    Right,
}

impl Outcome {
    pub const ALL: [Self; 5] = [
        Self::Unmarked,
        Self::Marked,
        Self::Asked,
        Self::Lost,
        Self::Right,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Unmarked => "unmarked",
            Self::Marked => "marked",
            Self::Asked => "asked",
            Self::Lost => "lost",
            Self::Right => "right",
        }
    }
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-5 * a.abs().max(1.0) && (a == 0.0) == (b == 0.0)
}

/// Letters that mean the same made one, and no blanks.
fn close(text: &str) -> String {
    let one = |c: char| match c {
        '×' => 'X',
        '⁄' => '/',
        c => c,
    };
    let all = text.chars().filter(|c| !c.is_whitespace() && *c != '#');
    all.map(one).collect::<String>().to_uppercase()
}

/// What a row wants, piece by piece: a depth is a piece of its own, as in the reader.
enum Want<'a> {
    Size(&'a Feature),
    Depth(f64),
    Thread(&'a str, u32),
    Chamfer(&'a [f64], u32),
}

fn wants(facts: &[Fact]) -> Vec<Want<'_>> {
    let mut out = Vec::new();
    for fact in facts {
        match fact {
            Fact::Size(f) => {
                if f.kind != Kind::Depth {
                    out.push(Want::Size(f));
                }
                out.extend(f.depth.map(Want::Depth));
            }
            Fact::Thread { name, count, depth } => {
                out.push(Want::Thread(name, *count));
                out.extend(depth.map(Want::Depth));
            }
            Fact::Chamfer { numbers, count } => out.push(Want::Chamfer(numbers, *count)),
            _ => {}
        }
    }
    out
}

fn is_size(f: &Feature, what: &What) -> bool {
    let What::Size {
        kind,
        value,
        count,
        tolerance,
        reference,
        basic,
        words,
    } = what
    else {
        return false;
    };
    let words = words.to_uppercase();
    let through = ["THRU", "THROUGH", "DURCH"]
        .iter()
        .any(|w| words.contains(w));
    let is_bored = |name: &str| words.contains(&name.to_uppercase());
    let bore = match f.bore {
        Some(name) => is_bored(name),
        None => !is_bored("counterbore") && !is_bored("countersink"),
    };
    let limits = match (f.tolerance, tolerance) {
        (None, None) => true,
        (Some(a), Some(b)) => same(a[0], b[0]) && same(a[1], b[1]),
        _ => false,
    };
    f.kind == *kind
        && value.is_some_and(|v| f.values.iter().any(|w| same(*w, v)))
        && f.count == *count
        && limits
        && f.reference == *reference
        && f.basic == *basic
        && f.through == through
        && bore
        && f.at
            .is_none_or(|a| numbers(&words).iter().any(|n| same(*n, a)))
}

/// Does this thing say this piece, all of it and nothing else?
fn says(thing: &Thing, want: &Want) -> bool {
    match (want, &thing.what) {
        (Want::Size(f), what) => is_size(f, what),
        (Want::Depth(d), What::Depth(all)) => all.len() == 1 && same(all[0], *d),
        // What a thread says stays its text, and its depth stands there.
        (Want::Depth(d), What::Thread { text, .. }) => numbers(text).iter().any(|n| same(*n, *d)),
        (Want::Thread(name, n), What::Thread { text, count }) => {
            n == count && close(text).contains(&close(name))
        }
        // So does the count of a chamfer.
        (Want::Chamfer(all, n), What::Other(text)) => {
            let there = numbers(text);
            let has = |x: f64| there.iter().any(|t| same(*t, x));
            all.iter().all(|x| has(*x)) && (*n == 1 || has(f64::from(*n)))
        }
        _ => false,
    }
}

/// The things to compare: when none stands alone, the numbers among words.
fn chosen<'a>(row: &Row, seen: &'a Seen, wants: &[Want]) -> &'a [Thing] {
    let alone = wants.is_empty() && row.means.is_some();
    match seen.things.is_empty() && !alone {
        true => &seen.loose,
        false => &seen.things,
    }
}

/// Is all that the row wants there, whether marked or not?
pub fn is_whole(row: &Row, seen: &Seen) -> bool {
    let wants = wants(row.means.as_deref().unwrap_or_default());
    let all = chosen(row, seen, &wants);
    wants.iter().all(|w| all.iter().any(|t| says(t, w)))
}

/// The sizes, threads and notes. `other`: something else of the row is clear without them.
fn things(row: &Row, seen: &Seen, other: bool) -> Outcome {
    let facts = row.means.as_deref().unwrap_or_default();
    let wants = wants(facts);
    let all = chosen(row, seen, &wants);
    let most = all.iter().map(|t| t.level).max();
    let silent = |t: &&Thing| t.level == Level::Taken;
    let is_wrong = |t: &&Thing| !wants.iter().any(|w| says(t, w));
    if all.iter().filter(silent).any(|t| is_wrong(&t)) {
        return Outcome::Unmarked;
    }
    let Some(most) = most else {
        let nothing = row.answer == Answer::Ignored || other;
        return if nothing {
            Outcome::Right
        } else {
            Outcome::Lost
        };
    };
    let whole = is_whole(row, seen);
    let loud = match most {
        Level::Asked => Outcome::Asked,
        _ => Outcome::Marked,
    };
    match (row.answer, most) {
        // One piece is said, another one is not. When it is listed as a note, a person sees it there.
        (Answer::Taken, Level::Taken) if whole => Outcome::Right,
        (_, Level::Taken) if !seen.left.is_empty() && !whole => Outcome::Lost,
        (_, Level::Taken) => Outcome::Unmarked,
        (Answer::Marked, Level::Marked) if whole => Outcome::Right,
        (Answer::Asked, _) => Outcome::Right,
        _ => loud,
    }
}

fn name_of(of: For) -> String {
    match of {
        For::All => "all".into(),
        For::Decimals(Some(n)) => format!("places{n}"),
        For::Decimals(None) => "decimals".into(),
        For::Fractions => "fractions".into(),
        For::Angles => "angles".into(),
    }
}

/// Does the general tolerance say all that the row wants, and nothing else?
fn is_general(facts: &[Fact], row: &Row, general: &General) -> bool {
    let rule = |fact: &Fact| match fact {
        Fact::Rule(name, [upper, lower]) => general.rules.iter().any(|r| {
            name_of(r.of) == *name
                && same(r.tolerance.upper, *upper)
                && same(r.tolerance.lower, *lower)
        }),
        Fact::Standard(name) => general.standard.as_ref().is_some_and(|s| {
            let letters = |t: &str| close(t).replace('-', "");
            match name.is_empty() {
                true => letters(&row.text()).ends_with(&letters(s)),
                false => letters(name) == letters(s),
            }
        }),
        _ => true,
    };
    let standards = usize::from(general.standard.is_some());
    general.rules.len() + standards == facts.len() && facts.iter().all(rule)
}

/// A general tolerance: also one that nobody wants here.
fn general(row: &Row, general: &General) -> Option<Outcome> {
    let facts = row.means.as_deref().unwrap_or_default();
    let is_one = |f: &Fact| matches!(f, Fact::Rule(..) | Fact::Standard(_));
    let wanted = facts.iter().any(is_one) || row.what == "general";
    let asks = !general.questions.is_empty() || !general.angles.is_empty() || general.in_part;
    let is_basic = facts.iter().any(|f| matches!(f, Fact::PlainBasic));
    match (is_basic, general.basic.is_some()) {
        (true, true) => return Some(Outcome::Right),
        (false, true) => return Some(Outcome::Unmarked),
        _ => {}
    }
    if !wanted {
        return match (general.sure(), asks) {
            (true, _) if !general.alone.is_empty() => Some(Outcome::Marked),
            (true, _) => Some(Outcome::Unmarked),
            (_, true) if row.answer == Answer::Asked => Some(Outcome::Right),
            (_, true) => Some(Outcome::Asked),
            _ => None,
        };
    }
    let marked = !general.alone.is_empty();
    Some(match row.answer {
        Answer::Asked if asks => Outcome::Right,
        _ if asks => Outcome::Asked,
        _ if !general.sure() => Outcome::Lost,
        Answer::Marked if marked && is_general(facts, row, general) => Outcome::Right,
        _ if marked => Outcome::Marked,
        Answer::Taken if is_general(facts, row, general) => Outcome::Right,
        _ => Outcome::Unmarked,
    })
}

fn scale(row: &Row, seen: &Seen) -> Option<Outcome> {
    let scale = &seen.all.sizes.scale;
    let ratio = |s: &String| {
        if let Some(word) = s.split([' ']).next().filter(|_| !s.contains(':')) {
            let known = [("FULL", 1.0), ("HALF", 0.5)];
            return known.iter().find(|k| k.0 == word).map(|k| k.1);
        }
        let (of, to) = s.split_once(':')?;
        Some(of.parse::<f64>().ok()? / to.parse::<f64>().ok()?)
    };
    // The scale at the name of a view is a scale that the text says, though not that of the sheet.
    let said = scale.said.as_ref().or(scale.views.first());
    let said = said.and_then(ratio);
    if row.what != "scale" {
        return said.map(|_| Outcome::Unmarked);
    }
    let facts = row.means.as_deref().unwrap_or_default();
    let want = facts.iter().find_map(|f| match f {
        Fact::Scale(of, to) => Some(of / to),
        _ => None,
    });
    Some(match (said, want) {
        (Some(a), Some(b)) if same(a, b) => Outcome::Right,
        (Some(_), _) => Outcome::Unmarked,
        _ if !scale.unsure.is_empty() => Outcome::Asked,
        _ => Outcome::Lost,
    })
}

/// The unit that the words name, or the number itself on a sheet that says none.
fn unit(row: &Row, seen: &Seen) -> Option<Outcome> {
    let facts = row.means.as_deref().unwrap_or_default();
    let want = facts.iter().find_map(|f| match f {
        Fact::Unit(u) => Some(*u),
        Fact::Size(s) => s.unit,
        _ => None,
    })?;
    let sizes = &seen.all.sizes;
    Some(match sizes.unit {
        Some(u) if Some(u) == unit_of(want) => Outcome::Right,
        Some(_) => Outcome::Unmarked,
        None if !sizes.units.is_empty() || sizes.foreign.is_some() => Outcome::Asked,
        None => Outcome::Lost,
    })
}

/// The worst that is true of a row. Of what is lost and what asks, the question is what a person sees.
pub fn judge(row: &Row, seen: &Seen) -> Outcome {
    let whole = matches!(row.what.as_str(), "general" | "scale" | "unit");
    let more = [
        general(row, &seen.all.sizes.general),
        scale(row, seen),
        unit(row, seen),
    ];
    let asked = more[0] == Some(Outcome::Right);
    let own = things(row, seen, whole || asked);
    let all = more.into_iter().flatten().chain([own]);
    all.min().unwrap_or(own)
}
