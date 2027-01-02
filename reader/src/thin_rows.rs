//! Which signs of single strokes can be letters, and how their row runs (#492): signs of one pen and one height that stand on one line,
//! close together, level, upright or along a slanted line of the sheet. What goes on from them (a point, a dash, a 1, an Ø) goes with them.
//! A sign alone has to be as high as the letters of such rows, and to stand at a line. In doubt it is a line of the part, and stays one.
//! Provenance: original code; plane geometry.

mod points;

use crate::pen::Pen;
use crate::shape::{LARGEST, area_of};
use crate::shapes::{Point, distance};
use crate::thin_forms::{Kind, is_pointed};
use crate::thin_ways::{is_beside, slanted};
use std::f64::consts::FRAC_PI_2;

/// Points: what is lower is no letter.
const LOW: f64 = 1.5;
/// Of the height of the letters: so far apart are two of them at most, and so little higher or lower is one.
const GAP: f64 = 0.95;
const OFF: f64 = 0.12;
/// So far a sign as Ø or a comma goes out of the row, and so high or wide it is at most.
const OVER: f64 = 0.3;
const MOST: f64 = 1.7;
/// So wide is a letter.
const WIDE: f64 = 1.4;
/// So far from it a dash of the same line lies.
const DASH: f64 = 3.0;
/// So near a line stands a sign that is alone, and so little other than the known ones is its height.
const BESIDE: f64 = 1.0;
const SAME: f64 = 0.1;
/// So often a row goes on to the next signs.
const STEPS: usize = 12;

/// A sign: strokes that touch, or a filled shape, which has no pen and can only be a point.
pub(crate) struct Form<'a> {
    pub lines: Vec<&'a [Point]>,
    pub pen: Option<&'a Pen>,
    pub kind: Kind,
}

/// How the net is shown a sign.
#[derive(Clone, Copy)]
pub(crate) enum As {
    Itself,
    /// It is a short stroke or a dot on the line of the row, here.
    Point(Point),
    /// It is a slash that goes far out of the row: so much of it is as high as the letters.
    Slash([Point; 2]),
}

/// A sign that can be a letter, how its row is turned on the page, and how high the letters of the row are.
pub(crate) struct Found {
    pub form: usize,
    pub turned: f64,
    pub cap: f64,
    pub drawn: As,
    /// Its strokes meet in a point at the foot.
    pub is_pointed: bool,
}

/// From, head, to, foot, along the row and across it.
type Area = [f64; 4];

struct Row {
    /// Those that say where the row is, and what goes with them.
    letters: Vec<usize>,
    more: Vec<usize>,
    drawn: Vec<(usize, As)>,
    turned: f64,
    head: f64,
    foot: f64,
}

impl Row {
    fn cap(&self) -> f64 {
        self.foot - self.head
    }

    fn all(&self) -> impl Iterator<Item = usize> {
        self.letters.iter().chain(&self.more).copied()
    }
}

/// The signs as they lie in rows that run one way.
struct Ground<'a> {
    forms: &'a [Form<'a>],
    areas: Vec<Area>,
    /// Those that are looked at, by where they begin.
    order: Vec<usize>,
    way: f64,
}

fn gap(a: &Area, b: &Area) -> f64 {
    a[0].max(b[0]) - a[2].min(b[2])
}

fn middle(all: impl Iterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = all.collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

impl<'a> Ground<'a> {
    fn new(forms: &'a [Form], among: Vec<usize>, way: f64) -> Self {
        let (sin, cos) = way.sin_cos();
        let back = |p: &Point| [cos * p[0] + sin * p[1], cos * p[1] - sin * p[0]];
        let area = |f: &Form| {
            let points: Vec<Point> = f.lines.iter().copied().flatten().map(back).collect();
            area_of(points.iter())
        };
        let areas: Vec<Area> = forms.iter().map(area).collect();
        let mut order = among;
        order.sort_by(|a, b| areas[*a][0].total_cmp(&areas[*b][0]));
        Self {
            forms,
            areas,
            order,
            way,
        }
    }

    /// Those that can lie within so much of this one along the row.
    fn near(&self, area: &Area, room: f64) -> &[usize] {
        let from = area[0] - room - MOST * LARGEST;
        let low = self.order.partition_point(|i| self.areas[*i][0] < from);
        let high = (self.order).partition_point(|i| self.areas[*i][0] < area[2] + room);
        &self.order[low..high.max(low)]
    }

    /// Signs as high as each other, on one line.
    fn rows(&self, turned: f64) -> Vec<Row> {
        let high = |i: usize| self.areas[i][3] - self.areas[i][1];
        let is_one = |i: &usize| {
            let [u0, _, u1, _] = self.areas[*i];
            let h = high(*i);
            let is_sign = self.forms[*i].pen.is_some() && self.forms[*i].kind != Kind::Plain;
            is_sign && h > LOW && u1 - u0 < WIDE * h
        };
        let all: Vec<usize> = self.order.iter().copied().filter(is_one).collect();
        let mut seen = vec![false; self.forms.len()];
        let mut out = Vec::new();
        for start in &all {
            if std::mem::replace(&mut seen[*start], true) {
                continue;
            }
            let (mut letters, mut open) = (Vec::new(), vec![*start]);
            while let Some(i) = open.pop() {
                letters.push(i);
                let (a, h) = (self.areas[i], high(i));
                for k in self.near(&a, GAP * h).iter().filter(|k| is_one(k)) {
                    let b = self.areas[*k];
                    let on_line = [1, 3].iter().all(|n| (a[*n] - b[*n]).abs() < OFF * h);
                    let is_next = on_line && gap(&a, &b) < GAP * h;
                    if is_next && !seen[*k] && self.forms[*k].pen == self.forms[i].pen {
                        seen[*k] = true;
                        open.push(*k);
                    }
                }
            }
            let [head, foot] = [1, 3].map(|n| middle(letters.iter().map(|i| self.areas[*i][n])));
            out.push(Row {
                letters,
                more: Vec::new(),
                drawn: Vec::new(),
                turned,
                head,
                foot,
            });
        }
        out
    }

    /// Does another line go on from this dash, as in a dashed line or a centre line?
    fn is_dashed(&self, dash: usize, row: &Row) -> bool {
        let (a, h) = (self.areas[dash], row.cap());
        let is_level = |b: &Area| b[3] - b[1] < OFF * h && (b[3] - a[3]).abs() < OFF * h;
        self.near(&a, DASH * h).iter().any(|k| {
            let b = &self.areas[*k];
            *k != dash
                && self.forms[*k].kind == Kind::Plain
                && is_level(b)
                && gap(&a, b) > 0.0
                && gap(&a, b) < DASH * h
        })
    }

    /// Can this sign stand in the row beside or over this one of it?
    fn goes_on(&self, one: usize, row: &Row, at: &Area) -> bool {
        let (b, h) = (self.areas[one], row.cap());
        let (wide, high, mid) = (b[2] - b[0], b[3] - b[1], (b[1] + b[3]) / 2.0);
        let is_in = mid > row.head - OVER * h && mid < row.foot + OVER * h;
        if !is_in || wide.max(high) > MOST * h || gap(at, &b) > GAP * h {
            return false;
        }
        if self.forms[one].kind != Kind::Plain || wide.max(high) < OVER * h {
            return true;
        }
        if high < OFF * h {
            // Over or under another stroke it is a part of ± or =, and beside a letter a minus.
            let is_over = gap(at, &b) < -0.5 * wide;
            let is_minus = ((row.head + row.foot) / 2.0 - mid).abs() < OVER * h && wide < h;
            return is_over || is_minus && !self.is_dashed(one, row);
        }
        // A 1, an I or a stroke as in 1/2. It stands on the line, and is as high as the letters.
        let is_high = [(b[1], row.head), (b[3], row.foot)];
        is_high.iter().all(|(a, b)| (a - b).abs() < 1.5 * OFF * h) && wide < 0.8 * h
            || self.slash(one, row).is_some()
    }

    fn with_more(&self, row: &mut Row, is_used: &mut [bool]) {
        let pen = self.forms[row.letters[0]].pen;
        let mut ends = row.letters.clone();
        for _ in 0..STEPS {
            let mut next = Vec::new();
            for i in ends {
                let a = self.areas[i];
                for k in self.near(&a, GAP * row.cap()) {
                    let near = || self.near(&self.areas[*k], 0.0);
                    let is_of_row = || self.forms[*k].pen == pen || self.is_point(*k, row, near());
                    if !is_used[*k] && self.goes_on(*k, row, &a) && is_of_row() {
                        is_used[*k] = true;
                        next.push(*k);
                    }
                }
            }
            if next.is_empty() {
                return;
            }
            row.more.extend(&next);
            ends = next;
        }
    }

    /// The rows with all that goes with them, the longest first.
    fn whole(&self, turned: f64) -> Vec<Row> {
        let (mut rows, mut out) = (self.rows(turned), Vec::new());
        rows.sort_by_key(|r| std::cmp::Reverse(r.letters.len()));
        let mut is_used = vec![false; self.forms.len()];
        for mut row in rows {
            // One letter can be taken by a longer row: an Ø, or a small letter.
            if row.letters.iter().any(|i| is_used[*i]) {
                continue;
            }
            row.letters.iter().for_each(|i| is_used[*i] = true);
            self.with_more(&mut row, &mut is_used);
            row.drawn = (row.more.iter())
                .map(|i| (*i, self.drawn(*i, &row)))
                .collect();
            out.push(row);
        }
        out
    }
}

/// Each sign that can be a letter, once. `page`: its lines, also the straight strokes of the signs.
pub(crate) fn rows(forms: &[Form], page: &[Vec<Point>]) -> Vec<Found> {
    let on_page: Vec<Area> = (forms.iter())
        .map(|f| area_of(f.lines.iter().copied().flatten()))
        .collect();
    let all = || (0..forms.len()).collect();
    let mut rows = Ground::new(forms, all(), 0.0).whole(0.0);
    // From below, as a drawing has them: 25 in straight strokes is a clean 52 from above, and few letters do not say which it is.
    rows.extend(Ground::new(forms, all(), -FRAC_PI_2).whole(-FRAC_PI_2));
    for (way, lines) in slanted(page) {
        let is_at = |i: &usize| {
            let area = &on_page[*i];
            lines.iter().any(|l| is_beside(area, l, LARGEST))
        };
        let among: Vec<usize> = (0..forms.len()).filter(is_at).collect();
        if !among.is_empty() {
            rows.extend(Ground::new(forms, among, way).whole(way));
        }
    }
    let signs = |r: &Row, is: fn(Kind) -> bool| {
        let all = r.letters.iter().filter(|i| is(forms[**i].kind));
        all.count()
    };
    let (mut sure, alone): (Vec<Row>, Vec<Row>) = (rows.into_iter())
        .filter(|r| signs(r, |k| k == Kind::Letter) > 0)
        .partition(|r| r.letters.len() > 1);
    // So high are the letters, and by this pen they are drawn.
    let known: Vec<(f64, Option<&Pen>)> = (sure.iter())
        .map(|r| (r.cap(), forms[r.letters[0]].pen))
        .collect();
    sure.extend(alone.into_iter().filter(|r| {
        let (cap, one) = (r.cap(), r.letters[0]);
        let is_known =
            (known.iter()).any(|(c, pen)| (cap / c - 1.0).abs() < SAME && *pen == forms[one].pen);
        is_known
            && r.all().any(|i| {
                let long = |l: &[Point]| l.len() > 2 || distance(l[0], l[1]) > MOST * cap;
                let mut lines = page.iter().filter(|l| long(l));
                lines.any(|l| is_beside(&on_page[i], l, BESIDE * cap))
            })
    }));
    // The longest row says how a letter stands.
    sure.sort_by_key(|r| (std::cmp::Reverse(r.letters.len()), r.turned != 0.0));
    let mut turned: Vec<Option<f64>> = vec![None; forms.len()];
    let mut out = Vec::new();
    for row in sure {
        let is_other = |i: &usize| turned[*i].is_some_and(|t| t != row.turned);
        if row.letters.iter().any(is_other) {
            continue;
        }
        let (sin, cos) = row.turned.sin_cos();
        let turned_back = |p: &Point| [cos * p[0] + sin * p[1], cos * p[1] - sin * p[0]];
        for form in row.all() {
            if turned[form].is_none() {
                turned[form] = Some(row.turned);
                out.push(Found {
                    form,
                    turned: row.turned,
                    cap: row.cap(),
                    drawn: (row.drawn.iter())
                        .find(|(i, _)| *i == form)
                        .map_or(As::Itself, |(_, drawn)| *drawn),
                    is_pointed: forms[form].kind == Kind::Letter
                        && is_pointed(&forms[form].lines, turned_back),
                });
            }
        }
    }
    out
}
