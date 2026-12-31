//! The profile of a turned part in true size: straight sides from corner to corner, and the corners that are round (#377).
//! Provenance: original code; plane geometry.

use super::corners::{Side, Spot};
use super::num::Num;
use super::{Res, stop};

/// mm: two places that are one.
const SAME: f64 = 1e-6;

/// A round corner of the profile, as the side view shows it above the axis.
#[derive(Clone)]
pub struct Bend {
    /// On the page: the corner that would be there without the round.
    pub corner: [f64; 2],
    /// To which side of the corner along the axis the round begins (1 is right), and to which side across it (1 is away from the
    /// axis). So a round at a shoulder and one at an edge are told apart.
    pub way: [f64; 2],
    pub radius: Num,
}

fn same(a: &Spot, b: &Spot) -> bool {
    (0..2).all(|k| (a[k].value - b[k].value).abs() < SAME)
}

/// Straight sides from place to place, without those that have no length, and one side for two that go on
/// in the same direction.
pub fn polygon(places: Vec<Spot>) -> Vec<Side> {
    let mut all: Vec<Spot> = Vec::new();
    for p in places {
        if all.last().is_some_and(|q| same(q, &p)) {
            continue;
        }
        let on = |k: usize, n: &[Spot]| n[0][k] == n[1][k] && n[1][k] == p[k];
        if all.len() > 1 && (0..2).any(|k| on(k, &all[all.len() - 2..])) {
            all.pop();
        }
        all.push(p);
    }
    if all.len() > 1 && same(&all[0], &all[all.len() - 1]) {
        all.pop();
    }
    let next = |i: usize| all[(i + 1) % all.len()].clone();
    (0..all.len())
        .map(|i| Side::Line(all[i].clone(), next(i)))
        .collect()
}

/// The corners of a part that are round, each with its true place, and whether a profile has it.
pub struct Bends {
    all: Vec<(Spot, Bend, bool)>,
}

/// One corner of a profile: where its side comes to, its round, and where the next side begins.
struct Turned {
    from: Spot,
    arc: Option<Side>,
    to: Spot,
}

impl Bends {
    /// `place`: the true place of a corner of the page, along the axis and away from it.
    pub fn new(bends: &[Bend], place: impl Fn([f64; 2]) -> Res<Spot>) -> Res<Self> {
        let all = bends
            .iter()
            .map(|b| Ok((place(b.corner)?, b.clone(), false)));
        Ok(Bends {
            all: all.collect::<Res<_>>()?,
        })
    }

    /// The straight sides of a profile with its round corners. The mouth of a hollow can be rounded to the outside: then its side at
    /// the face of the part begins farther away from the axis.
    pub fn on(&mut self, sides: Vec<Side>, hollow: bool) -> Res<Vec<Side>> {
        let lines: Vec<(Spot, Spot)> = sides
            .into_iter()
            .filter_map(|s| match s {
                Side::Line(p, q) => Some((p, q)),
                _ => None,
            })
            .collect();
        let n = lines.len();
        let mut corners = Vec::new();
        for i in 0..n {
            corners.push(self.corner(&lines[(i + n - 1) % n], &lines[i], hollow)?);
        }
        let mut out = Vec::new();
        for (i, (p, q)) in lines.iter().enumerate() {
            let (here, next) = (&corners[i], &corners[(i + 1) % n]);
            out.extend(here.arc.clone());
            let (a, b) = (&here.to, &next.from);
            if same(a, b) {
                continue;
            }
            let along = |k: usize| (q[k].value - p[k].value) * (b[k].value - a[k].value);
            let is_round = here.arc.is_some() || next.arc.is_some();
            let turns = is_round && along(0) + along(1) <= 0.0;
            if turns {
                return Err(stop("round edges that have no room beside each other", ""));
            }
            out.push(Side::Line(a.clone(), b.clone()));
        }
        Ok(out)
    }

    fn corner(&mut self, before: &(Spot, Spot), after: &(Spot, Spot), hollow: bool) -> Res<Turned> {
        let at = &after.0;
        let Some((_, bend, done)) = self.all.iter_mut().find(|b| !b.2 && same(&b.0, at)) else {
            return Ok(Turned {
                from: at.clone(),
                arc: None,
                to: at.clone(),
            });
        };
        let level = |l: &(Spot, Spot)| (l.0[1].value - l.1[1].value).abs() < SAME;
        let upright = |l: &(Spot, Spot)| (l.0[0].value - l.1[0].value).abs() < SAME;
        let (wall, face) = match (level(before), upright(after), upright(before), level(after)) {
            (true, true, ..) => (&before.0, &after.1),
            (_, _, true, true) => (&after.1, &before.0),
            _ => return Err(stop("a round edge between sides that are not square", "")),
        };
        // The other ends of its two sides have to lie where the round goes to, or the drawing means another corner.
        let ahead = [0, 1].map(|k| ([wall, face][k][k].value - at[k].value) * bend.way[k] > 0.0);
        if !ahead[0] || !(ahead[1] || hollow && bend.way[1] > 0.0) {
            return Err(stop(
                "a round edge that goes to another side than its corner",
                "",
            ));
        }
        *done = true;
        let off = |k: usize| at[k].add(&bend.radius.times(bend.way[k]));
        let begin = [[off(0), at[1].clone()], [at[0].clone(), off(1)]];
        let centre = [off(0), off(1)];
        let [on_wall, on_face] = begin;
        let (from, to) = if level(before) {
            (on_wall, on_face)
        } else {
            (on_face, on_wall)
        };
        let beside = |p: &Spot, k: usize| p[k].value - centre[k].value;
        let cross = beside(&from, 0) * beside(&to, 1) - beside(&from, 1) * beside(&to, 0);
        let arc = Side::Arc(centre, from.clone(), to.clone(), cross < 0.0);
        Ok(Turned {
            from,
            arc: Some(arc),
            to,
        })
    }

    /// Every round of the drawing has to be in a profile now. Gives them in words.
    pub fn told(&self) -> Res<Vec<String>> {
        if self.all.iter().any(|b| !b.2) {
            return Err(stop("a round edge that is at no corner of the part", ""));
        }
        let mut out: Vec<(String, usize)> = Vec::new();
        for (_, bend, _) in &self.all {
            let radius = bend.radius.text();
            match out.iter_mut().find(|o| o.0 == radius) {
                Some(o) => o.1 += 1,
                None => out.push((radius, 1)),
            }
        }
        let edges = |n: usize| if n == 1 { "edge" } else { "edges" };
        let each = |(radius, n): (String, usize)| {
            format!("{n} round {} with the radius {radius}", edges(n))
        };
        Ok(out.into_iter().map(each).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, r: f64) -> Spot {
        [Num::plain(x), Num::plain(r)]
    }

    fn bend(corner: [f64; 2], way: [f64; 2], radius: f64) -> Bend {
        Bend {
            corner,
            way,
            radius: Num::plain(radius),
        }
    }

    /// In these tests the page is the part.
    fn rounded(places: &[[f64; 2]], bends: &[Bend], hollow: bool) -> Res<Vec<Side>> {
        let mut all = Bends::new(bends, |p| Ok(at(p[0], p[1])))?;
        let out = all.on(
            polygon(places.iter().map(|p| at(p[0], p[1])).collect()),
            hollow,
        )?;
        all.told()?;
        Ok(out)
    }

    /// Its area, by Green: each arc is a quarter.
    fn area(sides: &[Side]) -> f64 {
        let cross = |p: &Spot, q: &Spot| p[0].value * q[1].value - p[1].value * q[0].value;
        let each = |s: &Side| match s {
            Side::Line(p, q) => cross(p, q) / 2.0,
            Side::Arc(c, p, q, clockwise) => {
                let r = (p[0].value - c[0].value).hypot(p[1].value - c[1].value);
                let bow = (std::f64::consts::PI / 4.0 - 0.5) * r * r;
                cross(p, q) / 2.0 + if *clockwise { -bow } else { bow }
            }
            Side::Circle(..) => 0.0,
        };
        sides.iter().map(each).sum::<f64>().abs()
    }

    const DISC: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 20.0], [10.0, 20.0], [10.0, 0.0]];
    const GONE: f64 = 1.0 - std::f64::consts::FRAC_PI_4;

    #[test]
    fn an_edge_loses_its_corner_and_a_shoulder_gets_one() {
        let edge = rounded(&DISC, &[bend([10.0, 20.0], [-1.0, -1.0], 3.0)], false).unwrap();
        assert!((area(&edge) - (200.0 - 9.0 * GONE)).abs() < 1e-9);
        let steps = [
            [0.0, 0.0],
            [0.0, 10.0],
            [8.0, 10.0],
            [8.0, 20.0],
            [12.0, 20.0],
            [12.0, 0.0],
        ];
        let shoulder = rounded(&steps, &[bend([8.0, 10.0], [-1.0, 1.0], 3.0)], false).unwrap();
        assert!((area(&shoulder) - (160.0 + 9.0 * GONE)).abs() < 1e-9);
        // The arc of the one is no arc of the other.
        assert!(rounded(&steps, &[bend([8.0, 10.0], [-1.0, -1.0], 3.0)], false).is_err());
        assert!(rounded(&DISC, &[bend([10.0, 20.0], [-1.0, 1.0], 3.0)], false).is_err());
    }

    #[test]
    fn a_whole_end_can_be_round_and_a_mouth_opens_to_the_outside() {
        let end = rounded(&DISC, &[bend([10.0, 20.0], [-1.0, -1.0], 10.0)], false).unwrap();
        assert!((area(&end) - (200.0 - 100.0 * GONE)).abs() < 1e-9);
        let mouth = rounded(&DISC, &[bend([10.0, 20.0], [-1.0, 1.0], 3.0)], true).unwrap();
        assert!((area(&mouth) - (200.0 + 9.0 * GONE)).abs() < 1e-9);
    }

    #[test]
    fn rounds_without_room_or_without_a_corner_are_a_question() {
        let both = |r: f64| {
            let two = [[0.0, 20.0], [10.0, 20.0]]
                .map(|c| bend(c, [if c[0] > 0.0 { -1.0 } else { 1.0 }, -1.0], r));
            rounded(&DISC, &two, false)
        };
        assert_eq!(both(5.0).unwrap().len(), 5, "two arcs meet in the middle");
        assert!(both(6.0).is_err());
        assert!(rounded(&DISC, &[bend([5.0, 20.0], [-1.0, -1.0], 1.0)], false).is_err());
    }
}
