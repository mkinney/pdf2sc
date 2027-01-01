//! Two limits above each other whose size stands on the line of one of them (#61): .500 -.001 with +.002 right above its end. Such
//! a row comes out of the file as one text. Here it is cut, so that the size and both limits are found.
//! Provenance: port of `web/page/read-level.js`, of this repository. The widths of the letters are Helvetica's, which every
//! PDF program knows.

use super::budget::{is_spent, spend};
use super::geometry::{Area, grown};
use super::ground::Ground;
use super::letters::{MINUS, is_minus};
use super::near::Near;
use super::pattern::{Found, patterns};
use super::run::{Piece, Run, over};
use super::value::plain;

const NUMBER: &str = r"(?:\d+[.,]\d+|[.,]\d+|\d+)";
const NIL: &str = r"(?:0?[.,]0+|0)";

patterns! {
    /// A limit in a text: with its sign, or a 0 that stands alone.
    PART = new(r"(?:[+{MINUS}] ?{NUMBER}|(?<=^| ){NIL})(?=$| )");
    SIGNED = new(r"^(?:[+{MINUS}] ?{NUMBER}|{NIL})$");
    ZERO = new(r"^{NIL}$");
    /// What has a number at its end can have limits behind it.
    SIZE = any_case(r#"\d ?(?:["°]|MM|IN\.?)?$"#);
    BETWEEN = new(r"^[ /]*$");
    LIMIT = new(r"[+{MINUS}] ?[\d.,]");
}

/// As many letters as `SIZE` can take.
const LAST: usize = 5;

/// A limit with its sign, or a 0 alone.
pub fn is_signed(text: &str) -> bool {
    SIGNED.is(text)
}

/// Does a plus or a minus stand in it?
pub fn has_sign(text: &str) -> bool {
    text.contains(|c| c == '+' || is_minus(c))
}

/// A 0 alone, also as .000.
pub fn is_zero(text: &str) -> bool {
    ZERO.is(text)
}

/// The last number.
fn amount(s: &str) -> f64 {
    let is = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
    let number = s.trim_end_matches(|c| !is(c));
    let before = number.trim_end_matches(is);
    plain(&number[before.len()..]).unwrap_or(f64::NAN)
}

/// 60-32 is a range, and 60 -40 no tolerance: a limit has a blank or a point, and is much smaller than its size.
fn is_likely(before: &str, limit: &str) -> bool {
    before.is_empty()
        || ((limit.contains(['.', ',']) || before.ends_with(' '))
            && amount(limit) < 0.5 * amount(before))
}

pub fn wide(text: &[char]) -> f64 {
    let one = |c: &char| match c {
        ' ' | '.' | ',' | '/' => 0.278,
        '-' | '(' | ')' => 0.333,
        '+' | '\u{2212}' => 0.584,
        '°' => 0.4,
        '\'' => 0.191,
        'Ø' => 0.778,
        c if c.is_ascii_digit() => 0.556,
        _ => 0.667,
    };
    text.iter().map(one).sum()
}

fn place(r: &Run) -> Area {
    r.area(r.x0, r.x1, r.y, r.y + 0.7 * r.size)
}

/// Where some letters of a run stand, and which texts of the page they are.
struct Spot {
    x0: f64,
    x1: f64,
    size: f64,
    from: Vec<usize>,
}

/// The place of the letters `from` to `to`. The pieces of a run are known, inside of one piece the place follows from the widths
/// of the letters. A file can hold the sign and the digits of a limit as two pieces (#94): then it begins in one piece and ends
/// in a later one.
fn place_of(r: &Run, from: usize, to: usize) -> Option<Spot> {
    let text: Vec<char> = r.text.chars().collect();
    spend(text.len());
    let whole = [Piece::of(r)];
    let pieces = if r.pieces.is_empty() {
        &whole[..]
    } else {
        &r.pieces
    };
    let mut own = Vec::new();
    let (mut at, mut last) = (text.len(), None);
    // From the end on: a sign that is drawn was put before the first letter.
    for p in pieces.iter().rev() {
        let letters: Vec<char> = p.text.chars().collect();
        let first = (0..=at.checked_sub(letters.len())?)
            .rev()
            .find(|i| text[*i..].starts_with(&letters))?;
        let each = (p.x1 - p.x0) / wide(&letters);
        let x = |i: usize| p.x0 + each * wide(&letters[..i - first]);
        let end = first + letters.len();
        if to > first && to <= end {
            last = Some((x(to), p.size));
        }
        if last.is_some() {
            own.splice(0..0, p.from.iter().copied());
        }
        if from >= first {
            let (x1, size) = last.filter(|_| from < end)?;
            let mut unique = Vec::new();
            own.retain(|i| {
                !unique.contains(i) && {
                    unique.push(*i);
                    true
                }
            });
            return Some(Spot {
                x0: x(from),
                x1,
                size,
                from: own,
            });
        }
        at = first;
    }
    None
}

/// Does the limit q stand right above or below this place on the row `y`, beginning or ending where that does?
fn is_beside(q: &Run, x0: f64, x1: f64, size: f64, y: f64) -> bool {
    let away = (q.y - y).abs();
    away > 0.6 * q.size
        && away < 2.0 * q.size
        && (q.size - size).abs() <= 0.2 * q.size.max(size)
        && q.x1.min(x1) - q.x0.max(x0) > 0.5 * (q.x1 - q.x0).min(x1 - x0)
        && (q.x0 - x0).abs().min((q.x1 - x1).abs()) < 0.6 * q.size
}

/// The end of what stands before a limit, when it is made of more than one piece: that of its last one.
fn end_of(r: &Run, before: &str, limit: &Spot) -> f64 {
    let is_before = |p: &&Piece| p.x1 <= limit.x0 + 0.1 * r.size;
    let last = r.pieces.iter().rfind(is_before);
    let last = last.filter(|p| before.ends_with(&p.text));
    last.map_or(limit.x0 - 0.278 * r.size, |p| p.x1)
}

struct Rows<'a> {
    runs: &'a [Run],
    /// Is it a limit alone? In a crowd each text is asked for by all others.
    signed: Vec<bool>,
    places: Near<usize>,
}

impl Rows<'_> {
    fn around(&self, i: usize, e: f64) -> Vec<usize> {
        let r = &self.runs[i];
        let near = self.places.within(grown(place(r), e)).into_iter();
        near.filter(|k| *k != i && self.runs[*k].same_way(r))
            .collect()
    }

    /// A limit that has a size before it, or another limit on its other side, is not free.
    fn is_free(&self, q: usize, r: usize) -> bool {
        let l = &self.runs[q];
        !self.around(q, 2.0 * l.size).into_iter().any(|k| {
            let o = &self.runs[k];
            let gap = l.x0 - o.x1;
            let before = (o.y - l.y).abs() < 0.12 * l.size
                && SIZE.is(&o.text)
                && gap > -0.3 * l.size
                && gap < 1.2 * l.size;
            let pair = self.signed[k] && is_beside(o, l.x0, l.x1, l.size, l.y);
            k != r && (before || pair)
        })
    }

    /// Rows close together: a limit that is clearly nearer to the limit of another row belongs there.
    fn is_elsewhere(&self, q: usize, r: usize) -> bool {
        let l = &self.runs[q];
        self.around(q, 2.0 * l.size).into_iter().any(|k| {
            let o = &self.runs[k];
            let limits = PART.all(&o.text).into_iter();
            k != r
                && (o.y - l.y).abs() < 0.8 * (self.runs[r].y - l.y).abs()
                && limits
                    .filter_map(|m| place_of(o, m.start(), m.end()))
                    .any(|t| is_beside(l, t.x0, t.x1, t.size, o.y))
        })
    }

    /// The parts of a row that has one of its limits in it; nothing when it stays whole.
    fn parts(&self, i: usize) -> Option<Vec<Run>> {
        let r = &self.runs[i];
        let text: Vec<char> = r.text.chars().collect();
        let part = |from: usize, to: usize| text[from..to].iter().collect::<String>();
        let mut limits = PART.all(&r.text);
        limits.retain(|m| match m.start() {
            0 => m.end() < text.len(),
            at => {
                // Its last letters say it, and a row can be long.
                let last = text[..at].iter().rposition(|c| !c.is_whitespace());
                last.is_some_and(|l| SIZE.is(&part((l + 1).saturating_sub(LAST), l + 1)))
            }
        });
        if limits.is_empty() {
            return None;
        }
        let mut close = self.around(i, 2.0 * r.size);
        close.retain(|q| self.signed[*q]);
        if close.is_empty() {
            return None;
        }
        // Two limits in one row are a whole tolerance.
        // Only neighbours can be one: nothing but blanks and a slash stands between them.
        let pairs = |two: &[Found]| BETWEEN.is(&part(two[0].end(), two[1].start()));
        let next: Vec<bool> = limits.windows(2).map(pairs).collect();
        for (k, m) in limits.iter().enumerate() {
            let is_pair = next.get(k) == Some(&true) || (k > 0 && next[k - 1]);
            // Each of them goes through the whole row.
            spend(text.len());
            if is_spent() {
                return None;
            }
            if is_pair || !is_likely(&part(0, m.start()), &m.all()) {
                continue;
            }
            let Some(spot) = place_of(r, m.start(), m.end()) else {
                continue;
            };
            let is_near = |q: &usize| {
                is_beside(&self.runs[*q], spot.x0, spot.x1, spot.size, r.y)
                    && !self.is_elsewhere(*q, i)
            };
            let near: Vec<usize> = close.iter().copied().filter(is_near).collect();
            let [q] = near[..] else { continue };
            let other = &self.runs[q];
            let signed = has_sign(&m.all()) || has_sign(&other.text);
            if !signed || !self.is_free(q, i) {
                continue;
            }
            let before = part(0, m.start()).trim().to_string();
            let known = place_of(r, 0, before.chars().count()).map(|s| s.x1);
            let end = known.unwrap_or_else(|| end_of(r, &before, &spot));
            if !before.is_empty() && other.x0 < end - 0.3 * r.size {
                continue;
            }
            return Some(cut_at(r, m, &before, end, spot));
        }
        None
    }
}

/// A row as its size, one of its limits, and what stands behind that.
fn cut_at(r: &Run, m: &Found, before: &str, end: f64, spot: Spot) -> Vec<Run> {
    let mut out = Vec::new();
    if !before.is_empty() {
        out.push(Run {
            text: before.into(),
            x1: end,
            whole: Some(r.text.clone()),
            pieces: Vec::new(),
            ..r.clone()
        });
    }
    let x1 = spot.x1;
    let limit = Run {
        text: m.all(),
        x0: spot.x0,
        x1,
        size: spot.size,
        low: r.y - 0.1 * spot.size,
        high: r.y + 0.8 * spot.size,
        from: spot.from,
        odd: false,
        pieces: Vec::new(),
        ..r.clone()
    };
    let rest = m.after().trim().to_string();
    let long = r.text.chars().count();
    let more = place_of(r, long - rest.chars().count(), long).filter(|_| !rest.is_empty());
    let behind = Run {
        size: r.size,
        x0: x1 + 0.3 * r.size,
        x1: r.x1,
        from: r.from.clone(),
        ..limit.clone()
    };
    out.push(limit);
    if !rest.is_empty() {
        let own = match more {
            Some(s) => Run {
                x0: s.x0,
                x1: s.x1,
                size: s.size,
                ..behind
            },
            None => behind,
        };
        out.push(Run { text: rest, ..own });
    }
    out
}

/// The runs, with each row of a size and one of its limits cut in two, or in three when more stands behind the limit. The size
/// can also be a text of its own already, and only the limit and what is behind it are one.
pub fn cut(runs: Vec<Run>, ground: &Ground) -> Vec<Run> {
    let mut places = Near::new(&ground.work);
    for (i, r) in runs.iter().enumerate() {
        places.add(i, place(r));
    }
    let rows = Rows {
        runs: &runs,
        signed: runs.iter().map(|r| is_signed(&r.text)).collect(),
        places,
    };
    let each = (0..runs.len()).map(|i| rows.parts(i));
    let each: Vec<Option<Vec<Run>>> = each.collect();
    let both = runs.into_iter().zip(each);
    both.flat_map(|(r, parts)| parts.unwrap_or_else(|| vec![r]))
        .collect()
}

/// A 0 right above or below a limit is a limit too and never a size, also when nobody can tell whose it is.
pub fn zeros(runs: &mut [Run]) {
    let is_nil = |r: &Run| {
        ZERO.is(&r.text)
            && !r.stacked
            && runs.iter().any(|o| {
                let away = (o.y - r.y).abs();
                away > 0.5 * r.size
                    && away < 2.2 * r.size
                    && over(o, r) > 0.0
                    && o.same_way(r)
                    && (o.limits.is_some() || LIMIT.is(&o.text))
            })
    };
    let nil: Vec<bool> = runs.iter().map(is_nil).collect();
    for (r, nil) in runs.iter_mut().zip(nil) {
        r.nil = nil;
    }
}
