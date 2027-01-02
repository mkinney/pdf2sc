//! Are these sizes drawn in one scale (#641)? A written number is rounded: 80 mm stands there as 3.15 in, and its line is as long as 80 mm.
//! So each size allows a range of scales: its number give or take half of its last decimal, over its line give or take what a line can be
//! off. Sizes agree when ONE scale lies in the range of each. A long size has a narrow range, so it counts for most.
//! Provenance: original code; school arithmetic with ranges. The rule is that of issue #641.

use super::Given;
use super::page::near;
use super::sane::rounded;
use crate::file::{File, Kind, Unit};

/// What is known of a size and its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// How long the line is, and how far that can be off.
    pub points: f64,
    pub off: f64,
    pub mm: f64,
    pub half: Half,
    /// A length along the paper's x (0) or its y (1). A round runs both ways.
    pub way: Option<usize>,
}

/// mm: how far a number can be from what it was before it was rounded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Half {
    /// Half of its last decimal.
    pub sure: f64,
    /// The same when a number without decimals is a rounded one too. It can as well be exact.
    pub most: f64,
}

impl Half {
    /// `whole`: a number without decimals counts as rounded too.
    pub fn of(&self, whole: bool) -> f64 {
        if whole { self.most } else { self.sure }
    }
}

/// The scales, in mm for a point: from, to.
type Range = [f64; 2];

impl Held {
    /// This size, whose line is `points` long, give or take `off`.
    pub fn new(given: &Given, points: f64, off: f64) -> Self {
        let way = match (given.kind, given.points.as_slice()) {
            (Kind::Length, [p, q]) => (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3)),
            _ => None,
        };
        let (mm, half) = (given.value, given.half);
        Held {
            points,
            off,
            mm,
            half,
            way,
        }
    }

    fn range(&self, half: f64) -> Range {
        let less = (self.points - self.off).max(f64::MIN_POSITIVE);
        let low = (self.mm - half).max(0.0) / (self.points + self.off);
        [low, (self.mm + half) / less]
    }

    fn sure(&self) -> Range {
        self.range(self.half.sure)
    }

    /// The same when its line is as exact as most are.
    fn fine(&self) -> Range {
        let off = FINE * self.off;
        Held { off, ..*self }.sure()
    }
}

/// A share of what a line can be off at most: lines that agree so well say how exact their sheet is.
const FINE: f64 = 0.25;
/// So many sizes have to agree so well, before the only other one is held against them.
const WITNESSES: usize = 3;

/// The only size that is off by more than a line can be, when all others agree much better than that: then these say the scale exactly,
/// and a wrong number cannot hide behind the slack of each of them.
fn beside_the_others(all: &[Held]) -> Option<usize> {
    let is_off = |i: &usize| {
        let others = all.iter().enumerate().filter(|(k, _)| k != i);
        let scale = in_all(others.map(|(_, h)| h.fine()));
        scale.is_some_and(|scale| in_all([scale, all[*i].sure()].into_iter()).is_none())
    };
    let mut off = (0..all.len())
        .filter(|_| all.len() > WITNESSES)
        .filter(is_off);
    off.next().filter(|_| off.next().is_none())
}

fn holds(r: &Range, by: f64) -> bool {
    r[0] <= by && by <= r[1]
}

/// The scales that lie in all of these ranges.
fn in_all(all: impl Iterator<Item = Range>) -> Option<Range> {
    let both = |a: Range, b: Range| [a[0].max(b[0]), a[1].min(b[1])];
    all.reduce(both).filter(|r| r[0] <= r[1])
}

/// How many of these sizes there are, where the same number with a line as long counts once: in two views it is still one mistake.
fn many(all: &[Held], of: &[usize]) -> usize {
    let same =
        |a: &Held, b: &Held| near(a.mm, b.mm, 1e-6) && near(a.points, b.points, a.off + b.off);
    let is_new = |n: &usize| !of[..*n].iter().any(|i| same(&all[*i], &all[of[*n]]));
    (0..of.len()).filter(is_new).count()
}

/// Those outside of the scale that lies in the range of most sizes, by their places in the list. `None`: two such scales leave out other ones.
fn outside(all: &[Held]) -> Option<Vec<usize>> {
    // Where most ranges overlap, one of them begins.
    let left_out = all.iter().map(|one| {
        let by = one.sure()[0];
        let out = all.iter().enumerate();
        let out = out.filter(|(_, h)| !holds(&h.sure(), by));
        out.map(|(i, _)| i).collect::<Vec<_>>()
    });
    let mut left_out: Vec<_> = left_out.collect();
    left_out.sort_by_key(|out| many(all, out));
    let first = left_out.first()?.clone();
    let least = many(all, &first);
    let is_other = |o: &Vec<usize>| many(all, o) == least && *o != first;
    (!left_out.iter().any(is_other)).then_some(first)
}

/// Whether one way of the paper has an exact scale of its own, and all the rest another one: such a drawing is stretched, not rounded.
fn is_stretched(all: &[Held]) -> bool {
    (0..2).any(|k| {
        let of = |is: bool| all.iter().filter(move |h| (h.way == Some(k)) == is);
        [true, false].map(|is| in_all(of(is).map(Held::sure)).is_some()) == [true; 2]
    })
}

/// Sizes that no common scale explains.
#[derive(Clone, Debug, PartialEq)]
pub enum Apart {
    /// All others agree, and these do not.
    These(Vec<usize>),
    /// These two contradict each other, and nothing says which one is wrong.
    Two(usize, usize),
}

/// The scales that explain all of these sizes, or those that do not fit. None without a size.
///
/// A number without decimals is most often exact. It counts as rounded only when two sizes or more do not fit without that: rounding
/// moves them all, and a wrong number only itself. When it is not clear which ones do not fit, one of them can be wrong, and nothing
/// counts as rounded. Nor is it rounded when the drawing is stretched one way. A wrong number can still hide there, so each part by this
/// rule has a mark (`by_whole_numbers` in off_line.rs).
pub fn one_scale(all: &[Held]) -> Option<Result<Range, Apart>> {
    if all.is_empty() {
        return None;
    }
    if let Some(range) = in_all(all.iter().map(Held::sure)) {
        let off = beside_the_others(all);
        return Some(off.map_or(Ok(range), |i| Err(Apart::These(vec![i]))));
    }
    let out = outside(all);
    if out.as_ref().is_some_and(|out| many(all, out) > 1) {
        let rounded = all.iter().map(|h| h.range(h.half.most));
        if let Some(range) = in_all(rounded).filter(|_| all.len() > 2 && !is_stretched(all)) {
            return Some(Ok(range));
        }
    }
    Some(Err(out.map_or_else(|| ends(all), Apart::These)))
}

/// A scale of the whole sheet, in mm for a point, and whether its whole numbers count as rounded too. None when its sizes do not agree,
/// or agree without any rounding: `0.5` beside `0.375` has its zeros left out, and is as exact as that one.
pub fn by_rounding(all: &[Held]) -> Option<(f64, bool)> {
    if in_all(all.iter().map(|h| h.range(0.0))).is_some() {
        return None;
    }
    let range = one_scale(all)?.ok()?;
    Some((best(all, range), whole_too(all)))
}

/// Whether sizes that agree do so only when their whole numbers count as rounded too.
pub fn whole_too(all: &[Held]) -> bool {
    in_all(all.iter().map(Held::sure)).is_none()
}

/// The two that are farthest apart.
fn ends(all: &[Held]) -> Apart {
    let of = |k: usize| all.iter().map(move |h| h.sure()[k]).enumerate();
    let low = of(0).max_by(|a, b| a.1.total_cmp(&b.1));
    let high = of(1).min_by(|a, b| a.1.total_cmp(&b.1));
    Apart::Two(low.map_or(0, |l| l.0), high.map_or(0, |h| h.0))
}

/// The one scale of these sizes, or two of them that contradict each other, the longer one first.
pub fn scale_or_two(all: &[Held]) -> Result<f64, [usize; 2]> {
    let two = match one_scale(all) {
        None => return Ok(0.0),
        Some(Ok(range)) => return Ok(best(all, range)),
        Some(Err(Apart::Two(a, b))) => [a, b],
        Some(Err(Apart::These(out))) => {
            let longest = |of: bool| {
                let its = (0..all.len()).filter(|i| out.contains(i) == of);
                its.max_by(|a, b| all[*a].points.total_cmp(&all[*b].points))
            };
            [true, false].map(|of| longest(of).unwrap_or(0))
        }
    };
    let [a, b] = two;
    Err(if all[a].points < all[b].points {
        [b, a]
    } else {
        two
    })
}

/// The scale that fits these sizes best, where a long one counts for most, and that lies in this range.
fn best(all: &[Held], [low, high]: Range) -> f64 {
    let sum = |of: fn(&Held) -> f64| all.iter().map(of).sum::<f64>();
    let by = sum(|h| h.mm * h.points) / sum(|h| h.points * h.points);
    by.clamp(low, high)
}

/// How many decimals a number has; None for a fraction and for what is no number.
fn decimals(text: &str) -> Option<usize> {
    let text = text.replace(',', ".");
    let begins = text.find(|c: char| c.is_ascii_digit())?;
    let number = text.get(begins..)?;
    let whole = number.trim_start_matches(|c: char| c.is_ascii_digit());
    if text[..begins].ends_with('.') {
        return Some(number.len() - whole.len());
    }
    if text.contains('/') {
        return None;
    }
    let after = whole.strip_prefix('.').unwrap_or("");
    Some(after.chars().take_while(char::is_ascii_digit).count())
}

/// How far the number of this size can be off by its rounding. Many sheets leave out the zeros at the end, and `12` beside `12.7` is
/// then as exact as that one. On a sheet in mm without any decimals it can be off by half a mm, or be exact.
pub fn half(file: &File, i: usize) -> Half {
    let sure = rounded(file, i);
    let of = |i: usize| file.dimensions[i].text.as_deref().and_then(decimals);
    if sure > 0.0 || of(i) != Some(0) {
        return Half { sure, most: sure };
    }
    let is_length = |k: Kind| matches!(k, Kind::Length | Kind::Diameter | Kind::Radius);
    let all = (0..file.dimensions.len()).filter(|i| is_length(file.dimensions[*i].kind));
    let finest = all.filter_map(of).max().unwrap_or(0);
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let most = match (finest, unit) {
        // Nobody rounds to whole inches.
        (0, Unit::Inch) => 0.0,
        (n, unit) => 0.5 * unit.factor() * 0.1_f64.powi(n as i32),
    };
    Half { sure, most }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INCH: f64 = 25.4;

    /// Lines of so many mm at so many points for a mm, written with so many decimals of this unit.
    fn written(mm: &[f64], k: f64, unit: f64, decimals: i32) -> Vec<Held> {
        let step = unit * 0.1_f64.powi(decimals);
        let one = |mm: &f64| {
            let half = if decimals > 0 { 0.5 * step } else { 0.0 };
            Held {
                points: mm * k,
                off: 0.2,
                mm: (mm / step).round() * step,
                half: Half {
                    sure: half,
                    most: 0.5 * step,
                },
                way: None,
            }
        };
        mm.iter().map(one).collect()
    }

    const PART: [f64; 6] = [80.0, 41.0, 6.6, 10.0, 60.0, 21.0];

    #[test]
    fn rounded_sizes_are_drawn_in_one_scale() {
        for k in [0.7, 1.4, 2.8346, 5.67] {
            for (unit, decimals) in [(INCH, 1), (INCH, 2), (INCH, 3), (INCH, 4), (1.0, 1)] {
                let all = written(&PART, k, unit, decimals);
                let Some(Ok(range)) = one_scale(&all) else {
                    panic!("{k} {unit} {decimals}");
                };
                assert!(holds(&range, 1.0 / k), "{range:?}");
                let by = best(&all, range);
                // The longest line is as long as its number says, give or take its rounding.
                let step = unit * 0.1_f64.powi(decimals);
                assert!((80.0 * k * by - 80.0).abs() <= 0.5 * step + 0.4 / k, "{by}");
            }
        }
    }

    #[test]
    fn a_wrong_size_is_named_whichever_it_is() {
        for at in 0..PART.len() {
            for slip in [-5.0, -2.0, 2.0, 5.0] {
                let mut all = written(&PART, 2.8346, INCH, 2);
                all[at].mm += slip * 0.01 * INCH;
                assert_eq!(
                    one_scale(&all),
                    Some(Err(Apart::These(vec![at]))),
                    "{at} {slip}"
                );
            }
        }
    }

    #[test]
    fn whole_numbers_are_exact_until_several_of_them_say_otherwise() {
        let k = 2.8346;
        let rounded = [80.4, 41.3, 20.6, 60.5];
        assert!(matches!(
            one_scale(&written(&rounded, k, 1.0, 0)),
            Some(Ok(_))
        ));
        // One number of an exact sheet is wrong by 1, the longest one too.
        for at in 0..4 {
            let mut all = written(&[80.0, 41.0, 20.0, 60.0], k, 1.0, 0);
            all[at].mm += 1.0;
            assert_eq!(one_scale(&all), Some(Err(Apart::These(vec![at]))), "{at}");
        }
    }

    #[test]
    fn a_wrong_whole_number_that_another_one_could_be_is_not_rounded() {
        // At 1:2. Without 200 or without 120 the short ones fit: 0.2 points are much for them.
        let mut all = written(&[200.0, 25.0, 12.0, 20.0, 120.0, 10.0], 1.4173, 1.0, 0);
        for wrong in [199.0, 201.0] {
            all[0].mm = wrong;
            let Some(Err(Apart::Two(a, b))) = one_scale(&all) else {
                panic!("{wrong}: {:?}", one_scale(&all));
            };
            assert_eq!([a.min(b), a.max(b)], [0, 4], "{wrong}");
            assert_eq!(by_rounding(&all), None, "{wrong}");
        }
    }

    #[test]
    fn a_wrong_whole_number_that_stands_there_twice_is_one_mistake() {
        for k in [1.4173, 2.8346] {
            let mut all = written(&[200.0, 25.0, 12.0, 20.0, 120.0, 10.0, 200.0], k, 1.0, 0);
            for wrong in [199.0, 201.0] {
                (all[0].mm, all[6].mm) = (wrong, wrong);
                assert!(matches!(one_scale(&all), Some(Err(_))), "{k} {wrong}");
            }
        }
    }

    #[test]
    fn nothing_is_rounded_where_each_number_fits_its_line() {
        // 3, 2.5, 0.5 and 0.375 in, with the zeros left out.
        let mut all = written(&[76.2, 63.5, 12.7, 9.525], 2.8346, INCH, 4);
        (all[1].half.sure, all[2].half.sure) = (1.27, 1.27);
        assert_eq!(by_rounding(&all), None);
        assert!(by_rounding(&written(&PART, 2.8346, INCH, 2)).is_some());
    }

    #[test]
    fn a_drawing_that_is_stretched_one_way_is_not_a_rounded_one() {
        let mut all = written(&[33.0, 8.0, 5.0, 60.0, 30.0], 3.0, 1.0, 0);
        for one in &mut all[..3] {
            (one.points, one.way) = (one.points * 1.02, Some(0));
        }
        assert!(matches!(one_scale(&all), Some(Err(_))));
    }

    #[test]
    fn of_two_sizes_nobody_knows_which_one_is_wrong() {
        let mut all = written(&[80.0, 41.0], 2.8346, INCH, 2);
        all[1].mm += 0.05 * INCH;
        assert!(matches!(one_scale(&all), Some(Err(Apart::Two(..)))));
        assert_eq!(one_scale(&[]), None);
    }

    #[test]
    fn the_last_decimal_of_a_text() {
        for (text, n) in [
            ("12.70", Some(2)),
            (".26", Some(2)),
            ("\u{d8}0.5", Some(1)),
            ("12,7", Some(1)),
            ("80", Some(0)),
            ("3/8", None),
            ("1 3/8", None),
            ("A", None),
        ] {
            assert_eq!(decimals(text), n, "{text}");
        }
    }
}
