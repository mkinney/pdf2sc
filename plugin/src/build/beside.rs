//! Lines beside the views, in other kinds than the edges, that close nothing and belong to no size (#78). They can be the
//! outline of a view with a gap in it, so they are counted, and the panel says where most of them are.
//! Provenance: original code; plane geometry.

use super::beyond::inside;
use super::frame::place;
use super::heaps::heaps;
use super::look_thread::Threaded;
use super::over::{across_round, drawn_for, goes_on, leads_to_thread};
use super::page::{Arc, Group, Line, P, View, dist};
use super::{Given, page};

/// Points: two ends that meet.
const MEET: f64 = 1.0;
/// With more lines than this only their number is said: to compare each with each would take too long.
const MANY: usize = 600;

/// The lines that are explained by nothing. `sizes`: also those for reference.
fn unexplained(
    loose: &Group,
    sizes: &[Given],
    views: &[View],
    threads: &[Threaded],
    larger: f64,
) -> Group {
    // How long an extension line goes on is known on the paper, and not on a sheet that is looked at larger.
    let paper = |p: P| p.map(|n| n / larger);
    let on_paper: Vec<Given> = (sizes.iter())
        .map(|s| Given {
            points: s.points.iter().map(|p| paper(*p)).collect(),
            ..s.clone()
        })
        .collect();
    let through = |l: Line| views.iter().any(|v| inside(l, v) > 0.0);
    let of_a_size = |l: Line| (on_paper.iter()).any(|s| drawn_for(s, l) || across_round(s, l));
    let known = |l: &Line| {
        through(*l)
            || of_a_size((paper(l.0), paper(l.1)))
            || threads.iter().any(|t| leads_to_thread(t, *l))
    };
    let (known, mut lines): (Vec<Line>, Vec<Line>) =
        loose.lines.iter().copied().partition(|l| known(l));
    if lines.len() + known.len() <= MANY {
        // The short level line at the end of a leader or of a dimension line, under or beside its number.
        let ends = |p: P, all: &[Line]| {
            let at = |l: &&Line| dist(p, l.0).min(dist(p, l.1)) < MEET;
            all.iter().filter(at).count()
        };
        let goes_on = |&(a, b): &Line| {
            let [(old, new), (other, more)] = [a, b].map(|p| (ends(p, &known), ends(p, &lines)));
            (old > 0 && other + more == 1) || (other > 0 && old + new == 1)
        };
        let keeps: Vec<bool> = lines.iter().map(|l| !goes_on(l)).collect();
        let mut keeps = keeps.into_iter();
        lines.retain(|_| keeps.next() == Some(true));
    }
    let in_view = |c: &Arc| {
        let has = |v: &View| v.holds(&c.centre) || c.extremes().iter().any(|p| v.holds(p));
        views.iter().any(has)
    };
    let free = |c: &&Arc| !in_view(c) && !sizes.iter().any(|s| goes_on(s, c));
    Group {
        lines,
        arcs: loose.arcs.iter().filter(free).copied().collect(),
        ..Group::default()
    }
}

/// In words, or None when there are none.
pub fn beside_the_views(
    loose: &Group,
    sizes: &[Given],
    views: &[View],
    threads: &[Threaded],
    (sheet, larger): (page::Bounds, f64),
) -> Option<String> {
    let left = unexplained(loose, sizes, views, threads, larger);
    let many = left.lines.len() + left.arcs.len();
    let lines = match many {
        0 => return None,
        1 => "1 line".to_string(),
        n => format!("{n} lines"),
    };
    let what = "in other kinds of lines beside the views that close nothing and belong to no size";
    let largest = (many <= MANY).then(|| {
        let boxes = heaps(&left).into_iter().map(|h| h.bounds);
        let size = |b: &page::Bounds| (b[2] - b[0]).max(b[3] - b[1]);
        boxes.max_by(|a, b| size(a).total_cmp(&size(b)))
    });
    let at = largest.flatten().map_or(String::new(), |b| {
        format!("the largest group is {}; ", place(b, sheet))
    });
    Some(format!(
        "{lines} {what} ({at}if they are edges of a view, this is not the whole part)"
    ))
}
