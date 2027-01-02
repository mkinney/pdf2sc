//! A round that a file holds in pieces (#90): short strokes and arcs that go on from end to end and lie on one circle are
//! one arc, and a whole circle when they come back to where they began. A polygon is none: its sides are seen to be
//! straight. In points of the page.
//! Provenance: original code; the circle through many points is Kasa's least squares, a sum that is solved directly.

use super::page::{Arc, Group, P, dist};
use std::collections::{BTreeMap, VecDeque};
use std::f64::consts::{PI, TAU};

/// One piece ends where the next one begins.
pub(super) const MEET: f64 = 0.05;
/// How far a place may be from the circle: places that are rounded to a grid of up to 0.12, and the curve between them.
const OFF: f64 = 0.11;
/// The same as a share of the radius, for very small rounds.
const SHARE: f64 = 0.05;
/// But a grid of 0.1 puts a place up to 0.07 beside its round, however small that is (#201).
const GRID: f64 = 0.08;
/// How far the middle of a stroke may be from the round that it stands for. More can be seen on paper: that is a side.
const FLAT: f64 = 0.06;
/// So many strokes that turn by less than this from one to the next, in radians (some 16 degrees), are a round however large it is: no
/// polygon on a drawing has so many sides.
const MANY: usize = 20;
const STEP: f64 = 0.28;
/// And so many of them, about equally long, follow each other without an arc between them: fewer are flats on a round (#655).
const ROW: usize = 5;
/// Radians: what turns by less goes straight on, as the two halves of a side do.
const STRAIGHT: f64 = 0.005;
/// A longer stroke is a side, unless one that is as long goes on from it by such a step.
const LONG: f64 = 8.0;
/// Points: the ends of very short strokes are told apart as far as this.
const TIGHT: f64 = 0.012;
/// Fewer pieces say nothing, and so does a smaller turn (in radians). An arc among strokes stands for strokes itself.
const LEAST: usize = 5;
const ARC: usize = 2;
const TURN: f64 = 0.3;
/// Radians: strokes alone that turn by more from one to the next are the sides of a hexagon, however small it is drawn (#78).
const CORNER: f64 = 0.9;

struct Piece {
    ends: [P; 2],
    arc: Option<Arc>,
}

impl Piece {
    fn long(&self) -> f64 {
        dist(self.ends[0], self.ends[1])
    }

    /// The way in which it leaves itself at one of its ends, as a vector of length 1.
    fn leaves(&self, side: usize) -> P {
        if let Some(arc) = self.arc {
            let (sin, cos) = (arc.from + if side == 1 { arc.sweep } else { 0.0 }).sin_cos();
            return if side == 1 { [-sin, cos] } else { [sin, -cos] };
        }
        let (a, b, long) = (self.ends[1 - side], self.ends[side], self.long().max(1e-9));
        [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
    }

    /// By how much a line turns, in radians, that leaves this piece at one end and goes on into another one.
    fn turn(&self, side: usize, next: &Piece, into: usize) -> f64 {
        let (u, v) = (self.leaves(side), next.leaves(into));
        (-u[0] * v[0] - u[1] * v[1]).clamp(-1.0, 1.0).acos()
    }

    /// Whether another piece can be the next one of the same round: a step of it, or an arc of the same circle.
    fn goes_on(&self, side: usize, next: &Piece, into: usize) -> bool {
        let steps = match (self.arc, next.arc) {
            (Some(a), Some(b)) => {
                dist(a.centre, b.centre) < 0.3 && (a.radius - b.radius).abs() < 0.1
            }
            (None, None) => {
                let (a, b) = (self.long(), next.long());
                a.max(b) <= 1.1 * a.min(b) + 0.2
            }
            (Some(arc), None) => next.long() <= STEP * arc.radius,
            (None, Some(arc)) => self.long() <= STEP * arc.radius,
        };
        steps && self.turn(side, next, into) <= STEP
    }

    /// Whether another stroke goes on from this one as the next step of a large round, and not as the other half of a side.
    fn steps_on(&self, side: usize, next: &Piece, into: usize) -> bool {
        next.arc.is_none()
            && self.goes_on(side, next, into)
            && self.turn(side, next, into) >= STRAIGHT
    }

    /// Places on it from one end to the other, without the first.
    fn way(&self, back: bool) -> Vec<P> {
        let Some(arc) = self.arc else {
            return vec![self.ends[usize::from(!back)]];
        };
        let n = (arc.sweep / 0.2).ceil().max(1.0) as u32;
        let share = |i: u32| f64::from(if back { n - i } else { i }) / f64::from(n);
        (1..=n).map(|i| arc.at(arc.sweep * share(i))).collect()
    }
}

/// Places that are one get one number.
#[derive(Default)]
pub(super) struct Nodes {
    cells: BTreeMap<(i64, i64), Vec<usize>>,
    pub(super) at: Vec<P>,
}

impl Nodes {
    pub(super) fn number(&mut self, p: P) -> usize {
        self.within(p, MEET)
    }

    /// The nearest place that is no farther than this.
    fn within(&mut self, p: P, meet: f64) -> usize {
        let cell = p.map(|v| (v / MEET).floor() as i64);
        let mut best = (meet, None);
        for x in cell[0] - 1..=cell[0] + 1 {
            for y in cell[1] - 1..=cell[1] + 1 {
                for i in self.cells.get(&(x, y)).into_iter().flatten() {
                    let far = dist(self.at[*i], p);
                    if far < best.0 {
                        best = (far, Some(*i));
                    }
                }
            }
        }
        if let Some(i) = best.1 {
            return i;
        }
        self.at.push(p);
        let i = self.at.len() - 1;
        self.cells.entry((cell[0], cell[1])).or_default().push(i);
        i
    }
}

/// The circle that fits these places best: its middle and radius.
pub(super) fn fit(points: &[P]) -> Option<(P, f64)> {
    let n = points.len() as f64;
    let mean = |k: usize| points.iter().map(|p| p[k]).sum::<f64>() / n;
    let m = [mean(0), mean(1)];
    let (mut uu, mut vv, mut uv, mut uz, mut vz) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let (u, v) = (p[0] - m[0], p[1] - m[1]);
        let z = u * u + v * v;
        (uu, vv, uv) = (uu + u * u, vv + v * v, uv + u * v);
        (uz, vz) = (uz + u * z, vz + v * z);
    }
    let d = 2.0 * (uu * vv - uv * uv);
    if d <= 1e-9 {
        return None;
    }
    let (a, b) = ((uz * vv - vz * uv) / d, (vz * uu - uz * uv) / d);
    let radius = (a * a + b * b + (uu + vv) / n).sqrt();
    Some(([m[0] + a, m[1] + b], radius))
}

/// A stroke that is longer than this is much longer than one of that length.
fn much(long: f64) -> f64 {
    1.5 * long + 0.2
}

/// Which pieces of a chain are strokes in a row of steps. `long`: how long each stroke is, nothing for an arc. `closed`: the last piece
/// goes on into the first one.
fn in_row(long: &[Option<f64>], closed: bool) -> Vec<bool> {
    let n = long.len();
    let alike = |a: f64, k: usize| long[k].is_some_and(|b| a.max(b) <= much(a.min(b)));
    let row = |i: usize| {
        let Some(mine) = long[i] else {
            return false;
        };
        let on = (1..ROW.min(n)).map(|d| (i + d < n || closed).then_some((i + d) % n));
        let back = (1..ROW.min(n)).map(|d| (i >= d || closed).then_some((i + n - d) % n));
        let on = on.map_while(|k| k.filter(|k| alike(mine, *k))).count();
        let back = back.map_while(|k| k.filter(|k| alike(mine, *k))).count();
        // Of a short closed chain both ways can meet the same strokes.
        (1 + on + back).min(n) >= ROW
    };
    (0..n).map(row).collect()
}

/// The one arc that these places in their order stand for. `strokes`: how long each is, and whether it is in a row of steps.
fn round(points: &[P], strokes: &[(f64, bool)]) -> Option<Arc> {
    let (centre, radius) = fit(points)?;
    let off = OFF.min(GRID.max(SHARE * radius));
    let near = |p: &P| (dist(*p, centre) - radius).abs() <= off;
    // An arc among them counts for the steps that it stands for.
    let steps = points.len() > MANY;
    let flat = |(long, in_row): &(f64, bool)| {
        steps && *in_row && *long <= STEP * radius || long * long / (8.0 * radius) <= FLAT
    };
    if !points.iter().all(near) || !strokes.iter().all(flat) {
        return None;
    }
    let angle = |p: &P| (p[1] - centre[1]).atan2(p[0] - centre[0]);
    // It has to go on in one direction; the grid may turn a step back a little.
    let (mut turn, mut least, mut most) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut back = [0.0_f64; 2];
    for pair in points.windows(2) {
        turn += (angle(&pair[1]) - angle(&pair[0]) + PI).rem_euclid(TAU) - PI;
        (least, most) = (least.min(turn), most.max(turn));
        back = [back[0].max(most - turn), back[1].max(turn - least)];
    }
    if turn.abs() < TURN || back[usize::from(turn < 0.0)] > 2.0 * OFF / radius {
        return None;
    }
    if points.len() == strokes.len() + 1 && turn.abs() > CORNER * strokes.len() as f64 {
        return None;
    }
    // Steps as short as the file rounds its places show a round only when it bends by more than they are off.
    let bend = radius * (1.0 - (turn.abs().min(TAU) / 2.0).cos());
    if strokes.iter().any(|(long, _)| *long < MEET) && bend < 2.0 * GRID {
        return None;
    }
    let (first, last) = (points.first()?, points.last()?);
    let whole = dist(*first, *last) < MEET && turn.abs() > TAU - TURN;
    Some(Arc {
        centre,
        radius,
        from: angle(if turn > 0.0 { first } else { last }),
        sweep: if whole { TAU } else { turn.abs().min(TAU) },
        id: 0,
        other: None,
    })
}

/// The pieces with their ends by number. `at`: which pieces end at each place.
struct Net {
    pieces: Vec<Piece>,
    nodes: Vec<[usize; 2]>,
    at: Vec<Vec<usize>>,
}

impl Net {
    fn new(pieces: Vec<Piece>) -> Self {
        let mut numbers = Nodes::default();
        let mut nodes = vec![[0; 2]; pieces.len()];
        // The shortest first, as exactly as their ends are apart: what is longer finds its place among them. What can be a side is last.
        let mut order: Vec<(f64, usize)> = pieces.iter().map(Piece::long).zip(0..).collect();
        let can_be_side = |(long, i): &(f64, usize)| pieces[*i].arc.is_none() && *long > LONG;
        order.sort_by(|a, b| {
            let first = can_be_side(a).cmp(&can_be_side(b));
            first.then(a.0.total_cmp(&b.0))
        });
        for (long, i) in order {
            let is_short = pieces[i].arc.is_none() && long < 3.0 * MEET;
            let meet = if is_short {
                TIGHT.max(long / 3.0)
            } else {
                MEET
            };
            nodes[i] = pieces[i].ends.map(|e| numbers.within(e, meet));
        }
        let mut at: Vec<Vec<usize>> = vec![Vec::new(); numbers.at.len()];
        for (i, ends) in nodes.iter().enumerate() {
            ends.iter().for_each(|n| at[*n].push(i));
        }
        Self { pieces, nodes, at }
    }

    /// What ends at the same place as this end of a piece, each with which of its ends that is.
    fn others(&self, piece: usize, side: usize) -> impl Iterator<Item = (usize, usize)> {
        let node = self.nodes[piece][side];
        let others = self.at[node].iter().filter(move |k| **k != piece);
        others.map(move |k| (*k, usize::from(self.nodes[*k][0] != node)))
    }

    /// Whether it is longer than a step of a small round, and no step of a large one.
    fn is_side(&self, k: usize) -> bool {
        let goes_on = |side: usize| {
            let mut others = self
                .others(k, side)
                .map(|(m, into)| (&self.pieces[m], into));
            others.any(|(m, into)| self.pieces[k].steps_on(side, m, into))
        };
        self.pieces[k].arc.is_none() && self.pieces[k].long() > LONG && !goes_on(0) && !goes_on(1)
    }

    /// What goes on from this end of a piece. Where more than two end, as at the tip of a leader, it is the one that turns least, if it
    /// can be of the same round. Where only a side goes on, the round ends.
    fn next(&self, piece: usize, side: usize, is_side: &[bool]) -> Option<(usize, usize)> {
        let all: Vec<(usize, usize)> = self.others(piece, side).collect();
        if let [(next, into)] = all[..] {
            return (!is_side[next]).then_some((next, into));
        }
        let from = &self.pieces[piece];
        let can = all
            .into_iter()
            .filter(|(k, into)| !is_side[*k] && from.goes_on(side, &self.pieces[*k], *into));
        let turn = |(k, into): &(usize, usize)| from.turn(side, &self.pieces[*k], *into);
        can.min_by(|a, b| turn(a).total_cmp(&turn(b)))
    }

    /// The pieces that go on from this one to both sides, each with whether it runs backwards.
    fn chain(&self, start: usize, is_side: &[bool], used: &mut [bool]) -> Vec<(usize, bool)> {
        let mut out = VecDeque::from([(start, false)]);
        used[start] = true;
        for side in [1, 0] {
            let mut at = (start, side);
            while let Some((next, into)) = self.next(at.0, at.1, is_side).filter(|n| !used[n.0]) {
                used[next] = true;
                if side == 1 {
                    out.push_back((next, into == 1));
                } else {
                    out.push_front((next, into == 0));
                }
                at = (next, 1 - into);
            }
        }
        out.into()
    }
}

/// Puts the rounds together that come in pieces. All other lines and arcs stay as they are.
pub fn whole_rounds(group: &mut Group) {
    let (open, mut arcs): (Vec<Arc>, Vec<Arc>) = group.arcs.iter().partition(|c| !c.whole());
    if group.lines.len() + ARC * open.len() < LEAST {
        return;
    }
    let strokes = group.lines.iter().map(|&(a, b)| Piece {
        ends: [a, b],
        arc: None,
    });
    let rounds = open.iter().map(|c| Piece {
        ends: c.ends(),
        arc: Some(*c),
    });
    let net = Net::new(strokes.chain(rounds).collect());
    let pieces = &net.pieces;
    let is_side: Vec<bool> = (0..pieces.len()).map(|k| net.is_side(k)).collect();
    let weight = |(k, _): &(usize, bool)| if pieces[*k].arc.is_some() { ARC } else { 1 };
    let mut used = is_side.clone();
    let mut gone = vec![false; pieces.len()];
    for i in 0..pieces.len() {
        if used[i] {
            continue;
        }
        let all = net.chain(i, &is_side, &mut used);
        let mut long: Vec<f64> = all
            .iter()
            .map(|(k, _)| &pieces[*k])
            .filter(|p| p.arc.is_none())
            .map(Piece::long)
            .collect();
        long.sort_by(f64::total_cmp);
        let most = long.get(long.len() / 2).map_or(0.0, |m| much(*m));
        let lengths: Vec<Option<f64>> = all
            .iter()
            .map(|(k, _)| pieces[*k].arc.is_none().then(|| pieces[*k].long()))
            .collect();
        let end = |at: Option<&(usize, bool)>, side: bool| {
            at.map(|(k, back)| net.nodes[*k][usize::from(*back != side)])
        };
        let in_row = in_row(&lengths, end(all.first(), false) == end(all.last(), true));
        let all: Vec<((usize, bool), bool)> = all.into_iter().zip(in_row).collect();
        // Much longer than the others, or long and no step of a row: a side between two rounds.
        let side = |((k, _), in_row): &((usize, bool), bool)| {
            let long = pieces[*k].long();
            pieces[*k].arc.is_none() && (long > most || long > LONG && !in_row)
        };
        for run in all
            .split(side)
            .filter(|run| run.iter().map(|(p, _)| weight(p)).sum::<usize>() >= LEAST)
        {
            let (first, back) = run[0].0;
            let mut points = vec![pieces[first].ends[usize::from(back)]];
            points.extend(run.iter().flat_map(|((k, back), _)| pieces[*k].way(*back)));
            let strokes = run.iter().map(|((k, _), in_row)| (&pieces[*k], *in_row));
            let strokes: Vec<(f64, bool)> = strokes
                .filter(|(p, _)| p.arc.is_none())
                .map(|(p, in_row)| (p.long(), in_row))
                .collect();
            if let Some(arc) = round(&points, &strokes) {
                arcs.push(arc);
                run.iter().for_each(|((k, _), _)| gone[*k] = true);
            }
        }
    }
    if !gone.contains(&true) {
        return;
    }
    group.lines.clear();
    for (piece, _) in pieces.iter().zip(&gone).filter(|(_, gone)| !**gone) {
        match piece.arc {
            Some(arc) => arcs.push(arc),
            None => group.lines.push((piece.ends[0], piece.ends[1])),
        }
    }
    for (id, arc) in arcs.iter_mut().enumerate() {
        arc.id = id;
    }
    group.arcs = arcs;
}

#[cfg(test)]
mod tests;
