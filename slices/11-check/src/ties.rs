//! What a size on the sheet says about the part: an equation between the places of the part that it stands at. The places are
//! found on the page, where the view of the part was laid, and by nothing that the part says about its own sizes.
//! Provenance: original code, after the idea of issue #323 of this repository.

use crate::geo::P2;
use crate::given::{Kind, Look, Place, Size};
use crate::model::{Form, Model, minus, value};

/// One equation: the sum `form` of unknowns is `rhs`.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub form: Form,
    pub rhs: f64,
    /// The size that says so, by its number.
    pub size: usize,
    /// How far the sum moves when the size moves by one: 1, and 2 where a radius is written for a way across.
    pub per: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tie {
    Rows(Vec<Row>),
    /// The part has nothing where the size stands.
    NoPlace,
    /// A letter stands there and no number.
    NoNumber,
    /// Its dimension line runs aslant: not counted yet.
    Aslant,
    /// The check has no word for what it stands at.
    NoWord,
    /// Its view was not laid, or is a detail: not counted.
    NoView,
}

/// Where a place along an axis of the room lies on the page: (0 for across the page and 1 for down it, the place there).
/// None: the view looks along that axis.
pub fn on_page(look: &Look, at: P2, axis: usize, v: f64) -> Option<(usize, f64)> {
    let (right, up) = (look.frame.right[axis.min(2)], look.frame.up[axis.min(2)]);
    if right.abs() > 0.5 {
        Some((0, look.put(at, [v * right, 0.0])[0]))
    } else if up.abs() > 0.5 {
        Some((1, at[1] - look.scale * v * up))
    } else {
        None
    }
}

/// The axis of the room that runs across the page (0) or down it (1) in this view, and the one that the eye looks along.
fn axes(look: &Look) -> ([usize; 2], usize) {
    let of = |w: [f64; 3]| (0..3).find(|&k| w[k].abs() > 0.5).unwrap_or(0);
    let (r, u) = (of(look.frame.right), of(look.frame.up));
    ([r, u], 3 - r - u)
}

/// The middle of a circle of the part on the page, or none when this view does not look along its axis.
fn middle(model: &Model, x: &[f64], circle: usize, look: &Look, at: P2) -> Option<P2> {
    let c = model.circles.get(circle)?;
    let (_, eye) = axes(look);
    if c.axis != eye {
        return None;
    }
    let (i, j) = crate::geo::across(c.axis);
    let mut p = [0.0; 2];
    for (axis, form) in [(i, &c.middle[0]), (j, &c.middle[1])] {
        let (which, place) = on_page(look, at, axis, value(form, x))?;
        p[which] = place;
    }
    Some(p)
}

/// The round of the part that a view shows at this place of the page with this radius, both in points.
pub fn round_at(
    model: &Model,
    x: &[f64],
    look: &Look,
    at: P2,
    m: P2,
    radius: f64,
    near: f64,
) -> Option<usize> {
    let fits = |c: usize| {
        middle(model, x, c, look, at).is_some_and(|p| (p[0] - m[0]).hypot(p[1] - m[1]) <= near)
    };
    (0..model.circles.len()).find(|&c| {
        fits(c) && (value(&model.circles[c].radius, x) * look.scale - radius).abs() <= near
    })
}

/// The equations of one size. `x`: the values of the unknowns; `at`: where its view was laid; `near`: in points.
pub fn tie(
    size: &Size,
    number: usize,
    model: &Model,
    x: &[f64],
    look: &Look,
    at: Option<P2>,
    near: f64,
) -> Tie {
    let (Some(at), Some(said)) = (at, size.value) else {
        return if size.value.is_none() {
            Tie::NoNumber
        } else {
            Tie::NoView
        };
    };
    let row = |form: Form, rhs: f64| Row {
        form,
        rhs,
        size: number,
        per: 1.0,
    };
    match size.place {
        Place::Between { from, to, line } => {
            let (dx, dy) = (
                (line[1][0] - line[0][0]).abs(),
                (line[1][1] - line[0][1]).abs(),
            );
            let which = if dy <= 0.02 * dx {
                0
            } else if dx <= 0.02 * dy {
                1
            } else {
                return Tie::Aslant;
            };
            let axis = axes(look).0[which];
            let at_place = |p: f64| -> Vec<(usize, f64)> {
                let found = model
                    .stations
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.axis == axis);
                found
                    .filter_map(|(n, s)| {
                        on_page(look, at, axis, value(&s.form, x))
                            .map(|(_, place)| (n, (place - p).abs()))
                    })
                    .filter(|f| f.1 <= near)
                    .collect()
            };
            // Of all pairs of places that lie there, the one that needs the fewest unknowns: a diameter across a round is one.
            let mut best: Option<(usize, f64, Form)> = None;
            for (a, off_a) in at_place(from[which]) {
                for (b, off_b) in at_place(to[which]) {
                    let (sa, sb) = (&model.stations[a], &model.stations[b]);
                    let form = if value(&sb.form, x) >= value(&sa.form, x) {
                        minus(&sb.form, &sa.form)
                    } else {
                        minus(&sa.form, &sb.form)
                    };
                    if form.is_empty() {
                        continue;
                    }
                    if best.as_ref().is_none_or(|(n, off, _)| {
                        form.len() < *n || (form.len() == *n && off_a + off_b < *off - 1e-9)
                    }) {
                        best = Some((form.len(), off_a + off_b, form));
                    }
                }
            }
            best.map_or(Tie::NoPlace, |(_, _, form)| {
                Tie::Rows(vec![row(form, said)])
            })
        }
        Place::NoWord => Tie::NoWord,
        Place::Thick => {
            let eye = axes(look).1;
            let along = model.stations.iter().filter(|s| s.axis == eye);
            let mut all: Vec<&Form> = along.map(|s| &s.form).collect();
            all.sort_by(|a, b| value(a, x).total_cmp(&value(b, x)));
            match (all.first(), all.last()) {
                (Some(low), Some(high)) => Tie::Rows(vec![row(minus(high, low), said)]),
                _ => Tie::NoPlace,
            }
        }
        Place::Round { middle: m, radius } => {
            let found = round_at(model, x, look, at, m, radius, near);
            let times =
                |form: &Form, k: f64| form.iter().map(|&(i, n)| (i, n * k)).collect::<Form>();
            match (found.map(|c| &model.circles[c]), size.kind) {
                (Some(c), Kind::Depth) => match &c.ends {
                    Some([begin, end]) if value(end, x) >= value(begin, x) => {
                        Tie::Rows(vec![row(minus(end, begin), said)])
                    }
                    Some([begin, end]) => Tie::Rows(vec![row(minus(begin, end), said)]),
                    None => Tie::NoPlace,
                },
                (Some(c), Kind::Radius) => Tie::Rows(vec![row(c.radius.clone(), said)]),
                (Some(c), _) => Tie::Rows(vec![row(times(&c.radius, 2.0), said)]),
                (None, Kind::Depth) => Tie::NoPlace,
                (None, kind) => {
                    // A circle that is only drawn, with rounds on it: across from each other they are as far apart as it is wide.
                    let on: Vec<(usize, P2)> = (0..model.circles.len())
                        .filter(|&c| model.circles[c].whole)
                        .filter_map(|c| middle(model, x, c, look, at).map(|p| (c, p)))
                        .filter(|(_, p)| ((p[0] - m[0]).hypot(p[1] - m[1]) - radius).abs() <= near)
                        .collect();
                    let mut rows = Vec::new();
                    let per = if kind == Kind::Radius { 2.0 } else { 1.0 };
                    for &(c, p) in &on {
                        for which in 0..2 {
                            // A round that lies straight beside or above the middle of the circle: half its width from a middle there.
                            if (p[1 - which] - m[1 - which]).abs() > near
                                || ((p[which] - m[which]).abs() - radius).abs() > near
                            {
                                continue;
                            }
                            let (i, j) = crate::geo::across(model.circles[c].axis);
                            let axis = axes(look).0[which];
                            let own = if axis == i {
                                &model.circles[c].middle[0]
                            } else if axis == j {
                                &model.circles[c].middle[1]
                            } else {
                                continue;
                            };
                            let heart = model
                                .stations
                                .iter()
                                .filter(|s| s.axis == axis && !s.side)
                                .find(|s| {
                                    on_page(look, at, axis, value(&s.form, x))
                                        .is_some_and(|(_, place)| (place - m[which]).abs() <= near)
                                });
                            if let Some(heart) = heart {
                                let form = if value(own, x) >= value(&heart.form, x) {
                                    minus(own, &heart.form)
                                } else {
                                    minus(&heart.form, own)
                                };
                                rows.push(Row {
                                    per,
                                    ..row(times(&form, 2.0), per * said)
                                });
                            }
                        }
                    }
                    if rows.is_empty() {
                        Tie::NoPlace
                    } else {
                        Tie::Rows(rows)
                    }
                }
            }
        }
    }
}
