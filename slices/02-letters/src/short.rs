//! A line of the drawing that is hardly longer than the letter it runs through: the end of an extension line, a mark of a
//! middle. It is no longer than a sign can be, so its length alone does not tell it from a stem. What does: it goes on
//! past the signs at both of its ends, and it is much longer than each of them is high. No stroke of a letter is both: a
//! stem ends at its letter, and the strokes of a + and an X are as long as each other. Here is the rule, and the strokes
//! of a page that are such lines; `short_ink` finds them in pictures.
//! Provenance: original code (#530).

use crate::pieces::{Mark, crosses, gap, one};
use crate::through::straight;
use pdf2sc_sheet::Point;

/// A line is at least so many capitals long.
pub const SHORT: f64 = 1.5;
/// It goes on past the ink at each end by this part of a capital.
const PAST: f64 = 0.2;
/// It is this many times as long as a sign that it crosses is high.
const LONGER: f64 = 1.5;
/// And this many times as long as each sign beside it, where it touches none: a Ø is higher than a capital.
const HIGHER: f64 = 1.35;
/// A sign that says how high a row is has this part of a capital. Beside a line that touches none it stands at most so far.
const HIGH: f64 = 0.6;
const NEAR: f64 = 0.6;
/// A digit at the bar of a fraction reaches at most this far into it, in heights of a capital: one that the line runs through does
/// more.
const INTO: f64 = 0.2;
/// A digit, or two that hang together, are at most this many times as wide as high.
const WIDE: f64 = 1.5;
/// Another sign of the row stands at most this far from the one that is crossed, and is at most so high.
const NEXT: f64 = 0.9;
const HIGHEST: f64 = 2.2;
/// Ink that reaches this many capitals across the line is more than one sign.
const SEVERAL: f64 = 1.3;
/// The ring of a Ø is this round, its stroke has its middle this near to that of the ring, and is at most so many times
/// as long as the ring is large. The first numbers hold for a line that is level or upright, as the lines of a drawing mostly
/// are and the stroke of a Ø only in a text that lies aslant. The second ones are for a line aslant.
const ROUND: [f64; 2] = [0.8, 0.6];
const MIDDLE: [f64; 2] = [0.15, 0.35];
const STROKE: f64 = 2.2;
/// A line lies aslant when it is this part as wide as it is high, or as high as it is wide.
const ASLANT: f64 = 0.3;
/// So many pairs of marks of a page are looked at: a part of a second.
const MOST_LOOKS: usize = 20_000_000;

/// The box of a sign as the line sees it: from where to where it reaches along the line and across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub along: [f64; 2],
    pub across: [f64; 2],
}

fn long(a: [f64; 2]) -> f64 {
    a[1] - a[0]
}

fn middle(a: [f64; 2]) -> f64 {
    (a[0] + a[1]) / 2.0
}

fn both(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0].min(b[0]), a[1].max(b[1])]
}

/// Does a line lie aslant on its page that reaches so far across and down?
pub fn aslant(wide: f64, high: f64) -> bool {
    wide.min(high) >= ASLANT * wide.max(high)
}

/// How far two reaches are apart; below 0 they share something.
fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[1]).max(a[0] - b[1])
}

impl Seen {
    fn size(&self) -> f64 {
        long(self.along).max(long(self.across))
    }

    fn and(self, o: Self) -> Self {
        Self {
            along: both(self.along, o.along),
            across: both(self.across, o.across),
        }
    }

    /// How large it is as a letter: as high as it is along the line, as letters that touch are wide. Ink that is flat there is
    /// the other stroke of a + or an X, or a dash, and as large as it is wide.
    fn letter(&self, cap: f64) -> f64 {
        match long(self.along) >= HIGH * cap {
            true => long(self.along),
            false => self.size(),
        }
    }
}

/// Has a line that `is_line` found the form of the bar of a fraction? No ink hangs on it, and a digit stands on each side of it,
/// higher across the bar than it is wide along it: beside a line across its row a digit lies the other way. On one side it can
/// be a wide one, or two that hang together.
pub fn is_bar(line: &Seen, crossed: &[Seen], others: &[Seen], cap: f64) -> bool {
    let digit = |before: bool, wide: f64| {
        others.iter().any(|s| {
            let high = long(s.across);
            let away = apart(s.across, line.across);
            (middle(s.across) < middle(line.across)) == before
                && high >= HIGH * cap
                && long(s.along) <= wide * high
                && apart(s.along, line.along) < 0.0
                && (-INTO * cap..=NEAR * cap).contains(&away)
        })
    };
    crossed.is_empty()
        && [true, false]
            .iter()
            .any(|side| digit(*side, 1.0) && digit(!side, WIDE))
}

/// Is a straight bar a line of the drawing that runs through a row? `line`: its own box. `crossed`: the signs that it
/// touches, without it. `others`: the other signs near it. `aslant`: it lies so on the page. `cap`: how high a capital is.
pub fn is_line(line: &Seen, crossed: &[Seen], others: &[Seen], aslant: bool, cap: f64) -> bool {
    let length = long(line.along);
    let past = |ink: [f64; 2]| {
        ink[0] - line.along[0] >= PAST * cap && line.along[1] - ink[1] >= PAST * cap
    };
    if length < SHORT * cap {
        return false;
    }
    let Some(all) = crossed.iter().copied().reduce(Seen::and) else {
        // In the gap between two signs: a large 1 has large signs beside it. Along a line across its row a digit is higher
        // than it is wide; the signs above and below the bar of a fraction lie the other way.
        let near = |s: &&Seen| {
            apart(s.along, line.along) < 0.0 && apart(s.across, line.across) <= NEAR * cap
        };
        let mut near = others.iter().filter(near).peekable();
        let high = |s: &Seen| long(s.along) >= (HIGH * cap).max(long(s.across)) && past(s.along);
        return near.clone().any(high) && near.all(|s| length >= HIGHER * long(s.along));
    };
    let largest = crossed.iter().map(|s| s.letter(cap)).fold(0.0, f64::max);
    if !past(all.along) || length < LONGER * largest {
        return false;
    }
    // A Ø: a ring, and a stroke that has its middle where the ring has it.
    let off = |a: [f64; 2], b: [f64; 2]| {
        (middle(a) - middle(b)).abs() <= MIDDLE[usize::from(aslant)] * all.size()
    };
    let round = long(all.along).min(long(all.across)) >= ROUND[usize::from(aslant)] * all.size();
    let centred = off(all.along, line.along) && off(all.across, line.across);
    if round && centred && length <= STROKE * all.size() {
        return false;
    }
    // One sign alone on a line can be a sign that is drawn so: that of a weld on its line.
    let next = |s: &Seen| {
        let far = apart(s.along, all.along).max(apart(s.across, all.across));
        (HIGH * cap..=HIGHEST * cap).contains(&s.size()) && far <= NEXT * cap
    };
    all.size() > SEVERAL * cap || others.iter().any(next)
}

/// What becomes of a short line that has the form of the bar of a fraction (`is_bar`). A page is read both ways, and only a
/// fraction that is found with its bar counts (`both.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bars {
    /// It is taken out as each line of the drawing is.
    Out,
    /// It stays.
    Kept,
}

/// The marks of a page that are short lines through a row, and whether one of these has the form of the bar of a fraction. Only
/// strokes are. `cap`: points.
pub fn among(marks: &[Mark], cap: f64, bars: Bars) -> (Vec<bool>, bool) {
    let mut bar = false;
    let mut found = vec![false; marks.len()];
    let mut order: Vec<usize> = (0..marks.len()).collect();
    let left = |i: &usize| marks[*i].area.u0;
    order.sort_by(|a, b| left(a).total_cmp(&left(b)));
    let widest = marks.iter().map(|m| m.area.wide()).fold(0.0, f64::max);
    let mut looks = 0;
    for (i, line) in marks.iter().enumerate() {
        let length = match straight(&line.lines, 2.0 * line.reach) {
            Some(length) if !line.closed && length >= SHORT * cap => length,
            _ => continue,
        };
        // All that can hang together with what the line crosses, and the signs beside that.
        let far = length.max(2.0 * cap);
        let from = order.partition_point(|j| left(j) < line.area.u0 - far - widest);
        let near = order[from..].iter().copied();
        let near = near.take_while(|j| left(j) <= line.area.u1 + far);
        let mut near: Vec<usize> = near
            .inspect(|_| looks += 1)
            .filter(|j| *j != i && gap(&line.area, &marks[*j].area) <= far)
            .collect();
        looks += near.len() * near.len();
        // A page with so many strokes close together is read without this look, as it was before.
        if looks > MOST_LOOKS {
            break;
        }
        let a = line.lines[0];
        let b = line.lines[line.lines.len() - 1];
        let way = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let seen = |p: &Point| {
            let [x, y] = [p[0] - a[0], p[1] - a[1]];
            let (along, across) = (x * way[0] + y * way[1], y * way[0] - x * way[1]);
            Seen {
                along: [along; 2],
                across: [across; 2],
            }
        };
        let (mut crossed, mut others) = (Vec::new(), Vec::new());
        while let Some(first) = near.pop() {
            let mut sign = vec![first];
            let mut k = 0;
            while let Some(own) = sign.get(k).copied() {
                near.retain(|j| {
                    let hangs = one(&marks[own], &marks[*j]);
                    if hangs {
                        sign.push(*j);
                    }
                    !hangs
                });
                k += 1;
            }
            let points = sign.iter().flat_map(|j| &marks[*j].lines).map(seen);
            if let Some(all) = points.reduce(Seen::and) {
                match sign.iter().any(|j| crosses(line, &marks[*j])) {
                    true => crossed.push(all),
                    false => others.push(all),
                }
            }
        }
        let own = seen(&a).and(seen(&b));
        let aslant = aslant(line.area.wide(), line.area.high());
        if is_line(&own, &crossed, &others, aslant, cap) {
            let of_fraction = is_bar(&own, &crossed, &others, cap);
            bar |= of_fraction;
            found[i] = !(of_fraction && bars == Bars::Kept);
        }
    }
    (found, bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box beside an upright line: from head to foot, from left to right.
    fn sign(along: [f64; 2], across: [f64; 2]) -> Seen {
        Seen { along, across }
    }

    /// A line at 3 from `from` to `to`. A capital is 10 high.
    fn line(from: f64, to: f64, crossed: &[Seen], others: &[Seen]) -> bool {
        is_line(&sign([from, to], [3.0, 3.0]), crossed, others, false, 10.0)
    }

    #[test]
    fn a_line_goes_past_its_sign_at_both_ends_and_a_stem_does_not() {
        let (six, next) = (
            sign([0.0, 10.0], [0.0, 7.0]),
            sign([0.0, 10.0], [9.0, 16.0]),
        );
        assert!(line(-4.0, 14.0, &[six], &[next]));
        assert!(!line(0.0, 16.0, &[six], &[next]), "it ends at the sign");
        assert!(!line(-1.0, 11.0, &[six], &[next]), "hardly longer than it");
        assert!(!line(-4.0, 14.0, &[six], &[]), "a sign alone on its line");
        let cross = sign([5.0, 5.0], [-6.0, 12.0]);
        assert!(!line(-4.0, 14.0, &[cross], &[next]), "a large +");
        let touching = sign([0.0, 10.0], [-7.0, 14.0]);
        assert!(line(-4.0, 14.0, &[touching], &[]), "two digits that touch");
    }

    #[test]
    fn the_stroke_of_a_diameter_sign_is_no_line() {
        let next = sign([0.0, 10.0], [14.0, 20.0]);
        let ring = sign([0.0, 9.0], [-1.5, 7.5]);
        assert!(!line(-4.0, 13.0, &[ring], &[next]));
        let beside = sign([0.0, 9.0], [0.5, 9.5]);
        let stroke = sign([-4.0, 13.0], [3.0, 3.0]);
        let by_hand = |aslant| is_line(&stroke, &[beside], &[next], aslant, 10.0);
        assert!(!by_hand(true), "a hand does not meet the middle");
        assert!(aslant(8.0, 12.0) && !aslant(1.0, 12.0));
        assert!(
            line(-4.0, 13.0, &[beside], &[next]),
            "not through its middle"
        );
    }

    #[test]
    fn the_bar_of_a_fraction_has_a_digit_on_each_side_and_nothing_hangs_on_it() {
        let bar = |crossed: &[Seen], others: &[Seen]| {
            is_bar(&sign([-4.0, 16.0], [3.0, 3.0]), crossed, others, 10.0)
        };
        let (above, below) = (
            sign([3.0, 9.0], [-13.0, -3.0]),
            sign([3.0, 10.0], [3.0, 13.0]),
        );
        assert!(!line(-4.0, 16.0, &[], &[above, below]));
        assert!(bar(&[], &[above, below]));
        let two = sign([-1.0, 12.0], [4.0, 14.0]);
        assert!(bar(&[], &[above, two]), "two that hang together");
        let comma = sign([10.5, 11.5], [0.0, 3.0]);
        assert!(!bar(&[comma], &[above, below]), "a comma hangs on it");
        // Between two digits of a row it is a line.
        let (left, right) = (
            sign([0.0, 10.0], [-5.0, 2.0]),
            sign([0.0, 10.0], [4.0, 11.0]),
        );
        assert!(line(-4.0, 14.0, &[], &[left, right]));
        assert!(!bar(&[], &[left, right]));
    }

    #[test]
    fn a_bar_in_a_row_is_a_line_when_it_goes_past_its_signs_and_else_a_one() {
        let digit = sign([0.0, 10.0], [5.0, 11.0]);
        assert!(line(-4.0, 14.0, &[], &[digit]));
        assert!(!line(0.0, 10.0, &[], &[digit]), "a 1, an l");
        assert!(!line(-1.5, 11.5, &[], &[digit]), "the | of a fit, a slash");
        assert!(!line(-4.0, 14.0, &[], &[]), "nothing beside it");
        let large = sign([-4.0, 14.0], [5.0, 16.0]);
        assert!(!line(-4.0, 14.0, &[], &[large]), "a 1 of larger letters");
        let dash = sign([4.0, 6.0], [5.0, 11.0]);
        assert!(!line(-4.0, 14.0, &[], &[dash]), "and its dash");
    }
}
