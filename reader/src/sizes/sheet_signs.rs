//! Which drawn signs belong to the sheet or to a text and not to the part (#358): the sign of the projection, a stamp or a datum in its
//! box, the triangle of a revision, a number in a circle, the sign of a surface, and a drawn Ø. Only what is known for sure is one: a
//! logo or a picture of the part is none, because it could be a view.
//! Provenance: original code; the forms are those of common drawing practice. Plane geometry.

use super::Size;
use super::areas::{Sheet, Why};
use super::balloons::circle_of;
use super::geometry::around;
use super::ground::Ground;
use super::marks::surface_legs;
use super::measured_at::Marks;
use super::run::Run;
use super::said::names_view;
use super::symbol::symbols;
use crate::Page;
use crate::shapes::{Point, distance};

/// A place on the page with four corners, one after the other. A triangle has its last one twice.
pub type Sign = [Point; 4];

/// Points: two ends that meet.
const MEET: f64 = 0.6;
/// With more lines than this around one text nothing is looked for: it is no sign that stands alone.
const CROWD: usize = 30;

fn boxed([a, b, c, d]: [f64; 4]) -> Sign {
    [[a, b], [c, b], [c, d], [a, d]]
}

/// How far a place is from the line between two others.
fn off(p: Point, [a, b]: [Point; 2]) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    distance(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn is_letter(text: &str) -> bool {
    (1..=2).contains(&text.len()) && text.bytes().all(|c| c.is_ascii_alphanumeric())
}

/// The boxes that are drawn close around this text, along its letters: of a stamp also both of a double frame.
fn boxes(ground: &Ground, r: &Run) -> Vec<Sign> {
    if names_view(&r.text) || !r.text.contains(|c: char| c.is_alphanumeric()) {
        return Vec::new();
    }
    let em = r.size;
    let (u0, u1, v0, v1) = (
        r.x0 - 1.5 * em,
        r.x1 + 1.5 * em,
        r.y - 1.2 * em,
        r.y + 2.0 * em,
    );
    let within =
        |p: &Point| u0 - MEET < p[0] && p[0] < u1 + MEET && v0 - MEET < p[1] && p[1] < v1 + MEET;
    let mut lines = r.lines(ground, r.area(u0, u1, v0, v1));
    lines.retain(|(_, l)| l.iter().all(within));
    if lines.len() > CROWD {
        return Vec::new();
    }
    // Each as: where it is, from where, to where.
    let level = |k: usize| -> Vec<[f64; 3]> {
        let its = lines
            .iter()
            .filter(move |(_, [a, b])| (a[k] - b[k]).abs() < 0.3);
        its.map(|(_, [a, b])| [a[k], a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k])])
            .collect()
    };
    let (flat, posts) = (level(1), level(0));
    let near = |a: f64, b: f64| (a - b).abs() < MEET;
    let mut out = Vec::new();
    for below in flat.iter().filter(|l| l[0] < r.y + 0.05 * em) {
        for above in flat.iter().filter(|l| l[0] > r.y + 0.6 * em) {
            let [from, to] = [below[1], below[2]];
            let same = near(above[1], from) && near(above[2], to);
            let is_around = from < r.x0 + 0.1 * em && to > r.x1 - 0.1 * em;
            let post = |u: f64| {
                (posts.iter())
                    .any(|p| near(p[0], u) && near(p[1], below[0]) && near(p[2], above[0]))
            };
            if same && is_around && post(from) && post(to) {
                let corners = [
                    [from, below[0]],
                    [to, below[0]],
                    [to, above[0]],
                    [from, above[0]],
                ];
                out.push(corners.map(|[u, v]| r.corner(u, v)));
            }
        }
    }
    out
}

/// The line from the box of a datum to its filled triangle.
fn stem(ground: &Ground, r: &Run, b: &Sign) -> Option<Sign> {
    let reach = 3.0 * r.size;
    let on = |p: Point| (0..4).any(|i| off(p, [b[i], b[(i + 1) % 4]]) < MEET);
    let to_head = |p: Point| !ground.heads.within(around(p, 1.5)).is_empty();
    let near = ground.lines_in(around(r.middle(), reach));
    let mut its = near.into_iter().map(|(_, l)| l).filter(|[p, q]| {
        distance(*p, *q) < reach
            && (on(*p) && !on(*q) && to_head(*q) || on(*q) && !on(*p) && to_head(*p))
    });
    let [p, q] = its.next().filter(|_| is_letter(&r.text))?;
    Some([p, q, q, p])
}

/// The triangle with equal sides around the letter of a revision.
fn triangle(ground: &Ground, r: &Run) -> Option<Sign> {
    let (em, at) = (r.size, r.middle());
    if !is_letter(&r.text) {
        return None;
    }
    let mut sides = ground.lines_in(around(at, 2.5 * em));
    sides.retain(|(_, [a, b])| (1.2 * em..4.5 * em).contains(&distance(*a, *b)));
    if sides.len() > CROWD {
        return None;
    }
    let meet = |p: Point, q: Point| distance(p, q) < MEET;
    let left =
        |p: Point, q: Point| (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]) > 0.0;
    for (i, [a, b]) in &sides {
        for (k, [c, d]) in sides.iter().filter(|s| s.0 != *i) {
            // From a over b to the third corner, and back.
            let ways = [(a, b, c, d), (a, b, d, c)];
            let Some((a, b, _, tip)) = ways.into_iter().find(|w| meet(*w.1, *w.2)) else {
                continue;
            };
            let closes = |[p, q]: &[Point; 2]| {
                meet(*p, *tip) && meet(*q, *a) || meet(*q, *tip) && meet(*p, *a)
            };
            let long = [distance(*a, *b), distance(*b, *tip), distance(*tip, *a)];
            let even = long
                .iter()
                .all(|x| *x < 1.3 * long.iter().copied().fold(f64::INFINITY, f64::min));
            let turns = [left(*a, *b), left(*b, *tip), left(*tip, *a)];
            let holds = turns.iter().all(|t| *t == turns[0]);
            let third = (sides.iter()).any(|(n, l)| n != i && n != k && closes(l));
            if even && holds && third {
                return Some([*a, *b, *tip, *tip]);
            }
        }
    }
    None
}

/// The circle around a number or a letter, with the line that leads away from it.
fn circled(ground: &Ground, r: &Run) -> Vec<Sign> {
    let found = circle_of(ground, r).filter(|_| r.frame.is_none() && is_letter(&r.text));
    let Some((centre, radius, _)) = found else {
        return Vec::new();
    };
    let mut out = vec![boxed(around(centre, radius))];
    for (_, [a, b]) in ground.lines_in(around(centre, radius + 1.0)) {
        let [near, far] = if distance(a, centre) < distance(b, centre) {
            [a, b]
        } else {
            [b, a]
        };
        let begins = (distance(near, centre) - radius).abs() < 0.1 * radius + 0.3;
        // It comes from the middle, as the edge of something behind the circle does not.
        let back = [0, 1].map(|k| 2.0 * near[k] - far[k]);
        let radial =
            off(centre, [near, back]) < 0.2 * radius || distance(near, centre) < 0.3 * radius;
        if begins && radial && distance(far, centre) > radius + 1.0 {
            out.push([near, far, far, near]);
        }
    }
    out
}

/// Where a sign was read that is drawn and stands in none of its texts: before the first of them, and between them.
fn drawn_in_text(ground: &Ground, r: &Run) -> Vec<Sign> {
    let texts: Vec<_> = r.from.iter().filter_map(|i| ground.texts.get(*i)).collect();
    let drawn = |c: &char| "Ø⌴⌵↧□°±".contains(*c) && !texts.iter().any(|t| t.text.contains(*c));
    if !r.text.chars().any(|c| drawn(&c)) {
        return Vec::new();
    }
    let mut spans: Vec<[f64; 2]> = (texts.iter())
        .map(|t| {
            let u = r.local(t.at)[0];
            [u, u + t.width]
        })
        .collect();
    spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (em, mut from, mut out) = (r.size, r.x0 - 0.3 * r.size, Vec::new());
    let ends = [[r.x1 + 0.3 * em; 2]];
    for [u, to] in spans.into_iter().chain(ends) {
        if u - from > 0.4 * em {
            let (low, high) = (r.low - 0.35 * em, r.high + 0.35 * em);
            let around = [[from, low], [u, low], [u, high], [from, high]];
            out.push(around.map(|[u, v]| r.corner(u, v)));
        }
        from = from.max(to);
    }
    out
}

/// Whether a sign is only a line, such as the one that leads away from a circle.
fn is_line(s: &Sign) -> bool {
    s[0] == s[3] && s[1] == s[2]
}

/// All signs of the page. What is measured, or what an arrow points at, is none of them, whatever it looks like: it can be a view.
/// `arrows`: the tip of each, and a place before it. Behind them the box of each symbol of the projection.
pub fn sheet_signs(
    page: &Page,
    ground: &Ground,
    (runs, sheet): (&[Run], &Sheet),
    (sizes, arrows): (&[Size], &[[Point; 2]]),
) -> (Vec<Sign>, Vec<[Point; 2]>) {
    let marks = Marks::new(sizes, arrows);
    let mut out = Vec::new();
    for (r, why) in runs.iter().zip(&sheet.others) {
        // The sizes are read by now: a crowded page keeps them, and each of its lines is asked about.
        if ground.work.is_too_much() {
            return (Vec::new(), Vec::new());
        }
        let mut stamp = boxes(ground, r);
        let stems: Vec<Sign> = stamp.iter().filter_map(|b| stem(ground, r, b)).collect();
        stamp.extend(stems);
        let triangle = triangle(ground, r).into_iter().collect();
        // What belongs together stays together: when one box of a stamp is measured, the other one is no sign either.
        for mut signs in [stamp, triangle, circled(ground, r)] {
            let mut shapes = signs.iter().filter(|s| !is_line(s));
            if !shapes.any(|s| marks.measure(ground, s)) {
                signs.retain(|s| !marks.touch(s));
                out.append(&mut signs);
            }
        }
        // It is open, so it is no view, and it often stands on an extension line.
        if *why == Some(Why::Finish) {
            let legs = surface_legs(ground, r).into_iter();
            let legs = legs.map(|[left, foot, right]| [left, foot, right, right]);
            out.extend(legs.filter(|s| !marks.touch(s)));
        }
    }
    out.extend(runs.iter().flat_map(|r| drawn_in_text(ground, r)));
    let symbols = symbols(page);
    out.extend(symbols.iter().flat_map(|s| s.signs(page)));
    (out, symbols.iter().map(|s| s.area()).collect())
}
