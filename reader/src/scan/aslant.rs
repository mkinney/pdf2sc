//! Numbers that stand aslant, along a dimension line that does (#361). The strip between two arrows that belong together is turned
//! until it lies level, and its rows are read as all others are. Each is read from both sides: 60 on its head is a clean 09.
//! Provenance: original code; that a number is read from below or from the right is a rule of ISO 129-1 and ASME Y14.5.

use super::arrows::Arrow;
use super::fit::{cross, dot, minus};
use super::grey::Grey;
use super::sheet::{Doubtful, Slanted};
use super::signs::{HEAD, LEVEL, Sheet};
use super::text::{Reader, Said};
use super::ways::{BAD, GOOD, sure};
use super::words::{Word, words_of};
use crate::shapes::{Point, distance};

/// The sine of the angle to a level or an upright line: less aslant than 5 degrees the rows are read as they stand.
const ASLANT: f64 = 0.09;
/// Two arrows are on one line, in heights of a capital, and so far from each other.
const BESIDE: f64 = 0.35;
const APART: [f64; 2] = [0.8, 60.0];
/// Heights of a capital: so far to each side of the line its number stands, and so far the strip goes.
const NEAR: f64 = 1.4;
const HALF: f64 = 2.2;
/// A side that is less sure than this gives no number.
const HALF_SURE: f32 = 0.3;
/// More strips than this are no sheet with a few slanted sizes.
const MOST: usize = 80;
/// How far a line of three pixels is from ink beside it, in heights of a capital (as REACH in mod.rs).
const REACH: f64 = 0.125;

fn middle_of(s: &Said) -> Point {
    let [a, b] = s.way.map(|n| n as f64);
    let (u, v) = (s.long / 2.0, s.cap / 2.0);
    [s.at[0] + a * u + b * v, s.at[1] + b * u - a * v]
}

/// A strip of the picture, turned until it lies level.
struct Strip {
    from: Point,
    way: Point,
    half: f64,
    pic: Grey,
}

impl Strip {
    fn new(pic: &Grey, from: Point, way: Point, long: f64, half: f64) -> Self {
        let (w, h) = (long.ceil() as usize, (2.0 * half).ceil() as usize);
        let mut own = Self {
            from,
            way,
            half,
            pic: Grey {
                w,
                h,
                g: Vec::new(),
            },
        };
        let all = (0..h).flat_map(|y| (0..w).map(move |x| [x as f64, y as f64]));
        own.pic.g = all
            .map(|p| {
                let [x, y] = own.back(p);
                (pic.between(x, y) + 0.5) as u8
            })
            .collect();
        own
    }

    /// Where a place of the strip is in the picture.
    fn back(&self, [u, v]: Point) -> Point {
        let ([a, b], v) = (self.way, v - self.half);
        [self.from[0] + a * u - b * v, self.from[1] + b * u + a * v]
    }
}

/// From which side this row is read. `seen`: from the side of the reader, and from the other one.
fn one_side(seen: [Option<(Said, f32)>; 2]) -> Option<Said> {
    let [first, second] = [sure(&seen[0]), sure(&seen[1])];
    if first.max(second) < BAD {
        return None;
    }
    // The net is quickly sure of a digit that leans: where the other side is half a number too, that is said.
    let open = first.min(second) > HALF_SURE;
    let [plain, turned] = seen;
    let twice = first > GOOD && second > GOOD;
    let (own, other) = if twice || first >= second {
        (plain, turned)
    } else {
        (turned, plain)
    };
    let mut own = own?.0;
    // Both sides give a number, and it is not the same one: the signs say what else they can be.
    if let Some((other, _)) = other.filter(|o| open && o.0.text != own.text) {
        let [a, b] = own.way.map(|n| n as f64);
        let all = own.text.chars().zip(other.text.chars()).zip(&own.ends);
        let differ = all.filter(|((s, o), _)| s != o);
        let more = differ.map(|((sign, other), end)| {
            let (u, v) = (end - 0.3 * own.cap, own.cap / 2.0);
            Doubtful {
                at: [own.at[0] + a * u + b * v, own.at[1] + b * u - a * v],
                sign,
                other: Some(other),
                lost: false,
                second: false,
            }
        });
        let mut more: Vec<Doubtful> = more.collect();
        // One side has a sign more, and the others are the same: the number ends in doubt.
        if let (true, Some(sign), Some(end)) =
            (more.is_empty(), own.text.chars().last(), own.ends.last())
        {
            let (u, v) = (end - 0.3 * own.cap, own.cap / 2.0);
            more.push(Doubtful {
                at: [own.at[0] + a * u + b * v, own.at[1] + b * u - a * v],
                sign,
                other: None,
                lost: false,
                second: false,
            });
        }
        own.unsure.extend(more);
    }
    Some(own)
}

/// The strips to look at: from the tip of an arrow to that of the other one on its line, which points the other way.
fn strips(arrows: &[Arrow], cap: f64) -> Vec<(Point, Point, f64)> {
    let mut out = Vec::new();
    for (i, a) in arrows.iter().enumerate() {
        if a.way[0].abs().min(a.way[1].abs()) < ASLANT {
            continue;
        }
        let fits = |b: &&Arrow| {
            let d = minus(b.tip, a.tip);
            dot(a.way, b.way) < -0.99
                && cross(d, a.way).abs() < BESIDE * cap
                && (APART[0] * cap..APART[1] * cap).contains(&distance(a.tip, b.tip))
        };
        let far = |b: &&Arrow| distance(a.tip, b.tip);
        let next = arrows[i + 1..].iter().filter(fits);
        let Some(b) = next.min_by(|b, c| far(b).total_cmp(&far(c))) else {
            continue;
        };
        let long = far(&b);
        // Between two near tips the arrows know the way better.
        let way = if long > 3.0 * cap {
            minus(b.tip, a.tip)
        } else {
            minus(a.way, b.way)
        };
        let size = way[0].hypot(way[1]);
        // As it is read: to the right.
        let sign = if way[0] < 0.0 { -1.0 } else { 1.0 };
        let way = way.map(|v| sign * v / size);
        let from = if dot(minus(b.tip, a.tip), way) > 0.0 {
            a.tip
        } else {
            b.tip
        };
        out.push((from, way, long));
        if out.len() >= MOST {
            break;
        }
    }
    out
}

/// What one strip says.
fn read(reader: &Reader, strip: &Strip, (paper, specked): (u8, bool), cap: f64) -> Vec<Slanted> {
    let ink = strip
        .pic
        .ink(paper, (REACH * cap).round().max(1.0) as usize);
    let Some(all) = ink.pieces() else {
        return Vec::new();
    };
    let sheet = Sheet {
        pic: &strip.pic,
        id: &all.id,
        paper,
        known: None,
        specked,
    };
    let words = words_of(&all.list, cap, None).words;
    let is_near = |w: &&Word| {
        let middle = (w.y0 + w.y1) as f64 / 2.0;
        !w.up && (middle - strip.half).abs() < NEAR * cap
    };
    let said = words.iter().filter(is_near).filter_map(|word| {
        let of = |way| reader.read_as(&sheet, word, way, cap);
        let said = one_side([of(LEVEL), of(HEAD)])?;
        let sign = said.way[0] as f64;
        let is_number = said.text.contains(|c: char| c.is_ascii_digit());
        let is_high = (0.6..1.5).contains(&(said.cap / cap));
        (is_number && is_high).then(|| Slanted {
            at: strip.back(said.at),
            along: strip.way.map(|v| sign * v),
            unsure: said
                .unsure
                .iter()
                .map(|d| Doubtful {
                    at: strip.back(d.at),
                    ..d.clone()
                })
                .collect(),
            text: said.text,
            long: said.long,
            cap: said.cap,
        })
    });
    said.collect()
}

fn is_sure(text: &str, unsure: &[Doubtful]) -> bool {
    unsure.is_empty() && !text.contains('\u{fffd}')
}

/// Does what was read of the same letters as they stand stay in place of the row aslant? When it is sure and says something else: a
/// level number can stand between two arrows aslant. A row that took no ink (second.rs) gives way: it is there only for what this
/// reader does not read itself.
fn stays(level: &Said, own: &Slanted) -> bool {
    let better = is_sure(&level.text, &level.unsure) || !is_sure(&own.text, &own.unsure);
    level.text != own.text && better && !level.ids.is_empty()
}

/// The rows aslant between the arrows. What else was read of the same letters is taken out of `said`, or it stays in their place.
pub fn aslant(
    reader: &Reader,
    (pic, paper, cap): (&Grey, u8, f64),
    specked: bool,
    arrows: &[Arrow],
    said: &mut Vec<Said>,
) -> Vec<Slanted> {
    let mut out: Vec<Slanted> = Vec::new();
    for (from, way, long) in strips(arrows, cap) {
        let strip = Strip::new(pic, from, way, long, HALF * cap);
        for own in read(reader, &strip, (paper, specked), cap) {
            let middle = own.middle();
            if out.iter().any(|o| o.holds(middle, 0.0)) {
                continue;
            }
            let same = |s: &Said| own.holds(middle_of(s), 0.3);
            if said.iter().any(|s| same(s) && stays(s, &own)) {
                continue;
            }
            said.retain(|s| !same(s));
            out.push(own);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(text: &str, sure: f32) -> Option<(Said, f32)> {
        let said = Said {
            text: text.into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [0.0; 2],
            long: 10.0 * text.len() as f64,
            cap: 10.0,
            ids: Vec::new(),
            ends: (1..=text.len()).map(|n| 10.0 * n as f64).collect(),
        };
        Some((said, sure))
    }

    #[test]
    fn a_60_is_no_09_from_either_side() {
        for pair in [["60", "09"], ["09", "60"]] {
            let own = one_side(pair.map(|t| seen(t, 1.0))).expect("a number");
            assert_eq!((own.text.as_str(), own.unsure.len()), ("60", 0));
        }
    }

    #[test]
    fn only_a_row_of_this_reader_stays_in_place_of_one_aslant() {
        let doubt = |second| Doubtful {
            at: [0.0; 2],
            sign: '6',
            other: Some('9'),
            lost: false,
            second,
        };
        let own = |unsure| Slanted {
            text: "60".into(),
            at: [0.0; 2],
            along: [0.8, -0.6],
            long: 20.0,
            cap: 10.0,
            unsure,
        };
        let level = |text: &str, ids, unsure| {
            let (said, _) = seen(text, 1.0).expect("a row");
            Said {
                ids,
                unsure,
                ..said
            }
        };
        let read = level("72", vec![1], Vec::new());
        assert!(stays(&read, &own(Vec::new())) && stays(&read, &own(vec![doubt(false)])));
        assert!(!stays(&level("60", vec![1], Vec::new()), &own(Vec::new())));
        // The second reader took no ink for it, and has a doubt at each number.
        let second = level("72", Vec::new(), vec![doubt(true)]);
        assert!(!stays(&second, &own(Vec::new())) && !stays(&second, &own(vec![doubt(false)])));
    }

    #[test]
    fn a_number_that_reads_from_both_sides_says_so() {
        let own = one_side([seen("68", 1.0), seen("89", 1.0)]).expect("a number");
        let other: Vec<_> = own.unsure.iter().map(|d| (d.sign, d.other)).collect();
        assert_eq!(own.text, "68");
        assert_eq!(other, [('6', Some('8')), ('8', Some('9'))]);
        let own = one_side([seen("88", 1.0), seen("88", 1.0)]).expect("a number");
        assert!(own.unsure.is_empty());
        // One sign more from one side, and the signs before it are the same.
        for pair in [["88", "888"], ["888", "88"]] {
            let own = one_side(pair.map(|t| seen(t, 1.0))).expect("a number");
            assert_eq!((own.text.as_str(), own.unsure.len()), (pair[0], 1));
        }
        assert!(one_side([seen("?1", 0.3), None]).is_none());
        let own = one_side([seen("6", 0.6), seen("9", 0.99)]).expect("a number");
        assert_eq!((own.text.as_str(), own.unsure[0].other), ("9", Some('6')));
    }
}
