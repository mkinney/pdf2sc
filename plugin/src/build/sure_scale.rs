//! Is the scale of a view sure? Only then a length can be measured from its lines (#201): two different sizes or more of this view
//! agree with each other, and one of them runs the same way.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::Given;
use super::one_scale::{Held, one_scale, scale_or_two, whole_too};
use super::other_scale::InLine;
use super::page::{View, near};
use super::true_scale::{Compared, all, longest};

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
    /// How far that can be off in mm for a point, because the number of that longest size is rounded, when that is seen (#641).
    loose: [f64; 2],
    /// Points: how far a line can be from its place.
    limit: f64,
}

impl Sure {
    /// So many points along the paper's k in mm, and by how much that can be off.
    pub fn measure(&self, k: usize, points: f64) -> [f64; 2] {
        let beyond = self.longest[k].map_or(f64::INFINITY, |long| points / long);
        let off = self.limit * self.by * (1.0 + beyond) + self.loose[k] * points;
        [points * self.by, off]
    }

    /// Whether both say the same of a line that is as long as their sizes, within what each of them can be off.
    pub fn agrees(&self, other: &Sure) -> bool {
        let long = |s: &Sure| s.longest.into_iter().flatten().fold(0.0, f64::max);
        let points = long(self).min(long(other));
        let loose = |s: &Sure| points * s.loose[0].max(s.loose[1]);
        near(
            points * self.by,
            points * other.by,
            4.0 * self.limit * self.by + loose(self) + loose(other),
        )
    }

    /// Whether a size of this view runs the same way.
    pub fn runs(&self, k: usize) -> bool {
        self.longest[k].is_some()
    }
}

/// The scale of a view that says none itself, by that of another view of the part that lines up with it (other_scale.rs). None when a size of
/// this view speaks against it, or when no size says it the way in which they line up.
pub fn borrowed(v: &View, sizes: &[&Given], from: &Sure, by: &InLine) -> Option<Sure> {
    let long = from.longest[by.k]?.min(by.points);
    let (loose, by, limit) = ([from.loose[by.k]; 2], from.by, from.limit);
    let sure = Sure {
        by,
        longest: [Some(long); 2],
        loose,
        limit,
    };
    let fits = |c: &Compared| {
        let [mm, off] = sure.measure(0, c.points);
        near(mm, c.mm, off + c.given.half.sure)
    };
    all(v, sizes).iter().all(fits).then_some(sure)
}

/// `sizes`: all that the drawing gives, also those for reference. `limit`: how far a line can be from its place (true_scale.rs).
pub fn scale_of(v: &View, sizes: &[&Given], limit: f64) -> Scale {
    scale_with(v, sizes, None, limit)
}

/// How far below and above its number the line of a size with two limits may be drawn, in mm: a CAD program draws it at either of them or at
/// the plain size, which can lie outside of both, by no more than they are apart (#376).
fn drawn_within(given: &Given) -> Option<[f64; 2]> {
    let [less, more] = given.limits?;
    Some([less + less + more, more + less + more])
}

/// The same with a second witness for a view whose sizes are all as long (#301): the scale that the sheet `stated`, when the
/// line of the longest size is as long as that scale says.
pub fn scale_with(v: &View, sizes: &[&Given], stated: Option<f64>, limit: f64) -> Scale {
    let all = all(v, sizes);
    let said = by_all(v, &all, stated, limit);
    if !matches!(said, Scale::Wrong(_)) {
        return said;
    }
    // The plain sizes have to agree without those that have two limits. One of these whose line fits its number is a witness too, and any
    // other one speaks against the scale only when its line fits none of its values.
    let (two, mut plain): (Vec<_>, Vec<_>) =
        (all.into_iter()).partition(|c| drawn_within(c.given).is_some());
    let Scale::Sure(Sure { by, .. }) = by_all(v, &plain, stated, limit) else {
        return said;
    };
    let off = |c: &Compared| c.points * by - c.mm;
    let (exact, other): (Vec<_>, Vec<_>) =
        (two.into_iter()).partition(|c| off(c).abs() < limit * by + c.given.half.sure);
    let fits = |c: &Compared| {
        let [low, high] = drawn_within(c.given).unwrap_or_default();
        (-low - limit * by..high + limit * by).contains(&off(c))
    };
    if !other.iter().all(fits) {
        return said;
    }
    plain.extend(exact);
    by_all(v, &plain, stated, limit)
}

/// A size with what its line can be off.
fn held(c: &Compared, limit: f64) -> Held {
    Held::new(c.given, c.points, limit)
}

/// What these sizes say, each by its one number.
fn by_all(v: &View, all: &[Compared], stated: Option<f64>, limit: f64) -> Scale {
    // A number with a second reading may have been read by the length of its line: it cannot prove that line.
    let witnesses = || all.iter().filter(|c| c.given.one_reading);
    let no_size = || Scale::Unknown(format!("no size at {} says its scale", v.called()));
    let Some(first) = longest(witnesses()).or_else(|| longest(all.iter())) else {
        return no_size();
    };
    let mut by = first.mm / first.points;
    let exact = |c: &Compared| {
        let slip = limit * (1.0 + c.points / first.points);
        near(c.points * by, c.mm, slip * by)
    };
    let is_exact = all.iter().all(exact);
    let lines: Vec<Held> = all.iter().map(|c| held(c, limit)).collect();
    if !is_exact {
        match scale_or_two(&lines) {
            Ok(its) => by = its,
            Err(two) => {
                let [a, b] = two.map(|i| all[i].given.name());
                let why = format!("{a} and {b} are not drawn in one scale in {}", v.called());
                return Scale::Wrong(why);
            }
        }
    }
    if witnesses().next().is_none() {
        return no_size();
    }
    // Two sizes that are as long agree in any scale, such as those of two small holes that are drawn larger than they are.
    let said_too = stated.is_some_and(|by| {
        let off = 2.0 * limit * by + first.given.half.sure;
        near(first.points * by, first.mm, off)
    });
    if !said_too && witnesses().all(|c| near(c.points, first.points, 1.0)) {
        let why = format!(
            "only {} says the scale of {}",
            first.given.name(),
            v.called()
        );
        return Scale::Unknown(why);
    }
    let along = [0, 1].map(|k| longest(witnesses().filter(|c| c.along[k])));
    let loose = |c: &Compared| c.given.half.of(whole_too(&lines)) / c.points;
    Scale::Sure(Sure {
        by,
        longest: along.map(|c| c.map(|c| c.points)),
        loose: along.map(|c| c.filter(|_| !is_exact).map_or(0.0, loose)),
        limit,
    })
}

/// Whether a view whose sizes do not agree can be stretched one way: its longest size along the paper's x and its longest one along y do
/// not say the same scale, or there is none along one of them. An angle in such a view is not the true one.
pub fn can_be_stretched(v: &View, sizes: &[&Given], limit: f64) -> bool {
    let all = all(v, sizes);
    let [x, y] = [0, 1].map(|k| longest(all.iter().filter(|c| c.along[k])));
    x.zip(y)
        .is_none_or(|(x, y)| !matches!(one_scale(&[held(x, limit), held(y, limit)]), Some(Ok(_))))
}

#[cfg(test)]
mod tests {
    use super::super::true_scale::LIMIT;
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
        scale_of(&view(), &sizes.iter().collect::<Vec<_>>(), LIMIT)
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

    /// The page of a picture is larger or smaller for the same drawing, by its letters: a length is as exact as its pixels all the same.
    #[test]
    fn what_was_measured_is_as_exact_on_a_page_of_any_size() {
        let measured = |by: f64| {
            let to = |p: [f64; 2]| p.map(|v| v * by);
            let mut on_page = view();
            on_page
                .lines
                .iter_mut()
                .for_each(|l| *l = (to(l.0), to(l.1)));
            let sizes = [wide(200.0), part(80.0)].map(|mut s| {
                s.points.iter_mut().for_each(|p| *p = to(*p));
                s
            });
            // A pixel of the picture is so many points of this page.
            let its = scale_of(&on_page, &sizes.iter().collect::<Vec<_>>(), 0.2 * by);
            let Scale::Sure(s) = its else {
                panic!("two agree");
            };
            s.measure(0, 25.0 * by)
        };
        let [first, large, small] = [1.0, 2.5, 0.6].map(measured);
        for other in [large, small] {
            assert!(
                (0..2).all(|k| near(first[k], other[k], 1e-9)),
                "{first:?} {other:?}"
            );
        }
    }

    #[test]
    fn the_scale_that_the_sheet_states_is_a_second_witness_when_the_line_is_as_long() {
        let sizes = [wide(200.0)];
        let sizes: Vec<&Given> = sizes.iter().collect();
        // 100 points for 200 mm: 2 mm for a point.
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.0), LIMIT),
            Scale::Sure(_)
        ));
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.02), LIMIT),
            Scale::Unknown(_)
        ));
        assert!(matches!(
            scale_with(&view(), &sizes, None, LIMIT),
            Scale::Unknown(_)
        ));
        // A stated scale never mends sizes that do not agree with each other.
        let sizes = [wide(200.0), part(81.0)];
        let sizes: Vec<&Given> = sizes.iter().collect();
        assert!(matches!(
            scale_with(&view(), &sizes, Some(2.0), LIMIT),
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

    /// A size with two limits, `less` under its number and nothing over it: 80 is the length of the line at 40 points.
    fn limited(value: f64, less: f64) -> Given {
        Given {
            limits: Some([less, 0.0]),
            ..part(value)
        }
    }

    #[test]
    fn a_size_with_two_limits_can_be_drawn_at_each_of_them_or_at_the_plain_size() {
        let sure = |limited: Given| {
            let found = scale(&[wide(200.0), high(100.0), limited]);
            matches!(found, Scale::Sure(s) if s.measure(0, 25.0)[0] == 50.0)
        };
        // Drawn at the upper limit, at the lower one, and 1 mm over the upper one.
        assert!(sure(limited(80.0, 1.0)) && sure(limited(81.0, 1.0)) && sure(limited(79.0, 1.0)));
        // Farther away than both limits allow.
        assert!(!sure(limited(83.0, 1.0)) && !sure(limited(77.0, 1.0)));
        // A plain size that does not fit is no better for it, and one plain size alone proves nothing.
        let wrong = |sizes: &[Given]| matches!(scale(sizes), Scale::Wrong(_));
        assert!(wrong(&[wide(200.0), high(104.0), limited(81.0, 1.0)]));
        assert!(wrong(&[wide(200.0), limited(81.0, 1.0)]));
    }

    #[test]
    fn a_view_without_a_size_goes_by_the_one_that_it_lines_up_with() {
        let Scale::Sure(from) = scale(&[wide(200.0), part(80.0)]) else {
            panic!("two agree");
        };
        let in_line = |k: usize| InLine {
            other: 0,
            k,
            points: 100.0,
        };
        let lent = |sizes: &[Given], k: usize| {
            borrowed(
                &view(),
                &sizes.iter().collect::<Vec<_>>(),
                &from,
                &in_line(k),
            )
        };
        let sure = lent(&[], 0).expect("nothing speaks against it");
        assert!(sure.runs(0) && sure.runs(1));
        assert_eq!(sure.measure(1, 50.0)[0], 100.0);
        // Its own one size fits, or does not. And no size says the scale of the other view up and down.
        assert!(lent(&[high(100.0)], 0).is_some());
        assert!(lent(&[high(104.0)], 0).is_none());
        assert!(lent(&[], 1).is_none());
    }

    #[test]
    fn a_view_is_stretched_when_its_two_ways_have_two_scales() {
        let stretched = |sizes: &[Given]| {
            let sizes: Vec<&Given> = sizes.iter().collect();
            can_be_stretched(&view(), &sizes, LIMIT)
        };
        // One size that does not fit its line stretches nothing.
        assert!(!stretched(&[wide(200.0), high(100.0), part(90.0)]));
        assert!(stretched(&[wide(200.0), high(104.0), part(80.0)]));
        // Nobody knows it.
        assert!(stretched(&[wide(200.0), part(90.0)]));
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
