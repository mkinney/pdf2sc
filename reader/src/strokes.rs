//! Dashed lines and centre lines that a PDF holds as single strokes, with no dash pattern (#581): what repeats along one straight line,
//! in one pen, is one line. The two rules are those for pictures (#565): a gap where another line begins, ends or runs through is a gap
//! of the part, and on a sheet with two pens the heavy one draws outline. So is a gap at which the walls of two holes end, in any pen.
//! What is not proven stays as it is.
//! Provenance: original code; plane geometry, and the usual forms of hidden lines, centre lines and centre marks.

mod around;
mod ends;
mod kinds;
mod left;
mod near;

use crate::Page;
use crate::one_pen::{AT, Line, cross, dot, minus, way_of};
use crate::pen::Pen;
use crate::scan::CAPITAL_HIGH;
use crate::shapes::{Point, distance};
use kinds::{LEAST, Row, is_even, kind};
use near::Ends;
use std::collections::BTreeMap;

/// Points: so far beside their one straight line the ends of the strokes may lie. The places of a file are rounded.
const BESIDE: f64 = 0.12;
/// The same before the line is known: a short stroke does not say exactly which way it runs.
const ABOUT: f64 = 0.3;
/// Points: strokes that are nearer touch.
const TOUCH: f64 = 0.3;
/// Points: no gap of a dashed line or a centre line is wider.
const WIDEST: f64 = 2.2 * CAPITAL_HIGH;
/// Two widths are one pen (as in one_pen.rs).
const THINNER: f64 = 0.97;
/// More lines than this are no drawing of a simple part: a drawing is hostile input.
const MOST: usize = 8000;
/// So often the gaps are asked again when more strokes are known.
const PASSES: usize = 4;

/// A line that was put together, its strokes by their number on the page, and "dash" or "chain".
pub(crate) struct Joined {
    pub line: Line,
    pub strokes: Vec<usize>,
    pub dash: &'static str,
    /// The pen of its strokes, and how wide the gaps are.
    width: f64,
    gap: f64,
    /// How long a dash between two others is.
    inner: f64,
}

fn middle([a, b]: Line) -> Point {
    [0, 1].map(|k| (a[k] + b[k]) / 2.0)
}

/// Whether two lines lie on one straight line. The longer one says best how it runs.
fn is_along(a: Line, b: Line, by: f64) -> bool {
    let [short, long] = if distance(a[0], a[1]) > distance(b[0], b[1]) {
        [b, a]
    } else {
        [a, b]
    };
    let on = |p: &Point| cross(minus(*p, long[0]), way_of(long)).abs() < by;
    short.iter().all(on)
}

/// Whether a line runs from one side of the gap to the other.
fn crosses(line: Line, gap: Line) -> bool {
    let side = |[a, b]: Line, p: Point| cross(minus(b, a), minus(p, a));
    let parts = |l: Line, [p, q]: Line| side(l, p) * side(l, q) < 0.0;
    parts(gap, line) && parts(line, gap)
}

/// What lies between two strokes of a chain.
struct Gap {
    wide: f64,
    is_open: bool,
    is_filled: bool,
    is_cut: bool,
    is_ended: bool,
}

/// The page, and the lines on it that can be dashes.
struct Strokes<'a> {
    page: &'a Page,
    which: Vec<usize>,
    ends: Ends,
    /// Which lines of the page are known as strokes of a dashed line or a centre line: they are no edges, and hold no gap.
    known: Vec<bool>,
}

impl<'a> Strokes<'a> {
    fn new(page: &'a Page, which: Vec<usize>) -> Self {
        Self {
            page,
            ends: Ends::new(which.iter().flat_map(|i| page.lines[*i].0)),
            which,
            known: vec![false; page.lines.len()],
        }
    }

    fn lines(&self) -> impl Iterator<Item = Line> {
        self.page.lines.iter().map(|(line, _)| *line)
    }

    fn pen(&self, e: usize) -> Option<&Pen> {
        self.page.lines[self.which[e / 2]].1.as_ref()
    }

    fn end(&self, e: usize) -> Point {
        self.page.lines[self.which[e / 2]].0[e % 2]
    }

    /// The end at which the line goes on behind a gap, when it is left at the end `e`. A stroke that lies over the gap is none: an
    /// extension line can lie on a centre line.
    fn next(&self, e: usize) -> Option<usize> {
        let (from, here) = (self.end(e ^ 1), self.end(e));
        let gap = |f: &usize| {
            let (there, to) = (self.end(*f), self.end(*f ^ 1));
            let is_longer = distance(from, here) >= distance(there, to);
            let way = way_of(if is_longer { [from, here] } else { [there, to] });
            let ahead = |p: Point, q: Point| dot(minus(q, p), way);
            let on = |p: Point| cross(minus(p, here), way).abs() < ABOUT;
            let gap = ahead(here, there);
            let fits = gap > TOUCH && gap < WIDEST && ahead(from, here) > 0.0;
            let goes_on = ahead(there, to) > 0.0 && [from, there, to].into_iter().all(on);
            (fits && goes_on && self.pen(e) == self.pen(*f)).then_some((gap, *f))
        };
        let all = self.ends.around(here);
        let all = all.iter().filter(|f| **f / 2 != e / 2).filter_map(gap);
        all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, f)| f)
    }

    /// Strokes that follow each other, each as the end where it begins.
    fn chains(&self) -> Vec<Vec<usize>> {
        let ends = 0..2 * self.which.len();
        let next: Vec<Option<usize>> = ends.map(|e| self.next(e)).collect();
        // Only when each is the next one of the other.
        let goes_on = |e: usize| next[e].filter(|f| next[*f] == Some(e));
        let mut used = vec![false; self.which.len()];
        let mut out = Vec::new();
        for first in (0..next.len()).filter(|e| goes_on(*e).is_none()) {
            let (mut chain, mut at) = (Vec::new(), Some(first));
            while let Some(e) = at.filter(|e| !used[e / 2]) {
                used[e / 2] = true;
                chain.push(e);
                at = goes_on(e ^ 1);
            }
            out.push(chain);
        }
        out
    }

    /// The line that all of these strokes are, or none. `gaps`: those between them.
    fn joined(&self, strokes: &[usize], gaps: &[Gap]) -> Option<Joined> {
        let row = [self.end(*strokes.first()?), self.end(strokes.last()? ^ 1)];
        let stroke = |e: &usize| [self.end(*e), self.end(*e ^ 1)];
        let long = |e: &usize| distance(self.end(*e), self.end(*e ^ 1));
        let gap = gaps.first()?.wide;
        let dash = kind(&Row {
            long: strokes.iter().map(long).collect(),
            gap,
            is_mark: strokes.len() == LEAST && self.is_cross(stroke(&strokes[1])),
        })?;
        let is_straight = strokes.iter().all(|e| is_along(stroke(e), row, BESIDE));
        // A centre line can have an extension line along it. In the gaps of a hidden line there is nothing.
        let is_filled = dash == "dash" && gaps.iter().any(|gap| gap.is_filled);
        // The marks of two holes side by side: the cross of a mark is no dash.
        let is_marks = dash == "dash" && strokes.iter().any(|e| self.is_cross(stroke(e)));
        (is_straight && !is_filled && !is_marks && !self.has_heads(row)).then(|| Joined {
            line: row,
            strokes: strokes.iter().map(|e| self.which[e / 2]).collect(),
            dash,
            width: self.pen(strokes[0]).map_or(0.0, |p| p.width),
            gap,
            inner: long(&strokes[1]),
        })
    }

    /// The same, perhaps without the first or the last stroke: what goes on at an end of a line, such as an extension line, is no dash.
    /// With the numbers of its first and its last stroke.
    fn found(
        &self,
        chain: &[usize],
        gaps: &[Gap],
        [from, to]: [usize; 2],
    ) -> Option<(Joined, [usize; 2])> {
        let cuts = [[0, 0], [0, 1], [1, 0], [1, 1]];
        cuts.iter().find_map(|[a, b]| {
            let (from, to) = (from + a, to.checked_sub(*b)?);
            let strokes = chain.get(from..=to)?;
            Some((self.joined(strokes, gaps.get(from..to)?)?, [from, to]))
        })
    }

    /// The dashed lines of one chain. Each is proven by strokes with free gaps alone. Once it is, it goes on in the same rhythm where an edge
    /// crosses it: a hidden hole runs through a collar.
    fn lines_of(&self, chain: &[usize]) -> Vec<Joined> {
        if chain.len() < LEAST {
            return Vec::new();
        }
        let gap = |two: &[usize]| {
            let line = [self.end(two[0] ^ 1), self.end(two[1])];
            let is_ended = self.is_ended(line);
            Gap {
                wide: distance(line[0], line[1]),
                is_ended,
                is_open: !is_ended && self.is_open(line, self.pen(two[0])),
                is_filled: self.is_filled(line),
                is_cut: self.lines().any(|l| crosses(l, line)),
            }
        };
        let gaps: Vec<Gap> = chain.windows(2).map(gap).collect();
        let (mut out, mut begin, mut from) = (Vec::new(), 0, 0);
        while from + LEAST <= chain.len() {
            let is_same = |gap: &&Gap| is_even(gap.wide, gaps[from].wide);
            let free = gaps[from..].iter().take_while(|g| is_same(g) && g.is_open);
            let to = from + free.count();
            let proven = self
                .found(chain, &gaps, [from, to])
                .filter(|(line, [a, b])| {
                    // An extension line can leave a gap at each dimension line that it meets.
                    let is_cut = gaps[*a..*b].iter().all(|gap| gap.is_cut);
                    !is_cut && !self.carry(&chain[*a..=*b], line.line)
                });
            let Some((line, [first, last])) = proven else {
                // A stroke at the end that is in no row can be the first one of the next.
                from = to.max(from + 1);
                continue;
            };
            let goes_on = |gap: &&Gap| is_same(gap) && !gap.is_ended;
            let before = gaps[begin..first].iter().rev().take_while(goes_on).count();
            let behind = gaps[last..].iter().take_while(goes_on).count();
            let whole = self.found(chain, &gaps, [first - before, last + behind]);
            let whole = whole.filter(|(_, [a, b])| *a <= first && last <= *b);
            let (line, [_, last]) = whole.unwrap_or((line, [first, last]));
            if line.dash == "dash" || !self.is_piece(&line) {
                out.push(line);
            }
            (begin, from) = (last + 1, last + 1);
        }
        out
    }
}

fn is_near(p: Point, q: Point) -> bool {
    distance(p, q) < AT
}

impl Page {
    /// Whether strokes are put together on this page.
    pub fn joins_strokes(&self) -> bool {
        !self.joined_strokes().is_empty()
    }

    /// The dashed lines and centre lines whose strokes are lines of their own. A page of a PDF alone: on a picture they are joined
    /// where the ink is (scan/pens.rs).
    pub(crate) fn joined_strokes(&self) -> Vec<Joined> {
        let is_pdf = self.quality.is_none() && !self.scanned && !self.strokes_apart;
        let few = self.lines.len() + self.arcs.len() <= MOST;
        let Some(heavy) = self.width_of_edges().filter(|_| is_pdf && few) else {
            return Vec::new();
        };
        let is_thin = |(line, pen): &(Line, Option<Pen>)| {
            let pen = pen.as_ref().filter(|p| p.dash == "none");
            pen.is_some_and(|p| p.width < THINNER * heavy) && distance(line[0], line[1]) > TOUCH
        };
        // A stroke that is drawn twice counts once, and both go.
        let mut same: BTreeMap<[i64; 4], Vec<usize>> = BTreeMap::new();
        for i in (0..self.lines.len()).filter(|i| is_thin(&self.lines[*i])) {
            let [a, b] = self.lines[i]
                .0
                .map(|p| p.map(|v| (v * 50.0).round() as i64));
            let ([x, y], [u, v]) = (a.min(b), a.max(b));
            same.entry([x, y, u, v]).or_default().push(i);
        }
        let first = |twins: &Vec<usize>| twins[0];
        let mut strokes = Strokes::new(self, same.values().map(first).collect());
        let twins: BTreeMap<usize, &Vec<usize>> = same.values().map(|t| (t[0], t)).collect();
        let chains = strokes.chains();
        let mut out: Vec<Joined> = Vec::new();
        // A hidden line and a centre line can cross in a gap. Where one of them is known, the other one is asked again.
        for _ in 0..PASSES {
            let before = out.len();
            out = chains.iter().flat_map(|c| strokes.lines_of(c)).collect();
            for row in &out {
                row.strokes.iter().for_each(|i| strokes.known[*i] = true);
            }
            if out.len() == before {
                break;
            }
        }
        let has_left = strokes.has_left(&chains, &out);
        for row in &mut out {
            let pen = &self.lines[row.strokes[0]].1;
            let all = row.strokes.iter().filter_map(|i| twins.get(i)).copied();
            let all = all.flatten().copied();
            row.strokes = all.filter(|i| self.lines[*i].1 == *pen).collect();
        }
        // Hidden lines of which one is not seen, or ends nobody knows where, make another part: a view with walls of a hole and without its
        // floor. What one view lacks, the others are compared with, so then the whole page stays as it is drawn, its centre lines too.
        if has_left || !ends::run_to_edges(self, &mut out) {
            return Vec::new();
        }
        out
    }
}
