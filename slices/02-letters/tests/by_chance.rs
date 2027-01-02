//! 3,000 made-up pages with a fraction with a level bar, or with two sizes above and below a stroke, drawn by chance with and
//! without small marks (#620). What is right is known from what was drawn: no wrong size comes out without a doubt that does not
//! come out so without the rules of fractions too.
//!
//!     cargo test -p pdf2sc-letters --test by_chance -- --nocapture       the counts
//!     cargo test -p pdf2sc-letters --test by_chance -- --nocapture --ignored      what was read on each page, to compare two states
//!
//! Provenance: original code; the letters are drawn here.

mod strokes;

use pdf2sc_letters::Found;
use pdf2sc_sheet::Point;
use std::fmt::Write;
use strokes::{Size, page_of, read, read_without_fractions, wide};

const PAGES: u64 = 3_000;
const THREADS: u64 = 4;

/// Numbers by chance that are the same each time (the steps of SplitMix64, which is in the public domain).
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[(self.next() % all.len() as u64) as usize]
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * (self.next() % 10_000) as f64 / 10_000.0
    }
}

/// What was drawn. The first ones are a fraction, the others two sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    DashBefore,
    DashBehind,
    /// A point or a comma at the feet of the row.
    RowBefore,
    RowBehind,
    /// A point or comma at the feet of a number, a point at half its height, and a minus.
    Feet,
    Middle,
    Minus,
    /// A comma whose tail ends in the bar or close to it.
    Joined,
}

impl Kind {
    fn is_fraction(self) -> bool {
        !matches!(self, Kind::Feet | Kind::Middle | Kind::Minus | Kind::Joined)
    }
}

const KINDS: [Kind; 9] = [
    Kind::Plain,
    Kind::DashBefore,
    Kind::DashBehind,
    Kind::RowBefore,
    Kind::RowBehind,
    Kind::Feet,
    Kind::Middle,
    Kind::Minus,
    Kind::Joined,
];

const FRACTIONS: [[&str; 2]; 14] = [
    ["1", "2"],
    ["3", "4"],
    ["5", "8"],
    ["3", "8"],
    ["7", "8"],
    ["5", "16"],
    ["3", "16"],
    ["13", "16"],
    ["15", "16"],
    ["15", "32"],
    ["27", "32"],
    ["25", "64"],
    ["37", "64"],
    ["53", "64"],
];

struct Drawn {
    kind: Kind,
    /// The texts that are right, without blanks: each of these alone is no wrong size.
    right: Vec<String>,
    /// The number above the bar and that below it, as a fraction.
    fraction: String,
    gap: f64,
    page: pdf2sc_letters::Page,
}

/// A point, or a comma with a tail of some length, whose head stands at `at`.
fn mark(chance: &mut Chance, [x, y]: Point, tail: Option<f64>) -> (char, Vec<Point>) {
    match tail {
        Some(tail) => {
            let lean = chance.between(0.0, 1.0);
            (',', vec![[x, y - 0.5], [x - lean, y + tail]])
        }
        None => ('.', vec![[x, y - 0.3], [x, y]]),
    }
}

/// The places before, between and behind the digits of a number whose first digit begins at `x`.
fn place(chance: &mut Chance, number: &str, x: f64) -> (usize, f64) {
    let at = (chance.next() % (number.len() as u64 + 1)) as usize;
    // Ink that runs into the foot of a 2 is one piece with it, with and without a bar (README, "What it cannot do").
    let close = at > 0 && (number[..at].ends_with('2') || number[at..].starts_with('2'));
    let at = if close { 0 } else { at };
    let before = x - chance.between(1.6, 3.0);
    let behind = x + wide(number) + chance.between(2.6, 4.0);
    match at {
        0 => (0, before),
        n if n == number.len() => (n, behind),
        n => (n, x + 8.5 * n as f64 - 0.9),
    }
}

fn draw(seed: u64) -> Drawn {
    let mut chance = Chance(seed);
    let c = &mut chance;
    let kind = c.of(&KINDS);
    let [over, under] = c.of(&FRACTIONS);
    let row = matches!(kind, Kind::Plain | Kind::DashBefore | Kind::RowBefore);
    let before = match kind {
        Kind::DashBefore => "2 ",
        Kind::RowBefore => "R ",
        Kind::Plain => c.of(&["", "1", "2"]),
        _ => "",
    };
    let behind = match kind {
        Kind::DashBehind => c.of(&[" 16", " 18"]),
        Kind::RowBehind => c.of(&["", " DRILL"]),
        _ if row => c.of(&["", " DRILL"]),
        _ => "",
    };
    let size = Size {
        before,
        over,
        under,
        behind,
        gap: c.between(0.8, 3.5),
        beyond: c.between(2.0, 4.0),
        pen: c.between(0.5, 1.2),
    };
    let mut lines = size.lines();
    let (left, right) = (lines[0][0][0], lines[0][1][0]);
    let middle = (left + right) / 2.0;
    let off = size.pen + size.gap;
    let feet = [60.0 - off, 70.0 + off];
    let tail = c.of(&[true, false]).then(|| c.between(0.6, 3.0));
    let plain = |t: &str| t.replace(' ', "");
    let whole = |before: &str, behind: &str| format!("{before}{over}/{under}{behind}");
    let (word, last) = (plain(before), plain(behind));
    let mut texts = vec![word.clone(), last.clone()];
    let which = match kind {
        Kind::Joined => 0,
        _ => (c.next() % 2) as usize,
    };
    let (number, other) = ([over, under][which], [under, over][which]);
    let x = middle - wide(number) / 2.0;
    match kind {
        Kind::Plain => texts.push(whole(&word, &last)),
        Kind::DashBefore | Kind::DashBehind => {
            let y = 60.0 + c.between(-0.8, 0.8);
            let (from, long) = (c.between(1.5, 2.2), c.between(2.5, 3.5));
            let line = match kind {
                Kind::DashBefore => [left - from - long, left - from],
                _ => [right + from, right + from + long],
            };
            lines.push(vec![[line[0], y], [line[1], y]]);
            texts.push(match kind {
                Kind::DashBefore => whole(&format!("{word}-"), &last),
                _ => whole(&word, &format!("-{last}")),
            });
        }
        Kind::RowBefore | Kind::RowBehind => {
            let away = c.between(1.5, 3.5);
            let (x, y) = match kind {
                Kind::RowBefore => (left - away, 65.0),
                _ => (right + away, 65.0),
            };
            let (sign, line) = mark(c, [x, y], tail);
            lines.push(line);
            texts.push(match kind {
                Kind::RowBefore => whole(&format!("{word}{sign}"), &last),
                _ => whole(&word, &format!("{sign}{last}")),
            });
        }
        Kind::Feet | Kind::Middle | Kind::Joined => {
            let (at, x) = place(c, number, x);
            let close = size.gap + size.pen + c.between(-0.6, 0.5);
            let (y, tail) = match kind {
                Kind::Middle => (feet[which] - 5.0, None),
                Kind::Joined => (feet[which], Some(close - size.pen)),
                _ => (feet[which], tail),
            };
            let (sign, line) = mark(c, [x, y], tail);
            lines.push(line);
            let [a, b] = [&number[..at], &number[at..]];
            texts.extend([format!("{a}{sign}{b}"), other.to_string()]);
        }
        Kind::Minus => {
            let y = feet[which] - 5.0;
            let from = x - c.between(1.5, 3.0);
            lines.push(vec![[from - c.between(2.5, 4.0), y], [from, y]]);
            texts.extend([format!("-{number}"), other.to_string()]);
        }
    }
    texts.retain(|t| !t.is_empty());
    let on_its_side = c.of(&[true, false]);
    Drawn {
        kind,
        right: texts,
        fraction: whole("", ""),
        gap: size.gap,
        page: page_of(lines, size.pen, on_its_side),
    }
}

#[derive(Default)]
struct Count {
    all: usize,
    /// The whole text is there: with and without a doubt.
    whole: usize,
    sure: usize,
    /// Pages with a wrong number without a doubt, those where it is so only with the rules of fractions, and those where it is a
    /// fraction.
    wrong: usize,
    new: usize,
    fraction: usize,
}

struct Seen {
    kind: Kind,
    /// The whole text is there, and without a doubt.
    whole: bool,
    sure: bool,
    /// The fraction was drawn and no text has it.
    lost: bool,
    /// The wrong numbers without a doubt, and those of them that are not so without the rules of fractions.
    wrong: Vec<String>,
    new: Vec<String>,
    /// All of it as one line.
    line: String,
}

fn look(seed: u64) -> Seen {
    let drawn = draw(seed);
    let texts = |found: Vec<Found>| -> Vec<(String, bool)> {
        let text = |f: &Found| {
            // I and l are the same stroke.
            let letters = f.claim.value().letters.replace(' ', "").replace('l', "I");
            (letters, f.claim.doubts().is_empty())
        };
        found.iter().map(text).collect()
    };
    let said = texts(read(&drawn.page));
    let wanted = drawn.right.last().cloned().unwrap_or_default();
    let whole = said.iter().find(|(t, _)| *t == wanted);
    let number = |t: &str| t.chars().any(|c| c.is_ascii_digit());
    // A row can come apart at a blank: then the fraction has to have all that stands before it.
    let part = |t: &String| {
        let start = wanted.split_inclusive(',').next().unwrap_or_default();
        let to_digit = |t: &str| {
            t.trim_end_matches(|c: char| !c.is_ascii_digit())
                .to_string()
        };
        let end = wanted.rfind(['-', '.', ',', 'D']).unwrap_or(0);
        t.contains('/') && (to_digit(start) == to_digit(t) || wanted[..end] == to_digit(t))
            || wanted[end..] == *t
    };
    let wrong = said.iter().filter(|(t, sure)| {
        let fraction = drawn.kind.is_fraction();
        *sure && number(t) && !drawn.right.contains(t) && !(fraction && part(t))
    });
    let wrong: Vec<String> = wrong.map(|(t, _)| t.clone()).collect();
    let mut new = wrong.clone();
    if !new.is_empty() {
        let plain = texts(read_without_fractions(&drawn.page));
        new.retain(|t| !plain.contains(&(t.clone(), true)));
    }
    let line = format!(
        "{seed}\t{:.2}\t{:?}\t{:?}\t{said:?}",
        drawn.gap, drawn.kind, drawn.right
    );
    Seen {
        kind: drawn.kind,
        whole: whole.is_some(),
        sure: whole.is_some_and(|(_, sure)| *sure),
        lost: drawn.kind.is_fraction() && !said.iter().any(|(t, _)| t.contains(&drawn.fraction)),
        wrong,
        new,
        line,
    }
}

fn all() -> Vec<Seen> {
    let mut seen: Vec<(u64, Seen)> = std::thread::scope(|scope| {
        let part = |t: u64| move || (t..PAGES).step_by(THREADS as usize).map(|s| (s, look(s)));
        let parts = (0..THREADS).map(|t| scope.spawn(move || part(t)().collect::<Vec<_>>()));
        let parts: Vec<_> = parts.collect();
        let done = parts.into_iter().map(|p| p.join().expect("a part"));
        done.flatten().collect()
    });
    seen.sort_by_key(|(seed, _)| *seed);
    seen.into_iter().map(|(_, seen)| seen).collect()
}

#[test]
#[ignore = "a list for a person, no check"]
fn what_was_read_on_each_page() {
    all().iter().for_each(|s| println!("{}", s.line));
}

#[test]
fn no_new_wrong_size_without_a_doubt() {
    let seen = all();
    let mut out = String::new();
    for kind in KINDS {
        let mut count = Count::default();
        for s in seen.iter().filter(|s| s.kind == kind) {
            count.all += 1;
            count.whole += usize::from(s.whole);
            count.sure += usize::from(s.sure);
            count.wrong += usize::from(!s.wrong.is_empty());
            count.new += usize::from(!s.new.is_empty());
            count.fraction += usize::from(s.wrong.iter().any(|t| t.contains('/')));
        }
        let _ = writeln!(
            out,
            "{kind:?}: {} pages, {} read, {} of them without a doubt; a wrong number without a doubt {}, a new one {}, a fraction {}",
            count.all, count.whole, count.sure, count.wrong, count.new, count.fraction
        );
    }
    println!("{out}");
    let lost = seen.iter().filter(|s| s.lost);
    let lost: Vec<&str> = lost.map(|s| s.line.as_str()).collect();
    assert!(
        lost.is_empty(),
        "fractions not read, {}:\n{}",
        lost.len(),
        lost.join("\n")
    );
    let wrong = seen.iter().filter(|s| !s.new.is_empty());
    let wrong: Vec<&str> = wrong.map(|s| s.line.as_str()).collect();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
