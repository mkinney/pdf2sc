//! Which other view can lend its scale to a view that says none itself, or none this way (#469): one that shows the same axis of the part,
//! is drawn as long along it, and stands in line with it where the two lie side by side on the paper.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::page::{View, near};
use super::sides::runs;
use super::sure_scale::{Scale, Sure};

/// How a view lines up with another one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InLine {
    /// The number of the other view.
    pub other: usize,
    /// Which way the axis that both show runs in the other view: along the paper's x or y.
    pub k: usize,
    /// How long both are along it, in points.
    pub points: f64,
}

/// All views that line up with the one of this number. `limit`: how far a line can be from its place (true_scale.rs).
pub fn in_line(views: &[View], view: usize, limit: f64) -> Vec<InLine> {
    let ends = |v: &View, k: usize| [[v.x0, v.x1], [v.y0, v.y1]][k];
    let v = &views[view];
    let others = views.iter().enumerate().filter(|(i, _)| *i != view);
    let ways = others.flat_map(|(i, w)| [0, 1].map(|own| (i, w, own)));
    let one = |(other, w, own): (usize, &View, usize)| {
        let axis = runs(v.role)[own].0;
        let k = (0..2).find(|k| runs(w.role)[*k].0 == axis)?;
        let (here, there) = (ends(v, own), ends(w, k));
        let points = there[1] - there[0];
        let as_long = near(here[1] - here[0], points, 2.0 * limit);
        // The view from above and the one from the side both show how deep the part is, and do not lie side by side.
        let beside = own != k || (0..2).all(|e| near(here[e], there[e], 2.0 * limit));
        (as_long && beside).then_some(InLine { other, k, points })
    };
    ways.filter_map(one).collect()
}

/// The scale of the first view in line that has one, as `borrow` allows it, and the sentence about it for the person. When another one
/// in line has another scale, nobody knows which of them counts.
pub fn lent(
    views: &[View],
    view: usize,
    limit: f64,
    scale: impl Fn(usize) -> Scale,
    borrow: impl Fn(&Sure, &InLine) -> Option<Sure>,
) -> Option<(Scale, String)> {
    let all = in_line(views, view, limit);
    let mut all = all.iter().filter_map(|l| {
        let Scale::Sure(from) = scale(l.other) else {
            return None;
        };
        Some((borrow(&from, l)?, views[l.other].called()))
    });
    let (sure, name) = all.next()?;
    if let Some((_, other)) = all.find(|(s, _)| !s.agrees(&sure)) {
        let why = format!("{name} and {other} line up with it and have different scales");
        return Some((Scale::Unknown(why), String::new()));
    }
    let told = format!(
        " No size of its own view says the scale this way: that of {name} was taken, which lines up with it."
    );
    Some((Scale::Sure(sure), told))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::Given;
    use crate::build::one_scale::Half;
    use crate::build::page::{Role, near};
    use crate::build::sure_scale::{borrowed, scale_of};
    use crate::build::true_scale::LIMIT;
    use crate::file::Kind;

    fn view(role: Role, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> View {
        let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        let lines = (0..4).map(|i| (corners[i], corners[(i + 1) % 4]));
        let mut view = View::new(lines.collect(), &[]);
        view.role = role;
        view
    }

    #[test]
    fn a_view_lines_up_with_one_that_is_as_long_and_stands_beside_it() {
        let front = || view(Role::Front, [0.0, 0.0], [100.0, 50.0]);
        let found = |other: View| in_line(&[front(), other], 1, LIMIT);
        let right = found(view(Role::Right, [150.0, 0.0], [180.0, 50.0]));
        let (other, k, points) = (0, 1, 50.0);
        assert_eq!(right, [InLine { other, k, points }]);
        // Not in line, and in a larger scale.
        assert!(found(view(Role::Right, [150.0, 9.0], [180.0, 59.0])).is_empty());
        assert!(found(view(Role::Right, [150.0, -25.0], [210.0, 75.0])).is_empty());
    }

    /// 100 points wide and 50 high or deep; so many mm of the part for a point of the page.
    fn says(view: &View, by: f64) -> Scale {
        let size = |n: usize, long: f64, ends: [[f64; 2]; 2]| Given {
            value: long * by,
            points: ends.to_vec(),
            ..Given::new(n, Kind::Length)
        };
        let [x, y] = [view.x0, view.y0];
        let wide = size(0, 100.0, [[x, y], [x + 100.0, y]]);
        let high = size(1, 50.0, [[x, y], [x, y + 50.0]]);
        scale_of(view, &[&wide, &high], LIMIT)
    }

    /// 1.008 mm for a point: 101, 71, 40, 60 and 50 fit one scale only when each can be off by half a mm.
    #[test]
    fn what_is_measured_by_rounded_whole_numbers_can_be_off_by_their_rounding() {
        let lines = [0.0, 40.0, 70.0, 100.0].map(|x| ([x, 0.0], [x, 50.0]));
        let ends = [0.0, 50.0].map(|y| ([0.0, y], [100.0, y]));
        let v = View::new([&lines[..], &ends[..]].concat(), &[]);
        let size = |mm: f64, a, b| Given {
            value: mm,
            points: vec![a, b],
            half: Half {
                sure: 0.0,
                most: 0.5,
            },
            ..Given::new(mm as usize, Kind::Length)
        };
        let across = |mm, from, to| size(mm, [from, -5.0], [to, -5.0]);
        let sizes = [
            across(101.0, 0.0, 100.0),
            across(71.0, 0.0, 70.0),
            across(40.0, 0.0, 40.0),
            across(60.0, 40.0, 100.0),
            size(50.0, [-9.0, 0.0], [-9.0, 50.0]),
        ];
        let Scale::Sure(s) = scale_of(&v, &sizes.iter().collect::<Vec<_>>(), 0.2) else {
            panic!("one scale fits all");
        };
        // 0.3 mm from the lines, and a quarter of a mm because 101 can be 100.5.
        let [mm, off] = s.measure(0, 50.0);
        assert!(near(mm, 50.4, off) && off > 0.5, "{mm} {off}");
    }

    #[test]
    fn two_views_in_line_with_different_scales_are_a_question() {
        let views = [
            view(Role::Right, [150.0, 0.0], [200.0, 50.0]),
            view(Role::Front, [0.0, 0.0], [100.0, 50.0]),
            view(Role::Above, [0.0, -60.0], [100.0, -10.0]),
        ];
        assert_eq!(in_line(&views, 0, LIMIT).len(), 2);
        let found = |above: f64| {
            let scale = |w: usize| says(&views[w], if w == 1 { 2.0 } else { above });
            lent(&views, 0, LIMIT, scale, |from, l| {
                borrowed(&views[0], &[], from, l)
            })
            .expect("a scale")
        };
        let (scale, told) = found(2.0);
        assert!(matches!(scale, Scale::Sure(_)) && told.contains("that of the front view"));
        let (scale, told) = found(3.0);
        let Scale::Unknown(why) = scale else {
            panic!("{scale:?}, {told}");
        };
        assert!(why.contains("front view") && why.contains("above"), "{why}");
    }

    #[test]
    fn the_depth_lines_up_between_the_side_and_the_view_from_above() {
        let right = view(Role::Right, [150.0, 0.0], [180.0, 50.0]);
        let above = |deep: f64| view(Role::Above, [0.0, -60.0], [100.0, deep - 60.0]);
        let (other, k, points) = (1, 1, 30.0);
        let found = in_line(&[right.clone(), above(30.0)], 0, LIMIT);
        assert_eq!(found, [InLine { other, k, points }]);
        assert!(in_line(&[right, above(36.0)], 0, LIMIT).is_empty());
    }
}
