//! The outline of a feature as the check takes it (slices/11-check): corners that may be round, or a circle.
//! Provenance: original code; plane geometry.

use crate::again_num::{SAME, Two, sum, times};
use crate::again_part::Reader;
use crate::model::{Curve, Feature, Spot};
use pdf2sc_check::part::{Corner, Num};

/// A closed row of lines and arcs, or one circle.
pub enum Loop {
    Corners(Vec<Corner>),
    Circle(Two, Num),
}

impl Reader<'_> {
    /// A place across the axis of the feature, the lower axis first. On the plane XZ a sketch counts z downwards.
    fn spot(&self, spot: &Spot, axis: usize) -> Option<Two> {
        let up = self.sizes.num(&spot[1])?;
        let up = if axis == 1 { times(&up, -1.0) } else { up };
        Some([self.sizes.num(&spot[0])?, up])
    }

    /// The corners that an arc rounds: one for a quarter, two for a half. The arc has to begin and end along the axes.
    fn rounded(&self, [c, p, q]: [&Two; 3], way: f64) -> Option<Vec<Corner>> {
        let off = |a: &Two| [0, 1].map(|k| self.at(&a[k]) - self.at(&c[k]));
        let (u, v) = (off(p), off(q));
        let along = usize::from(u[0].abs() < SAME);
        let radius = times(&sum(&p[along], -1.0, &c[along]), u[along].signum());
        if u[1 - along].abs() > SAME || self.at(&radius) < SAME {
            return None;
        }
        let corner = |at: Two| Corner {
            at,
            round: radius.clone(),
        };
        let turn = (u[0] * v[1] - u[1] * v[0]) * way;
        let r = self.at(&radius);
        if (u[0] * v[0] + u[1] * v[1]).abs() < SAME * r && turn > 0.0 {
            let at = [0, 1].map(|k| sum(&sum(&p[k], 1.0, &q[k]), -1.0, &c[k]));
            return Some(vec![corner(at)]);
        }
        if (u[0] + v[0]).abs() > SAME || (u[1] + v[1]).abs() > SAME {
            return None;
        }
        // Half around: past the middle of the arc.
        let past = [-u[1] * way, u[0] * way][1 - along].signum();
        let out = |from: &Two| {
            let mut at = from.clone();
            at[1 - along] = sum(&c[1 - along], past, &radius);
            corner(at)
        };
        Some(vec![out(p), out(q)])
    }

    pub fn loops(&self, feature: &Feature) -> Option<Vec<Loop>> {
        let axis = feature.axis;
        let flip = if axis == 1 { -1.0 } else { 1.0 };
        let meet = |a: &Two, b: &Two| self.same(&a[0], &b[0]) && self.same(&a[1], &b[1]);
        let mut out = Vec::new();
        // Of the row that is open: where it began, where it is, its corners, whether it began and now ends with an arc.
        let mut open: Option<(Two, Two, Vec<Corner>, bool, bool)> = None;
        for curve in &feature.curves {
            let (from, to, arc) = match curve {
                Curve::Circle { centre, diameter } => {
                    let circle = (self.spot(centre, axis)?, self.sizes.num(diameter)?);
                    out.push(Loop::Circle(circle.0, circle.1));
                    continue;
                }
                Curve::Line(p, q) => (self.spot(p, axis)?, self.spot(q, axis)?, None),
                Curve::Arc {
                    centre,
                    from,
                    to,
                    clockwise,
                } => {
                    let c = self.spot(centre, axis)?;
                    let (p, q) = (self.spot(from, axis)?, self.spot(to, axis)?);
                    let way = if *clockwise { -flip } else { flip };
                    let corners = self.rounded([&c, &p, &q], way)?;
                    (p, q, Some(corners))
                }
            };
            let is_arc = arc.is_some();
            let row =
                open.get_or_insert_with(|| (from.clone(), from.clone(), Vec::new(), is_arc, false));
            if !meet(&row.1, &from) {
                return None;
            }
            match arc {
                Some(corners) => row.2.extend(corners),
                // Where an arc ends, no corner stands.
                None if !row.4 => row.2.push(Corner {
                    at: from,
                    round: Num::fixed(0.0),
                }),
                None => {}
            }
            (row.1, row.4) = (to, is_arc);
            if meet(&row.0, &row.1) {
                let (_, _, mut corners, first, last) = open.take()?;
                if last && !first {
                    corners.remove(0);
                }
                out.push(Loop::Corners(corners));
            }
        }
        open.is_none().then_some(out)
    }
}
