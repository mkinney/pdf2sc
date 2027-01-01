//! The rows of a picture where the reader of this folder says nothing, as the letters slice (`slices/02-letters`) reads them. What
//! stands already is not touched. Only one of the two readers sees such a row, so each number of it has a doubt, also where the
//! slice is sure. And none of them takes ink out of the drawing: a small hole beside a number looks like its 0, and two edges like
//! an 11, so what a row was read from is still followed as a line or a round.
//! Provenance: original code; the counts behind it are in docs/decisions/309-letters-slice.md, of this repository.

use super::grey::Grey;
use super::net::NONE;
use super::sheet::Doubtful;
use super::signs::{DOWN, LEVEL, UP, Way};
use super::text::Said;
use pdf2sc_letters::doubt::{Doubt, named};
use pdf2sc_letters::{Found, Page, Picture, Reader};

/// Points for one pixel: a picture does not say how fine it is, and 200 pixels to the inch are usual.
const STEP: f64 = 72.0 / 200.0;
/// Heights of a capital: nearer than this to a row that was read, a row is a part of it.
const NEAR: f64 = 0.6;
/// Degrees: a row that leans more is neither level nor upright.
const LEAN: f64 = 5.0;

/// A row of the slice, in pixels of the picture that was given to it.
#[derive(Debug)]
pub struct Row {
    letters: Vec<char>,
    way: Way,
    /// Left, top, right, bottom.
    sides: [f64; 4],
    /// A place among the letters, and what else can stand there.
    unsure: Vec<(usize, char, Option<char>)>,
}

fn way_of(turned: f64) -> Option<Way> {
    let ways = [(0.0, LEVEL), (90.0, UP), (-90.0, DOWN)];
    let near = ways.into_iter().find(|w| (w.0 - turned).abs() < LEAN);
    near.map(|w| w.1)
}

/// The signs of a row that a person has to look at: those that can be another one, and one for each number at least.
fn unsure(
    letters: &[char],
    alts: &[(usize, char)],
    point: bool,
) -> Vec<(usize, char, Option<char>)> {
    let mut out: Vec<(usize, char, Option<char>)> = Vec::new();
    for (at, other) in alts {
        let sign = letters.get(*at).filter(|c| **c != NONE && **c != ' ');
        if let Some(sign) = sign.filter(|_| out.iter().all(|o| o.0 != *at)) {
            out.push((*at, *sign, Some(*other)));
        }
    }
    let of_number = |c: char| c.is_ascii_digit() || ".,".contains(c);
    let mut from = 0;
    for run in letters.chunk_by(|a, b| of_number(*a) == of_number(*b)) {
        let to = from + run.len();
        let digit = (from..to).find(|k| letters[*k].is_ascii_digit());
        if let Some(k) = digit {
            if point && !run.iter().any(|c| ".,".contains(*c)) {
                out.push((k, '.', None));
            }
            if !out.iter().any(|o| (from..to).contains(&o.0)) {
                out.push((k, letters[k], None));
            }
        }
        from = to;
    }
    out
}

/// Is this a number that stands on the sheet, and not lines that look like one? Where half is no sign, nothing is said. The head of an
/// arrow is a 7, so one sign alone counts only when the slice is `sure` of it. Bars beside each other are hatching. Where each sign can
/// be another one (`alts`: the places of those), nothing was read.
fn says_a_number(letters: &[char], alts: &[(usize, char)], sure: bool) -> bool {
    let known = letters.iter().filter(|c| c.is_alphanumeric());
    let count = known.clone().count();
    let bars = known.clone().all(|c| "1lI".contains(*c)) && known.clone().any(|c| *c != '1');
    let clear = |(at, c): (usize, &char)| c.is_alphanumeric() && alts.iter().all(|a| a.0 != at);
    letters.iter().any(char::is_ascii_digit)
        && letters.iter().enumerate().any(clear)
        && 2 * count
            > letters
                .iter()
                .filter(|c| **c != ' ' && !".,".contains(**c))
                .count()
        && (count > 1 || sure)
        && !bars
}

/// What a row says from its other end, sign by sign: 66 can be 99 as well.
fn on_its_head(letters: &[char], other: &str) -> Vec<(usize, char)> {
    let other: Vec<char> = other.chars().collect();
    if other.len() != letters.len() {
        return Vec::new();
    }
    let both = letters.iter().zip(other).enumerate();
    let differ = both.filter(|(_, (a, b))| a.is_ascii_digit() && b.is_ascii_digit() && *a != b);
    differ.map(|(at, (_, b))| (at, b)).collect()
}

fn row(found: &Found) -> Option<Row> {
    let text = found.claim.value();
    let letters: Vec<char> = text.letters.chars().collect();
    let has = |doubt: Doubt| named(&found.claim).any(|d| d == doubt);
    let alts: Vec<(usize, char)> = text.alts.iter().map(|a| (a.at, a.letter)).collect();
    if has(Doubt::Bare) || !says_a_number(&letters, &alts, found.claim.is_sure()) {
        return None;
    }
    let mut alts = alts;
    // The other end is the first of the others.
    if let Some(other) = found.claim.others().first().filter(|_| has(Doubt::Turned)) {
        alts.splice(0..0, on_its_head(&letters, &other.letters));
    }
    let a = text.area;
    Some(Row {
        way: way_of(found.turned)?,
        sides: [a.left, a.top, a.right, a.bottom].map(|n| n / STEP),
        unsure: unsure(&letters, &alts, has(Doubt::Point)),
        letters,
    })
}

/// One sign that was read with a doubt. Small letters are looked for everywhere, and the round in a large 8 is a 9 of them.
fn is_scrap(s: &Said) -> bool {
    s.text.chars().count() == 1 && !s.unsure.is_empty()
}

/// The picture without the rows that were read: each is painted over, so that only the rest is looked at.
fn rest(pic: &Grey, k: f64, said: &[Said], paper: u8) -> Vec<u8> {
    let mut grey = pic.g.clone();
    for s in said.iter().filter(|s| !is_scrap(s)) {
        let [x0, y0, x1, y1] = sides(s).map(|n| ((n + 0.5) / k).round().max(0.0) as usize);
        let across = x0.min(pic.w)..(x1 + 1).min(pic.w);
        for row in grey.chunks_mut(pic.w).take(y1 + 1).skip(y0) {
            row[across.clone()].fill(paper);
        }
    }
    grey
}

/// All rows with a number that the slice reads beside those that were read. `pic`: the picture as it came, and how many times as
/// large the one is in which `said` stands.
pub fn rows((pic, k): (&Grey, f64), said: &[Said], paper: u8) -> Vec<Row> {
    let (w, h) = (pic.w, pic.h);
    let caps = said.iter().filter(|s| !is_scrap(s)).map(|s| s.cap);
    let page = Page {
        width: w as f64 * STEP,
        height: h as f64 * STEP,
        pictures: vec![Picture {
            w,
            h,
            grey: rest(pic, k, said, paper),
            to_page: [STEP, 0.0, 0.0, STEP, STEP / 2.0, STEP / 2.0],
        }],
        usual: caps.reduce(f64::max).map(|cap| cap / k * STEP),
        ..Page::default()
    };
    let read = Reader::new().and_then(|r| r.read(&page).ok());
    let texts = read.map(|r| r.texts).unwrap_or_default();
    texts.iter().filter_map(row).collect()
}

/// Left, top, right, bottom of a row that was read.
fn sides(s: &Said) -> [f64; 4] {
    let [a, b] = s.way.map(|n| n as f64);
    let far = [
        s.at[0] + a * s.long + b * s.cap,
        s.at[1] + b * s.long - a * s.cap,
    ];
    let of = |k: usize| (s.at[k].min(far[k]), s.at[k].max(far[k]));
    let ((x0, x1), (y0, y1)) = (of(0), of(1));
    [x0, y0, x1, y1]
}

fn touch(a: &[f64; 4], b: &[f64; 4], room: f64) -> bool {
    (0..2).all(|k| a[k] - room < b[k + 2] && b[k] - room < a[k + 2])
}

impl Row {
    /// As the reader of this folder says it, on a picture that is `k` times as large.
    fn said(&self, k: f64) -> Said {
        // The middle of a pixel is its place there.
        let own = self.sides.map(|n| n * k - 0.5);
        let [x0, y0, x1, y1] = own;
        let level = self.way == LEVEL;
        let (long, cap) = if level {
            (x1 - x0, y1 - y0)
        } else {
            (y1 - y0, x1 - x0)
        };
        let at = match self.way {
            LEVEL => [x0, y1],
            UP => [x1, y1],
            _ => [x0, y0],
        };
        let each = long / self.letters.len() as f64;
        let [a, b] = self.way.map(|n| n as f64);
        let place = |n: usize| {
            let (u, v) = ((n as f64 + 0.5) * each, -cap / 2.0);
            [at[0] + a * u - b * v, at[1] + b * u + a * v]
        };
        let doubtful = self.unsure.iter().map(|(n, sign, other)| Doubtful {
            at: place(*n),
            sign: *sign,
            other: *other,
            lost: false,
            second: true,
        });
        Said {
            text: self.letters.iter().collect(),
            unsure: doubtful.collect(),
            way: self.way,
            at,
            long,
            cap,
            // It takes no ink.
            ids: Vec::new(),
            ends: (1..=self.letters.len()).map(|n| n as f64 * each).collect(),
        }
    }
}

/// Puts the rows where nothing was read to those that were. `k`: so many times as large the picture is now. A scrap in a row that is
/// more than twice as high is a part of its sign, and goes.
pub fn added(said: &mut Vec<Said>, rows: &[Row], k: f64) {
    let mut gone = vec![false; said.len()];
    let mut more = Vec::new();
    for row in rows {
        let own = row.said(k);
        let its = sides(&own);
        let near = (0..said.len()).filter(|i| touch(&sides(&said[*i]), &its, NEAR * said[*i].cap));
        let near: Vec<usize> = near.collect();
        let is_part = |i: &usize| {
            let (s, [x0, y0, x1, y1]) = (&said[*i], sides(&said[*i]));
            let inside = its[0] <= x0 && its[1] <= y0 && x1 <= its[2] && y1 <= its[3];
            is_scrap(s) && inside && 2.0 * s.cap < own.cap
        };
        if near.iter().all(is_part) {
            near.iter().for_each(|i| gone[*i] = true);
            more.push(own);
        }
    }
    let mut gone = gone.into_iter();
    said.retain(|_| !gone.next().unwrap_or(false));
    said.extend(more);
}

/// Lies the middle of this place (left, top, right, bottom) in a row that only the slice read? Then it was read, with a doubt.
pub fn has_read(said: &[Said], place: &[f64; 4]) -> bool {
    let middle = [0, 1].map(|k| (place[k] + place[k + 2]) / 2.0 - 0.5);
    let of_slice = |s: &&Said| s.unsure.iter().any(|d| d.second);
    said.iter().filter(of_slice).any(|s| {
        let own = sides(s);
        (0..2).all(|k| (own[k]..=own[k + 2]).contains(&middle[k]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(letters: &str, way: Way, sides: [f64; 4]) -> Row {
        let letters: Vec<char> = letters.chars().collect();
        Row {
            unsure: unsure(&letters, &[], false),
            letters,
            way,
            sides,
        }
    }

    #[test]
    fn each_number_has_a_doubt_also_when_the_slice_is_sure() {
        let signs = |text: &str, alts: &[(usize, char)], point: bool| {
            let letters: Vec<char> = text.chars().collect();
            unsure(&letters, alts, point)
        };
        assert_eq!(signs("2.5", &[], false), [(0, '2', None)]);
        assert_eq!(
            signs("4X R25", &[], false),
            [(0, '4', None), (4, '2', None)]
        );
        // One that can be another sign says which, and the other number still has its own.
        assert_eq!(
            signs("4X R25", &[(5, '6')], false),
            [(5, '5', Some('6')), (0, '4', None)]
        );
        // A point that can be lost is what is not clear.
        assert_eq!(signs("25", &[], true), [(0, '.', None)]);
        assert!(signs("THRU", &[], false).is_empty());
    }

    #[test]
    fn a_number_that_reads_from_its_other_end_names_both() {
        let head = |text: &str, other: &str| on_its_head(&text.chars().collect::<Vec<_>>(), other);
        assert_eq!(head("66", "99"), [(0, '9'), (1, '9')]);
        assert_eq!(head("86", "98"), [(0, '9'), (1, '8')]);
        assert!(head("8", "8").is_empty() && head("66", "9.9").is_empty());
        let signs = unsure(&['6', '6'], &head("66", "99"), false);
        assert_eq!(signs, [(0, '6', Some('9')), (1, '6', Some('9'))]);
    }

    #[test]
    fn a_row_is_added_only_where_nothing_was_read() {
        let mut said = vec![row("12", LEVEL, [10.0, 10.0, 30.0, 24.0]).said(1.0)];
        let rows = [
            // Over it, right beside it, and far from it.
            row("72", LEVEL, [11.0, 10.0, 30.0, 24.0]),
            row("5", LEVEL, [33.0, 10.0, 40.0, 24.0]),
            row("60", LEVEL, [90.0, 10.0, 110.0, 24.0]),
        ];
        added(&mut said, &rows, 1.0);
        let texts: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, ["12", "60"]);
        // In the 8 of a larger row a small 9 was read: with a doubt it is a part of the 8, and without one it stands.
        let large = [row(".875", LEVEL, [8.0, 8.0, 90.0, 60.0])];
        for (doubt, after) in [(true, vec![".875"]), (false, vec!["9"])] {
            let mut said = vec![row("9", LEVEL, [30.0, 20.0, 40.0, 36.0]).said(1.0)];
            if !doubt {
                said[0].unsure.clear();
            }
            added(&mut said, &large, 1.0);
            let texts: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
            assert_eq!(texts, after);
        }
    }

    /// The box is the same whichever way the row goes, it takes no ink, and its doubt lies in it.
    #[test]
    fn a_row_keeps_its_place_in_a_larger_picture() {
        for (way, sides_of) in [
            (LEVEL, [10.0, 40.0, 50.0, 54.0]),
            (UP, [40.0, 10.0, 54.0, 50.0]),
            (DOWN, [40.0, 10.0, 54.0, 50.0]),
        ] {
            let [x0, y0, x1, y1] = sides_of.map(|n| 2.0 * n);
            let mut said = Vec::new();
            added(&mut said, &[row("25", way, sides_of)], 2.0);
            let one = &said[0];
            assert_eq!(sides(one), [x0, y0, x1, y1].map(|n| n - 0.5), "{way:?}");
            assert!(one.ids.is_empty(), "it takes no ink");
            let at = one.unsure[0].at;
            assert!(at[0] > x0 && at[0] < x1 && at[1] > y0 && at[1] < y1);
        }
    }

    #[test]
    fn what_was_read_is_painted_over_also_at_the_edge() {
        let pic = Grey {
            w: 20,
            h: 10,
            g: vec![9; 200],
        };
        let read = |sides| [row("85", LEVEL, sides).said(2.0)];
        let left = rest(&pic, 2.0, &read([2.0, 3.0, 5.0, 7.0]), 250);
        let white = |x: usize, y: usize| left[20 * y + x] == 250;
        assert!(white(2, 3) && white(5, 7) && !white(1, 5) && !white(7, 5) && !white(3, 2));
        let left = rest(&pic, 2.0, &read([15.0, 6.0, 30.0, 14.0]), 250);
        assert!(left[199] == 250 && left[0] == 9);
        // One that lies outside in whole.
        let left = rest(&pic, 2.0, &read([25.0, 16.0, 30.0, 24.0]), 250);
        assert!(left.iter().all(|g| *g == 9));
        // One sign with a doubt can be a piece of a larger one: it stays to be looked at.
        let scrap = [row("8", LEVEL, [2.0, 3.0, 5.0, 7.0]).said(2.0)];
        assert!(rest(&pic, 2.0, &scrap, 250).iter().all(|g| *g == 9));
    }

    #[test]
    fn an_arrow_head_and_hatching_are_no_number() {
        let says = |text: &str, sure| says_a_number(&text.chars().collect::<Vec<_>>(), &[], sure);
        assert!(says("4", true) && says("12", false) && says("1:1", false));
        assert!(says("2X Ø8.5 THRU", false) && says("R14", false) && says("2.\u{fffd}5", false));
        assert!(!says("7", false) && !says("\u{fffd} 7", false) && !says("7.", false));
        assert!(!says("1ll", true) && !says("I 1 1", true));
        let unclear = |alts: &[(usize, char)]| says_a_number(&['2', '/', '2'], alts, false);
        assert!(unclear(&[(0, 'z')]) && !unclear(&[(0, 'z'), (1, '1'), (2, 's')]));
        assert!(!says("THRU", true) && !says("\u{fffd}\u{fffd}4\u{fffd}2", false));
    }

    #[test]
    fn a_row_that_leans_is_left() {
        assert_eq!(way_of(1.0), Some(LEVEL));
        assert_eq!(way_of(-90.0), Some(DOWN));
        assert_eq!(way_of(30.0), None);
        assert_eq!(way_of(180.0), None);
    }
}
