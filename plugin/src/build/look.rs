//! Does the built part look like its drawing? SolidCraft draws the part once more, in the views of the sheet,
//! and every line of the one has to lie on a line of the other over its whole length: seen on seen, hidden
//! on hidden, a middle line along its own round. And both ends of every size have to be there, that far
//! apart. The page's points are used to compare, never for a size.
//! Provenance: original code; plane geometry. The rules of tools/roundtrip/looks.py, and more for a slight bend.

use super::look_bend::slight;
use super::look_curve::{Bend, curves};
use super::look_hidden::{bare, has_hidden, shown_elsewhere};
use super::look_middle::{on_middle, pitch, ring};
use super::look_mouth::through_the_mouth;
use super::look_thread::{as_built, in_place, reach, walls};
use super::looked::{Beside, Looked};
use super::page::{Arc, Line, P, View, dist, near};
use super::places::AGREE;
use super::rounded::nearest;
use super::sheet::{Lines, Marked, Sheet};
use serde_json::Value;
use std::f64::consts::TAU;

/// Points: two lines at one place.
pub const NEAR: f64 = 0.7;
/// Points from one place that is looked at to the next.
const STEP: f64 = 1.5;
/// Points at both ends of a line that are not looked at.
const ENDS: f64 = 1.2;

/// How far a point is from a straight line with two ends.
fn beside(p: P, (a, b): &Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = way[0] * way[0] + way[1] * way[1];
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn on_arc(p: P, c: &Arc) -> bool {
    let slack = NEAR / c.radius;
    let angle = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]);
    c.whole() || (angle - c.from + slack).rem_euclid(TAU) < c.sweep + 2.0 * slack
}

/// Shares of a line of this length: its middle, or places between its ends.
pub fn steps(long: f64) -> Vec<f64> {
    if long <= 2.0 * ENDS + STEP {
        return vec![0.5];
    }
    let n = ((long - 2.0 * ENDS) / STEP).ceil() as u32;
    let share = |i| (ENDS + (long - 2.0 * ENDS) * f64::from(i) / f64::from(n)) / long;
    (0..=n).map(share).collect()
}

impl Lines {
    pub fn has(&self, p: P) -> bool {
        self.lines.iter().any(|l| beside(p, l) < NEAR)
            || self
                .arcs
                .iter()
                .any(|c| (dist(p, c.centre) - c.radius).abs() < NEAR && on_arc(p, c))
    }

    /// Whether all places on these lines, but none near an end, are on one of the others.
    pub fn all_on(&self, others: &[&Lines]) -> bool {
        let on = |p: P| others.iter().any(|o| o.has(p));
        let straight = |(a, b): &Line| {
            let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            steps(dist(*a, *b)).into_iter().all(|t| on(at(t)))
        };
        let round = |c: &Arc| {
            let all = steps(c.radius * c.sweep).into_iter();
            all.map(|t| c.at(c.sweep * t)).all(on)
        };
        self.lines.iter().all(straight) && self.arcs.iter().all(round)
    }
}

/// The lines of one view of the built part, in points of the page.
pub struct Built {
    pub view: View,
    middle: P,
    at: P,
    pub scale: f64,
    pub seen: Lines,
    pub hidden: Lines,
    /// Where a round runs into a side without a bend, or with a slight one (look_bend.rs). A sheet may leave such a line out.
    smooth: Lines,
    smooth_hidden: Lines,
    /// Where a round ends in a slanted face or in another round (look_curve.rs).
    pub bends: Vec<Bend>,
    /// mm along the paper's x and y: where a line ends, or a round has its middle or its side.
    pub(super) places: [Vec<f64>; 2],
    /// (middle in mm, radius in mm)
    pub rounds: Vec<(P, f64)>,
}

pub(super) fn pair(v: &Value) -> Option<P> {
    Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?])
}

/// The box of a snapshot in mm: its least and its greatest place.
fn boundary(shot: &Value) -> Option<[P; 2]> {
    let b = shot.get("boundary_mm")?;
    Some([pair(b.get("min")?)?, pair(b.get("max")?)?])
}

impl Built {
    pub(super) fn new(shot: &Value, view: View, scale: f64) -> Option<Self> {
        let [low, high] = boundary(shot)?;
        let mut out = Built {
            middle: [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0],
            at: [(view.x0 + view.x1) / 2.0, (view.y0 + view.y1) / 2.0],
            scale,
            view,
            seen: Lines::default(),
            hidden: Lines::default(),
            smooth: Lines::default(),
            smooth_hidden: Lines::default(),
            bends: Vec::new(),
            places: Default::default(),
            rounds: Vec::new(),
        };
        for line in shot.get("lines")?.as_array()? {
            let source = line.get("source");
            let tangent = source
                .and_then(|s| s.get("tangent"))
                .and_then(Value::as_bool);
            for piece in line.get("pieces")?.as_array()? {
                let seen = piece.get("visibility")?.as_str()? == "visible";
                if source.is_some_and(|s| s.get("curve") == Some(&Value::Bool(true))) {
                    let bend = Bend::new(seen, piece.get("path")?, |p| out.place(p))?;
                    out.bends.push(bend);
                    continue;
                }
                for step in piece.get("path")?.as_array()? {
                    out.add(step, seen, tangent == Some(true))?;
                }
            }
        }
        Some(out)
    }

    pub fn place(&self, p: P) -> P {
        [
            self.at[0] + (p[0] - self.middle[0]) * self.scale,
            self.at[1] - (p[1] - self.middle[1]) * self.scale,
        ]
    }

    fn add(&mut self, step: &Value, seen: bool, tangent: bool) -> Option<()> {
        let (mut line, mut arc) = (None, None);
        if step.get("type")?.as_str()? == "line" {
            let (a, b) = (pair(step.get("a")?)?, pair(step.get("b")?)?);
            let on_page = (self.place(a), self.place(b));
            line = (dist(on_page.0, on_page.1) > 0.05).then_some(on_page);
            for k in 0..2 {
                self.places[k].extend([a[k], b[k]]);
            }
        } else {
            let number = |key: &str| step.get(key).and_then(Value::as_f64);
            let (centre, r) = (pair(step.get("center")?)?, number("radius")?);
            let (start, sweep) = (number("start")?, number("sweep")?);
            // The page's y goes down, so the way round changes.
            arc = Some(Arc {
                centre: self.place(centre),
                radius: r * self.scale,
                from: -start.min(start + sweep) - sweep.abs(),
                sweep: sweep.abs(),
                id: 0,
                other: None,
            });
            self.rounds.push((centre, r));
            for (all, c) in self.places.iter_mut().zip(centre) {
                all.extend([c - r, c, c + r]);
            }
        }
        let into = match (seen, tangent) {
            (true, false) => &mut self.seen,
            (false, false) => &mut self.hidden,
            (true, true) => &mut self.smooth,
            (false, true) => &mut self.smooth_hidden,
        };
        into.lines.extend(line);
        into.arcs.extend(arc);
        Some(())
    }

    pub fn any(&self, p: P) -> bool {
        let all = [&self.seen, &self.hidden, &self.smooth, &self.smooth_hidden];
        all.iter().any(|l| l.has(p))
    }

    /// How far apart two places along the paper's k are, at these ends of a size: those that are nearest to what it says.
    pub fn apart(&self, k: usize, ends: [f64; 2], value: f64) -> Option<f64> {
        let at = |e: f64| -> Vec<f64> {
            let there = |v: &&f64| near(self.place([**v, **v])[k], e, 0.9);
            self.places[k].iter().filter(there).copied().collect()
        };
        let (from, to) = (at(ends[0]), at(ends[1]));
        let all = from
            .iter()
            .flat_map(|a| to.iter().map(move |b| (a - b).abs()));
        all.min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
    }

    /// The middle, in mm, of the two places along the paper's k that are as far apart as `wide` and lie evenly about `middle`,
    /// a place of the page: that of the built hole, not of the drawn one.
    fn pair_at(&self, k: usize, middle: f64, wide: f64) -> Option<f64> {
        let all = &self.places[k];
        let off = |c: f64| (self.place([c; 2])[k] - middle).abs();
        let pairs = all.iter().flat_map(|a| all.iter().map(move |b| (a, b)));
        pairs
            .filter(|(a, b)| (*b - *a - wide).abs() <= 1.5 * AGREE)
            .map(|(a, b)| (a + b) / 2.0)
            .filter(|c| off(*c) < 0.9)
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
    }
}

/// The lines of the built part in each view, and how many points of the page a mm of it is.
pub fn built(sheet: &Sheet, shots: &[Value]) -> Result<(f64, Vec<Built>), String> {
    let strange = || "SolidCraft's picture of the part cannot be read".to_string();
    let mut sizes = Vec::new();
    for (v, shot) in sheet.views.iter().zip(shots) {
        let [low, high] = boundary(shot).ok_or_else(strange)?;
        let on_page = v.view().size();
        sizes.extend([0, 1].map(|k| (on_page[k], high[k] - low[k])));
    }
    let most = |of: fn(&(f64, f64)) -> f64| sizes.iter().map(of).fold(0.0, f64::max);
    let scale = most(|s| s.0) / most(|s| s.1);
    if !sizes.iter().all(|(p, m)| near(*p, m * scale, 1.5)) {
        return Err("a view is larger or smaller than on the drawing".into());
    }
    let mut built = sheet
        .views
        .iter()
        .zip(shots)
        .map(|(v, shot)| Built::new(shot, v.view(), scale).ok_or_else(strange))
        .collect::<Result<Vec<_>, _>>()?;
    let edges = slight(&built);
    for (part, edges) in built.iter_mut().zip(edges) {
        part.smooth.lines.extend(&edges);
        part.smooth_hidden.lines.extend(edges);
    }
    // A hole seen only from the side has silhouette walls, not a circle; the middle between the built ones is a place too.
    for size in &sheet.sizes {
        if let Marked::Side(_, radius, sides) = size {
            for &(v, k, m) in sides {
                if let Some(b) = built.get_mut(v)
                    && let Some(c) = b.pair_at(k, m, 2.0 * radius)
                {
                    b.places[k].push(c);
                }
            }
        }
    }
    super::look_middle::from_the_side(&mut built);
    Ok((scale, built))
}

/// The holes that this view shows only from the side: the paper's way across their walls, their middle and radius in points.
fn side_holes(sheet: &Sheet, view: usize, scale: f64) -> Vec<(usize, f64, f64)> {
    let mut out = Vec::new();
    for size in &sheet.sizes {
        if let Marked::Side(_, radius, sides) = size {
            let here = sides.iter().filter(|s| s.0 == view);
            out.extend(here.map(|(_, k, m)| (*k, *m, radius * scale)));
        }
    }
    out
}

/// What is not as on the drawing, in words with `{3}` for size 3. `shots`: the answers to `questions`.
pub fn unlike(sheet: &Sheet, shots: &[Value]) -> Result<(), String> {
    looked(sheet, shots).map(|_| ())
}

/// The same, with what was worked out for it. None when the sheet is no witness, and nothing was compared.
pub fn looked(sheet: &Sheet, shots: &[Value]) -> Result<Option<Looked>, String> {
    if sheet.no_witness {
        return Ok(None);
    }
    let (scale, built) = built(sheet, shots)?;
    in_place(sheet, scale)?;
    // Lengths first: a hole at a wrong place comes from one of them.
    let is_length = |m: &&Marked| matches!(m, Marked::Length(..));
    let (lengths, rounds): (Vec<_>, Vec<_>) = sheet.sizes.iter().partition(is_length);
    for size in lengths.into_iter().chain(rounds) {
        let (size, fits) = match size {
            Marked::Length(size, value, k, ends) => {
                let slack = sheet.slack(*size).max(1.5 * AGREE);
                let its = nearest(&built, *k, *ends, *value);
                (size, its.is_some_and(|i| (i - value).abs() <= slack))
            }
            Marked::Round(size, radius, centre, _) => {
                let is = |b: &Built, (o, r): &(P, f64)| {
                    dist(b.place(*o), *centre) < 1.5 && (r - radius).abs() <= AGREE
                };
                let any = built.iter().any(|b| b.rounds.iter().any(|o| is(b, o)));
                (size, any)
            }
            Marked::Side(size, radius, sides) => {
                let any = !sides.is_empty()
                    && sides.iter().all(|(v, k, m)| {
                        built
                            .get(*v)
                            .is_some_and(|b| b.pair_at(*k, *m, 2.0 * radius).is_some())
                    });
                (size, any)
            }
            Marked::Pitch(size, radius) => (size, built.iter().any(|b| ring(b, *radius))),
            // flat.rs has compared it.
            Marked::Thick(..) => continue,
        };
        if !fits {
            return Err(format!(
                "the size {{{size}}} does not fit the place where it is marked"
            ));
        }
    }
    // The sheet may have no hidden lines at all. On a turned part each diameter has its size in the side view.
    let bare = bare(sheet);
    let mut beside = Vec::new();
    for (i, (part, on)) in built.iter().zip(&sheet.views).enumerate() {
        let (side, where_) = (sheet.side == Some(i), part.view.called());
        let wrong = |what: &str| Err(format!("{where_} {what}"));
        let moved = |lines: &Lines, own: [&Lines; 2]| {
            let there = |l: &Line| {
                let one = Lines {
                    lines: vec![*l],
                    arcs: Vec::new(),
                };
                one.all_on(&own)
            };
            as_built(lines, i, &part.view, sheet, scale, there)
        };
        let seen = moved(&on.seen, [&part.seen, &part.smooth]);
        let hidden = moved(&on.hidden, [&part.hidden, &part.smooth_hidden]);
        let mut bent = curves(part, &seen, true);
        if !seen.all_on(&[&part.seen, &part.smooth, &bent]) {
            return wrong("has a line that the part lacks");
        }
        if !part.seen.all_on(&[&seen]) {
            return wrong("lacks a line of the part");
        }
        // The wall of a thread that is seen may have its outside dashed.
        let mut more = walls(sheet, i, scale, &part.seen);
        // The walls of a hole may be drawn on through its counterbore.
        let mouths = through_the_mouth(&part.hidden);
        let also = curves(part, &hidden, false);
        more.lines.extend(also.lines);
        more.arcs.extend(also.arcs);
        if !hidden.all_on(&[&part.hidden, &part.smooth_hidden, &more, &mouths]) {
            return wrong("has a hidden line that the part lacks");
        }
        let cut = sheet.section.is_some_and(|s| s.view == i);
        let without = !has_hidden(sheet, i);
        let left_out = bare && sheet.side.is_some() || without && shown_elsewhere(i, &built, sheet);
        // A hidden line behind one that is seen is not drawn.
        if !left_out && !cut && !part.hidden.all_on(&[&hidden, &seen]) {
            return wrong(if without {
                "shows no hidden lines, and the part has some there: without them the builder cannot check what it makes"
            } else {
                "lacks a hidden line of the part"
            });
        }
        let middles = &on.middles;
        let thread = |at: P| reach(sheet, i, at, scale);
        let holes = side_holes(sheet, i, scale);
        if !middles.lines.iter().all(|l| {
            on_middle(
                l,
                middles,
                part,
                &built,
                (side, &holes),
                thread,
                sheet.beyond,
            )
        }) || !middles.arcs.iter().all(|c| pitch(part, c))
        {
            return wrong("has a middle line where the part has no round");
        }
        for (all, smooth) in [(&mut bent, &part.smooth), (&mut more, &part.smooth_hidden)] {
            all.lines.extend(&smooth.lines);
            all.arcs.extend(smooth.arcs.iter().cloned());
        }
        beside.push(Beside {
            mouths,
            seen: bent,
            hidden: more,
        });
    }
    Ok(Some(Looked {
        parts: built,
        beside,
    }))
}
