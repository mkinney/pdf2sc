//! What one sign is, by two witnesses: the network and the kept examples. Sure is a sign only when the network is sure of
//! it, the examples name it too, and it is not far from all of them. If not, the best candidates are handed on.
//! Provenance: original code. The rule is that of issue #301: two witnesses that agree are sure, two that differ are a mark.

use crate::kept::{Kept, Measure};
use crate::net::{INPUT, NONE, Net, SIDE};
use crate::signs::{digit_at_bar, twins};

/// The network is sure of a sign and its twins together from this share on.
pub const SURE: f32 = 0.98;
/// From this share on, "no sign" is taken as said.
const NO_SIGN: f32 = 0.9;
/// The examples agree when the sign of the network is at most this much farther than their nearest sign.
const AGREE: f32 = 1.3;
/// Places of the picture: farther than this from every example of its sign, the shape is not known.
const FAR: f32 = 4.5;
/// Among twins the network has chosen when its sign has this part of their share.
const CHOSEN: f32 = 0.85;
/// A candidate is handed on from this share on.
const WORTH: f32 = 0.02;

/// Ink is slim when it is spread less than this part across of what it is spread along.
const SLIM: f32 = 0.15;

/// A place of the picture has ink from this share on. The foot of a sign is this part of its height.
const INK: f32 = 0.3;
const FOOT: usize = 6;

/// Which witnesses are asked: both, or one alone for the trial that chose the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Both,
    Net,
    Map,
    Zones,
}

/// One sign as it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub letter: char,
    /// What else it can be, the likeliest first.
    pub alts: Vec<char>,
    /// Nothing else fits as well, and the witnesses agree.
    pub sure: bool,
    /// The witnesses could not choose between the sign and its twins (0 and O, 1 and I): the row has to.
    pub open: bool,
    /// A bar or a ring: ink that a drawing has also where nothing is written.
    pub bare: bool,
    /// The network says with a large share that this is no sign.
    pub nothing: bool,
}

impl Sign {
    pub fn sure(letter: char) -> Self {
        Self {
            letter,
            alts: Vec::new(),
            sure: true,
            open: false,
            bare: false,
            nothing: false,
        }
    }

    /// The row has chosen this one among the twins; what the sign was is a candidate.
    pub fn take(&mut self, letter: char) {
        if letter != self.letter {
            self.alts.retain(|c| *c != letter);
            self.alts.insert(0, self.letter);
            self.letter = letter;
        }
        self.open = false;
    }
}

pub struct Judge {
    pub net: Net,
    pub kept: Kept,
    pub way: Way,
}

/// How the ink of a picture is spread: (along the way in which it reaches farthest, across that way, the degrees by which that
/// way leans from upright to the right). None: no ink.
pub fn spread(picture: &[f32]) -> Option<(f32, f32, f32)> {
    let all: f32 = picture.iter().sum();
    if all <= 0.0 {
        return None;
    }
    let at = |i: usize| ((i % SIDE) as f32, (i / SIDE) as f32);
    let (mx, my) = picture.iter().enumerate().fold((0.0, 0.0), |m, (i, v)| {
        (m.0 + at(i).0 * v / all, m.1 + at(i).1 * v / all)
    });
    let part = |f: &dyn Fn(f32, f32) -> f32| {
        picture
            .iter()
            .enumerate()
            .map(|(i, v)| f(at(i).0 - mx, at(i).1 - my) * v / all)
            .sum::<f32>()
    };
    let (xx, yy, xy) = (
        part(&|x, _| x * x),
        part(&|_, y| y * y),
        part(&|x, y| x * y),
    );
    let root = ((xx - yy) * (xx - yy) / 4.0 + xy * xy).sqrt();
    let lean = (-2.0 * xy).atan2(yy - xx).to_degrees() / 2.0;
    let middle = (xx + yy) / 2.0;
    Some((middle + root, (middle - root).max(0.0), lean))
}

/// A straight bar, by how its ink is spread: narrow one way, long the other.
fn bar(picture: &[f32]) -> bool {
    spread(picture).is_some_and(|(long, narrow, _)| narrow.sqrt() < 1.2 && narrow < 0.04 * long)
}

/// Ink that reaches much farther one way than the other: a bar, the head of an arrow, a stroke with a hook. No digit
/// and no capital but I is so slim.
pub fn slim(input: &[f32; INPUT]) -> bool {
    spread(&input[..SIDE * SIDE]).is_some_and(|(long, narrow, _)| narrow < SLIM * long)
}

/// Does the ink end below in a bar (±), and not in a tip (↧)?
fn stands_on_a_bar(picture: &[f32]) -> bool {
    let rows = || picture.chunks(SIDE);
    let inked = |row: &[f32]| row.iter().any(|v| *v > INK);
    let (Some(top), Some(foot)) = (rows().position(inked), rows().rposition(inked)) else {
        return false;
    };
    // The leftmost and the rightmost ink of some rows of the picture.
    let wide = |from: usize| {
        let of = |x: usize| (from..=foot).any(|y| picture[y * SIDE + x] > INK);
        let all: Vec<usize> = (0..SIDE).filter(|x| of(*x)).collect();
        all.last().zip(all.first()).map_or(0, |(b, a)| b - a + 1)
    };
    2 * wide(foot - (foot - top) / FOOT) > wide(top)
}

/// A tolerance taken for a depth gives a hole that nobody drew. So ± and ↧ have a witness of their own, the foot of the sign;
/// where it speaks against the name, or the sign is not sure, the other one is a candidate.
fn plus_minus_or_depth(sign: &mut Sign, picture: &[f32]) {
    let other = match sign.letter {
        '±' => '↧',
        '↧' => '±',
        _ => return,
    };
    let fits = stands_on_a_bar(picture) == (sign.letter == '±');
    sign.sure &= fits;
    if !sign.sure {
        sign.alts.retain(|c| *c != other);
        sign.alts
            .insert(if fits { sign.alts.len() } else { 0 }, other);
    }
}

impl Judge {
    fn by_examples(&self, input: &[f32; INPUT], measure: Measure) -> Sign {
        let near = self.kept.nearest(input, measure);
        let Some((letter, least)) = near.first().copied() else {
            return Sign {
                letter: NONE,
                alts: Vec::new(),
                sure: false,
                open: false,
                bare: false,
                nothing: false,
            };
        };
        let others = || {
            near.iter()
                .skip(1)
                .filter(|(c, _)| !twins(letter).any(|t| t == *c))
        };
        let next = others().next().map_or(f32::MAX, |(_, d)| *d);
        let alts = near
            .iter()
            .skip(1)
            .take(3)
            .map(|(c, _)| *c)
            .filter(|c| *c != NONE)
            .collect();
        let sure = letter != NONE && least < FAR / 2.0 && next > 1.5 * least + 0.5;
        Sign {
            letter,
            alts,
            sure,
            open: twins(letter).next().is_some(),
            bare: false,
            nothing: letter == NONE && sure,
        }
    }

    pub fn sign(&self, input: &[f32; INPUT]) -> Sign {
        let mut sign = match self.way {
            Way::Map => self.by_examples(input, Measure::Map),
            Way::Zones => self.by_examples(input, Measure::Zones),
            Way::Net | Way::Both => self.by_both(input),
        };
        let wide_as_high = input[SIDE * SIDE + 1] >= 0.9 * input[SIDE * SIDE];
        sign.bare = match sign.letter {
            '0' | 'O' | 'o' | '°' => wide_as_high,
            'I' | 'l' | '1' | '-' | '_' | '/' | '\'' | '.' | ',' => {
                bar(&input[..SIDE * SIDE]) || sign.letter == '.'
            }
            _ => false,
        };
        plus_minus_or_depth(&mut sign, &input[..SIDE * SIDE]);
        sign
    }

    /// A sign above or below the bar of a fraction, where only digits stand: the shares of all signs that look like a digit are
    /// its own. That chooses the digit and makes none sure but the 1, which is the only one that is a mere stroke.
    pub fn digit(&self, input: &[f32; INPUT]) -> Sign {
        let sign = Sign {
            bare: false,
            ..self.sign(input)
        };
        if sign.sure && !sign.open && sign.letter.is_ascii_digit() {
            return sign;
        }
        if bar(&input[..SIDE * SIDE]) {
            return Sign::sure('1');
        }
        let likely = self.net.likely(input);
        let share = |digit: char| -> f32 {
            let own = self.net.signs.iter().zip(&likely);
            let own = own.filter(|(c, _)| digit_at_bar(**c) == Some(digit));
            own.map(|(_, share)| share).sum()
        };
        let mut all: Vec<(char, f32)> = ('0'..='9').map(|d| (d, share(d))).collect();
        all.retain(|d| d.1 >= WORTH);
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let near = self.kept.nearest(input, Measure::Map);
        let near = near.iter().filter(|(_, far)| *far <= FAR);
        let near = near.into_iter().find_map(|(c, _)| digit_at_bar(*c));
        let stroke = slim(input).then_some('1');
        // Where the network sees no digit at all, what is slim is a 1, and else the nearest example says it.
        let mut found: Vec<char> = all.iter().take(4).map(|d| d.0).collect();
        for c in stroke.into_iter().chain(near) {
            if !found.contains(&c) {
                found.push(c);
            }
        }
        let letter = found.first().copied().unwrap_or(NONE);
        let alts = found.into_iter().skip(1).collect();
        Sign {
            alts,
            sure: false,
            ..Sign::sure(letter)
        }
    }

    /// Two strokes high behind a fraction, where an inch sign stands and no comma: what the shape says else is a candidate.
    pub fn inch(&self, input: &[f32; INPUT]) -> Sign {
        let mut sign = self.sign(input);
        if sign.letter != '"' {
            sign.alts.retain(|c| *c != '"');
            sign.alts.extend(Some(sign.letter).filter(|c| *c != NONE));
            sign.sure = false;
        }
        Sign {
            letter: '"',
            open: false,
            bare: false,
            nothing: false,
            ..sign
        }
    }

    fn by_both(&self, input: &[f32; INPUT]) -> Sign {
        let likely = self.net.likely(input);
        let signs = &self.net.signs;
        let share_of = |c: char| {
            signs
                .iter()
                .position(|s| *s == c)
                .map_or(0.0, |i| likely[i])
        };
        let mut order: Vec<usize> = (0..likely.len()).collect();
        order.sort_by(|a, b| likely[*b].total_cmp(&likely[*a]));
        let letter = signs[order[0]];
        let own = likely[order[0]];
        let share = own + twins(letter).map(share_of).sum::<f32>();
        let mut alts: Vec<char> = order[1..]
            .iter()
            .take(4)
            .filter(|i| likely[**i] >= WORTH)
            .map(|i| signs[*i])
            .collect();
        let mut sure = share >= SURE && letter != NONE;
        if self.way == Way::Both && letter != NONE {
            let near = self.kept.nearest(input, Measure::Map);
            let group = |c: char| c == letter || twins(letter).any(|t| t == c);
            let own_far = near
                .iter()
                .find(|(c, _)| group(*c))
                .map_or(f32::MAX, |(_, d)| *d);
            let least = near.first().map_or(f32::MAX, |(_, d)| *d);
            let agree = own_far <= FAR && own_far <= AGREE * least + 0.3;
            if let Some((c, _)) = near
                .first()
                .filter(|(c, _)| !group(*c) && *c != NONE && !alts.contains(c))
            {
                alts.push(*c);
            }
            sure &= agree;
        }
        alts.retain(|c| *c != NONE && *c != letter);
        let open = twins(letter).next().is_some() && own < CHOSEN * share;
        Sign {
            letter,
            alts,
            sure,
            open,
            bare: false,
            nothing: letter == NONE && own >= NO_SIGN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(ink: impl Fn(usize, usize) -> bool) -> Vec<f32> {
        (0..SIDE * SIDE)
            .map(|i| f32::from(ink(i % SIDE, i / SIDE)))
            .collect()
    }

    #[test]
    fn a_plus_minus_and_a_depth_are_told_by_their_foot() {
        let plus_minus = picture(|x, y| {
            (x == 12 && (2..17).contains(&y)) || ((4..20).contains(&x) && (y == 9 || y == 21))
        });
        let depth = picture(|x, y| {
            (x == 12 && (2..22).contains(&y))
                || ((4..20).contains(&x) && y == 2)
                || ((14..22).contains(&y) && x.abs_diff(12) == (21 - y) / 2)
        });
        let seen = |letter: char, sure: bool, picture: &[f32]| {
            let mut sign = Sign {
                letter,
                alts: vec!['+'],
                sure,
                open: false,
                bare: false,
                nothing: false,
            };
            plus_minus_or_depth(&mut sign, picture);
            (sign.sure, sign.alts.iter().collect::<String>())
        };
        assert_eq!(seen('±', true, &plus_minus), (true, "+".into()));
        assert_eq!(seen('↧', true, &depth), (true, "+".into()));
        // Taken for each other they are never sure, and the other one comes first.
        assert_eq!(seen('↧', true, &plus_minus), (false, "±+".into()));
        assert_eq!(seen('±', true, &depth), (false, "↧+".into()));
        assert_eq!(seen('±', false, &plus_minus), (false, "+↧".into()));
    }

    #[test]
    fn a_bar_is_bare_whichever_way_it_lies() {
        assert!(bar(&picture(|x, y| x == 12 && (2..22).contains(&y))));
        assert!(bar(&picture(
            |x, y| (11..=13).contains(&x) && (2..22).contains(&y)
        )));
        assert!(bar(&picture(|x, y| x == y && (3..21).contains(&x))));
        // a 1 with its flag, an L, a ring and an empty picture are not
        assert!(!bar(&picture(
            |x, y| (x == 14 && (2..22).contains(&y)) || (x + y == 16 && (8..14).contains(&x))
        )));
        assert!(!bar(&picture(
            |x, y| (x == 6 && (2..22).contains(&y)) || (y == 21 && (6..18).contains(&x))
        )));
        assert!(!bar(&picture(|x, y| (x as i32 - 12).pow(2)
            + (y as i32 - 12).pow(2)
            == 64)));
        assert!(!bar(&picture(|_, _| false)));
    }
}
