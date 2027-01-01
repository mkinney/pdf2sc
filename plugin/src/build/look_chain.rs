//! The straight chain lines that no round of the built part explains (#384). A closed box of them is a frame for a note; one through the
//! middle of the outline or between equal holes shows that both sides are alike. Any other one is said: as a remark where a view shows
//! that no round is there, else as a mark at the sizes that lead to it, because a hole can be missing. So is an empty crossing of two
//! lines, also of those through rows of holes.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-asked.md.

use super::axes::in_the_middle;
use super::beyond::Across;
use super::look::{Built, NEAR, built, side_holes};
use super::look_middle::on_middle;
use super::look_odd::sizes_at;
use super::look_thread::reach;
use super::page::{Line, P, dist, near};
use super::places::AGREE;
use super::sheet::{Lines, Marked, Sheet};
use super::sides::{page_at, place_on, runs, toward};
use crate::measure::tidy;
use serde_json::Value;

/// Points: the ends of two lines that meet.
const MEETS: f64 = 1.0;
/// So many times as far as a middle line goes on past its round: farther outside of its view it carries a size.
const CARRIES: f64 = 2.0;

/// What is said about a line, or about the place where two of them cross.
#[derive(Clone, Debug, PartialEq)]
pub struct Stray {
    /// In words, without a full stop.
    pub text: String,
    /// The sizes that lead there, by their numbers, when a round could be missing. None: it is only a remark.
    pub sizes: Vec<usize>,
}

/// What a line shows.
#[derive(Clone, Copy, PartialEq)]
enum Shows {
    /// The axis of a round that this view shows as one, and it goes on far past it.
    Row,
    /// Both sides of it are alike.
    Alike,
    /// Something else that needs no round.
    Known,
    /// Both sides are alike, but the part could be round about it.
    Round,
    Nothing,
}

/// One view of the built part, and the chain lines of the drawing in it.
struct Seen<'a> {
    at: usize,
    sheet: &'a Sheet,
    all: &'a [Built],
    scale: f64,
    lines: Vec<Line>,
}

/// The paper's way across a line, when it is level or upright.
fn across((a, b): &Line) -> Option<usize> {
    (0..2).find(|k| near(a[*k], b[*k], 0.05))
}

/// How far a point lies beside a line, and whether it lies between its ends.
fn beside(p: P, (a, b): &Line) -> (f64, bool) {
    let long = dist(*a, *b).max(1e-9);
    let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let from = [p[0] - a[0], p[1] - a[1]];
    let along = from[0] * way[0] + from[1] * way[1];
    let off = (from[0] * way[1] - from[1] * way[0]).abs();
    (off, -MEETS < along && along < long + MEETS)
}

/// Where two lines cross, when both go through that place.
fn crossing(l: &Line, m: &Line) -> Option<P> {
    let way = |(a, b): &Line| [b[0] - a[0], b[1] - a[1]];
    let (u, v) = (way(l), way(m));
    let area = u[0] * v[1] - u[1] * v[0];
    if area.abs() < 0.1 * dist(l.0, l.1) * dist(m.0, m.1) {
        return None;
    }
    let t = ((m.0[0] - l.0[0]) * v[1] - (m.0[1] - l.0[1]) * v[0]) / area;
    let at = [l.0[0] + t * u[0], l.0[1] + t * u[1]];
    (beside(at, l).1 && beside(at, m).1).then_some(at)
}

impl Seen<'_> {
    fn part(&self) -> &Built {
        &self.all[self.at]
    }

    /// The middles of the rounds of the built part on the page, and their radii in points.
    fn rounds(&self) -> impl Iterator<Item = (P, f64)> {
        let part = self.part();
        let on_page = |(c, r): &(P, f64)| (part.place(*c), r * self.scale);
        part.rounds.iter().map(on_page)
    }

    /// How far the built part goes along an axis, in points: by a view, or by the thickness that no view shows.
    fn extent(&self, axis: usize) -> Option<f64> {
        let ways = self.all.iter().flat_map(|b| [(b, 0), (b, 1)]);
        let mut its = ways.filter(|(b, k)| runs(b.view.role)[*k].0 == axis);
        let thick = || {
            let thick = |m: &Marked| match m {
                Marked::Thick(_, mm) => Some(mm * self.scale),
                _ => None,
            };
            self.sheet.sizes.iter().find_map(thick)
        };
        its.next().map(|(b, k)| b.view.size()[k]).or_else(thick)
    }

    /// A bar that is as high as it is deep, and no view of its end: it could be round, and the line its axis.
    fn could_be_round(&self, k: usize) -> bool {
        let role = self.part().view.role;
        let along = runs(role)[1 - k].0;
        let end = self.all.iter().any(|b| toward(b.view.role).0 == along);
        let wide = self.part().view.size()[k];
        let deep = self.extent(toward(role).0);
        !end && deep.is_none_or(|deep| near(deep, wide, 1.5))
    }

    /// Whether the line is a side of a closed box whose corners are no middles of rounds.
    fn in_box(&self, line: &Line) -> bool {
        let next = |at: P, not: &Line| {
            let mut all = self.lines.iter().filter(|l| *l != not);
            let mut meet = all.by_ref().filter_map(|l| {
                let ends = [(l.0, l.1), (l.1, l.0)];
                let its = ends.into_iter().find(|(p, _)| dist(*p, at) < MEETS)?;
                Some((l, its.1))
            });
            let first = meet.next()?;
            meet.next().is_none().then_some(first)
        };
        let (mut now, mut at, mut corners) = (line, line.1, vec![line.0]);
        for _ in 0..3 {
            corners.push(at);
            let Some((l, end)) = next(at, now) else {
                return false;
            };
            (now, at) = (l, end);
        }
        let square = corners.windows(2).all(|c| across(&(c[0], c[1])).is_some());
        let on_round = |c: &P| self.rounds().any(|(o, _)| dist(o, *c) < NEAR);
        square && dist(at, line.0) < MEETS && !corners.iter().any(on_round)
    }

    /// Whether two equal holes lie on both sides of the line, as in a mirror, and it runs past both.
    fn between_equal(&self, line: &Line, k: usize) -> bool {
        let reaches = |c: P| {
            let (low, high) = (
                line.0[1 - k].min(line.1[1 - k]),
                line.0[1 - k].max(line.1[1 - k]),
            );
            low - MEETS < c[1 - k] && c[1 - k] < high + MEETS
        };
        let all: Vec<(P, f64)> = self.rounds().filter(|(c, _)| reaches(*c)).collect();
        all.iter().any(|(c, r)| {
            let mut there = *c;
            there[k] = 2.0 * line.0[k] - c[k];
            let is = |(o, s): &(P, f64)| {
                dist(*o, there) < NEAR && near(*r, *s, 1.5 * AGREE * self.scale)
            };
            !near(there[k], c[k], NEAR) && all.iter().any(is)
        })
    }

    fn shows(&self, line: &Line) -> Shows {
        let (sheet, part) = (self.sheet, self.part());
        let marks = Lines {
            lines: self.lines.clone(),
            arcs: Vec::new(),
        };
        let holes = side_holes(sheet, self.at, self.scale);
        let its = (sheet.side == Some(self.at), holes.as_slice());
        let thread = |at: P| reach(sheet, self.at, at, self.scale);
        let explained = on_middle(line, &marks, part, self.all, its, thread, sheet.beyond);
        let k = across(line);
        let alike = k.is_some_and(|k| in_the_middle(line, &part.view, k));
        if !explained && alike && k.is_some_and(|k| self.could_be_round(k)) {
            return Shows::Round;
        }
        if self.in_box(line) {
            return Shows::Known;
        }
        if alike || k.is_some_and(|k| self.between_equal(line, k)) {
            return Shows::Alike;
        }
        if !explained {
            return Shows::Nothing;
        }
        let v = &part.view;
        let out = [line.0, line.1].map(|p| {
            let off = |k: usize, low: f64, high: f64| (low - p[k]).max(p[k] - high);
            off(0, v.x0, v.x1).max(off(1, v.y0, v.y1))
        });
        let carries = out.iter().any(|o| *o > CARRIES * sheet.beyond);
        if self.on(line).next().is_some() && !carries {
            Shows::Row
        } else {
            Shows::Known
        }
    }

    /// The rounds on a line.
    fn on<'b>(&'b self, line: &'b Line) -> impl Iterator<Item = (P, f64)> + 'b {
        self.rounds().filter(|(c, _)| {
            let (off, between) = beside(*c, line);
            off < NEAR && between
        })
    }

    /// Whether a line can come from a round at this place, where it crosses the other one: it belongs to none, or it goes on past its
    /// own. One that shows that both sides are alike can when the other line has a round on one side only.
    fn leads_to(&self, line: &Line, shows: Shows, (other, its): (&Line, Shows), at: P) -> bool {
        let far = || {
            self.on(line)
                .all(|(c, r)| dist(c, at) > r + self.sheet.beyond)
        };
        let one_sided = || {
            let there = |c: P| [2.0 * at[0] - c[0], 2.0 * at[1] - c[1]];
            let has = |p: P| self.on(other).any(|(c, _)| dist(c, p) < NEAR);
            self.on(other).any(|(c, _)| !has(there(c)))
        };
        match shows {
            Shows::Nothing => true,
            Shows::Row => far(),
            Shows::Alike => {
                its == Shows::Nothing || self.on(line).next().is_some() && far() && one_sided()
            }
            Shows::Round | Shows::Known => false,
        }
    }

    /// Whether the views show that no round belongs to this line: the one that looks along it has nothing at its place, and hidden
    /// lines would show the walls.
    fn none_there(&self, line: &Line) -> bool {
        let Some(k) = across(line) else {
            return false;
        };
        let v = &self.part().view;
        let (axis, at) = place_on(v, k, line.0[k]);
        let along = runs(v.role)[1 - k].0;
        let shown = self.all.iter().zip(&self.sheet.views).enumerate();
        let mut ends = shown.filter(|(_, (b, _))| toward(b.view.role).0 == along);
        let own = &self.sheet.views[self.at].hidden;
        ends.any(|(i, (end, on))| {
            let j = usize::from(runs(end.view.role)[0].0 != axis);
            let there = page_at(&end.view, j, at);
            let more = self
                .sheet
                .across
                .iter()
                .filter(|a| a.view == i)
                .map(|a| &a.line);
            let mut chains = on.middles.lines.iter().chain(more);
            let hides = !own.lines.is_empty() || !on.hidden.lines.is_empty();
            hides && !chains.any(|l| across(l) == Some(j) && near(l.0[j], there, 1.0))
        })
    }

    /// Where it is, in words.
    fn place(&self, at: P, ways: &[usize], (factor, sign): (f64, &str)) -> String {
        let v = &self.part().view;
        let one = |k: &usize| {
            let (from, end) = [(v.x0, "left"), (v.y0, "upper")][*k];
            let far = (at[*k] - from) / self.scale / factor;
            let far = tidy(far, if factor > 1.0 { 2 } else { 1 });
            format!("{far} {sign} from its {end} end")
        };
        let all: Vec<String> = ways.iter().map(one).collect();
        format!("{}, about {}", v.called(), all.join(" and "))
    }

    fn sizes(&self, at: P, ways: &[usize]) -> Vec<usize> {
        let all = ways.iter().flat_map(|k| sizes_at(self.sheet, *k, at[*k]));
        let mut all: Vec<usize> = all.collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    fn strays(&self, unit: (f64, &str)) -> Vec<Stray> {
        let shows: Vec<Shows> = self.lines.iter().map(|l| self.shows(l)).collect();
        let (mut out, mut crossed) = (Vec::new(), vec![false; shows.len()]);
        let mut places: Vec<P> = Vec::new();
        for (i, l) in self.lines.iter().enumerate() {
            for (n, m) in self.lines.iter().enumerate().skip(i + 1) {
                let Some(at) = crossing(l, m) else {
                    continue;
                };
                let leads = self.leads_to(l, shows[i], (m, shows[n]), at)
                    && self.leads_to(m, shows[n], (l, shows[i]), at);
                let filled = self.rounds().any(|(c, _)| dist(c, at) < NEAR);
                if !leads || filled || !self.part().view.holds(&at) {
                    continue;
                }
                (crossed[i], crossed[n]) = (true, true);
                if places.iter().any(|p| dist(*p, at) < MEETS) {
                    continue;
                }
                places.push(at);
                out.push(Stray {
                    text: format!(
                        "two middle lines cross in {}, and the part has no hole there",
                        self.place(at, &[0, 1], unit)
                    ),
                    sizes: self.sizes(at, &[0, 1]),
                });
            }
        }
        for (i, line) in self.lines.iter().enumerate() {
            if crossed[i] || shows[i] != Shows::Nothing {
                continue;
            }
            let middle = [(line.0[0] + line.1[0]) / 2.0, (line.0[1] + line.1[1]) / 2.0];
            let ways = across(line).map_or(vec![0, 1], |k| vec![k]);
            let known = self.none_there(line);
            let text = format!(
                "a middle line in {}, belongs to no round of the part",
                self.place(middle, &ways, unit)
            );
            out.push(Stray {
                text,
                sizes: if known {
                    Vec::new()
                } else {
                    self.sizes(middle, &ways)
                },
            });
        }
        out
    }
}

/// Each view with its chain lines: those inside of it, and those that go on beyond it.
fn seen<'a>(sheet: &'a Sheet, all: &'a [Built], scale: f64) -> Vec<Seen<'a>> {
    let views = sheet.views.iter().enumerate();
    let of = |(at, on): (usize, &super::sheet::Shown)| {
        let more = sheet.across.iter().filter(|a| a.view == at).map(|a| a.line);
        Seen {
            at,
            sheet,
            all,
            scale,
            lines: on.middles.lines.iter().copied().chain(more).collect(),
        }
    };
    views.map(of).collect()
}

/// Whether a chain line inside of this view can be the axis of a round part that was taken for a square one.
pub(super) fn can_be_round(sheet: &Sheet, all: &[Built], scale: f64, view: usize) -> bool {
    let seen = seen(sheet, all, scale);
    let inside = &sheet.views[view].middles.lines;
    inside.iter().any(|l| seen[view].shows(l) == Shows::Round)
}

/// What is said about the chain lines of a part that looks like its drawing. `unit`: how many mm one of the drawing is, and its sign.
pub fn strays(sheet: &Sheet, shots: &[Value], unit: (f64, &str)) -> Vec<Stray> {
    if sheet.no_witness {
        // Nothing of the part can be found on the page: what the drawing itself does not explain is asked.
        let loose = sheet.across.iter().filter(|a| a.loose);
        let ask = |a: &Across| Stray {
            text: format!(
                "a middle line in {} belongs to no round of the drawing",
                sheet.views[a.view].view().called()
            ),
            sizes: sizes_at(
                sheet,
                across(&a.line).unwrap_or(0),
                a.line.0[across(&a.line).unwrap_or(0)],
            ),
        };
        return loose.map(ask).collect();
    }
    let Ok((scale, all)) = built(sheet, shots) else {
        return Vec::new();
    };
    let seen = seen(sheet, &all, scale);
    seen.iter().flat_map(|s| s.strays(unit)).collect()
}
