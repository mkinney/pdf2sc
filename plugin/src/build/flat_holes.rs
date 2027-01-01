//! The holes of a flat part (#31): which circle of the outline has which size, and whether each one goes through and has
//! room in the part. What the drawing does not say about a hole ends with a reason.
//! Provenance: original code; plane geometry.

use super::net::ONE;
use super::num::Num;
use super::page::{Arc, P, circle, dist};
use super::walls::NO_DEPTH_AT_ALL;
use super::{Given, Res, measured, stop};
use crate::file::Kind;

/// Points: how far the circle of a size may be from the one that it is marked on.
const OFF: f64 = 0.5;

/// A size of the drawing and the circles that it is for, by their numbers.
pub struct Bore {
    pub given: Given,
    pub circles: Vec<usize>,
}

impl Bore {
    fn half(&self) -> f64 {
        if self.given.kind == Kind::Radius {
            1.0
        } else {
            0.5
        }
    }

    /// In mm.
    pub fn radius(&self) -> f64 {
        self.given.value * self.half()
    }

    /// The same as a formula.
    pub fn num(&self) -> Num {
        self.given.num().times(self.half())
    }
}

pub fn is_round(s: &Given) -> bool {
    matches!(s.kind, Kind::Diameter | Kind::Radius)
}

/// Only what goes through: one view does not show the bottom of a hole. Without a word about its depth it is taken as one that
/// does, and flat.rs says so (#207). `asks`: the drawing is a picture, and there it is a question (#31).
fn through(s: &Given, asks: bool) -> Res<()> {
    if let Some(other) = &s.other {
        let about = format!("\"{other}\" beside {}", s.name());
        return Err(stop(
            "a word beside a hole that the builder does not know",
            &about,
        ));
    }
    if s.wider || s.depth.is_some() {
        return Err(stop(
            "a hole that does not go through a flat part",
            &s.name(),
        ));
    }
    if asks && !s.is_through() {
        return Err(stop(NO_DEPTH_AT_ALL, &s.name()));
    }
    Ok(())
}

/// Each circle with its size. A size stands at one circle, and `4x` means equal ones beside it: exactly so many.
pub fn bores(arcs: &[Arc], sizes: &[Given], asks: bool) -> Res<Vec<Bore>> {
    let mut out: Vec<Bore> = Vec::new();
    let mut free: Vec<bool> = vec![true; arcs.len()];
    for s in sizes.iter().filter(|s| is_round(s)) {
        through(s, asks)?;
        let (centre, radius) = circle(&s.points)
            .ok_or_else(|| stop("a size without a place on the drawing", &s.name()))?;
        let at = |a: &Arc| dist(a.centre, centre) < OFF && (a.radius - radius).abs() < OFF;
        let own = arcs.iter().position(at);
        let own = own.ok_or_else(|| stop("a size that ends at no edge", &s.name()))?;
        if !std::mem::replace(&mut free[own], false) {
            return Err(stop("two sizes for one hole", &s.name()));
        }
        let given = s.clone();
        out.push(Bore {
            given,
            circles: vec![own],
        });
    }
    for (i, arc) in arcs.iter().enumerate().filter(|(i, _)| free[*i]) {
        let away = |b: &Bore| dist(arcs[b.circles[0]].centre, arc.centre);
        let equal = |b: &&mut Bore| (arcs[b.circles[0]].radius - arc.radius).abs() < ONE;
        let open = |b: &&mut Bore| b.given.typical || b.circles.len() < b.given.count as usize;
        let mut mine: Vec<&mut Bore> = out.iter_mut().filter(equal).filter(open).collect();
        let first = mine.first().map(|b| b.radius());
        if mine.iter().any(|b| Some(b.radius()) != first) {
            let names: Vec<String> = mine.iter().map(|b| b.given.name()).collect();
            return Err(stop("a hole without a size of its own", &names.join(", ")));
        }
        mine.sort_by(|a, b| away(a).total_cmp(&away(b)));
        match mine.into_iter().next() {
            Some(bore) => bore.circles.push(i),
            None => {
                let about = format!("{} across", measured(2.0 * arc.radius));
                return Err(stop("a hole without a size of its own", &about));
            }
        }
    }
    for b in out.iter().filter(|b| !b.given.typical) {
        if b.circles.len() != b.given.count as usize {
            let there = b.circles.len();
            let about = format!(
                "{} is for {}, and {there} fit",
                b.given.name(),
                b.given.count
            );
            return Err(stop("a size for another number of holes", &about));
        }
    }
    Ok(out)
}

/// Whether each hole lies in the part, with material around it. Places in mm; `holes`: middle and radius.
pub fn have_room(outline: &[P], holes: &[(P, f64)]) -> bool {
    let n = outline.len();
    let sides = || (0..n).map(|i| (outline[i], outline[(i + 1) % n]));
    let inside = |p: P| {
        let crosses = |(a, b): &(P, P)| {
            (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1])
        };
        sides().filter(crosses).count() % 2 == 1
    };
    let away = |p: P, (a, b): (P, P)| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let square = way[0] * way[0] + way[1] * way[1];
        let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
        let t = t.clamp(0.0, 1.0);
        dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
    };
    holes.iter().enumerate().all(|(i, (p, r))| {
        inside(*p)
            && sides().all(|s| away(*p, s) > *r)
            && holes[..i].iter().all(|(q, s)| dist(*p, *q) > r + s)
    })
}
