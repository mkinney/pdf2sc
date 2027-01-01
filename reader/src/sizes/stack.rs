//! Texts above each other: a fraction with its bar, and the two limits beside a size.
//! Provenance: port of `stack` and `barOf` in `web/page/read-limits.js`, of this repository.

use super::geometry::{Area, around, box_of, grown};
use super::ground::Ground;
use super::level::{has_sign, is_signed};
use super::levels::{crosses, sorted};
use super::limits::{WIDEST, is_plain, limits_of, number_of};
use super::near::Near;
use super::pattern::{Pattern, patterns};
use super::run::{Run, over};
use crate::shapes::Point;

patterns! {
    WHOLE = new(r"^\d+$");
    ENDS_NUMBER = new(r"[\d.,]$");
    ENDS_DIGIT = new(r"\d$");
}

fn whole_number(text: &str) -> Option<u64> {
    WHOLE.is(text).then(|| text.parse().ok()).flatten()
}

/// Does another level line go on from an end of this one? Then it is no bar.
fn goes_on(ground: &Ground, r: &Run, bar: usize, [a, b]: [Point; 2]) -> bool {
    [a, b].iter().any(|end| {
        let here = grown(box_of(&[r.corner(end[0], end[1])]), 0.8);
        r.lines(ground, here).into_iter().any(|(i, l)| {
            let l = sorted(l);
            i != bar
                && l.iter().all(|p| (p[1] - end[1]).abs() < 0.3)
                && l[1][0] - l[0][0] > 0.8
                && ((l[0][0] - end[0]).abs() < 0.8 || (l[1][0] - end[0]).abs() < 0.8)
        })
    })
}

/// What two texts above each other are.
enum What {
    Fraction {
        crossed: bool,
    },
    /// Limits with their signs.
    Signed,
    /// The two limits of one size.
    Pair,
}

enum Bar {
    None,
    Clear,
    Crossed,
}

/// Is there the bar of a fraction between these two? Nothing touches or crosses a bar, and a dimension line goes to its
/// arrows and to other lines. Only an upright line through the middle of it, as a centre line, can also run over a fraction:
/// then a person looks.
fn bar_of(ground: &Ground, up: &Run, down: &Run) -> Bar {
    let (v0, v1) = (down.y + 0.5 * down.size, up.y + 0.1 * up.size);
    let (u0, u1) = (up.x0.min(down.x0), up.x1.max(down.x1));
    let mut found = Bar::None;
    let between = box_of(&[up.corner(u0, v0), up.corner(u1, v1)]);
    for (i, line) in up.lines(ground, between) {
        let [a, b] = sorted(line);
        let e = 0.3 * up.size;
        let fits = (a[1] - b[1]).abs() < 0.1
            && a[1] > v0
            && a[1] < v1
            && a[0] < u0 + e
            && b[0] > u1 - e
            && b[0] - a[0] < 2.0 * (u1 - u0) + up.size;
        let ends = ground.lines[i].ends;
        if !fits
            || ends
                .iter()
                .any(|p| !ground.heads.within(around(*p, 0.8)).is_empty())
        {
            continue;
        }
        let over: Vec<[Point; 2]> = up
            .lines(ground, grown(box_of(&ends), 0.8))
            .into_iter()
            .filter(|(k, l)| *k != i && crosses(*l, [a, b]))
            .map(|(_, l)| l)
            .collect();
        if over.is_empty() {
            return Bar::Clear;
        }
        let through = |[p, q]: &[Point; 2]| {
            (p[0] - q[0]).abs() < 0.3
                && p[0] > a[0] + 1.0
                && p[0] < b[0] - 1.0
                && p[1].max(q[1]) > up.y + up.size
                && p[1].min(q[1]) < down.y
        };
        if over.iter().all(through) && !goes_on(ground, up, i, [a, b]) {
            found = Bar::Crossed;
        }
    }
    found
}

fn place(r: &Run) -> Area {
    r.area(r.x0, r.x1, r.y, r.y + 0.7 * r.size)
}

struct Runs {
    all: Vec<Run>,
    gone: Vec<bool>,
    places: Near<usize>,
}

impl Runs {
    /// The others around a run, in its direction.
    fn close(&self, i: usize) -> Vec<usize> {
        let r = &self.all[i];
        let around = self.places.within(grown(place(r), WIDEST * r.size));
        around
            .into_iter()
            .filter(|k| *k != i && !self.gone[*k] && self.all[*k].same_way(r))
            .collect()
    }

    /// The number right before two texts above each other.
    fn host(&mut self, up: usize, down: usize, both: bool) -> Option<usize> {
        let (a, b) = (&self.all[up], &self.all[down]);
        let (em, x0) = (a.size, a.x0.min(b.x0));
        let mut before = self.close(up);
        before.extend(self.close(down));
        before.sort_unstable();
        before.dedup();
        before.retain(|h| {
            let o = &self.all[*h];
            *h != up && *h != down && !o.stacked && x0 - o.x1 > -0.3 * em && x0 - o.x1 < 1.2 * em
        });
        let level = |h: &usize, o: &Run| (self.all[*h].y - o.y).abs() < 0.12 * em;
        let middle =
            |h: &&usize| self.all[**h].y < a.y - 0.1 * em && self.all[**h].y > b.y + 0.1 * em;
        if let Some(h) = before.iter().find(middle) {
            return Some(*h);
        }
        // The size can also stand on the line of one of its limits (#61). With a number on both lines nobody knows whose they are.
        before.retain(|h| {
            let text = &self.all[*h].text;
            self.all[*h].has_digit() && !is_signed(text) && (level(h, a) || level(h, b))
        });
        let (true, [host]) = (both, &before[..]) else {
            return None;
        };
        let r = &mut self.all[*host];
        r.row = Some([r.y - 0.1 * r.size, r.y + 0.8 * r.size]);
        Some(*host)
    }

    /// Puts two texts above each other together: a fraction, or the limits of a size.
    fn put(&mut self, up: usize, down: usize, what: &What) -> bool {
        let is_signed = matches!(what, What::Signed);
        let mut host = self.host(up, down, is_signed);
        let ends = |h: usize, p: &Pattern| p.is(&self.all[h].text);
        match what {
            What::Fraction { .. } if host.is_some_and(|h| !ends(h, &ENDS_DIGIT)) => return false,
            // 60 and then 60.1 over 59.9 are two texts: one number is never written into another one.
            What::Pair if host.is_some_and(|h| ends(h, &ENDS_NUMBER)) => host = None,
            _ => {}
        }
        let (a, b) = (self.all[up].clone(), self.all[down].clone());
        let em = a.size;
        let (x0, x1) = (a.x0.min(b.x0), a.x1.max(b.x1));
        self.gone[down] = true;
        let target = host.unwrap_or(up);
        self.gone[up] |= host.is_some();
        let r = &mut self.all[target];
        r.from.extend(b.from);
        if host.is_some() {
            r.from.extend(a.from);
        }
        let before = host.map(|_| r.text.clone());
        match (what, before) {
            (What::Fraction { crossed }, before) => {
                r.crossed = *crossed;
                let before = before.map_or(String::new(), |t| t + " ");
                r.text = format!("{before}{}/{}", a.text, b.text);
            }
            (What::Signed, Some(_)) => r.limits = Some([a.text, b.text]),
            // The number that they belong to stands farther away.
            (What::Signed, None) => r.text = format!("{} {}", a.text, b.text),
            (What::Pair, before) => {
                r.text = before.unwrap_or_default() + &a.text;
                r.pair = Some([&a.text, &b.text].map(|t| number_of(t)));
                r.vague = a.vague;
            }
        }
        if host.is_none() {
            (r.x0, r.y) = (x0, (a.y + b.y) / 2.0);
        }
        (r.x1, r.low, r.high) = (x1, b.y - 0.1 * em, a.y + 0.8 * em);
        r.stacked = true;
        if !is_signed || host.is_some() {
            self.behind(target, em);
        }
        true
    }

    /// What goes on right behind it belongs to it.
    fn behind(&mut self, target: usize, em: f64) {
        let r = &self.all[target];
        let next = self.close(target).into_iter().find(|n| {
            let n = &self.all[*n];
            (n.y - r.y).abs() < 0.12 * em && n.x0 - r.x1 > -0.3 * em && n.x0 - r.x1 < em
        });
        if let Some(n) = next.filter(|n| !self.all[*n].stacked) {
            self.gone[n] = true;
            let more = self.all[n].clone();
            let r = &mut self.all[target];
            r.after = Some(more.text);
            r.x1 = more.x1;
            r.from.extend(more.from);
        }
    }
}

pub fn stack(mut all: Vec<Run>, ground: &Ground) -> Vec<Run> {
    let limits = limits_of(&all, ground);
    let mut places = Near::new(&ground.work);
    for (i, (r, vague)) in all.iter_mut().zip(limits.vague).enumerate() {
        r.vague = vague;
        places.add(i, place(r));
    }
    let gone = vec![false; all.len()];
    let mut runs = Runs { all, gone, places };
    for up in 0..runs.all.len() {
        let r = &runs.all[up];
        let signed = is_signed(&r.text);
        if runs.gone[up] || r.stacked || !(signed || is_plain(&r.text)) {
            continue;
        }
        // The nearest one first: of rows close together each keeps its own two limits.
        let mut below = runs.close(up);
        let far = |k: &usize| (runs.all[up].y - runs.all[*k].y).abs();
        below.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for down in below {
            let (a, b) = (&runs.all[up], &runs.all[down]);
            let (em, away) = (a.size, a.y - b.y);
            let least = (a.x1 - a.x0).min(b.x1 - b.x0);
            let is_pair = limits.pairs.get(&up) == Some(&down);
            if away < 0.6 * em
                || (away > 2.0 * em && !is_pair)
                || over(a, b) < 0.5 * least
                || (a.size - b.size).abs() > 0.2 * em
                || b.stacked
            {
                continue;
            }
            let one_sign = [a, b].iter().any(|r| has_sign(&r.text));
            let bar = match (whole_number(&a.text), whole_number(&b.text)) {
                (Some(top), Some(bottom)) if top < bottom && away < 1.7 * em => {
                    bar_of(ground, a, b)
                }
                _ => Bar::None,
            };
            let what = match bar {
                Bar::Clear => What::Fraction { crossed: false },
                Bar::Crossed => What::Fraction { crossed: true },
                Bar::None if signed && is_signed(&b.text) && one_sign => What::Signed,
                Bar::None if is_pair => What::Pair,
                Bar::None => continue,
            };
            if runs.put(up, down, &what) {
                break;
            }
        }
    }
    let kept = runs.all.into_iter().zip(runs.gone);
    kept.filter(|(_, gone)| !gone).map(|(r, _)| r).collect()
}
