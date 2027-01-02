//! Which kind of line the program of today takes each asked line for (#658). It has no answer of that form: this puts together what its
//! rules say about one line, each by its own public interface. A dashed line is a hidden one for all who use it, and a chain is a centre
//! line. A whole line is one of a size, one of a hatching, or an edge by its width; and what is thin and none of these is just `thin`:
//! the program knows no more about it, and says nothing.
//! Provenance: original code on the public interfaces of reader/ and plugin/.

use crate::case::Case;
use crate::look::Said;
use pdf2sc_plugin::build::by_kind::groups;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::hatched::has_hatching;
use pdf2sc_plugin::build::page::{Group, circle};
use pdf2sc_plugin::file::File;
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::{Point, distance};
use pdf2sc_reader::sizes::{Kind, places_of, statements_of, texts_of};
use pdf2sc_sheet::Shows;
use std::collections::HashSet;

/// Points: the line is at the asked place. And so near to a place of a size its lines end.
const AT: f64 = 1.0;
const ENDS: f64 = 3.0;
/// Two lines run the same way when the sine between them is less.
const SAME_WAY: f64 = 0.02;

type Line = [Point; 2];

fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn way([a, b]: Line) -> Point {
    let long = distance(a, b).max(1e-9);
    minus(b, a).map(|v| v / long)
}

/// How far along a line a place is, and how far beside it.
fn place(p: Point, line: Line) -> [f64; 2] {
    let ([u, v], [x, y]) = (way(line), minus(p, line[0]));
    [x * u + y * v, (x * v - y * u).abs()]
}

fn off(p: Point, line: Line) -> f64 {
    let [along, beside] = place(p, line);
    let over = (-along).max(along - distance(line[0], line[1])).max(0.0);
    beside.hypot(over)
}

/// The lines of a size, by the places that the reader found for it.
fn of_a_size(page: &Page, line: Line) -> Option<&'static str> {
    let long = distance(line[0], line[1]);
    let said = statements_of(texts_of(page, &HashSet::new()), None);
    for span in places_of(said).spans() {
        if !matches!(span.shows, Shows::Length) {
            continue;
        }
        let [[a, from], [b, to]] = [span.from, span.to].map(|p| place(p, line));
        // It may be open at its number: then each half has one of the two ends.
        let is_end = |at: f64| at.abs() < ENDS || (at - long).abs() < ENDS;
        let runs = (a - b).abs() > distance(span.from, span.to) - AT;
        if runs && (is_end(a) || is_end(b)) {
            return Some("dimension");
        }
        if (a - b).abs() < AT && (from < AT) != (to < AT) {
            return Some("extension");
        }
    }
    let sizes = page.sizes_in(None).ok()?;
    let rounds = sizes.sizes.iter();
    let rounds = rounds.filter(|s| matches!(s.kind, Kind::Diameter | Kind::Radius));
    let leads = |(c, r): (Point, f64)| {
        let ends = line.map(|p| distance(p, c) - r);
        ends.iter().any(|d| d.abs() < ENDS) && ends.iter().any(|d| *d > ENDS)
    };
    let mut rounds = rounds.filter_map(|s| circle(&s.points));
    rounds.any(leads).then_some("leader")
}

/// Whether the program calls a sheet hatched that has only the lines that run as this one does.
fn is_hatching(file: &File, line: Line) -> bool {
    let mut file = file.clone();
    let [u, v] = way(line);
    for kind in file.drawing.lines.iter_mut().flatten() {
        kind.lines.retain(|l| {
            let [x, y] = way([[l[0], l[1]], [l[2], l[3]]]);
            (u * y - v * x).abs() < SAME_WAY
        });
        kind.arcs.clear();
    }
    has_hatching(&file)
}

/// The line or the round at this place, after all who put strokes together.
fn nearest(groups: &[Group], at: Point) -> Option<(&Group, Option<Line>)> {
    let mut best: Option<(f64, &Group, Option<Line>)> = None;
    for group in groups {
        let lines = group.lines.iter().map(|l| [l.0, l.1]);
        let lines = lines.map(|l| (off(at, l), Some(l)));
        let arcs = group.arcs.iter().filter(|a| a.carries(at));
        let arcs = arcs.map(|a| ((distance(a.centre, at) - a.radius).abs(), None));
        for (by, line) in lines.chain(arcs) {
            if by < best.map_or(AT, |b| b.0) {
                best = Some((by, group, line));
            }
        }
    }
    best.map(|(_, group, line)| (group, line))
}

pub fn kinds(case: &Case) -> Said {
    let file = case.file()?;
    let turn = Turn::new(0.0).map_err(|_| "no turn")?;
    let groups = groups(&file.drawing, &turn);
    let whole = groups.iter().filter(|g| !g.dash);
    let widest = whole.map(|g| g.width).fold(0.0, f64::max);
    let known = case.page.of_sizes();
    let mut out = Vec::new();
    for &at in &case.which {
        // None: an edge. Else whether it is sure that it belongs to a size.
        let of_sizes = known.lines.iter().find(|(i, _)| {
            let line = case.page.lines.get(*i);
            line.is_some_and(|(line, _)| off(at, *line) < AT)
        });
        let of_sizes = of_sizes.map(|(_, is_sure)| *is_sure);
        let word = match nearest(&groups, at) {
            None => "nothing",
            Some((group, _)) if group.chain => "centre",
            Some((group, _)) if group.dash => "hidden",
            // A size ends at edges too: in the widest pen only those lines are asked which the reader gives to a size.
            Some((group, line)) => match line
                .filter(|_| group.width < widest || of_sizes.is_some())
                .and_then(|l| of_a_size(&case.page, l))
            {
                Some(size) => size,
                None if of_sizes == Some(true) => "size",
                None if line.is_some_and(|l| is_hatching(&file, l)) => "section",
                None if group.width < widest => "thin",
                None => "visible",
            },
        };
        out.push(format!("kind {} {} {word}", at[0], at[1]));
        if of_sizes == Some(false) {
            out.push(format!("marked the line at {} {}", at[0], at[1]));
        }
    }
    Ok(out)
}
