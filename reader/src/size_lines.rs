//! Which lines belong to a size and are no edges of the part (#361), by their form first: a line that runs into the back of an arrow
//! head, a line that ends at a text, a line that a head points at and that ends at nothing, and what hangs on such a line with a
//! loose end. An edge closes an outline, so neither of its ends is loose. No number is needed for it. The color is one more
//! witness: it is heard only where it is plain (line_colors.rs), and never against the form.
//! Provenance: original code; plane geometry, and the usual forms of a dimension.

use crate::line_colors::Told;
use crate::one_pen::{AT, Line, SAME_WAY, cross, dot, minus, off, way_of};
use crate::one_pen_heads::Head;
use crate::shapes::{Arc, Point, distance};
use crate::sight::Text;
use crate::{OfSizes, Page};

/// So often a line that went can make the next one loose: a chain of lines that hang on each other is short, and a drawing is
/// hostile input.
const PASSES: usize = 32;
/// Points: a shorter line that ends at a text is a piece of a sign.
const SHORT: f64 = 4.0;
/// Of the size of a text: how high its capitals are, and how far from it the line to it ends.
const CAPITAL: f64 = 0.72;
const BESIDE: f64 = 0.9;
/// The cosine of the angle between the end of an arc and its arrow head, which is straight.
const TANGENT: f64 = 0.94;

/// What a line of the pen of the edges is taken for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Is {
    Edge,
    /// A dimension line, an extension line, a leader or a piece of an arrow head.
    OfASize,
    /// It hangs on such a line, or goes on into the view, where an edge can lie in one line with it.
    Doubtful,
}

/// The lines of one pen, and what is known of each.
pub(crate) struct Lines {
    pub all: Vec<Line>,
    pub is: Vec<Is>,
    /// The rounds of the same pen: an edge can end at one.
    pub rounds: Vec<Arc>,
    pub round_is: Vec<Is>,
}

/// The two ends of an arc, each with the way in which it would go on.
pub(crate) fn ends_of(arc: &Arc) -> [(Point, Point); 2] {
    [(arc.from, 1.0), (arc.from + arc.sweep, -1.0)].map(|(angle, sign)| {
        let (y, x) = angle.sin_cos();
        let at = [
            arc.centre[0] + arc.radius * x,
            arc.centre[1] + arc.radius * y,
        ];
        (at, [sign * y, -sign * x])
    })
}

fn is_whole(arc: &Arc) -> bool {
    arc.sweep > std::f64::consts::TAU - 0.02
}

/// Whether an arc ends at the tip of this head, and goes on through it.
pub(crate) fn has_round_shaft(head: &Head, arc: &Arc) -> bool {
    let is = |(end, way): (Point, Point)| {
        distance(head.tip, end) < 2.0 * AT && dot(head.way, way) < -TANGENT
    };
    !is_whole(arc) && arc.sweep * arc.radius > head.long && ends_of(arc).into_iter().any(is)
}

/// Does a line that ends here, and would go on this way, meet the text shortly behind its end?
fn leads_to(end: Point, way: Point, text: &Text) -> bool {
    let cap = CAPITAL * text.height;
    let [a, b] = text.along;
    let from = minus(end, text.at);
    // Along the text, and up from its foot.
    let (u, v) = (dot(from, text.along), cross(from, text.along));
    let (du, dv) = (a * way[0] + b * way[1], cross(way, text.along));
    let within = |s: f64| {
        let (x, y) = (u + s * du, v + s * dv);
        // The shoulder of a leader can stand at the foot of its text or at its head.
        (0.0..=text.width).contains(&x) && (-0.15 * cap..=1.15 * cap).contains(&y)
    };
    let steps = 12;
    text.width > 0.0
        && !within(-0.5 * cap)
        && (0..=steps).any(|k| within(BESIDE * text.height * f64::from(k) / f64::from(steps)))
}

/// Where two lines cross, not at their ends.
pub(crate) fn cross_at([a, b]: Line, [c, d]: Line) -> Option<Point> {
    let (u, v) = (minus(b, a), minus(d, c));
    let by = cross(u, v);
    if by.abs() < SAME_WAY * distance(a, b) * distance(c, d) {
        return None;
    }
    let (t, s) = (cross(minus(c, a), v) / by, cross(minus(c, a), u) / by);
    let near = |t: f64, long: f64| (-AT..=long + AT).contains(&(t * long));
    let is = near(t, distance(a, b)) && near(s, distance(c, d));
    is.then(|| [a[0] + t * u[0], a[1] + t * u[1]])
}

/// Whether an arc goes through this direction from its middle.
fn carries(arc: &Arc, p: Point) -> bool {
    let turn = (p[1] - arc.centre[1]).atan2(p[0] - arc.centre[0]) - arc.from;
    let turn = turn.rem_euclid(std::f64::consts::TAU);
    let more = AT / arc.radius.max(AT);
    turn < arc.sweep + more || turn > std::f64::consts::TAU - more
}

/// Whether a place is on an arc, or as good as at its end.
pub(crate) fn is_on(arc: &Arc, p: Point) -> bool {
    (distance(arc.centre, p) - arc.radius).abs() < AT && carries(arc, p)
}

/// Where a line goes through an arc.
fn through([a, b]: Line, arc: &Arc) -> impl Iterator<Item = Point> {
    let (way, long) = (way_of([a, b]), distance(a, b));
    let foot = dot(minus(arc.centre, a), way);
    let gap = arc.radius.powi(2) - cross(minus(arc.centre, a), way).powi(2);
    let by = gap.max(0.0).sqrt();
    let arc = arc.clone();
    [foot - by, foot + by]
        .into_iter()
        .filter(move |s| gap > 0.0 && (0.0..=long).contains(s))
        .map(move |s| [a[0] + s * way[0], a[1] + s * way[1]])
        .filter(move |p| carries(&arc, *p))
}

impl Lines {
    /// Whether an end of line `i` is loose: no other line that is still an edge comes to it, and no round.
    pub fn is_loose(&self, i: usize, end: Point) -> bool {
        self.meets_no_line(i, end) && !self.is_at_round(end)
    }

    fn meets_no_line(&self, i: usize, end: Point) -> bool {
        // A line that is drawn twice does not hold itself.
        let same = |l: &Line| {
            let [a, b] = self.all[i];
            (distance(l[0], a) < AT && distance(l[1], b) < AT)
                || (distance(l[0], b) < AT && distance(l[1], a) < AT)
        };
        let others = (0..self.all.len()).filter(|j| *j != i && self.is[*j] == Is::Edge);
        let mut others = others.map(|j| self.all[j]).filter(|l| !same(l));
        !others.any(|l| off(end, l) < AT)
    }

    /// Only where the round is drawn: the other half of the end of a slot is none.
    pub fn is_at_round(&self, end: Point) -> bool {
        self.edge_rounds().any(|arc| is_on(arc, end))
    }

    fn edge_rounds(&self) -> impl Iterator<Item = &Arc> {
        let all = self.rounds.iter().zip(&self.round_is);
        all.filter(|(_, is)| **is == Is::Edge).map(|(c, _)| c)
    }

    pub fn take(&mut self, i: usize, what: Is) -> bool {
        let new = self.is[i] == Is::Edge;
        if new || what == Is::OfASize {
            self.is[i] = what;
        }
        new
    }

    /// The lines that run into the back of a head or through it, and the pieces of the head itself.
    pub fn shafts(&mut self, head: &Head) {
        for i in 0..self.all.len() {
            let line = self.all[i];
            if head.own.contains(&i) {
                self.take(i, Is::OfASize);
                continue;
            }
            let straight = cross(way_of(line), head.way).abs() < SAME_WAY;
            let on = cross(minus(line[0], head.tip), head.way).abs() < AT
                && cross(minus(line[1], head.tip), head.way).abs() < AT;
            if !straight || !on {
                continue;
            }
            let s = line.map(|p| dot(minus(p, head.tip), head.way));
            let (from, to) = (s[0].min(s[1]), s[0].max(s[1]));
            if from < head.long + 1.0 && to > head.behind().min(1.2 * head.long) {
                self.take(i, Is::OfASize);
            }
        }
    }

    /// The arcs with a head at an end: the round lines of angles.
    pub fn round_shafts(&mut self, heads: &[Head]) {
        for (arc, is) in self.rounds.iter().zip(&mut self.round_is) {
            if heads.iter().any(|h| !h.slash && has_round_shaft(h, arc)) {
                *is = Is::OfASize;
            }
        }
    }

    /// Which lines are sure to be of a size by now, and which meet other edges at both ends. Lines shorter than `least` are not
    /// asked: on a picture they are strokes of letters, and a stamp has many of them.
    pub fn known(&self, least: f64) -> (Vec<bool>, Vec<bool>) {
        let long = |i: usize| distance(self.all[i][0], self.all[i][1]) >= least;
        let closes = |i: usize| {
            let ends = self.all[i];
            self.is[i] == Is::Edge && ends.iter().all(|e| !self.is_loose(i, *e))
        };
        let all = 0..self.all.len();
        let sure = all.clone().map(|i| long(i) && self.is[i] == Is::OfASize);
        (sure.collect(), all.map(|i| long(i) && closes(i)).collect())
    }

    /// The line between two heads that point at each other from outside: it starts at the tip of each and runs to the other one.
    pub fn between(&mut self, all: &[Head]) {
        for i in 0..self.all.len() {
            let [a, b] = self.all[i];
            let ends_at = |p: Point, q: Point| {
                all.iter().any(|h| {
                    distance(h.tip, p) < AT
                        && !h.slash
                        && dot(way_of([p, q]), h.way) < -1.0 + SAME_WAY
                })
            };
            if ends_at(a, b) && ends_at(b, a) {
                self.take(i, Is::OfASize);
            }
        }
    }

    /// At a slash, the dimension line and the extension line cross, and nothing says which is which. A line through two slashes is
    /// a dimension line. The others wait for a loose end, as the lines that a head points at.
    pub fn through_slashes(&mut self, all: &[Head]) -> Vec<usize> {
        let mut pointed = Vec::new();
        for i in 0..self.all.len() {
            let line = self.all[i];
            let on = |h: &&Head| h.slash && !h.own.contains(&i) && off(h.tip, line) < AT;
            match all.iter().filter(on).count() {
                0 => {}
                1 => pointed.push(i),
                _ => {
                    self.take(i, Is::OfASize);
                }
            }
        }
        pointed
    }

    /// The lines and arcs with a loose end at a text: a leader, or a dimension line with a gap for its number. An edge ends at
    /// other edges, also where a text stands beside it. A text that only the second reader of a picture saw can be two edges that look
    /// like an 11: it takes no line out of the drawing (#309).
    pub fn at_texts(&mut self, texts: &[Text]) {
        let texts: Vec<&Text> = texts.iter().filter(|t| !t.is_second()).collect();
        for i in 0..self.all.len() {
            let [a, b] = self.all[i];
            if self.is[i] != Is::Edge || distance(a, b) < SHORT {
                continue;
            }
            let leads = |end: Point, from: Point| {
                let way = way_of([from, end]);
                texts.iter().any(|t| leads_to(end, way, t)) && self.is_loose(i, end)
            };
            if leads(a, b) || leads(b, a) {
                self.take(i, Is::OfASize);
            }
        }
        for k in 0..self.rounds.len() {
            let arc = &self.rounds[k];
            let leads = |(end, way): (Point, Point)| {
                let mut lines = self.all.iter().zip(&self.is);
                // The other half of a round holds it, and the same arc drawn twice does not.
                let mut others = self.edge_rounds().filter(|c| {
                    let twice = distance(c.centre, arc.centre) < AT
                        && (c.radius - arc.radius).abs() < AT
                        && c.from == arc.from
                        && c.sweep == arc.sweep;
                    !twice
                });
                texts.iter().any(|t| leads_to(end, way, t))
                    && !lines.any(|(l, is)| *is == Is::Edge && off(end, *l) < AT)
                    && !others.any(|c| ends_of(c).iter().any(|(e, _)| distance(*e, end) < AT))
            };
            if self.round_is[k] == Is::Edge
                && !is_whole(arc)
                && ends_of(arc).iter().any(|e| leads(*e))
            {
                self.round_is[k] = Is::OfASize;
            }
        }
    }

    /// Whether a line goes on behind an edge that it crosses, and ends at one: what lies there can be an edge in one line with it.
    fn goes_in(&self, i: usize) -> bool {
        let line = self.all[i];
        let others = (0..self.all.len()).filter(|j| *j != i && self.is[*j] == Is::Edge);
        let straight = others.filter_map(|j| cross_at(line, self.all[j]));
        let round = self.edge_rounds().flat_map(|c| through(line, c));
        let inner = |p: &Point| line.iter().all(|e| distance(*e, *p) > 2.0 * AT);
        line.iter().any(|end| !self.is_loose(i, *end)) && straight.chain(round).any(|p| inner(&p))
    }

    /// Whether it goes on from the end of a line of a size, as the shoulder of a leader does, and ends at nothing.
    fn is_shoulder(&self, i: usize) -> bool {
        let mut of_sizes = (0..self.all.len()).filter(|j| self.is[*j] == Is::OfASize);
        let line = self.all[i];
        of_sizes.any(|j| {
            let meets = |k: usize| self.all[j].iter().any(|p| distance(*p, line[k]) < AT);
            (0..2).any(|k| meets(k) && self.is_loose(i, line[1 - k]))
        })
    }

    /// What a head points at, and what hangs on a line of a size, is of a size too when one of its ends is loose. Again and again:
    /// a line that went leaves the end of the next one loose. `colors`: a line in the plain color of the edges does not go because
    /// it hangs on something. `slashed`: so many of `pointed` have a slash. A leader can end with it at a round, which does not hold it.
    pub fn loose_ends(&mut self, mut pointed: Vec<usize>, slashed: usize, colors: Option<&Told>) {
        let by_head = pointed.len();
        for _ in 0..PASSES {
            // What ends at a line of a size hangs on it: the shoulder of a leader, an extension line without a piece beyond.
            let before = pointed.len();
            for i in 0..self.all.len() {
                if self.is[i] != Is::Edge || pointed.contains(&i) {
                    continue;
                }
                let hangs = self.all[i].iter().any(|end| {
                    let mut of_sizes = (0..self.all.len()).filter(|j| self.is[*j] != Is::Edge);
                    of_sizes.any(|j| off(*end, self.all[j]) < AT)
                });
                if hangs && !colors.is_some_and(|c| c.is_edge(i)) {
                    pointed.push(i);
                }
            }
            let mut changed = pointed.len() > before;
            for (n, &i) in pointed.iter().enumerate() {
                let line = self.all[i];
                let is_loose = |end: &Point| {
                    self.is_loose(i, *end) || n < slashed && self.meets_no_line(i, *end)
                };
                if self.is[i] == Is::Edge && line.iter().any(is_loose) {
                    let own_color = colors.is_some_and(|c| c.is_of_a_size(i));
                    let sure =
                        own_color || !self.goes_in(i) && (n < by_head || self.is_shoulder(i));
                    changed |= self.take(i, if sure { Is::OfASize } else { Is::Doubtful });
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The color as one more witness: what has the plain color of the sizes goes, but surely only with a loose end. What the form
    /// calls a line of a size, in the plain color of the edges, is in doubt: a stamp that touches an edge can look like a head.
    pub fn by_color(&mut self, colors: &Told) {
        for i in 0..self.all.len() {
            if self.is[i] == Is::OfASize && colors.is_edge(i) {
                self.is[i] = Is::Doubtful;
            } else if self.is[i] == Is::Edge && colors.is_of_a_size(i) {
                let loose = self.all[i].iter().any(|end| self.is_loose(i, *end));
                self.take(i, if loose { Is::OfASize } else { Is::Doubtful });
            } else if self.is[i] == Is::Edge && colors.is_foreign(i) {
                self.take(i, Is::Doubtful);
            }
        }
        for k in 0..self.rounds.len() {
            let is_other = colors.is_round_of_a_size(k) || colors.is_round_foreign(k);
            if self.round_is[k] == Is::Edge && is_other {
                self.round_is[k] = Is::Doubtful;
            }
        }
    }
}

impl Page {
    /// The lines in the pen of the edges that belong to a size. `Default`: none, or no arrow head says that there are sizes.
    pub fn of_sizes(&self) -> OfSizes {
        let Some(pen) = self.one_pen_lines(1, true) else {
            return OfSizes::default();
        };
        let taken = |is: &[Is], which: &[usize]| {
            let all = is.iter().zip(which).filter(|(is, _)| **is != Is::Edge);
            all.map(|(is, at)| (*at, *is == Is::OfASize)).collect()
        };
        OfSizes {
            lines: taken(&pen.lines.is, &pen.which),
            arcs: taken(&pen.lines.round_is, &pen.which_arcs),
            ends: pen.cut.iter().map(|(i, l)| (pen.which[*i], *l)).collect(),
        }
    }
}
