//! A tapped hole as a view shows it from the side (#371): two pairs of dashed lines about one middle line, the drill, and outside of it
//! the thread, which ends before the drill does, with a line across or with two short slanted lines where it runs out. The drill ends
//! flat or in a point. The end of the thread is no edge of the part. A stepped hole looks alike, but its wide pair does not fit the
//! thread of the note, or a size or a circle of its own says that it is real.
//! Provenance: original code; plane geometry. The rule is docs/decisions/62-tap-drill.md.

use super::Given;
use super::look_thread::shown_as;
use super::page::{Line, P, View, dist, near};
use super::thread_table::between;
use super::threads::Tap;
use super::unplaced::OFF;
use crate::file::Kind;

/// Points: two places that are one.
pub(super) const SAME: f64 = 0.5;
/// Points: how far a wall may be drawn from where it belongs, and two walls that are two lie farther apart.
const SLIP: f64 = 0.1;
pub(super) const APART: f64 = 0.3;

/// Lines of a view that go along a hole: how far across it they stand, and from where to where they go.
#[derive(Clone, Copy)]
struct Wall {
    at: f64,
    ends: [f64; 2],
}

/// A tapped hole in one view, in points of the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub view: usize,
    /// The paper's way along the hole.
    pub along: usize,
    /// Its middle, the other way.
    pub middle: f64,
    /// Where the hole begins, where its thread ends and where the drill has its full width no more.
    pub mouth: f64,
    pub threaded: f64,
    pub end: f64,
    /// Where the point of the drill ends.
    pub tip: Option<f64>,
    pub through: bool,
    /// Half as wide as the drill and as the thread are drawn.
    pub half: [f64; 2],
}

fn walls(lines: &[Line], along: usize) -> Vec<Wall> {
    let k = 1 - along;
    let straight = |(a, b): &&Line| near(a[k], b[k], 0.05) && dist(*a, *b) > SAME;
    let wall = |(a, b): &Line| Wall {
        at: (a[k] + b[k]) / 2.0,
        ends: [a[along].min(b[along]), a[along].max(b[along])],
    };
    lines.iter().filter(straight).map(wall).collect()
}

/// The thread's pitch in mm.
pub(super) fn pitch(tap: &Tap) -> f64 {
    (tap.major - tap.core) / 1.082_532
}

impl Shown {
    fn sign(&self) -> f64 {
        (self.end - self.mouth).signum()
    }

    /// How deep the thread, the drill and its point go, in points.
    pub fn deep(&self) -> [f64; 3] {
        let far = |at: f64| (at - self.mouth).abs();
        [
            far(self.threaded),
            far(self.end),
            far(self.tip.unwrap_or(self.end)),
        ]
    }

    pub fn is_even(&self) -> bool {
        near(self.threaded, self.end, SAME)
    }

    /// As long as the drill, and from face to face: nobody knows its mouth, and nothing is in the way.
    fn is_plain(&self) -> bool {
        self.through && self.is_even()
    }

    /// Whether another view, or another hole, shows the same.
    fn is_like(&self, other: &Shown) -> bool {
        let same = self.deep().into_iter().zip(other.deep());
        self.through == other.through
            && self.tip.is_some() == other.tip.is_some()
            && same.into_iter().all(|(a, b)| near(a, b, SAME))
    }

    /// How far along the hole and beside its middle a place is.
    pub(super) fn from(&self, p: P) -> [f64; 2] {
        let deep = (p[self.along] - self.mouth) * self.sign();
        [deep, p[1 - self.along] - self.middle]
    }

    /// One of the two lines at the outside of the thread.
    pub(super) fn is_outside(&self, (a, b): &Line) -> bool {
        let [threaded, ..] = self.deep();
        let ends = [self.from(*a), self.from(*b)];
        let is = |off: f64, side: f64| near(off, side * self.half[1], SLIP);
        [-1.0, 1.0]
            .iter()
            .any(|s| ends.iter().all(|e| is(e[1], *s)))
            && ends.iter().any(|e| near(e[0], 0.0, SAME))
            && ends.iter().any(|e| near(e[0], threaded, SAME))
    }

    /// The line across where the thread ends, all of it or only what stands outside of the drill. At a drill that goes on, all that
    /// stands there is of the thread.
    pub(super) fn is_across(&self, (a, b): &Line) -> bool {
        let [threaded, ..] = self.deep();
        let [p, q] = [self.from(*a), self.from(*b)];
        let there = [p, q].iter().all(|e| near(e[0], threaded, APART));
        let within = [p, q].iter().all(|e| e[1].abs() < self.half[1] + SAME);
        let outside = p[1] * q[1] > 0.0
            && [p, q]
                .iter()
                .all(|e| e[1].abs() > self.half[0] - SAME.min(self.half[0] / 2.0));
        there && within && (!self.is_even() || outside)
    }

    /// A short slanted line from the end of the thread to the wall of the drill.
    pub(super) fn is_run_out(&self, (a, b): &Line, longest: f64) -> bool {
        let [threaded, end, _] = self.deep();
        let [p, q] = [self.from(*a), self.from(*b)];
        let [p, q] = if p[0] < q[0] { [p, q] } else { [q, p] };
        let begins = near(p[0], threaded, SAME) && near(p[1].abs(), self.half[1], SAME);
        let ends = near(q[1].abs(), self.half[0], SAME) && q[0] < end + SAME;
        let slanted = p[1] * q[1] > 0.0 && p[1].abs() > q[1].abs() + APART / 2.0;
        !self.is_even() && begins && ends && slanted && q[0] - p[0] < longest && q[0] - p[0] > SLIP
    }

    /// One of the two slanted lines of the point.
    pub(super) fn is_point(&self, (a, b): &Line) -> bool {
        let [_, end, tip] = self.deep();
        let [p, q] = [self.from(*a), self.from(*b)];
        let [p, q] = if p[0] < q[0] { [p, q] } else { [q, p] };
        self.tip.is_some()
            && near(p[0], end, SAME)
            && near(p[1].abs(), self.half[0], SAME)
            && near(q[0], tip, SAME)
            && near(q[1], 0.0, SAME)
    }
}

/// Whether something ends or begins here all across the hole and beside it: a face of the part, or the floor of a wider bore. Its line can
/// be drawn in pieces that end at the walls of the hole: then one stands on each side.
pub(super) fn is_face(v: &View, along: usize, at: f64, [low, high]: [f64; 2]) -> bool {
    let across = 1 - along;
    let all = v.lines.iter().chain(&v.dashed);
    let level = all.filter(|(a, b)| near(a[along], at, SAME) && near(b[along], at, SAME));
    let (mut below, mut above, mut whole) = (false, false, false);
    for (a, b) in level {
        let ends = [a[across].min(b[across]), a[across].max(b[across])];
        let (before, behind) = (ends[0] < low - SAME, ends[1] > high + SAME);
        whole |= before && ends[1] > low + SAME || behind && ends[0] < high - SAME;
        below |= before && ends[1] > low - SAME;
        above |= behind && ends[0] < high + SAME;
    }
    whole || below && above
}

/// Where two slanted lines from the ends of the walls meet in the middle.
fn tip(v: &View, one: &Shown) -> Option<f64> {
    let far = |side: f64| {
        let mut its = v.dashed.iter().filter_map(|(a, b)| {
            let [p, q] = [one.from(*a), one.from(*b)];
            let (p, q, at) = if p[0] < q[0] { (p, q, b) } else { (q, p, a) };
            let begins = near(p[0], one.deep()[1], SAME) && near(p[1], side * one.half[0], SAME);
            (begins && near(q[1], 0.0, SAME) && q[0] > p[0] + SAME).then_some(at[one.along])
        });
        its.next()
    };
    let (a, b) = (far(-1.0)?, far(1.0)?);
    near(a, b, SAME).then_some((a + b) / 2.0)
}

/// All holes that the dashed lines of a view show with this thread. `by`: how many mm of the part a point of the page is.
fn in_view(view: usize, v: &View, tap: &Tap, by: f64) -> Vec<Shown> {
    let mut out: Vec<Shown> = Vec::new();
    let outside = tap.major / 2.0 / by;
    let [least, _] = shown_as(tap).map(|r| r / by);
    // A drawing shows the drilled wall at the drill or at the core.
    let most = if tap.drill > 0.0 {
        tap.value() * (1.0 + OFF) / 2.0 / by
    } else {
        outside * (1.0 - OFF)
    };
    for along in 0..2 {
        let all = walls(&v.dashed, along);
        let same = |a: &Wall, b: &Wall| (0..2).all(|i| near(a.ends[i], b.ends[i], SAME));
        let pairs = |low: f64, high: f64| -> Vec<(f64, f64, Wall)> {
            let two = all.iter().flat_map(|a| all.iter().map(move |b| (a, b)));
            let is = |(a, b): &(&Wall, &Wall)| {
                let half = (b.at - a.at) / 2.0;
                low - SLIP < half && half < high + SLIP && same(a, b)
            };
            let pair = |(a, b): (&Wall, &Wall)| ((a.at + b.at) / 2.0, (b.at - a.at) / 2.0, *a);
            two.filter(is).map(pair).collect()
        };
        let inner = pairs(least, most);
        for (middle, wide, thread) in pairs(outside * (1.0 - OFF), outside * (1.0 + OFF)) {
            for (other, half, drill) in &inner {
                if !near(middle, *other, 2.0 * SLIP) || wide - half < APART {
                    continue;
                }
                for mouth in 0..2 {
                    let far = 1 - mouth;
                    let sides = [middle - wide, middle + wide];
                    let face = |at: f64| is_face(v, along, at, sides);
                    let sign = if mouth == 0 { 1.0 } else { -1.0 };
                    let begins = near(thread.ends[mouth], drill.ends[mouth], SAME)
                        && (drill.ends[far] - thread.ends[far]) * sign > -SAME
                        && face(drill.ends[mouth]);
                    if !begins {
                        continue;
                    }
                    let mut one = Shown {
                        view,
                        along,
                        middle,
                        mouth: drill.ends[mouth],
                        threaded: thread.ends[far],
                        end: drill.ends[far],
                        tip: None,
                        through: false,
                        half: [*half, wide],
                    };
                    // A drill ends where its point begins, also when that is just at a shoulder of the part (#469).
                    one.tip = tip(v, &one);
                    one.through = one.tip.is_none() && face(drill.ends[far]);
                    let is_known = |o: &Shown| o.is_like(&one) && near(o.middle, middle, SAME);
                    if !out.iter().any(is_known) {
                        out.push(one);
                    }
                }
            }
        }
    }
    out
}

/// Whether the wide pair is a real bore: a size says so, or an end view shows both circles in the lines of the outlines.
fn is_real(views: &[View], tap: &Tap, sizes: &[Given], by: f64) -> bool {
    let own = |s: &Given| s.tap.is_none() && matches!(s.kind, Kind::Diameter);
    let sized = |s: &Given| own(s) && near(s.value, tap.major, OFF * tap.major);
    let [least, _] = shown_as(tap).map(|r| r / by);
    let outside = tap.major / 2.0 / by;
    let seen = |v: &View| {
        let whole = || v.arcs.iter().filter(|a| a.whole() && a.other.is_none());
        let wide = |r: f64| near(r, outside, OFF * outside + SLIP);
        whole().any(|a| {
            let inner = |b: &super::page::Arc| {
                b.radius > least - SLIP && b.radius < a.radius - APART && !wide(b.radius)
            };
            wide(a.radius) && whole().any(|b| inner(b) && dist(a.centre, b.centre) < SAME)
        })
    };
    sizes.iter().any(sized) || views.iter().any(seen)
}

/// Whether a view shows a hole of this thread from face to face, with a thread as long as its drill.
pub fn is_plain_through(views: &[View], tap: &Tap, by: f64) -> bool {
    let mut all = views.iter().enumerate();
    all.any(|(i, v)| in_view(i, v, tap, by).iter().any(Shown::is_plain))
}

/// The holes of a note about a thread, all of one kind, in each view that shows them from the side. `count`: how many it is for.
/// `fits`: whether a hole can be the one of the note. None when nobody can say it in one way.
pub fn holes_of(
    views: &[View],
    (tap, count): (&Tap, u32),
    sizes: &[Given],
    by: f64,
    fits: impl Fn(&Shown) -> bool,
) -> Option<Vec<Shown>> {
    if !between(tap.core, tap.major, tap.value()) && tap.drill > 0.0
        || is_real(views, tap, sizes, by)
    {
        return None;
    }
    let all = views.iter().enumerate();
    let mut all: Vec<Shown> = all.flat_map(|(i, v)| in_view(i, v, tap, by)).collect();
    all.retain(|one| !one.is_plain() && fits(one));
    let first = all.first()?;
    let alike = all.iter().all(|s| s.is_like(first));
    let many = |view: usize| all.iter().filter(|s| s.view == view).count();
    let not_more = (0..views.len()).all(|v| tap.typical || many(v) <= count as usize);
    (alike && not_more).then_some(all)
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tap_marks::without_marks;
    use super::super::threads::{Thread, thread};
    use super::*;
    use crate::file::Unit;

    /// How many mm a point of the page is, at 1:1.
    pub const BY: f64 = 25.4 / 72.0;

    fn tap() -> Tap {
        match thread("M10X1.5", Unit::Mm) {
            Thread::Hole(tap) => tap,
            other => panic!("{other:?}"),
        }
    }

    /// The side of a round 60 long, 40 thick, with dashed lines (x, y from the middle) on both sides of its middle. All in mm.
    pub fn side(dashes: &[[f64; 4]]) -> View {
        let at = |x: f64, y: f64| [x / BY, y / BY];
        let ends = [[0.0, -20.0], [60.0, -20.0], [60.0, 20.0], [0.0, 20.0]].map(|[x, y]| at(x, y));
        let edges = (0..4).map(|i| (ends[i], ends[(i + 1) % 4]));
        let mut v = View::new(edges.collect(), &[]);
        let both = |[a, b, c, d]: &[f64; 4]| [1.0, -1.0].map(|s| (at(*a, s * b), at(*c, s * d)));
        v.dashed = dashes.iter().flat_map(both).collect();
        v
    }

    pub fn found(v: &View, sizes: &[Given]) -> Option<Vec<Shown>> {
        holes_of(std::slice::from_ref(v), (&tap(), 1), sizes, BY, |_| true)
    }

    /// The thread 14 deep with a line across its end, its run-out, the drill 20 deep and its point.
    pub const HOLE: [[f64; 4]; 5] = [
        [46.0, 5.0, 60.0, 5.0],
        [46.0, 0.0, 46.0, 5.0],
        [44.5, 4.25, 46.0, 5.0],
        [40.0, 4.25, 60.0, 4.25],
        [40.0, 4.25, 37.446, 0.0],
    ];

    #[test]
    fn a_thread_that_ends_before_its_drill_is_no_step() {
        let mut views = [side(&HOLE)];
        let holes = found(&views[0], &[]).expect("a tapped hole");
        let [threaded, drilled, tip] = holes[0].deep().map(|d| d * BY);
        assert!(near(threaded, 14.0, 0.01) && near(drilled, 20.0, 0.01));
        assert!(near(tip, 22.554, 0.01) && !holes[0].through);
        without_marks(&mut views, &mut [], &holes, &tap(), BY);
        // The two walls of the drill stay.
        assert_eq!(views[0].dashed.len(), 2);
    }

    #[test]
    fn a_stepped_hole_stays_one() {
        // Its wide pair does not fit the thread, or a size says that it is a bore.
        let wide = HOLE.map(|l| l.map(|n| if n == 5.0 { 7.0 } else { n }));
        assert_eq!(found(&side(&wide), &[]), None);
        let mut bore = Given::new(0, Kind::Diameter);
        bore.value = 10.0;
        assert_eq!(found(&side(&HOLE), &[bore]), None);
    }

    #[test]
    fn a_far_face_in_pieces_is_one() {
        // The line of the face at x = 0 ends at each wall of the thread, and begins again behind it.
        let through = [[46.0, 5.0, 60.0, 5.0], [0.0, 4.25, 60.0, 4.25]];
        let mut v = side(&through);
        let at = |y: f64| [0.0, y / BY];
        v.lines.retain(|(a, b)| a[0].max(b[0]) > SAME);
        assert!(!found(&v, &[]).is_some_and(|all| all[0].through));
        v.lines.extend([(at(-20.0), at(-5.0)), (at(5.0), at(20.0))]);
        assert!(found(&v, &[]).is_some_and(|all| all[0].through));
    }
}
