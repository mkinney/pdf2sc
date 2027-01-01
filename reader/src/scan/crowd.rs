//! A picture with more pieces of lines than can be put together: which of them are the drawing. What lies outside of the frame of
//! the sheet goes first (the edge of a film, a punched card, the shadow of the scanner), then the shortest.
//! Provenance: original code.

use super::fit::Circle;
use super::grey::{Piece, Pieces};
use super::spent::{Spent, leaves_time, too_much};
use super::thin::Chain;
use crate::shapes::Point;
use std::collections::{HashMap, HashSet};

/// Of the picture: a frame is at least so wide and so high.
const LARGE: f64 = 0.55;
/// Of its length: so far a side of the frame may lean in a scan that lies askew.
const LEAN: f64 = 0.02;
/// Of its length: so much of a side has ink.
const WHOLE: f64 = 0.8;
/// A run of points, alone or with something beside it.
pub trait Run {
    fn points(&self) -> &[Point];
}

impl Run for &[Point] {
    fn points(&self) -> &[Point] {
        self
    }
}

impl Run for (Circle, Vec<Point>) {
    fn points(&self) -> &[Point] {
        &self.1
    }
}

/// One height of letters that is looked at, on a picture that is `w` pixels wide.
pub struct Pass<'a> {
    pub w: usize,
    /// 0 where a letter was read before.
    pub left: &'a [u16],
    /// Which piece of ink each pixel belongs to.
    pub id: &'a [u16],
    /// The pieces that can be letters, and those that can be letters of a height that comes later.
    pub taken: &'a HashSet<u16>,
    pub later: &'a HashSet<u16>,
}

/// Would this picture take too long? The plugin has 30 seconds, and most of them go to the letters: it is said before all of them
/// are looked at.
pub struct Load {
    /// Pieces of lines, without those of what can still be a letter.
    lines: usize,
    /// How many pieces each of these has, by its number.
    of: HashMap<u16, usize>,
    /// What all looks at the sheet took, with each piece that can be a letter, also those that turn out to be lines.
    spent: Spent,
}

impl Load {
    /// `chains`: of all ink. `spent`: with the letters of this pass.
    pub fn of(chains: &[Chain], pass: &Pass, spent: Spent) -> Self {
        let mut out = Self {
            lines: 0,
            of: HashMap::new(),
            spent,
        };
        for c in chains {
            let own = c.points.get(c.points.len() / 2);
            let Some(at) = own.map(|[x, y]| *y as usize * pass.w + *x as usize) else {
                continue;
            };
            let is_read = pass.left.get(at) == Some(&0);
            match pass.id.get(at).filter(|i| **i != 0) {
                _ if is_read => {}
                Some(i) if pass.taken.contains(i) => *out.of.entry(*i).or_default() += 1,
                Some(i) if pass.later.contains(i) => {}
                _ => out.lines += 1,
            }
        }
        out
    }

    /// These are no letters.
    pub fn lines_after_all(&mut self, ids: impl Iterator<Item = u16>) {
        self.lines += ids.filter_map(|i| self.of.remove(&i)).sum::<usize>();
    }

    /// Only a crowded picture is, one with clearly more pieces of lines than are followed. Many letters alone have a limit of
    /// their own.
    pub fn is_too_much(&self) -> bool {
        too_much(self.lines, self.spent)
    }

    /// Is there time for a second reader too?
    pub fn leaves_time(&self) -> bool {
        leaves_time(self.lines, self.spent)
    }
}

/// Keeps the `most` longest, in their order, and says how many went.
pub fn longest<T: Run>(all: &mut Vec<T>, most: usize) -> usize {
    if all.len() <= most {
        return 0;
    }
    let mut long: Vec<usize> = all.iter().map(|r| r.points().len()).collect();
    long.sort_unstable_by(|a, b| b.cmp(a));
    let least = long[most - 1];
    let before = all.len();
    let mut room = most - long.iter().take_while(|n| **n > least).count();
    all.retain(|r| {
        let n = r.points().len();
        let stays = n > least || (n == least && room > 0);
        room -= usize::from(n == least && room > 0);
        stays
    });
    before - all.len()
}

/// Is this place inside of the box, or up to `slack` beside it?
pub fn inside(frame: &[f64; 4], p: Point, slack: f64) -> bool {
    p[0] > frame[0] - slack
        && p[0] < frame[2] + slack
        && p[1] > frame[1] - slack
        && p[1] < frame[3] + slack
}

/// A frame holds the texts of its sheet. With more than a fifth of them outside it is something else: the outline of a part,
/// say, with its sizes around it.
pub fn holds(frame: &[f64; 4], texts: impl Iterator<Item = Point>, slack: f64) -> bool {
    let (mut all, mut within) = (0_usize, 0_usize);
    for at in texts {
        all += 1;
        within += usize::from(inside(frame, at, slack));
    }
    5 * within >= 4 * all
}

/// Keeps what has a place inside of the frame, and says how many went.
pub fn framed<T: Run>(all: &mut Vec<T>, frame: &[f64; 4], slack: f64) -> usize {
    let before = all.len();
    all.retain(|r| {
        let p = r.points();
        let some = [p.first(), p.get(p.len() / 2), p.last()];
        some.into_iter().flatten().any(|p| inside(frame, *p, slack))
    });
    before - all.len()
}

/// Where the long lines of a piece lie, from a list of how much ink each row or column of it has in long runs.
/// `band`: so many rows side by side are one line that leans. `least`: so much ink is a long line.
fn long_lines(counts: &[usize], band: usize, least: usize) -> Vec<usize> {
    let window = |from: usize| &counts[from..(from + band).min(counts.len())];
    let mut found: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < counts.len() {
        let all: usize = window(i).iter().sum();
        if all < least {
            i += 1;
            continue;
        }
        // The line is where the middle of that ink is.
        let at: usize = window(i).iter().enumerate().map(|(k, n)| k * n).sum();
        let middle = i + at / all.max(1);
        if found.last().is_none_or(|last| middle > last + band) {
            found.push(middle);
        }
        i += band;
    }
    found
}

/// How much of its ink each row and each column of a piece has in runs that are at least `long`: letters, hatching and dirt have
/// none, a side of a frame has little else. A side that leans is a row of such runs, each a step higher.
fn in_long_runs(p: &Piece, id: &[u16], w: usize, long: [usize; 2]) -> [Vec<usize>; 2] {
    let (wide, high) = (p.wide(), p.high());
    let mut rows = vec![0_usize; high];
    let mut columns = vec![0_usize; wide];
    // How long the run is that ends above this place.
    let mut above = vec![0_usize; wide];
    for y in 0..=high {
        let mut run = 0;
        for x in 0..=wide {
            let own = x < wide && y < high && id[(p.y0 + y) * w + p.x0 + x] == p.id;
            if own {
                run += 1;
                above[x] += 1;
                continue;
            }
            if run >= long[0] {
                rows[y] += run;
            }
            run = 0;
            if x < wide {
                if above[x] >= long[1] {
                    columns[x] += above[x];
                }
                above[x] = 0;
            }
        }
    }
    [rows, columns]
}

/// The rectangle of one piece of ink whose four sides are long lines: left, top, right, bottom. From the outermost long lines
/// inwards, as the edge of a film can hang on a frame.
fn rectangle(p: &Piece, id: &[u16], w: usize) -> Option<[f64; 4]> {
    let (wide, high) = (p.wide(), p.high());
    let [rows, columns] = in_long_runs(p, id, w, [wide / 20, high / 20]);
    let band = |long: usize| (LEAN * long as f64).ceil() as usize + 2;
    let level = long_lines(&rows, band(wide), wide / 2);
    let upright = long_lines(&columns, band(high), high / 2);
    // Has this side ink nearly all along, between the two that it joins?
    let covered = |along: [usize; 2], at: usize, band: usize, is_level: bool| {
        let near = at.saturating_sub(band)..=at + band;
        let has = |i: usize| {
            near.clone().any(|j| {
                let (x, y) = if is_level { (i, j) } else { (j, i) };
                x < wide && y < high && id[(p.y0 + y) * w + p.x0 + x] == p.id
            })
        };
        let n = (along[0]..=along[1]).filter(|i| has(*i)).count();
        n as f64 >= WHOLE * (along[1] - along[0] + 1) as f64
    };
    // Which of the lines each side is: top, bottom, left, right.
    let (mut t, mut l) = (0, 0);
    let (mut b, mut r) = (level.len().checked_sub(1)?, upright.len().checked_sub(1)?);
    while t < b && l < r {
        let (rows, columns) = ([level[t], level[b]], [upright[l], upright[r]]);
        if !covered(columns, rows[0], band(wide), true) {
            t += 1;
        } else if !covered(columns, rows[1], band(wide), true) {
            b -= 1;
        } else if !covered(rows, columns[0], band(high), false) {
            l += 1;
        } else if !covered(rows, columns[1], band(high), false) {
            r -= 1;
        } else {
            // A side is known only to the width of its band, where a second line of a border can lie too: the frame is taken
            // that much larger, so that nothing of the sheet is outside of it.
            let [x, y] = [p.x0 as f64, p.y0 as f64];
            let (across, along) = (band(high) as f64, band(wide) as f64);
            return Some([
                columns[0] as f64 + x - across,
                rows[0] as f64 + y - along,
                columns[1] as f64 + x + across,
                rows[1] as f64 + y + along,
            ]);
        }
    }
    None
}

/// The frame of the sheet: the largest rectangle of long lines that takes most of the picture. A part is never drawn so large
/// that nothing of the sheet is left beside it, and what is taken for a frame without being one only counts on a crowded sheet,
/// which says that lines were left out.
pub fn frame(all: &Pieces, size: [usize; 2]) -> Option<[f64; 4]> {
    let [w, h] = size;
    let large =
        |p: &&Piece| p.wide() as f64 >= LARGE * w as f64 && p.high() as f64 >= LARGE * h as f64;
    let found = all.list.iter().filter(large);
    let found = found.filter_map(|p| rectangle(p, &all.id, w));
    let is_large =
        |f: &[f64; 4]| f[2] - f[0] >= LARGE * w as f64 && f[3] - f[1] >= LARGE * h as f64;
    let area = |f: &[f64; 4]| (f[2] - f[0]) * (f[3] - f[1]);
    found
        .filter(is_large)
        .max_by(|a, b| area(a).total_cmp(&area(b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_stay_in_their_order() {
        let p = |n: usize| vec![[0.0, 0.0]; n];
        let all = [p(3), p(9), p(5), p(5), p(1)];
        let mut runs: Vec<&[Point]> = all.iter().map(Vec::as_slice).collect();
        assert_eq!(longest(&mut runs, 3), 2);
        let long: Vec<usize> = runs.iter().map(|r| r.len()).collect();
        assert_eq!(long, [9, 5, 5]);
    }

    #[test]
    fn a_crowded_picture_has_a_limit_too() {
        let is = |lines: usize, letters: usize| {
            let of = HashMap::from([(7, 2_000)]);
            let spent = Spent::default().and(letters);
            Load { lines, of, spent }.is_too_much()
        };
        assert!(!is(20_000, 500) && !is(9_000, 3_000));
        assert!(is(60_000, 100) && is(15_000, 4_600));
        // Many letters alone, until some of them are lines after all.
        assert!(!is(6_000, 5_000));
        let mut load = Load {
            lines: 6_000,
            of: HashMap::from([(7, 2_000)]),
            spent: Spent::default().and(5_000),
        };
        load.lines_after_all([7, 8].into_iter());
        assert!(load.is_too_much());
    }

    #[test]
    fn a_full_picture_leaves_no_time_for_a_second_reader() {
        let leaves = |lines: usize, letters: usize| {
            let of = HashMap::new();
            let spent = Spent::default().and(letters);
            Load { lines, of, spent }.leaves_time()
        };
        assert!(leaves(9_000, 300) && leaves(100, 1_400));
        assert!(!leaves(6_000, 1_300) && !leaves(18_000, 0));
    }

    #[test]
    fn a_leaning_side_is_found_in_its_middle() {
        let mut counts = vec![0; 40];
        counts[10..14].fill(30);
        counts[30..34].fill(30);
        assert_eq!(long_lines(&counts, 4, 100), [11, 31]);
        assert!(long_lines(&counts, 4, 200).is_empty());
    }

    /// A frame of 60 by 40 from (20, 10), with a line of the film's edge that hangs on it at the left, and dirt.
    #[test]
    fn the_frame_is_inside_of_the_edge_of_a_film() {
        let (w, h) = (100, 60);
        let mut id = vec![0_u16; w * h];
        let mut line = |from: [usize; 2], to: [usize; 2]| {
            for y in from[1]..=to[1] {
                (from[0]..=to[0]).for_each(|x| id[y * w + x] = 1);
            }
        };
        line([20, 10], [80, 10]);
        line([20, 50], [80, 50]);
        line([20, 10], [20, 50]);
        line([80, 10], [80, 50]);
        // The edge of the film: upright, shorter than the frame is high, joined to it by a tick.
        line([5, 20], [5, 55]);
        line([5, 30], [20, 30]);
        let piece = Piece {
            id: 1,
            x0: 5,
            y0: 10,
            x1: 80,
            y1: 55,
            n: 0,
        };
        let all = Pieces {
            id,
            list: vec![piece],
        };
        // The sides are at 20, 10, 80 and 50, and the frame is taken larger by the band of each: 3 and 4 here.
        assert_eq!(frame(&all, [w, h]), Some([17.0, 6.0, 83.0, 54.0]));
        let run = [[3.0, 3.0], [4.0, 4.0]];
        let mut runs: Vec<&[Point]> = vec![&run, &[[30.0, 30.0]]];
        assert_eq!(framed(&mut runs, &[20.0, 10.0, 80.0, 50.0], 2.0), 1);
        assert_eq!(runs.len(), 1);
    }
}
