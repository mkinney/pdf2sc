//! Round bites around the rim of a turned part or a round plate (#475), `8X Ø12 THRU EQ SP ON Ø64 B.C.`: each is a hole on a bolt circle
//! whose outer side lies beside the part, so the view of the end shows an arc and no whole circle, and the rim in as many pieces. Here
//! that view gets its rim and its bites as whole circles, and the view from the side the edge that the rim had before it was cut. Then
//! axis_holes.rs turns the part and cuts the bites as it does with holes. The look at the built part compares the lines as they are drawn.
//! Provenance: original code; plane geometry. The rule is docs/decisions/301-bolt-circle.md.

use super::page::{Arc, Line, P, TOUCH, View, circle, dist, near};
use std::f64::consts::TAU;

/// Points: two places that are one, and two radii.
const SAME: f64 = 0.3;

/// The rim of an end view with bites in it.
struct Rim {
    axis: P,
    radius: f64,
    bites: Vec<Arc>,
    /// Its pieces and the bites follow each other without a gap.
    closed: bool,
}

impl Rim {
    fn new(v: &View) -> Option<Self> {
        let (whole, cut): (Vec<Arc>, Vec<Arc>) = v.arcs.iter().partition(|a| a.whole());
        let rim_of = |first: &Arc| {
            // A short piece says little about its middle: three places far apart on all that lies on its circle say more.
            let about = |a: &&Arc| {
                dist(a.centre, first.centre) < 10.0 * SAME
                    && near(a.radius, first.radius, 10.0 * SAME)
            };
            let spots: Vec<P> = cut.iter().filter(about).flat_map(|a| a.ends()).collect();
            let far = |from: &[P]| {
                let least = |p: &P| {
                    from.iter()
                        .map(|f| dist(*p, *f))
                        .fold(f64::INFINITY, f64::min)
                };
                spots
                    .iter()
                    .copied()
                    .max_by(|p, q| least(p).total_cmp(&least(q)))
            };
            let p = *spots.first()?;
            let q = far(&[p])?;
            let (centre, radius) = circle(&[p, q, far(&[p, q])?])?;
            let rim = Arc {
                centre,
                radius,
                ..*first
            };
            let on = |p: P| near(dist(p, rim.centre), rim.radius, SAME);
            let is_piece = |a: &Arc| [0.0, 0.5, 1.0].iter().all(|k| on(a.at(a.sweep * k)));
            let (pieces, bites): (Vec<Arc>, Vec<Arc>) = cut.iter().partition(|a| is_piece(a));
            let is_bite = |a: &Arc| {
                let deepest = dist(a.at(a.sweep / 2.0), rim.centre);
                a.radius < rim.radius
                    && a.ends().into_iter().all(on)
                    && deepest < rim.radius - TOUCH
            };
            let within = |a: &Arc| dist(a.centre, rim.centre) + a.radius < rim.radius - TOUCH;
            let is = !bites.is_empty() && bites.iter().all(is_bite) && whole.iter().all(within);
            // How much of the rim each bite takes.
            let angle = |p: P| (p[1] - rim.centre[1]).atan2(p[0] - rim.centre[0]);
            let gone = |a: &Arc| {
                let [p, q] = a.ends().map(angle);
                let turn = (p - q).rem_euclid(TAU);
                turn.min(TAU - turn)
            };
            let all =
                pieces.iter().map(|a| a.sweep).sum::<f64>() + bites.iter().map(gone).sum::<f64>();
            is.then(|| Rim {
                axis: rim.centre,
                radius: rim.radius,
                closed: near(all, TAU, 2.0 * SAME / rim.radius),
                bites,
            })
        };
        cut.iter().filter(|_| v.lines.is_empty()).find_map(rim_of)
    }

    /// The view of the end with whole circles.
    fn end(&self, v: &View) -> View {
        let round = |a: &Arc| Arc {
            from: 0.0,
            sweep: TAU,
            ..*a
        };
        let outside = v.arcs.iter().find(|a| !a.whole()).map(|a| Arc {
            centre: self.axis,
            radius: self.radius,
            ..round(a)
        });
        let whole = v.arcs.iter().filter(|a| a.whole()).copied();
        let all: Vec<Arc> = outside
            .into_iter()
            .chain(self.bites.iter().map(round))
            .chain(whole)
            .collect();
        // The bites lie partly beside the part, and do not count for how large it is.
        let [[x0, y0], [x1, y1]] = [-self.radius, self.radius].map(|r| self.axis.map(|c| c + r));
        View {
            bitten: true,
            x0,
            y0,
            x1,
            y1,
            ..with(v, Vec::new(), &all, v.dashed.clone())
        }
    }

    /// At which heights of the page a bite has an edge, or turns away from the eye, as it is seen from the side.
    fn heights(&self) -> Vec<f64> {
        let of = |a: &Arc| {
            let corners = a.ends().map(|p| p[1]);
            let turns = [-a.radius, a.radius].map(|r| [a.centre[0], a.centre[1] + r]);
            let turns = turns
                .into_iter()
                .filter(|p| dist(*p, self.axis) < self.radius);
            corners
                .into_iter()
                .chain(turns.map(|p| p[1]))
                .collect::<Vec<f64>>()
        };
        self.bites.iter().flat_map(of).collect()
    }

    /// The view from the side as it was before the bites were cut. None when that is not clear: an edge as far out as the rim that no
    /// bite crosses, or that goes out farther than the corners of the bites, can be another flange.
    fn side(&self, v: &View, [top, low]: [f64; 2]) -> Option<View> {
        let span = |(a, b): &Line| [a[0].min(b[0]), a[0].max(b[0])];
        let level = |(a, b): &Line, y: f64| near(a[1], y, SAME) && near(b[1], y, SAME);
        let at = |y: f64| v.lines.iter().filter(move |l| level(l, y)).map(span);
        let same = |p: [f64; 2], q: [f64; 2]| near(p[0], q[0], SAME) && near(p[1], q[1], SAME);
        let heights = self.heights();
        let between = |y: &&f64| **y > top + SAME && **y < low - SAME;
        let is_bitten = |flange: &[f64; 2]| {
            let all = v.lines.iter().chain(&v.dashed);
            let mut its = all.filter(|l| same(span(l), *flange));
            its.any(|l| heights.iter().filter(between).any(|y| level(l, *y)))
        };
        let flanges: Vec<[f64; 2]> = at(top).collect();
        let both = flanges.len() == at(low).count()
            && flanges.iter().all(|f| at(low).any(|g| same(g, *f)));
        let farther = |p: &P| p[1] < top - SAME || p[1] > low + SAME;
        let other = v.lines.iter().any(|(a, b)| farther(a) || farther(b));
        if other || flanges.is_empty() || !both || !flanges.iter().all(is_bitten) {
            return None;
        }
        let of_bite = |l: &Line| {
            let here = flanges.iter().any(|f| same(span(l), *f));
            here && heights.iter().chain(&[top, low]).any(|y| level(l, *y))
        };
        let [up, down] = [-self.radius, self.radius].map(|r| self.axis[1] + r);
        // The faces go out to the rim again.
        let longer = |p: P| match p {
            [x, y] if near(y, top, SAME) => [x, up],
            [x, y] if near(y, low, SAME) => [x, down],
            p => p,
        };
        let is_face = |(a, b): &Line| near(a[0], b[0], SAME);
        let kept = v.lines.iter().filter(|l| !of_bite(l));
        let mut lines: Vec<Line> = kept
            .map(|l| {
                if is_face(l) {
                    (longer(l.0), longer(l.1))
                } else {
                    *l
                }
            })
            .collect();
        lines.extend(
            flanges
                .iter()
                .flat_map(|[a, b]| [up, down].map(|y| ([*a, y], [*b, y]))),
        );
        let dashed = v.dashed.iter().filter(|l| !of_bite(l)).copied().collect();
        Some(View {
            had_hidden: !v.dashed.is_empty(),
            ..with(v, lines, &[], dashed)
        })
    }
}

/// The same view with other edges.
fn with(v: &View, lines: Vec<Line>, arcs: &[Arc], dashed: Vec<Line>) -> View {
    View {
        dashed,
        dashed_arcs: v.dashed_arcs.clone(),
        middles: v.middles.clone(),
        axes: v.axes.clone(),
        role: v.role,
        ..View::new(lines, arcs)
    }
}

/// The views of a turned part as they were before the bites at its rim were cut, and whether nothing of the rim is missing. None when
/// there are no such bites, or when the views do not say clearly what they cut.
pub fn before_the_bites(views: &[View]) -> Option<(Vec<View>, bool)> {
    let rims: Vec<Option<Rim>> = views.iter().map(Rim::new).collect();
    let (n, rim) = rims
        .iter()
        .enumerate()
        .find_map(|(n, r)| Some((n, r.as_ref()?)))?;
    let ends = [views[n].y0, views[n].y1];
    let made = views.iter().zip(&rims).map(|(v, r)| match r {
        Some(r) => Some(r.end(v)),
        None if v.arcs.is_empty() => rim.side(v, ends),
        None => Some(v.clone()),
    });
    let closed = rims.iter().flatten().all(|r| r.closed);
    Some((made.collect::<Option<Vec<View>>>()?, closed))
}
