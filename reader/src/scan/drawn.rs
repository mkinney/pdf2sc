//! Reads the letters of a PDF that are drawn as small filled shapes (#492). Only the rows of such shapes are painted, and the net and the
//! rows of this folder say what they are; where a letter stands, how high it is and how it is turned is known from the file.
//! Provenance: original code; the rows are those of words.rs, and the net is that of net.rs.

mod alike;
mod doubt;
mod heights;
mod ink;

use self::alike::{compared, in_pieces, outlines, sign_at};
pub(crate) use self::doubt::Read;
use self::doubt::{can_be_windows, doubted, is_of_rounds, pointed};
use self::heights::{FINE, Heights};
use self::ink::{Letters, Patch};
use super::CAP;
use super::crowd::{Load, Pass};
use super::grey::Piece;
use super::meant::spaced;
use super::net::NONE;
use super::sheet::{CAPITAL, Doubtful};
use super::signs::{Known, Sheet};
use super::spent::Spent;
use super::text::{Reader, Said};
use super::ways::Lies;
use super::words::{Word, words_of};
use crate::Text;
use crate::shape::{Shape, area_of};
use crate::shapes::{Point, distance};
use crate::sign_shape::painted_sign;
use hayro_interpret::kurbo::BezPath;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

/// Radians: letters that are turned the same.
const SAME_WAY: f64 = 0.01;
const MOST_LETTERS: usize = 8000;
/// How far a letter differs from the height of a capital, in parts of it, and how many of them tell how wide they are.
const HIGH: f64 = 0.1;
const FEW: usize = 8;
/// Heights of a capital: how wide the letter in the middle is, and how much narrow ones are widened at most.
const USUAL: f64 = 0.6;
const WIDEST: f64 = 2.0;

/// A way in which the units of some shapes are turned on the page.
struct Way {
    sin: f64,
    cos: f64,
    /// Where the corner of all of them lies, when they are turned back.
    from: Point,
}

impl Way {
    fn back(&self, p: Point) -> Point {
        let [x, y] = p;
        [self.cos * x + self.sin * y, self.cos * y - self.sin * x]
    }

    fn on_page(&self, p: Point) -> Point {
        let [x, y] = [p[0] + self.from[0], p[1] + self.from[1]];
        [self.cos * x - self.sin * y, self.sin * x + self.cos * y]
    }
}

/// A shape in the units of its way.
struct Own {
    way: usize,
    rings: Vec<Vec<Point>>,
    area: [f64; 4],
}

impl Own {
    /// Its picture, with so many pixels for a point across and down.
    fn painted(&self, shape: &Shape, k: [f64; 2]) -> Patch {
        let [x, y, ..] = self.area;
        let to = |p: &Point| [(p[0] - x) * k[0], (p[1] - y) * k[1]];
        let rings: Vec<Vec<Point>> = (self.rings.iter())
            .map(|r| r.iter().map(to).collect())
            .collect();
        Patch::of(&rings, shape.is_even_odd)
    }
}

/// The corners of an outline, each once.
fn corners(ring: &[Point]) -> Vec<Point> {
    let mut all: Vec<Point> = Vec::new();
    for p in ring {
        if all.last().is_none_or(|q| distance(*p, *q) > 0.02) {
            all.push(*p);
        }
    }
    if all.len() > 1 && distance(all[0], all[all.len() - 1]) <= 0.02 {
        all.pop();
    }
    all
}

/// An arrow head is a filled shape as well: three corners, or four that are no box.
pub(crate) fn is_arrow(shape: &Shape) -> bool {
    let [ring] = shape.rings.as_slice() else {
        return false;
    };
    match corners(ring)[..] {
        [a, b, c, d] => {
            // The middles of the two diagonals of a box are one place, also of one that leans as a slanted letter.
            let apart = (0..2).map(|k| (a[k] + c[k] - b[k] - d[k]).abs() / 2.0);
            let [x0, y0, x1, y1] = shape.area();
            apart.sum::<f64>() > 0.1 * (x1 - x0).max(y1 - y0)
        }
        ref all => all.len() < 4,
    }
}

/// The sign of a hole that these outlines are, when their form leaves no doubt. `up`: the row goes up the sheet.
fn sign_of(rings: &[Vec<Point>], up: bool, work: &Cell<usize>) -> Option<char> {
    let mut path = BezPath::new();
    for ring in rings {
        for (n, [x, y]) in ring.iter().enumerate() {
            // There y goes up.
            let p = if up { (-y, -x) } else { (*x, -y) };
            if n == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
        path.close_path();
    }
    // The net knows an R.
    painted_sign(&path, work).filter(|c| *c != 'R')
}

/// The shapes turned back, in the units of few ways.
fn turned_back(shapes: &[Shape]) -> (Vec<Own>, Vec<Way>) {
    let mut angles: Vec<f64> = Vec::new();
    let near = |a: f64, b: f64| ((a - b + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs() < SAME_WAY;
    let ways: Vec<usize> = (shapes.iter())
        .map(|s| {
            let known = angles.iter().position(|a| near(*a, s.turned));
            known.unwrap_or_else(|| {
                angles.push(s.turned);
                angles.len() - 1
            })
        })
        .collect();
    let mut all: Vec<Way> = (angles.iter())
        .map(|a| Way {
            sin: a.sin(),
            cos: a.cos(),
            from: [f64::MAX; 2],
        })
        .collect();
    let mut own: Vec<Own> = Vec::new();
    for (shape, way) in shapes.iter().zip(ways) {
        let back = |r: &Vec<Point>| r.iter().map(|p| all[way].back(*p)).collect();
        let rings: Vec<Vec<Point>> = shape.rings.iter().map(back).collect();
        let area = area_of(rings.iter().flatten());
        let from = all[way].from;
        all[way].from = [from[0].min(area[0]), from[1].min(area[1])];
        own.push(Own { way, rings, area });
    }
    for one in &mut own {
        let [x, y] = all[one.way].from;
        let moved = |p: &mut Point| *p = [p[0] - x, p[1] - y];
        one.rings.iter_mut().flatten().for_each(moved);
        one.area = [0, 1, 2, 3].map(|k| one.area[k] - [x, y][k % 2]);
    }
    (own, all)
}

fn sides([x0, y0, x1, y1]: [f64; 4]) -> [f64; 2] {
    [x1 - x0, y1 - y0]
}

/// Many programs write narrow letters. The net knows letters of the usual width best, and the gap between two words is seen by that width:
/// so narrow ones are painted wider. So much is the letter in the middle of those that are as high as a capital.
fn stretch(all: impl Iterator<Item = [f64; 2]>, cap: f64) -> f64 {
    let full = all.filter(|[_, h]| (h / cap - 1.0).abs() < HIGH);
    let mut wide: Vec<f64> = full.map(|[w, _]| w / cap).collect();
    wide.sort_by(f64::total_cmp);
    match wide.get(wide.len() / 2) {
        Some(w) if wide.len() >= FEW => (USUAL / w.max(1e-9)).clamp(1.0, WIDEST),
        _ => 1.0,
    }
}

/// A row that was read, as a text of the page.
fn text(s: &Said, k: [f64; 2], moved: [f64; 2], way: &Way) -> Text {
    let to = |p: Point| way.on_page([0, 1].map(|n| (p[n] + 0.5 - moved[n]) / k[n]));
    let (from, end) = (
        to(s.at),
        to([0, 1].map(|n| s.at[n] + s.way[n] as f64 * s.long.max(1.0))),
    );
    let long = distance(from, end);
    Text {
        text: spaced(&s.text),
        at: from,
        along: [0, 1].map(|n| (end[n] - from[n]) / long),
        width: long,
        height: s.cap / k[1] / CAPITAL,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: (s.unsure.iter())
            .map(|d| Doubtful {
                at: to(d.at),
                ..d.clone()
            })
            .collect(),
    }
}

struct Sheets<'a> {
    shapes: &'a [Shape],
    own: Vec<Own>,
    ways: Vec<Way>,
    outline: Vec<usize>,
    reader: Reader,
    /// How much was looked at for the signs of holes (sign_shape.rs).
    work: Cell<usize>,
    /// The sign of each outline that was looked at, in a level row or in one that goes up: letters that are drawn alike are looked at once.
    signs: RefCell<HashMap<(usize, bool), Option<char>>>,
}

/// The number of a piece is the place of its shape in the list, and 1 more.
fn place(id: u16) -> usize {
    usize::from(id) - 1
}

impl Sheets<'_> {
    /// What is known of the shapes of these rows without the net. The signs of holes are none that it was taught.
    fn known(&self, words: &[Word]) -> Known {
        let mut out = Known::default();
        for (word, p) in words
            .iter()
            .flat_map(|w| w.items.iter().map(move |p| (w, p)))
        {
            let rings = &self.own[place(p.id)].rings;
            let outline = (self.outline[place(p.id)], word.up);
            let mut signs = self.signs.borrow_mut();
            let sign = signs.entry(outline);
            let sign = *sign.or_insert_with(|| sign_of(rings, word.up, &self.work));
            out.signs.extend(sign.map(|sign| (p.id, sign)));
            if rings.len() > 1 || rings.iter().any(|r| corners(r).len() > 4) {
                out.letters.insert(p.id);
            }
        }
        out
    }

    /// The rows of letters that are so high, in points. Takes the shapes that it looked at out of `left`.
    fn read(&self, cap: f64, some: &[usize], left: &mut Vec<usize>, out: &mut Read) -> Option<()> {
        let k = CAP / cap;
        for (number, way) in self.ways.iter().enumerate() {
            let of_way = some.iter().filter(|i| self.own[**i].way == number);
            let of_way: Vec<usize> = of_way.copied().collect();
            let sides = of_way.iter().map(|i| sides(self.own[*i].area));
            let k = [k * stretch(sides, cap), k];
            let patches: HashMap<u16, Patch> = (of_way.iter())
                .map(|i| ((i + 1) as u16, self.own[*i].painted(&self.shapes[*i], k)))
                .collect();
            let pieces: Vec<Piece> = of_way
                .iter()
                .map(|i| {
                    let id = (i + 1) as u16;
                    patches[&id].piece(id, self.own[*i].area, k)
                })
                .collect();
            let words = words_of(&pieces, CAP, None);
            let sheet = Letters::of(&words.words, |id| &patches[&id]);
            let Some(sheet) = sheet else { continue };
            let known = self.known(&words.words);
            let view = Sheet {
                pic: &sheet.pic,
                id: &sheet.id,
                paper: Letters::PAPER,
                known: Some(&known),
                specked: false,
            };
            let pass = Pass {
                w: 0,
                left: &[],
                id: &[],
                taken: &words.taken,
                later: &HashSet::new(),
            };
            let mut load = Load::of(&[], &pass, Spent::default());
            // How each row stands is known from its letters, and not one way for the sheet.
            let mut lies = Lies::default();
            let rows = self
                .reader
                .rows(&view, &sheet.words, CAP, &mut load, &mut lies)
                .ok()?;
            let rows = rows.into_iter().enumerate();
            let (of, mut said): (Vec<usize>, Vec<Said>) =
                rows.filter_map(|(n, row)| Some((n, row?))).unzip();
            let middles: HashMap<u16, Point> = (sheet.words.iter().flat_map(|w| &w.items))
                .map(|p| {
                    (
                        p.id,
                        [(p.x0 + p.x1) as f64 / 2.0, (p.y0 + p.y1) as f64 / 2.0],
                    )
                })
                .collect();
            let pieces = in_pieces(&said, |id| {
                let is_thin = self.shapes[place(id)].is_thin;
                middles.get(&id).copied().filter(|_| is_thin)
            });
            compared(&mut said, |id| {
                (!pieces.contains(&id)).then_some(())?;
                Some((self.outline[place(id)], *middles.get(&id)?))
            });
            for s in &mut said {
                let is_pointed = |id: &&u16| self.shapes[place(**id)].is_pointed;
                let at = (s.ids.iter().filter(is_pointed)).filter_map(|id| middles.get(id));
                let signs: Vec<usize> = at.filter_map(|at| sign_at(s, *at)).collect();
                signs.into_iter().for_each(|sign| pointed(s, sign));
            }
            let is_thin = |id: &u16| self.shapes[place(*id)].is_thin;
            for (s, n) in said.iter().zip(&of) {
                // A stroke that is no sign for the net can be a line of the part: it stays, and the row has a doubt (doubted).
                let is_taken = |id: &&u16| {
                    let at = middles.get(id).and_then(|at| sign_at(s, *at));
                    let c = at.and_then(|k| s.text.chars().nth(k));
                    match &self.shapes[place(**id)] {
                        shape if !shape.is_thin => true,
                        // A dot that lies on a digit is not in what the digit says.
                        shape if shape.is_point => c.is_some_and(|c| ".,:".contains(c)),
                        _ => c.is_some_and(|c| c != NONE),
                    }
                };
                let taken = s.ids.iter().filter(is_taken).map(|id| place(*id));
                let row = (text(s, k, sheet.moved[*n], way), taken.collect());
                let signs = s.ids.iter().map(|id| place(*id));
                let signs = signs.map(|i| (self.shapes[i].is_window, self.outline[i]));
                let is_thin = s.ids.iter().all(is_thin);
                if is_thin && is_of_rounds(s) {
                    out.rounds.push(row);
                } else if is_thin && can_be_windows(signs) {
                    out.windows.push(row);
                } else {
                    out.take(row);
                }
            }
            let seen: HashSet<u16> = words
                .words
                .iter()
                .flat_map(|w| w.items.iter().map(|p| p.id))
                .collect();
            left.retain(|i| !seen.contains(&((i + 1) as u16)));
        }
        Some(())
    }
}

/// Reads the rows of letters among these shapes. None: there are too many of them.
pub(crate) fn read(shapes: &[Shape]) -> Option<Read> {
    if shapes.len() > MOST_LETTERS {
        return None;
    }
    let (own, ways) = turned_back(shapes);
    let mut left: Vec<usize> = (0..shapes.len())
        .filter(|i| !is_arrow(&shapes[*i]))
        .collect();
    let sheets = Sheets {
        shapes,
        own,
        ways,
        outline: outlines(shapes),
        reader: Reader::new()?,
        work: Cell::new(0),
        signs: RefCell::default(),
    };
    let mut out = Read::default();
    let areas: Vec<[f64; 4]> = sheets.own.iter().map(|o| o.area).collect();
    let heights = Heights::of(&areas, &left, |i| {
        sheets.own[i].painted(&shapes[i], [FINE; 2])
    });
    for cap in &heights.caps {
        let some = heights.at(*cap, &left, &areas);
        sheets.read(*cap, &some, &mut left, &mut out)?;
    }
    out.take_rest();
    let open: HashSet<usize> = out.open.iter().flat_map(|(_, its)| its).copied().collect();
    for (i, shape) in shapes.iter().enumerate() {
        if !out.taken.contains(&i) && !is_arrow(shape) && !open.contains(&i) {
            doubted(&mut out.texts, shape.area());
        }
    }
    Some(out)
}
