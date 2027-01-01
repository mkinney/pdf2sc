//! Tells the letters of a picture from its lines, and puts them into rows as they are read: level, or upright from below. It looks
//! only at the size and the place of the pieces of ink, not at what they say.
//! Provenance: port of `web/page/scan-words.js`, of this repository.

use super::grey::Piece;
use std::collections::{HashMap, HashSet};

/// Squares of a capital's height: a decimal point is at least so large. Finer ink is dust.
const POINT: f64 = 0.006;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Letter,
    /// A straight stroke is a 1, or a dash of a line. Its row decides.
    Stroke,
    /// A point, a sign or a bar.
    Small,
}

#[derive(Clone, Copy)]
struct Item {
    p: Piece,
    role: Role,
}

/// A row of letters. `up`: they stand on their side.
#[derive(Clone, Debug)]
pub struct Word {
    pub items: Vec<Piece>,
    pub up: bool,
    pub x0: usize,
    pub x1: usize,
    pub y0: usize,
    pub y1: usize,
}

/// The rows, the bars of fractions, and the numbers of all pieces that are taken.
pub struct Words {
    pub words: Vec<Word>,
    pub bars: Vec<(Piece, bool)>,
    pub taken: HashSet<u16>,
}

/// Through the middle of a bar, from end to end.
pub fn middle_line(p: &Piece, up: bool) -> [[f64; 2]; 2] {
    let middle = |a: usize, b: usize| (a + b) as f64 / 2.0;
    if up {
        let x = middle(p.x0, p.x1);
        [[x, p.y0 as f64], [x, p.y1 as f64]]
    } else {
        let y = middle(p.y0, p.y1);
        [[p.x0 as f64, y], [p.x1 as f64, y]]
    }
}

fn role_of(p: &Piece, cap: f64) -> Option<Role> {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    let (long, short) = (w.max(h), w.min(h));
    // The point of small letters has only a pixel or two.
    if (p.n as f64) < POINT * cap * cap {
        return None;
    }
    if long > 1.75 * cap {
        // Letters that touch are one piece, as high as a letter. Ø8 fills 0.6 of its box.
        let row = (0.8..1.3).contains(&(short / cap)) && long < 6.0 * cap;
        let share = p.n as f64 / (w * h);
        return (row && (0.22..0.7).contains(&share)).then_some(Role::Letter);
    }
    if long < 0.55 * cap {
        return Some(Role::Small);
    }
    if short < 0.3 * long {
        return Some(Role::Stroke);
    }
    let full = p.n as f64 > 0.85 * w * h && short > 0.5 * cap;
    (!full).then_some(Role::Letter)
}

fn overlap(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[1].min(b[1]) - a[0].max(b[0]) + 1.0
}

fn long(a: [f64; 2]) -> f64 {
    a[1] - a[0] + 1.0
}

/// Along the row, and across it.
fn sides(p: &Piece, up: bool) -> ([f64; 2], [f64; 2]) {
    let x = [p.x0 as f64, p.x1 as f64];
    let y = [p.y0 as f64, p.y1 as f64];
    if up { ([-y[1], -y[0]], x) } else { (x, y) }
}

struct Row {
    items: Vec<Item>,
    u: [f64; 2],
    v: [f64; 2],
}

/// Rows of pieces that stand beside each other.
fn rows_of(items: &[Item], cap: f64, up: bool) -> Vec<Vec<Item>> {
    let mut at: Vec<(Item, [f64; 2], [f64; 2])> = items
        .iter()
        .map(|i| {
            let (u, v) = sides(&i.p, up);
            (*i, u, v)
        })
        .collect();
    at.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]).then(a.0.p.id.cmp(&b.0.p.id)));
    let mut rows: Vec<Row> = Vec::new();
    // Where a new piece can be put: the rows that end near it. The others stay as they are.
    let mut first = 0;
    for (item, u, v) in at {
        while rows.get(first).is_some_and(|r| u[0] - r.u[1] > 40.0 * cap) {
            first += 1;
        }
        let mut best: Option<(f64, usize)> = None;
        for (k, r) in rows.iter().enumerate().skip(first) {
            let gap = u[0] - r.u[1];
            if gap > 0.95 * cap || gap < -1.3 * cap {
                continue;
            }
            let share = overlap(v, r.v) / long(v).min(long(r.v));
            // A comma hangs half below its row, and the bar of a ± stands at its foot.
            let flat = item.role == Role::Small || long(v) < 0.3 * cap;
            let least = if flat { 0.25 } else { 0.6 };
            if share > least && best.is_none_or(|b| gap < b.0) {
                best = Some((gap, k));
            }
        }
        let Some((_, k)) = best else {
            rows.push(Row {
                items: vec![item],
                u,
                v,
            });
            continue;
        };
        let r = &mut rows[k];
        r.items.push(item);
        r.u[1] = r.u[1].max(u[1]);
        if v[1] - v[0] >= 0.5 * cap {
            r.v = [r.v[0].min(v[0]), r.v[1].max(v[1])];
        }
    }
    // The bar of a ± can begin a row before its + is there: what holds no letter goes to the row that it stands in.
    let (empty, mut rows): (Vec<Row>, Vec<Row>) = rows.into_iter().partition(|r| {
        let mut all = r.items.iter();
        all.all(|i| i.role == Role::Small || long(sides(&i.p, up).1) < 0.3 * cap)
    });
    let mut alone = Vec::new();
    for e in empty {
        let home = rows.iter_mut().find(|r| {
            e.u[0] >= r.u[0] - 0.3 * cap
                && e.u[0] <= r.u[1] + 0.95 * cap
                && overlap(e.v, r.v) > 0.25 * long(e.v)
        });
        match home {
            Some(r) => {
                r.u[0] = r.u[0].min(e.u[0]);
                r.items.extend(e.items);
            }
            None => alone.push(e),
        }
    }
    rows.extend(alone);
    rows.into_iter().map(|r| r.items).collect()
}

/// More than 0 for a letter that stands, and less for one on its side.
fn stands(p: &Piece) -> f64 {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    ((h - w) / h.max(w) * 2.0).clamp(-1.0, 1.0)
}

/// Two letters that touch are as wide as a larger letter on its side is: the others of the row decide, and else it is level.
fn votes(p: &Piece, cap: f64) -> f64 {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    let (long, short) = (w.max(h), w.min(h));
    let can_be_two = (0.85..1.3).contains(&(short / cap)) && long > 1.15 * short;
    if can_be_two { 0.3 } else { stands(p) }
}

/// The same for the numbers above and below a bar, whose letters often touch: then they lie along their row.
fn stand_at_bar<'a>(list: impl Iterator<Item = &'a Item>, cap: f64) -> f64 {
    list.map(|i| {
        let (w, h) = (i.p.wide() as f64, i.p.high() as f64);
        let (long, short) = (w.max(h), w.min(h));
        if (0.85..1.3).contains(&(short / cap)) && long > 1.15 * short {
            return (w - h).signum();
        }
        stands(&i.p)
    })
    .sum()
}

struct Bar {
    bar: Item,
    above: Vec<Item>,
    below: Vec<Item>,
}

/// The bars of fractions: a short stroke along the row with letters close on both sides.
fn bars_of(strokes: &[Item], letters: &[Item], cap: f64, up: bool) -> Vec<Bar> {
    let along = |i: &Item| {
        let (u, v) = sides(&i.p, up);
        (if up { [-u[1], -u[0]] } else { u }, v)
    };
    let mut out = Vec::new();
    for bar in strokes {
        let (u, v) = along(bar);
        if long(v) > 0.3 * cap || long(u) < 0.35 * cap || long(u) > 3.2 * cap {
            continue;
        }
        let beside = |i: &&Item| overlap(along(i).0, u) > 0.5 * long(along(i).0);
        let near = |gap: f64| gap < 0.6 * cap && gap > -2.0;
        let above = letters.iter().filter(|i| near(v[0] - along(i).1[1]));
        let below = letters.iter().filter(|i| near(along(i).1[0] - v[1]));
        let above: Vec<Item> = above.filter(beside).copied().collect();
        let below: Vec<Item> = below.filter(beside).copied().collect();
        // The I in DIM is as high as the letters beside it. A bar is longer than the numbers, or they are of different length.
        let even = |i: &Item| {
            let own = along(i).0;
            (own[0] - u[0]).abs().max((own[1] - u[1]).abs()) < 0.1 * cap
        };
        let is_letter = above.iter().chain(&below).all(even);
        if !above.is_empty() && !below.is_empty() && !is_letter {
            out.push(Bar {
                bar: *bar,
                above,
                below,
            });
        }
    }
    out
}

impl Words {
    fn take(&mut self, items: &[Item], up: bool) {
        let items: Vec<Piece> = items.iter().map(|i| i.p).collect();
        self.taken.extend(items.iter().map(|p| p.id));
        let low = |f: fn(&Piece) -> usize| items.iter().map(f).min().unwrap_or(0);
        let high = |f: fn(&Piece) -> usize| items.iter().map(f).max().unwrap_or(0);
        self.words.push(Word {
            up,
            x0: low(|p| p.x0),
            x1: high(|p| p.x1),
            y0: low(|p| p.y0),
            y1: high(|p| p.y1),
            items,
        });
    }

    fn fractions(&mut self, all: &[Item], cap: f64) {
        let is = |role| move |i: &&Item| i.role == role;
        let mut strokes: Vec<Item> = all.iter().filter(is(Role::Stroke)).copied().collect();
        let short = all.iter().filter(is(Role::Small));
        strokes.extend(short.filter(|i| i.p.wide().max(i.p.high()) as f64 > 0.3 * cap));
        for up in [false, true] {
            // Strokes across the row can be a 1.
            let across = |i: &&Item| {
                let (u, v) = sides(&i.p, up);
                i.role == Role::Letter || (i.role == Role::Stroke && long(v) > 2.0 * long(u))
            };
            let letters: Vec<Item> = all.iter().filter(across).copied().collect();
            for f in bars_of(&strokes, &letters, cap, up) {
                let mut mine = [&f.bar].into_iter().chain(&f.above).chain(&f.below);
                if mine.any(|i| self.taken.contains(&i.p.id)) {
                    continue;
                }
                // 8 over 8 on its side is no fraction: the letters have to stand the same way as the bar lies.
                let way = if up { -1.0 } else { 1.0 };
                if stand_at_bar(f.above.iter().chain(&f.below), cap) * way <= 0.0 {
                    continue;
                }
                self.take(&f.above, up);
                self.take(&f.below, up);
                self.taken.insert(f.bar.p.id);
                self.bars.push((f.bar.p, up));
            }
        }
    }
}

/// `next`: the next smaller height of letters. Rows of such letters are left for it.
pub fn words_of(list: &[Piece], cap: f64, next: Option<f64>) -> Words {
    let all: Vec<Item> = list
        .iter()
        .filter_map(|p| role_of(p, cap).map(|role| Item { p: *p, role }))
        .collect();
    let mut out = Words {
        words: Vec::new(),
        bars: Vec::new(),
        taken: HashSet::new(),
    };
    out.fractions(&all, cap);
    let mut rest: Vec<Item> = all;
    rest.retain(|i| !out.taken.contains(&i.p.id));
    let both = [false, true].map(|up| rows_of(&rest, cap, up));
    let of: Vec<HashMap<u16, usize>> = both
        .iter()
        .map(|rows| {
            let all = rows.iter().enumerate();
            all.flat_map(|(k, r)| r.iter().map(move |i| (i.p.id, k)))
                .collect()
        })
        .collect();
    let weight = |up: usize, id: u16| {
        let row = &both[up][of[up][&id]];
        let big = || row.iter().filter(|i| i.role != Role::Small);
        let way = if up == 1 { -1.0 } else { 1.0 };
        big().count() as f64 + way * big().map(|i| votes(&i.p, cap)).sum::<f64>()
    };
    let mut seen = HashSet::new();
    // From the largest pieces on, so that a point goes to the row of its number.
    rest.sort_by(|a, b| b.p.n.cmp(&a.p.n).then(a.p.id.cmp(&b.p.id)));
    for i in rest.iter().filter(|i| i.role != Role::Small) {
        let id = i.p.id;
        let up = usize::from(weight(1, id) > weight(0, id));
        if out.taken.contains(&id) || !seen.insert((up, of[up][&id])) {
            continue;
        }
        let row = both[up][of[up][&id]].iter();
        let free: Vec<Item> = row
            .filter(|i| !out.taken.contains(&i.p.id))
            .copied()
            .collect();
        // Strokes that lie along the row, alone or among themselves, are dashes of a line.
        let across = |i: &Item| long(sides(&i.p, up == 1).1);
        let along = |i: &Item| long(sides(&i.p, up == 1).0);
        let real: Vec<&Item> = free
            .iter()
            .filter(|i| {
                i.role == Role::Letter || (i.role == Role::Stroke && across(i) > 2.0 * along(i))
            })
            .collect();
        let only_strokes = real.iter().all(|i| i.role == Role::Stroke);
        if real.is_empty() || (only_strokes && free.len() > real.len()) {
            continue;
        }
        if let Some(next) = next {
            let mut high: Vec<f64> = real.iter().map(|i| across(i)).collect();
            high.sort_by(f64::total_cmp);
            let is_low = high[high.len() / 2] < (0.85 * cap).max((next * cap).sqrt());
            let small = free.iter().filter(|i| i.role == Role::Small);
            let small = small.filter(|i| across(i) > 0.7 * next).count();
            if is_low || small > real.len() {
                continue;
            }
        }
        if real.iter().any(|i| across(i) > 0.5 * cap) {
            out.take(&free, up == 1);
        }
    }
    out
}
