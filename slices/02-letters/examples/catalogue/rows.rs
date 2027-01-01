//! From the marks of a page to its rows: which way each mark is read, what stands beside what, and which marks are one sign.
//! A mark in units of a font says itself which way it stands; the others take the way in which they have neighbours.
//! Provenance: original code. That a text is read level or from the right of the sheet is ISO 129-1, as in rule 10 of
//! `docs/standards/RULES.md`.

use crate::take::{Mark, corners};
use hayro::hayro_interpret::kurbo::{Affine, BezPath, Rect, Shape};
use std::collections::HashSet;

/// How high a capital is, in heights of an em: between 0.69 and 0.73 in the usual fonts of drawings.
const CAPITAL: f64 = 0.72;
/// A gap wider than this many capitals ends a row.
const APART: f64 = 1.3;
/// Two bands belong to one row when they share this part of the higher one.
const SHARED: f64 = 0.62;
/// What is in no font and smaller than this part of a capital is dust or a dot of a chain line.
const DUST: f64 = 0.07;
/// What is in no font and wider than this many heights of its row is a line of the drawing: the sign of a counterbore has 1.9.
const WIDE: f64 = 2.3;
/// A gap wider than this part of a capital is a blank.
pub const BLANK: f64 = 0.42;
/// As wide as a digit, in parts of a capital. A tall sign that is narrower, as 1 is, often stands in a place as wide as that of the
/// other digits: what it lacks can be that room (`15`) or a gap (`1 5`), and nobody can tell from the two boxes.
const DIGIT: f64 = 0.6;

/// What stands between a sign and the one before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gap {
    No,
    /// As wide as a blank, but not more than the room that a narrow sign can have.
    Unclear,
    Blank,
}

/// One sign in its row. `path` lies level, in points: x along the row, y down, from the left end of the foot line of the row.
pub struct Sign {
    pub path: BezPath,
    pub area: Rect,
    /// The mark in units of its font, when the sign is one.
    pub em: Option<Mark>,
    pub filled: bool,
    pub pen: f64,
    /// What stands before it.
    pub gap: Gap,
}

pub struct Row {
    pub signs: Vec<Sign>,
    /// Degrees against the clock.
    pub turned: f64,
    pub cap: f64,
    /// The box on the page.
    pub page: Rect,
    /// A sign in no font that stands at a text but not in its row, as the sign of a surface finish does. It can also be a piece
    /// of the drawing: whether it is a sign, only its being on many sheets can tell.
    pub alone: bool,
}

struct Placed {
    which: usize,
    turned: f64,
    path: BezPath,
    area: Rect,
    /// The foot and the top of its capitals; for a mark that is in no font, of its own box.
    foot: f64,
    top: f64,
    em: bool,
}

/// Turns the page so that a row which is turned by so many degrees lies level.
fn level(turned: f64) -> Affine {
    Affine::rotate(turned.to_radians())
}

fn own_turn(mark: &Mark) -> Option<f64> {
    let [a, b, ..] = mark.to_page.as_coeffs();
    let degrees = (-b).atan2(a).to_degrees();
    mark.em.then_some((degrees * 2.0).round() / 2.0 + 0.0)
}

fn placed(which: usize, mark: &Mark, turned: f64) -> Placed {
    let path = level(turned) * mark.on_page();
    let area = path.bounding_box();
    let (mut foot, mut top) = (area.y1, area.y0);
    if mark.em {
        let [_, _, c, d, x, y] = mark.to_page.as_coeffs();
        foot = (level(turned) * hayro::hayro_interpret::kurbo::Point::new(x, y)).y;
        top = foot - CAPITAL * c.hypot(d);
    }
    Placed {
        which,
        turned,
        path,
        area,
        foot,
        top,
        em: mark.em,
    }
}

fn linked(a: &Placed, b: &Placed) -> bool {
    if (a.turned - b.turned).abs() > 0.6 {
        return false;
    }
    let (high_a, high_b) = (a.foot - a.top, b.foot - b.top);
    let (large, small) = if high_a >= high_b { (a, b) } else { (b, a) };
    let high = large.foot - large.top;
    let odd = |p: &Placed| {
        let long = p.area.width().max(p.area.height());
        !p.em && (long < DUST * high || p.area.width() > WIDE * high)
    };
    if odd(a) || odd(b) {
        return false;
    }
    let gap = a.area.x0.max(b.area.x0) - a.area.x1.min(b.area.x1);
    if gap > APART * high || gap < -0.6 * high {
        return false;
    }
    let shared = large.foot.min(small.foot) - large.top.max(small.top);
    if a.em && b.em {
        return shared > SHARED * high;
    }
    let low = small.foot - small.top;
    // A point, a dash or a tick that is in no font: it has to stand within the band and near.
    if !small.em && low < 0.5 * high {
        let middle = (small.foot + small.top) / 2.0;
        let within = middle < large.foot + 0.25 * high && middle > large.top - 0.1 * high;
        return within && gap < 0.6 * high;
    }
    shared > SHARED * high
}

fn groups(all: &[Placed]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..all.len()).collect();
    for i in 0..all.len() {
        for j in 0..i {
            if group[i] != group[j] && linked(&all[i], &all[j]) {
                let (from, to) = (group[i], group[j]);
                for g in group.iter_mut().filter(|g| **g == from) {
                    *g = to;
                }
            }
        }
    }
    let of = |g: usize| (0..all.len()).filter(|i| group[*i] == g).collect();
    let found = (0..all.len()).map(of);
    found.filter(|g: &Vec<usize>| !g.is_empty()).collect()
}

/// Marks that are in no font and lie above each other or cross are one sign (`=`, `±`, `i`, the sign of a depth).
fn signs(all: &[Placed], row: &[usize], high: f64) -> Vec<Vec<usize>> {
    let mut order = row.to_vec();
    order.sort_by(|a, b| all[*a].area.x0.total_cmp(&all[*b].area.x0));
    let mut out: Vec<(Rect, Vec<usize>)> = Vec::new();
    for i in order {
        let area = all[i].area;
        if let Some((with, own)) = out.last_mut()
            && !all[i].em
            && own.iter().all(|k| !all[*k].em)
        {
            let shared = with.x1.min(area.x1) - with.x0.max(area.x0);
            let least = with.width().min(area.width());
            if shared > 0.6 * least - 0.01 * high && shared >= 0.0 {
                *with = with.union(area);
                own.push(i);
                continue;
            }
        }
        out.push((area, vec![i]));
    }
    out.into_iter().map(|(_, s)| s).collect()
}

/// A mark that is in no font and that drawings are full of: one straight stroke that stands upright, the box of a thick line,
/// a dart with a hollow back. A letter that is a bare upright stroke, in no font, is lost with them.
fn is_line(mark: &Mark, turned: f64) -> bool {
    let all = corners(&(level(turned) * mark.on_page()), 0.05);
    let points: Vec<_> = all.iter().flatten().collect();
    if mark.filled {
        return points.len() <= 5;
    }
    points.len() == 2 && (points[0].x - points[1].x).abs() < 0.1 * points[0].distance(*points[1])
}

/// A ring or a single straight stroke: holes and hatching stand in rows too.
fn is_plain(path: &BezPath) -> bool {
    let all = corners(path, 0.02);
    let area = path.bounding_box();
    let round = || {
        let (middle, half) = (area.center(), area.width() / 2.0);
        let off =
            |p: &hayro::hayro_interpret::kurbo::Point| (p.distance(middle) / half - 1.0).abs();
        all.iter()
            .any(|l| l.len() > 8 && l.iter().all(|p| off(p) < 0.05))
    };
    all.iter().all(|l| l.len() == 2) && all.len() < 3 || round()
}

/// Is a row without any letter of a font writing? Two signs or more of one height that are neither lines nor rings.
fn is_writing(all: &[Placed], row: &[usize]) -> bool {
    let signs: Vec<&Placed> = row
        .iter()
        .map(|i| &all[*i])
        .filter(|p| !is_plain(&p.path))
        .collect();
    let high = signs.iter().map(|p| p.area.height()).fold(0.0, f64::max);
    let like = signs
        .iter()
        .filter(|p| p.area.height() > 0.93 * high && p.area.width() < 1.3 * high);
    (1.5..16.0).contains(&high) && like.count() > 1
}

/// Is there a blank between two signs that follow each other?
fn gap(left: Rect, right: Rect, cap: f64) -> Gap {
    let lacks = |r: Rect| {
        let tall = r.height() > 0.8 * cap;
        if tall {
            (DIGIT * cap - r.width()).max(0.0)
        } else {
            0.0
        }
    };
    let more = right.x0 - left.x1 - BLANK * cap;
    if more <= 0.0 {
        Gap::No
    } else if more <= lacks(left).max(lacks(right)) {
        Gap::Unclear
    } else {
        Gap::Blank
    }
}

pub fn rows(marks: &[Mark]) -> Vec<Row> {
    let mut all: Vec<Placed> = Vec::new();
    for (i, mark) in marks.iter().enumerate() {
        if let Some(turned) = own_turn(mark) {
            all.push(placed(i, mark, turned));
        }
    }
    let fonts = all.len();
    let mut ways: Vec<f64> = vec![0.0, 90.0];
    for p in &all {
        if !ways.iter().any(|w| (w - p.turned).abs() < 0.6) {
            ways.push(p.turned);
        }
    }
    let others: Vec<(usize, &Mark)> = marks.iter().enumerate().filter(|(_, m)| !m.em).collect();
    // For each way: how many letters of a font, and how many others, stand beside the mark?
    let mut best: Vec<(usize, usize, f64)> = vec![(0, 0, 0.0); others.len()];
    for way in ways {
        let turned: Vec<Placed> = others.iter().map(|(i, m)| placed(*i, m, way)).collect();
        for (k, p) in turned.iter().enumerate() {
            if is_line(others[k].1, way) {
                continue;
            }
            let of_font = all[..fonts].iter().filter(|o| linked(p, o)).count();
            let beside = |(j, o): &(usize, &Placed)| *j != k && linked(p, o);
            let plain = turned.iter().enumerate().filter(beside).count();
            if (of_font, plain) > (best[k].0, best[k].1) {
                best[k] = (of_font, plain, way);
            }
        }
    }
    for ((i, mark), (_, _, way)) in others.iter().zip(&best) {
        if !is_line(mark, *way) {
            all.push(placed(*i, mark, *way));
        }
    }
    let mut out = Vec::new();
    let mut used: HashSet<usize> = HashSet::new();
    for group in groups(&all) {
        let font = group.iter().any(|i| all[*i].em);
        if !font && !is_writing(&all, &group) {
            continue;
        }
        let leads = || group.iter().filter(|i| all[**i].em || !font);
        let high = |p: &Placed| p.foot - p.top;
        let Some(lead) = leads().max_by(|a, b| high(&all[**a]).total_cmp(&high(&all[**b]))) else {
            continue;
        };
        let (cap, foot) = (high(&all[*lead]), all[*lead].foot);
        let areas = group.iter().map(|i| all[*i].area);
        let Some(whole) = areas.reduce(|a, b| a.union(b)) else {
            continue;
        };
        let turned = all[*lead].turned;
        let to_row = Affine::translate((-whole.x0, -foot));
        let mut row: Vec<Sign> = Vec::new();
        for own in signs(&all, &group, cap) {
            let mut path = BezPath::new();
            for i in &own {
                path.extend(to_row * all[*i].path.clone());
            }
            let area = path.bounding_box();
            let mark = &marks[all[own[0]].which];
            let gap = row.last().map_or(Gap::No, |l| gap(l.area, area, cap));
            row.push(Sign {
                path,
                area,
                em: (own.len() == 1 && mark.em).then(|| mark.clone()),
                filled: own.iter().any(|i| marks[all[*i].which].filled),
                pen: mark.pen,
                gap,
            });
        }
        out.push(Row {
            signs: row,
            turned,
            cap,
            page: level(-turned).transform_rect_bbox(whole),
            alone: false,
        });
        used.extend(group.iter().map(|i| all[*i].which));
    }
    let signs = beside(marks, &out, &used);
    out.extend(signs);
    out
}

/// The marks that are in no row, are about as large as a letter or a few times larger, and stand at a row of letters.
fn beside(marks: &[Mark], rows: &[Row], used: &HashSet<usize>) -> Vec<Row> {
    let left = marks.iter().enumerate();
    let left = left.filter(|(i, m)| !used.contains(i) && !m.em && !m.filled);
    let mut out = Vec::new();
    for (_, mark) in left {
        let area = mark.on_page().bounding_box();
        let long = area.width().max(area.height());
        let away = |r: &&Row| {
            let (x, y) = (
                (area.x0.max(r.page.x0) - area.x1.min(r.page.x1)).max(0.0),
                (area.y0.max(r.page.y0) - area.y1.min(r.page.y1)).max(0.0),
            );
            x.hypot(y) / r.cap
        };
        let near = rows.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
        let Some(row) = near.filter(|r| away(r) < 1.0 && (0.7..3.5).contains(&(long / r.cap)))
        else {
            continue;
        };
        let path = level(row.turned) * mark.on_page();
        let own = path.bounding_box();
        if is_plain(&path) || own.width().min(own.height()) < 0.3 * row.cap {
            continue;
        }
        let path = Affine::translate((-own.x0, -own.y1)) * path;
        out.push(Row {
            signs: vec![Sign {
                area: path.bounding_box(),
                path,
                em: None,
                filled: false,
                pen: mark.pen,
                gap: Gap::No,
            }],
            turned: row.turned,
            cap: row.cap,
            page: area,
            alone: true,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A capital is 10 high; the sign begins at `x`.
    fn sign(x: f64, wide: f64, high: f64) -> Rect {
        Rect::new(x, -high, x + wide, 0.0)
    }

    #[test]
    fn the_room_of_a_narrow_digit_is_told_apart() {
        // `15` and `11` where each digit has a place 8.8 wide, and the same with a blank of 4.2 between them.
        for (wide, more) in [(6.0, 0.0), (2.0, 0.0), (6.0, 4.2), (2.0, 4.2)] {
            let (one, next) = (sign(0.0, 2.0, 10.0), sign(8.8 + more, wide, 10.0));
            let want = if more > 0.0 { Gap::Blank } else { Gap::Unclear };
            assert_eq!(gap(one, next, 10.0), want, "{wide} {more}");
        }
        // `15` close together: nothing to doubt.
        let (one, five) = (sign(0.0, 2.0, 10.0), sign(6.0, 6.0, 10.0));
        assert_eq!(gap(one, five, 10.0), Gap::No);
        // `40`, `4   0`, and a point with room behind it, which the judge of the table lets pass.
        let (four, point) = (sign(0.0, 6.0, 10.0), sign(0.0, 1.0, 1.0));
        assert_eq!(gap(four, sign(8.0, 6.0, 10.0), 10.0), Gap::No);
        assert_eq!(gap(four, sign(18.0, 6.0, 10.0), 10.0), Gap::Blank);
        assert_eq!(gap(point, sign(6.0, 6.0, 10.0), 10.0), Gap::Blank);
    }
}
