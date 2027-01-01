//! What is as wide as the outlines and belongs to the sheet, not to the part (#62): its frame, what lies outside of it or
//! touches it, such as the title block, and lines that enclose nothing, such as centering marks. It is counted and told.
//! Provenance: original code; plane geometry.

use super::of_a_size::{drawn_for, goes_on};
use super::page::{Arc, Group, Line, MOST, P, TOUCH, bounds, circle, dist, near};
use super::{Given, measured};
use crate::file::Kind;

/// How far from the edge of the page the frame is, and how much of its side a line of it covers, as shares.
const EDGE: f64 = 0.15;
const LONG: f64 = 0.8;
/// The same for a frame with gaps or a corner cut out for its title block (#188). It is so close to the edge that no view is.
const CLOSE: f64 = 0.03;
const PIECES: f64 = 0.3;
/// How wide a box is that is taken for the frame wherever it begins and ends, as a share of the page.
const WIDE: f64 = 0.9;
/// Points: marks of a section line and the like are smaller. So can a view be.
pub const SMALL: f64 = 20.0;

/// The frame as [left, top, right, bottom], when lines run along all four edges of the page. `edge`, `long`: as EDGE and LONG.
fn at_the_edges(groups: &[Group], page: [f64; 4], [edge, long]: [f64; 2]) -> Option<[f64; 4]> {
    let mut out = [0.0; 4];
    for (side, at) in out.iter_mut().enumerate() {
        let k = side % 2;
        let (low, high) = (page[k], page[k + 2]);
        let whole = page[3 - k] - page[1 - k];
        let inward = |v: f64| if side < 2 { v - low } else { high - v };
        let mut lines: Vec<(f64, f64)> = groups
            .iter()
            .filter(|g| !g.dash)
            .flat_map(|g| &g.lines)
            .filter(|(a, b)| near(a[k], b[k], 0.05) && inward(a[k]) < edge * (high - low))
            .map(|(a, b)| (inward(a[k]), dist(*a, *b)))
            .collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Of a double frame the inner one.
        let mut runs = lines.chunk_by(|a, b| b.0 - a.0 < TOUCH);
        let is_side = |run: &&[(f64, f64)]| run.iter().map(|l| l.1).sum::<f64>() > long * whole;
        let in_from = runs.rfind(is_side)?.last()?.0;
        *at = if side < 2 {
            low + in_from
        } else {
            high - in_from
        };
    }
    Some(out)
}

/// A box that is as wide as the page and goes over half of its height or more: the frame of a sheet with room for something
/// else above or below it.
fn wide_box(groups: &[Group], page: [f64; 4]) -> Option<[f64; 4]> {
    let whole = [page[2] - page[0], page[3] - page[1]];
    let lines = || groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
    let level = |k: usize| lines().filter(move |(a, b)| near(a[k], b[k], 0.05));
    let across = level(1).map(|(a, b)| (a[1], a[0].min(b[0]), a[0].max(b[0])));
    let across: Vec<_> = across.filter(|l| l.2 - l.1 > WIDE * whole[0]).collect();
    let mut found: Vec<[f64; 4]> = Vec::new();
    for (a, b) in level(0) {
        let (x, y0, y1) = (a[0], a[1].min(b[1]), a[1].max(b[1]));
        let ends = |y: f64| {
            across
                .iter()
                .find(|l| near(l.0, y, TOUCH) && near(l.1, x, TOUCH))
        };
        if let (Some(up), Some(down)) = (ends(y0), ends(y1)) {
            let right = |(a, b): &Line| {
                let y = [a[1].min(b[1]), a[1].max(b[1])];
                near(a[0], up.2, TOUCH) && near(y[0], y0, TOUCH) && near(y[1], y1, TOUCH)
            };
            if y1 - y0 > whole[1] / 2.0 && near(up.2, down.2, TOUCH) && level(0).any(right) {
                found.push([x, y0, up.2, y1]);
            }
        }
    }
    found.into_iter().max_by(|a, b| a[0].total_cmp(&b[0]))
}

/// The frame of the sheet, and whether it is a wide box, with room for something else beside it. Every mark of a size is inside
/// of it: a part that fills its sheet has its sizes outside. Of a round it is enough that its middle is, or all of its marks: a diameter
/// that is measured from the side has three marks on a circle that nobody drew, and a flat bow has its middle anywhere.
pub fn frame(groups: &[Group], sizes: &[Given], page: [f64; 4]) -> Option<([f64; 4], bool)> {
    let round = |s: &Given| matches!(s.kind, Kind::Diameter | Kind::Radius);
    let middle = |s: &Given| circle(&s.points).filter(|_| round(s)).map(|c| c.0);
    let holds = |f: &[f64; 4]| {
        let has = |p: &P| (0..2).all(|k| f[k] + 1.0 < p[k] && p[k] < f[k + 2] - 1.0);
        let is_in = |s: &Given| middle(s).as_ref().is_some_and(has) || s.points.iter().all(has);
        sizes.iter().all(is_in)
    };
    let marked = sizes.iter().any(|s| !s.points.is_empty());
    let wide = || wide_box(groups, page).filter(|_| marked);
    let pieces = || at_the_edges(groups, page, [CLOSE, PIECES]).filter(|_| marked);
    at_the_edges(groups, page, [EDGE, LONG])
        .filter(holds)
        .map(|f| (f, false))
        .or_else(|| wide().filter(holds).map(|f| (f, true)))
        .or_else(|| pieces().filter(holds).map(|f| (f, false)))
}

/// What is not built, and the frame, which nobody has to look for in it.
pub fn with_frame(not: String, framed: bool) -> String {
    let frame = "Taken for the sheet and not for the part: its frame, with what stands on it, such as a title block. If a view hangs on it, this is not the whole part.";
    match (framed, not.is_empty()) {
        (false, _) => not,
        (true, true) => frame.into(),
        (true, false) => format!("{not} {frame}"),
    }
}

/// How far a place is from a line with two ends.
pub fn from_line(p: P, (a, b): Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn meet(one: Line, other: Line) -> bool {
    let side = |p: P, (a, b): Line| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let apart = |l: Line, m: Line| side(l.0, m) * side(l.1, m) < 0.0;
    let close = |l: Line, m: Line| from_line(l.0, m) < TOUCH || from_line(l.1, m) < TOUCH;
    close(one, other) || close(other, one) || apart(one, other) && apart(other, one)
}

/// The outlines without what belongs to the frame of the sheet, and what that is.
pub fn without_frame(
    outline: &Group,
    groups: &[Group],
    sizes: &[Given],
    page: [f64; 4],
) -> (Group, Group) {
    match frame(groups, sizes, page) {
        Some((frame, _)) => apart(outline, frame),
        None => (outline.clone(), Group::default()),
    }
}

/// The same for full lines in other widths that close nothing. `aside`: the sizes that the builder does not go by. The lines of
/// a size carry nothing: what touches them does not hang on the frame. What stands beside a wide box can be anything, and more
/// lines than can be compared in time stay as they are, so that the person is told of them.
pub fn hangs_on_frame(
    loose: &Group,
    groups: &[Group],
    [sizes, aside]: [&[Given]; 2],
    page: [f64; 4],
) -> (Group, Group) {
    let many = loose.lines.len() > MOST || loose.arcs.len() > MOST / 4;
    let found = frame(groups, sizes, page).filter(|_| !many);
    let Some((frame, false)) = found else {
        return (loose.clone(), Group::default());
    };
    let all = || sizes.iter().chain(aside);
    let lines = loose.lines.iter().copied();
    let arcs = loose.arcs.iter().copied();
    let (mut lines, free): (Vec<Line>, Vec<Line>) =
        lines.partition(|l| all().any(|s| drawn_for(s, *l)));
    let (mut arcs, round): (Vec<Arc>, Vec<Arc>) = arcs.partition(|c| all().any(|s| goes_on(s, c)));
    let free = Group {
        lines: free,
        arcs: round,
        threads: Vec::new(),
        ..*loose
    };
    let (mut stays, gone) = apart(&free, frame);
    stays.lines.append(&mut lines);
    stays.arcs.append(&mut arcs);
    (stays, gone)
}

/// What does not hang on this frame, and what does.
fn apart(outline: &Group, frame: [f64; 4]) -> (Group, Group) {
    let part = |mine: &dyn Fn(usize) -> bool| {
        let n = outline.lines.len();
        let lines = (0..n).filter(|i| mine(*i)).map(|i| outline.lines[i]);
        let arcs = (0..outline.arcs.len()).filter(|i| mine(n + i));
        Group {
            lines: lines.collect(),
            arcs: arcs.map(|i| outline.arcs[i]).collect(),
            threads: Vec::new(),
            ..*outline
        }
    };
    let straight = outline.lines.iter().map(|l| vec![*l]);
    let all: Vec<Vec<Line>> = straight
        .chain(outline.arcs.iter().map(Arc::pieces))
        .collect();
    let boxes: Vec<[f64; 4]> = all
        .iter()
        .map(|lines| bounds(&lines.iter().flat_map(|l| [l.0, l.1]).collect::<Vec<P>>()))
        .collect();
    let outside = |b: &[f64; 4]| {
        (0..2).any(|k| b[k] < frame[k] + TOUCH) || (2..4).any(|k| b[k] > frame[k] - TOUCH)
    };
    let mut gone: Vec<bool> = boxes.iter().map(outside).collect();
    let mut next: Vec<usize> = (0..all.len()).filter(|i| gone[*i]).collect();
    while let Some(i) = next.pop() {
        let (a, mine) = (boxes[i], &all[i]);
        for k in 0..all.len() {
            let b = boxes[k];
            if gone[k] || (0..2).any(|j| a[j] - TOUCH > b[j + 2] || b[j] - TOUCH > a[j + 2]) {
                continue;
            }
            if mine.iter().any(|l| all[k].iter().any(|m| meet(*l, *m))) {
                gone[k] = true;
                next.push(k);
            }
        }
    }
    (part(&|i| !gone[i]), part(&|i| gone[i]))
}

/// Whether all lines go in one direction, so that they enclose nothing.
pub fn encloses_nothing(lines: &[Line], arcs: &[Arc]) -> bool {
    let way = |(a, b): &Line| {
        let long = dist(*a, *b).max(1e-9);
        [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
    };
    let mut ways = lines.iter().filter(|(a, b)| dist(*a, *b) > 0.05).map(way);
    let Some(first) = ways.next() else {
        return arcs.is_empty();
    };
    arcs.is_empty() && ways.all(|w| (first[0] * w[1] - first[1] * w[0]).abs() < 0.01)
}

/// Where on the sheet something stands, and how large it is.
pub fn place(b: [f64; 4], page: [f64; 4]) -> String {
    let third = |k: usize| {
        let share = ((b[k] + b[k + 2]) / 2.0 - page[k]) / (page[k + 2] - page[k]);
        (share * 3.0).clamp(0.0, 2.0) as usize
    };
    let (x, y) = (third(0), third(1));
    let at = match (["left", "", "right"][x], ["upper", "", "lower"][y]) {
        ("", "") => "in the middle".into(),
        ("", up) => format!("in the {up} middle"),
        (side, "") => format!("at the {side}"),
        (side, up) => format!("in the {up} {side}"),
    };
    let [wide, high] = [b[2] - b[0], b[3] - b[1]].map(measured);
    format!("{at}, {wide} wide and {high} high")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: [f64; 4] = [0.0, 0.0, 800.0, 600.0];

    fn sheet(lines: &[[f64; 4]]) -> Group {
        let line = |l: &[f64; 4]| ([l[0], l[1]], [l[2], l[3]]);
        Group {
            width: 1.4,
            lines: lines.iter().map(line).collect(),
            ..Group::default()
        }
    }

    const FRAME: [[f64; 4]; 5] = [
        // The upper side in two pieces, as a mark in its middle leaves it.
        [20.0, 20.0, 400.0, 20.0],
        [400.0, 20.0, 780.0, 20.0],
        [780.0, 20.0, 780.0, 580.0],
        [780.0, 580.0, 20.0, 580.0],
        [20.0, 580.0, 20.0, 20.0],
    ];

    #[test]
    fn a_frame_takes_with_it_what_touches_it_and_nothing_else() {
        let more = [
            [400.0, 5.0, 400.0, 40.0],    // a centering mark across it
            [600.0, 580.0, 600.0, 500.0], // the title block, which stands on it
            [600.0, 500.0, 780.0, 500.0], // and goes on from there
            [690.0, 500.0, 690.0, 580.0], // a cell of it
            [100.0, 5.0, 110.0, 5.0],     // outside of it
            [100.0, 100.0, 300.0, 100.0], // the part
            [610.0, 100.0, 610.0, 499.0], // near the title block, but not at it
        ];
        let all = sheet(&[&FRAME[..], &more[..]].concat());
        let (left, gone) = without_frame(&all, std::slice::from_ref(&all), &[], PAGE);
        assert_eq!(gone.lines.len(), 10);
        assert_eq!(left.lines.len(), 2);
    }

    /// The marks of a flat bow are on the bow, and its middle can be off the page. Of a diameter that is measured from the side it is the
    /// other way round. When neither its middle nor all of its marks are inside, it is no frame.
    #[test]
    fn a_round_is_inside_by_its_middle_or_by_its_marks() {
        let all = sheet(&FRAME);
        let found = |points: &[P]| {
            let size = Given {
                points: points.to_vec(),
                ..Given::new(0, Kind::Radius)
            };
            frame(std::slice::from_ref(&all), &[size], PAGE).is_some()
        };
        assert!(found(&[[300.0, 301.25], [400.0, 300.0], [500.0, 301.25]]));
        assert!(found(&[[100.0, 300.0], [50.0, 350.0], [0.0, 300.0]]));
        assert!(!found(&[[10.0, 301.25], [110.0, 300.0], [210.0, 301.25]]));
    }

    #[test]
    fn a_page_without_a_whole_frame_loses_nothing() {
        let all = sheet(&FRAME[1..]);
        let (left, gone) = without_frame(&all, std::slice::from_ref(&all), &[], PAGE);
        assert_eq!((left.lines.len(), gone.lines.len()), (4, 0));
    }

    #[test]
    fn lines_in_one_direction_enclose_nothing() {
        let one = ([400.0, 14.0], [400.0, 41.0]);
        let beside = ([402.0, 41.0], [402.0, 10.0]);
        let across = ([400.0, 41.0], [402.0, 41.0]);
        assert!(encloses_nothing(&[one], &[]));
        assert!(encloses_nothing(&[one, beside], &[]));
        assert!(!encloses_nothing(&[one, beside, across], &[]));
    }
}
