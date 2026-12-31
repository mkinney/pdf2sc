//! Is the scale of a view sure? Only then a length can be measured from its lines (#201): two different sizes or more of this view
//! agree with each other, and one of them runs the same way.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::Given;
use super::limits::can_be;
use super::page::{View, near};
use super::true_scale::{Compared, LIMIT, all, longest};
use crate::file::{File, PageUnit};

/// What the sizes of a view say about its scale.
#[derive(Clone, Debug, PartialEq)]
pub enum Scale {
    Sure(Sure),
    /// The sizes say so, or there is something else against it, in words for behind "But".
    Wrong(String),
    /// Too little to compare with, in the same way.
    Unknown(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sure {
    /// How many mm of the part a point of the page is.
    by: f64,
    /// Points: the longest size that says so along the paper's x, and along its y. None when no size runs that way.
    longest: [Option<f64>; 2],
}

impl Sure {
    /// So many points along the paper's k in mm, and by how much that can be off.
    pub fn measure(&self, k: usize, points: f64) -> [f64; 2] {
        let beyond = self.longest[k].map_or(f64::INFINITY, |long| points / long);
        [points * self.by, LIMIT * self.by * (1.0 + beyond)]
    }

    /// Whether a size of this view runs the same way.
    pub fn runs(&self, k: usize) -> bool {
        self.longest[k].is_some()
    }
}

/// `sizes`: all that the drawing gives, also those for reference.
pub fn scale_of(v: &View, sizes: &[&Given]) -> Scale {
    scale_with(v, sizes, None)
}

/// How many mm of the part a point of the page is, by the scale that the sheet states: `2:1` on a page in points of 1/72 inch.
pub fn stated(file: &File) -> Option<f64> {
    let text = file.drawing.title_block.scale.as_deref()?;
    let (paper, part) = text.trim().split_once(':')?;
    let [paper, part] = [paper, part].map(|n| n.trim().parse::<f64>().ok().filter(|n| *n > 0.0));
    let in_points = matches!(file.drawing.page.unit, PageUnit::Pt);
    Some(25.4 / 72.0 * part? / paper?).filter(|by| in_points && by.is_finite())
}

/// The same with a second witness for a view whose sizes are all as long (#301): the scale that the sheet `stated`, when the
/// line of the longest size is as long as that scale says.
pub fn scale_with(v: &View, sizes: &[&Given], stated: Option<f64>) -> Scale {
    let all = all(v, sizes);
    // A number with a second reading may have been read by the length of its line: it cannot prove that line.
    let witnesses = || all.iter().filter(|c| c.given.one_reading);
    let no_size = || Scale::Unknown(format!("no size at {} says its scale", v.called()));
    let plain = longest(witnesses().filter(|c| c.given.limits.is_none()));
    let other = || longest(witnesses()).or_else(|| longest(all.iter()));
    let Some(first) = plain.or_else(other) else {
        return no_size();
    };
    let by = first.mm / first.points;
    let slip = |c: &Compared| LIMIT * (1.0 + c.points / first.points) * by;
    let fits = |c: &Compared| near(c.points * by, c.mm, slip(c));
    // CAD may draw another size than the limit that is written first (limits.rs). Then it does not speak against a plain size, nor
    // for it.
    let may_be = |c: &Compared| {
        let both = c.given.limits.filter(|_| plain.is_some());
        both.is_some_and(|both| can_be(both, c.points * by, slip(c)))
    };
    for c in &all {
        if !fits(c) && !may_be(c) {
            let why = format!(
                "{} and {} are not drawn in one scale in {}",
                first.given.name(),
                c.given.name(),
                v.called()
            );
            return Scale::Wrong(why);
        }
    }
    let witnesses = || witnesses().filter(|c| fits(c));
    if witnesses().next().is_none() {
        return no_size();
    }
    // Two sizes that are as long agree in any scale, such as those of two small holes that are drawn larger than they are.
    // A size with limits is never the only one that says it (#376).
    let stated = stated.filter(|_| plain.is_some());
    let said_too = stated.is_some_and(|by| near(first.points * by, first.mm, 2.0 * LIMIT * by));
    if !said_too && witnesses().all(|c| near(c.points, first.points, 1.0)) {
        let why = format!(
            "only {} says the scale of {}",
            first.given.name(),
            v.called()
        );
        return Scale::Unknown(why);
    }
    Scale::Sure(Sure {
        by,
        longest: [0, 1].map(|k| longest(witnesses().filter(|c| c.along[k])).map(|c| c.points)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::Kind;

    fn length(size: usize, value: f64, points: [[f64; 2]; 2]) -> Given {
        Given {
            value,
            points: points.to_vec(),
            ..Given::new(size, Kind::Length)
        }
    }

    /// 100 by 50 points, with a line at 40 from the left.
    fn view() -> View {
        let corners = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]];
        let mut lines: Vec<_> = (0..4).map(|i| (corners[i], corners[(i + 1) % 4])).collect();
        lines.push(([40.0, 0.0], [40.0, 50.0]));
        View::new(lines, &[])
    }

    fn scale(sizes: &[Given]) -> Scale {
        scale_of(&view(), &sizes.iter().collect::<Vec<_>>())
    }

    fn wide(value: f64) -> Given {
        length(0, value, [[0.0, -9.0], [100.0, -9.0]])
    }

    fn part(value: f64) -> Given {
        length(1, value, [[0.0, -5.0], [40.0, -5.0]])
    }

    fn high(value: f64) -> Given {
        length(2, value, [[-9.0, 0.0], [-9.0, 50.0]])
    }

    #[test]
    fn sizes_that_agree_say_the_scale_along_the_ways_that_they_run() {
        let Scale::Sure(s) = scale(&[wide(200.0), part(80.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(0) && !s.runs(1));
        assert_eq!(s.measure(0, 25.0)[0], 50.0);
        let Scale::Sure(s) = scale(&[wide(200.0), high(100.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(0) && s.runs(1));
        // 0.2 points are 0.4 mm. The longest size that runs across has 100 points, and the one that runs down only 50.
        assert!(near(s.measure(0, 100.0)[1], 0.8, 1e-9) && near(s.measure(1, 100.0)[1], 1.2, 1e-9));
    }

    #[test]
    fn the_scale_that_the_sheet_states_is_a_second_witness_when_the_line_is_as_long() {
        let sizes = [wide(200.0)];
        let sizes: Vec<&Given> = sizes.iter().collect();
        // 100 points for 200 mm: 2 mm for a point.
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.0)),
            Scale::Sure(_)
        ));
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.02)),
            Scale::Unknown(_)
        ));
        assert!(matches!(
            scale_with(&view(), &sizes, None),
            Scale::Unknown(_)
        ));
        // A stated scale never mends sizes that do not agree with each other.
        let sizes = [wide(200.0), part(81.0)];
        let sizes: Vec<&Given> = sizes.iter().collect();
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.0)),
            Scale::Wrong(_)
        ));
    }

    #[test]
    fn one_size_alone_proves_nothing_also_when_it_stands_there_twice() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        assert!(is_unknown(&[]));
        assert!(is_unknown(&[wide(200.0)]));
        assert!(is_unknown(&[wide(200.0), wide(200.0)]));
        // As long, at another place.
        let right = length(3, 80.0, [[60.0, -5.0], [100.0, -5.0]]);
        assert!(is_unknown(&[part(80.0), right]));
    }

    #[test]
    fn a_size_that_does_not_fit_its_lines_says_that_the_scale_is_wrong() {
        let is_wrong = |sizes: &[Given]| matches!(scale(sizes), Scale::Wrong(_));
        assert!(is_wrong(&[wide(200.0), part(81.0)]));
        // Stretched: 100 points are 200 mm one way, and 50 points are 104 mm the other way.
        assert!(is_wrong(&[wide(200.0), high(104.0)]));
        // 0.2 points of the paper are 0.4 mm of this part, and a little more for the long one.
        assert!(!is_wrong(&[wide(200.0), part(80.4)]));
        assert!(is_wrong(&[wide(200.0), part(80.7)]));
    }

    #[test]
    fn a_size_with_limits_may_be_drawn_beside_them_and_proves_nothing_then() {
        let limited = |value: f64, both| Given {
            limits: Some(both),
            ..high(value)
        };
        let beside = limited(99.0, [98.0, 99.0]); // its line says 100
        let Scale::Sure(s) = scale(&[wide(200.0), part(80.0), beside.clone()]) else {
            panic!("two plain ones agree");
        };
        assert!(s.runs(0) && !s.runs(1), "it is no witness across");
        let is_wrong = |sizes: &[Given]| matches!(scale(sizes), Scale::Wrong(_));
        assert!(is_wrong(&[
            wide(200.0),
            part(80.0),
            limited(98.0, [97.5, 98.0])
        ]));
        assert!(is_wrong(&[wide(200.0), part(81.0), beside.clone()]));
        // One plain size and this one are too little, and so is this one with the scale that the sheet states.
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        assert!(is_unknown(&[wide(200.0), beside]));
        let alone = limited(100.0, [99.0, 100.0]);
        let said = scale_with(&view(), &[&alone], Some(2.0));
        assert!(matches!(said, Scale::Unknown(_)));
        // Drawn as it is written it counts as before.
        let Scale::Sure(s) = scale(&[wide(200.0), alone]) else {
            panic!("they agree");
        };
        assert!(s.runs(1));
    }

    #[test]
    fn what_was_measured_or_can_be_read_in_two_ways_is_no_witness() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        let mut other = part(80.0);
        other.one_reading = false;
        assert!(is_unknown(&[wide(200.0), other.clone()]));
        // But when it does not fit, that counts.
        other.value = 90.0;
        assert!(matches!(
            scale(&[wide(200.0), other.clone()]),
            Scale::Wrong(_)
        ));
        let mut both = wide(200.0);
        both.one_reading = false;
        assert!(matches!(scale(&[both, other]), Scale::Wrong(_)));
        let mut own = part(80.0);
        own.measured = true;
        assert!(is_unknown(&[wide(200.0), own]));
    }
}
