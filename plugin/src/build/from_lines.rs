//! A length or a round as the lines of the drawing show it, when their scale is sure, and by how much it can be off (#201).
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::about::{ends, middle};
use super::lack::{COARSE, Lack, Lines};
use super::page::{Arc, P, View};
use super::sure_scale::Scale;
use crate::file::Kind;
use std::f64::consts::PI;

impl Lack {
    /// What the lines measure for it. Each kind stands here by its name, so that a new one cannot forget to say it.
    pub fn measured(&mut self) -> Option<&mut Lines> {
        match self {
            Lack::Lines(l) | Lack::Drill(_, l) | Lack::Point(_, l) | Lack::Round(_, l) => Some(l),
            Lack::Middle(_)
            | Lack::Diagonal(_)
            | Lack::Equal(..)
            | Lack::Chamfers(..)
            | Lack::Not(_) => None,
        }
    }
}

/// `part`: from where to where. None for all of the view.
pub fn length(v: &View, k: usize, part: Option<P>, scale: &Scale) -> Result<Lack, String> {
    let [from, at] = part.unwrap_or(ends(v, k));
    let way = match part {
        None => [
            "from the left to the right of",
            "from the top to the bottom of",
        ],
        Some(_) => ["from left to right in", "up and down in"],
    };
    let mut points = [middle(v); 2];
    (points[0][k], points[1][k]) = (from, at);
    let [mm, off] = measured(v, k, (at - from).abs(), scale)?;
    Ok(Lack::Lines(Lines {
        points: points.to_vec(),
        mm,
        off,
        way: format!("{} {}", way[k], v.called()),
        width: None,
        more: String::new(),
    }))
}

/// How large a round is, with three marks spread over it. A size of the view proves the scale both ways. Not so in the view of a
/// turned part from its `side`, which has no circle: a round is measured up and down there.
pub fn round(v: &View, arc: &Arc, scale: &Scale, side: bool) -> Result<Lack, String> {
    let (kind, long) = if arc.whole() {
        (Kind::Diameter, 2.0 * arc.radius)
    } else {
        (Kind::Radius, arc.radius)
    };
    let k = usize::from(side || matches!(scale, Scale::Sure(s) if !s.runs(0)));
    // The less of its circle an arc shows, the more its radius is off for the same slip of its ends, as in alike.rs.
    let shown = (arc.sweep.min(PI) / 2.0).sin();
    let [mm, off] = measured(v, k, long, scale).and_then(|[mm, off]| fine([mm, off / shown]))?;
    Ok(Lack::Round(kind, on_round(v, arc, [mm, off])))
}

/// A round of this radius or diameter and its error, in mm, with no width and no more words.
pub fn on_round(v: &View, arc: &Arc, [mm, off]: [f64; 2]) -> Lines {
    let mark = |share: f64| arc.at(arc.sweep * share);
    Lines {
        points: [0.1, 0.45, 0.8].map(mark).to_vec(),
        mm,
        off,
        way: format!("in {}", v.called()),
        width: None,
        more: String::new(),
    }
}

fn measured(v: &View, k: usize, points: f64, scale: &Scale) -> Result<[f64; 2], String> {
    let sure = match scale {
        Scale::Sure(s) if s.runs(k) => s,
        Scale::Sure(_) => return Err(format!("no size of {} runs this way", v.called())),
        Scale::Unknown(why) | Scale::Wrong(why) => return Err(why.clone()),
    };
    fine(sure.measure(k, points))
}

fn fine([mm, off]: [f64; 2]) -> Result<[f64; 2], String> {
    if off > COARSE {
        return Err("the drawing is too small to measure on it".into());
    }
    Ok([mm, off])
}
