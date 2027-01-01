//! Is each number as long as its line? The sheet itself says how exact it is: most of its sizes are so far from their
//! lines, and one that is much farther off is named. A number needs a second witness: its line, or other sizes that say
//! the same in another way. Where the sheet is too coarse to show a wrong last digit, or the line is not to scale, and no
//! other size speaks for the number, that is said. A depth is measured between the lines that show its two ends in a view
//! from the side.
//! Provenance: original code. To hold a number against the length of its line is the second witness of the plan in issue
//! #301 and the idea of `sane.rs` on the branch issue-301-sanity; the slack of 0.2 points for a sheet with too few sizes
//! to say how exact it is, is the one that `sane.rs` uses for a found line. Nothing else is taken from there.

use crate::compare::Fine;
use crate::flat::Path;
use crate::geo::P2;
use crate::given::{Given, Kind, Look, Place, Size};
use crate::ink::Ink;
use crate::model::{Model, value};
use crate::ties::on_page;
use crate::verdict::Finding;

/// What the labels of a sheet can be off by, as they are written to a hundredth of a point.
const GRAIN: f64 = 0.012;
/// The slack where fewer than three sizes can say how exact the sheet is.
const UNKNOWN: f64 = 0.2;

/// How far the line of a size is from its number, in points, and how long the line says it is.
fn off(size: &Size, look: &Look) -> Option<(f64, f64)> {
    let said = size.value?;
    let long = match (size.place, size.kind) {
        (Place::Between { from, to, line }, _) => {
            let (dx, dy) = (
                (line[1][0] - line[0][0]).abs(),
                (line[1][1] - line[0][1]).abs(),
            );
            if dy <= 0.02 * dx {
                (to[0] - from[0]).abs()
            } else if dx <= 0.02 * dy {
                (to[1] - from[1]).abs()
            } else {
                (to[0] - from[0]).hypot(to[1] - from[1])
            }
        }
        (Place::Round { radius, .. }, Kind::Diameter) => 2.0 * radius,
        (Place::Round { radius, .. }, Kind::Radius) => radius,
        (Place::Round { .. } | Place::Thick | Place::NoWord, _) => return None,
    };
    Some(((long - said * look.scale).abs(), long / look.scale))
}

/// The same for a depth: between the two lines across the axis of its round, in a view that shows it from the side.
fn deep(
    model: &Model,
    x: &[f64],
    circle: usize,
    said: f64,
    views: &[(Look, Option<P2>, Ink)],
    near: f64,
) -> Option<(f64, f64)> {
    let c = model.circles.get(circle)?;
    let [begin, end] = c.ends.as_ref()?;
    let (i, j) = crate::geo::across(c.axis);
    let r = value(&c.radius, x);
    for (look, at, ink) in views {
        let Some(at) = *at else { continue };
        let Some((which, a)) = on_page(look, at, c.axis, value(begin, x)) else {
            continue;
        };
        let Some((_, b)) = on_page(look, at, c.axis, value(end, x)) else {
            continue;
        };
        // Across the axis, the round reaches from its one side to its other in this view.
        let side = [(i, &c.middle[0]), (j, &c.middle[1])]
            .into_iter()
            .find_map(|(axis, form)| {
                let (w, low) = on_page(look, at, axis, value(form, x) - r)?;
                let (_, high) = on_page(look, at, axis, value(form, x) + r)?;
                (w != which).then_some((low.min(high), low.max(high)))
            });
        let Some((low, high)) = side else { continue };
        let line_at = |want: f64| {
            let all = ink.thick.iter().chain(&ink.dashed);
            let across = all.filter_map(|p| match *p {
                Path::Line { a, b }
                    if (a[which] - b[which]).abs() <= 0.02
                        && a[1 - which].max(b[1 - which]) > low + near
                        && a[1 - which].min(b[1 - which]) < high - near =>
                {
                    Some((a[which] + b[which]) / 2.0)
                }
                _ => None,
            });
            across
                .filter(|p| (p - want).abs() <= near)
                .min_by(|p, q| (p - want).abs().total_cmp(&(q - want).abs()))
        };
        if let (Some(p), Some(q)) = (line_at(a), line_at(b)) {
            let long = (p - q).abs();
            return Some(((long - said * look.scale).abs(), long / look.scale));
        }
    }
    None
}

/// The marks for numbers that do not fit their lines or cannot be held against one, and how exact the sheet is, in points.
/// `circles`: for each size of a depth, the round of the part that it stands at.
pub fn exact(
    given: &Given,
    model: &Model,
    x: &[f64],
    views: &[(Look, Option<P2>, Ink)],
    circles: &[Option<usize>],
    witnessed: &[bool],
    fine: &Fine,
) -> (Vec<Finding>, f64) {
    let mut out = Vec::new();
    let mut found: Vec<(usize, f64, f64, f64)> = Vec::new(); // (the size, how far off, what the line says, points for one unit)
    let alone = |n: usize| !witnessed.get(n).copied().unwrap_or(false);
    for (n, size) in given.sizes.iter().enumerate() {
        let (Some(look), Some(said)) = (given.views.get(size.view), size.value) else {
            continue;
        };
        if size.place == Place::NoWord {
            continue;
        }
        let measured = match size.kind {
            _ if size.not_to_scale => None,
            Kind::Depth => circles
                .get(n)
                .copied()
                .flatten()
                .and_then(|c| deep(model, x, c, said, views, fine.near)),
            _ => off(size, look),
        };
        match measured {
            Some((far, line)) => found.push((n, far, line, look.scale)),
            // No line can speak for it: a broken view, a depth that no view shows. Then other sizes must, or it is marked.
            None if alone(n)
                && (size.not_to_scale
                    || size.kind == Kind::Depth
                    || size.place == Place::Thick) =>
            {
                out.push(Finding::Unproved { size: n })
            }
            None => {}
        }
    }
    let mut all: Vec<f64> = found.iter().map(|f| f.1).collect();
    all.sort_by(f64::total_cmp);
    let exact = if all.len() >= 3 {
        GRAIN.max(4.0 * all[all.len() / 2])
    } else {
        UNKNOWN
    };
    for (n, far, line, scale) in found {
        let step = given.sizes[n].step;
        let exact = match given.sizes[n].kind {
            Kind::Diameter | Kind::Radius => exact + fine.round * line * scale,
            _ => exact,
        };
        // A line that rounds to the number itself speaks for it.
        if far > exact && far > 0.5 * step * scale + GRAIN {
            out.push(Finding::Off {
                size: n,
                line: (line / step).round() * step,
            });
        } else if step * scale - far <= exact && alone(n) {
            // The next number would fit this line as well, so the line does not say which of the two is right.
            out.push(Finding::Coarse { size: n });
        }
    }
    (out, exact)
}
