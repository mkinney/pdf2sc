//! The ink of a picture as blobs: pixels that hang together, kept as their runs in each row of pixels. And the small picture
//! of a sign that is made of blobs, taken from the grey of the picture so that a soft edge stays soft.
//! Provenance: original code. Where paper ends and ink begins is chosen so that the two heaps of greys are as far apart as
//! they can be (known as the threshold of Otsu); blobs are found row by row with a
//! union of runs that touch: both are textbook ways. That only a blob's own pixels and their neighbours are taken into the
//! picture of a sign follows `cut` in `web/page/scan-letters.js` of this repository.

use crate::frame::{Frame, Lines, Span, beside, input, window};
use crate::ink::Picture;
use crate::lines::{BACK, Plane, take_out};
use crate::mend::{put_back, without_crumbs};
use crate::net::{INPUT, SIDE};
use crate::paint::{Grid, Map};
use crate::paper::{counts, evened, levels, second};
use crate::short::Bars;
use crate::short_ink;

/// Fewer pixels than this are dust.
const DUST: usize = 3;
/// Paper and ink have to be this many greys apart, or the picture shows nothing.
const APART: f64 = 40.0;
/// The ink of a sign counts as full ink when it is at least this part as dark as the ink of the page.
const FAINTEST: f64 = 0.2;
/// Pixels: a blob that is lower is not asked how high the letters of the picture are.
const LEAST: u32 = 6;
/// Ink that runs on straight for this many heights of a capital is a line of the drawing, and at least so many pixels.
const LONG: f64 = 2.5;
const LEAST_LONG: f64 = 16.0;

/// A row of pixels of a blob: `y`, and from `x0` to `x1`, both counted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub y: u32,
    pub x0: u32,
    pub x1: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blob {
    pub runs: Vec<Run>,
}

/// The blobs of one picture that can be letters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blobs {
    pub list: Vec<Blob>,
    /// For each blob: a line was taken out of its ink.
    pub torn: Vec<bool>,
    /// Where lines were taken out of the picture; empty when none was.
    pub(crate) plane: Plane,
    /// How many blobs are too large for a letter: lines of the drawing.
    pub large: usize,
    /// A short line that was found in it has the form of the bar of a fraction (`short`).
    pub bar: bool,
    /// The grey of the paper and of the ink, after the picture was set to dark on light.
    pub paper: f64,
    pub ink: f64,
    /// The picture as dark ink on even paper, where it was not so; else empty.
    even: Vec<u8>,
}

/// The ink that hangs together, as blobs. `is_ink`: for the pixel with this number, counted row by row.
pub fn hung(w: usize, h: usize, is_ink: &dyn Fn(usize) -> bool) -> Vec<Blob> {
    let mut runs: Vec<Run> = Vec::new();
    let mut parents: Vec<u32> = Vec::new();
    let mut above = 0..0;
    for y in 0..h {
        let first = runs.len();
        let mut x = 0;
        while x < w {
            if !is_ink(y * w + x) {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < w && is_ink(y * w + x) {
                x += 1;
            }
            let run = Run {
                y: y as u32,
                x0: x0 as u32,
                x1: x as u32 - 1,
            };
            let mut own = runs.len() as u32;
            parents.push(own);
            for i in above.clone() {
                if runs[i].x0 <= run.x1 + 1 && run.x0 <= runs[i].x1 + 1 {
                    let other = root(&mut parents, i as u32);
                    let (low, high) = (own.min(other), own.max(other));
                    parents[high as usize] = low;
                    own = low;
                }
            }
            let last = parents.len() - 1;
            parents[last] = own;
            runs.push(run);
        }
        above = first..runs.len();
    }
    let mut at = vec![u32::MAX; runs.len()];
    let mut list: Vec<Blob> = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        let r = root(&mut parents, i as u32) as usize;
        if at[r] == u32::MAX {
            at[r] = list.len() as u32;
            list.push(Blob::default());
        }
        list[at[r] as usize].runs.push(*run);
    }
    list
}

/// Pixels: how high a capital usually is, as the middle one of the blobs that can be letters.
fn usual(list: &[Blob], most: f64) -> Option<f64> {
    let mut highs: Vec<u32> = list
        .iter()
        .map(|b| b.sides())
        .filter(|s| {
            let (wide, high) = (s[2] - s[0] + 1, s[3] - s[1] + 1);
            high >= LEAST && f64::from(high) <= most && 5 * high >= 3 * wide && wide * 5 >= high
        })
        .map(|s| s[3] - s[1] + 1)
        .collect();
    highs.sort_unstable();
    highs.get(highs.len() / 2).map(|h| f64::from(*h))
}

/// Pixels: ink that runs on straight for this long is a line of the drawing. Two and a half capitals; where nobody knows
/// how high those are, as long as the largest sign.
fn long(cap: Option<f64>, most: f64) -> usize {
    match cap {
        Some(cap) => (LONG * cap).clamp(LEAST_LONG, most.max(LEAST_LONG)) as usize,
        None => most.max(LEAST_LONG) as usize,
    }
}

impl Blobs {
    /// `largest`: points of the page; a blob that is higher and wider is no letter. `cap`: points; how high a capital is,
    /// where the one who asks knows it. `bars`: what becomes of a line that has the form of the bar of a fraction.
    pub fn of(picture: &Picture, largest: f64, cap: Option<f64>, bars: Bars) -> Self {
        let (w, h) = (picture.w, picture.h);
        // Dark ink on even paper (`paper`): a blueprint is turned, light that falls off is evened out.
        let even = evened(&picture.grey, w, h);
        let grey: &[u8] = even.as_deref().unwrap_or(&picture.grey);
        let Some((bound, ink, paper)) = levels(&counts(grey)) else {
            return Self::default();
        };
        if paper - ink < APART {
            return Self::default();
        }
        // Numbers in a lighter ink than the lines are ink too.
        let bound = second(grey, w, h, bound).unwrap_or(bound);
        let all = hung(w, h, &|i| grey[i] <= bound);
        let most = largest / picture.step();
        let cap = cap.map(|c| c / picture.step()).or(usual(&all, most));
        let long = long(cap, most);
        let extent = |b: &Blob| {
            let [x0, y0, x1, y1] = b.sides();
            (x1 - x0).max(y1 - y0) as usize + 1
        };
        // Lines and arcs are taken out of the ink that is too long for a sign; what is left of it are blobs again.
        let (big, mut list): (Vec<Blob>, Vec<Blob>) =
            all.into_iter().partition(|b| extent(b) > long);
        let mut torn = vec![false; list.len()];
        let mut plane = Plane::default();
        let pixels: Vec<[u32; 2]> = big
            .iter()
            .flat_map(|b| &b.runs)
            .flat_map(|r| (r.x0..=r.x1).map(|x| [x, r.y]))
            .collect();
        if !pixels.is_empty() {
            plane = Plane::new(w, h);
            take_out(&mut plane, &pixels, long);
            let rest = hung(w, h, &|i| plane.is_ink(i));
            crate::arcs::take_out(&mut plane, &rest, long);
            put_back(&mut plane, &pixels, long / 4);
            let rest = hung(w, h, &|i| plane.is_ink(i));
            for (blob, cut) in without_crumbs(rest, &plane) {
                list.push(blob);
                torn.push(cut);
            }
        }
        // And lines that are hardly longer than the sign that they cross.
        let mut bar = false;
        if let Some(cap) = cap {
            let by = (cap, bars);
            (list, torn, bar) = short_ink::out_of_all(list, torn, &mut plane, (w, h), by);
        }
        let dust = |b: &Blob| {
            let all: usize = b.runs.iter().map(|r| (r.x1 - r.x0 + 1) as usize).sum();
            all < DUST
        };
        let fits = |b: &Blob| extent(b) as f64 <= most;
        let large = list.iter().filter(|b| !fits(b)).count();
        let keep: Vec<bool> = list.iter().map(|b| fits(b) && !dust(b)).collect();
        let mut kept = keep.iter();
        list.retain(|_| kept.next().copied().unwrap_or(false));
        let mut kept = keep.iter();
        torn.retain(|_| kept.next().copied().unwrap_or(false));
        Self {
            list,
            torn,
            plane,
            large,
            bar,
            paper,
            ink,
            even: even.unwrap_or_default(),
        }
    }

    /// The greys in which the ink was looked for: those of the picture, or evened ones.
    fn grey<'a>(&'a self, picture: &'a Picture) -> &'a [u8] {
        match self.even.is_empty() {
            true => &picture.grey,
            false => &self.even,
        }
    }

    /// A line of the drawing was taken out of the ink of this blob, or runs through its box: something of a sign can
    /// be missing, or hidden in the line.
    pub fn crossed(&self, blob: usize) -> bool {
        if self.torn.get(blob).copied().unwrap_or(false) {
            return true;
        }
        let Some(blob) = self.list.get(blob).filter(|_| !self.plane.v.is_empty()) else {
            return false;
        };
        let [x0, y0, x1, y1] = blob.sides().map(|v| v as isize);
        (y0 - 1..=y1 + 1).any(|y| (x0 - 1..=x1 + 1).any(|x| self.plane.gone(x, y)))
    }

    /// The picture as it is read, for a person who looks for a fault: the ink of the blobs black, what was taken out
    /// as a line light grey, what was put back dark grey.
    pub fn shown(&self, picture: &Picture) -> Vec<u8> {
        let mut out = vec![255_u8; picture.w * picture.h];
        for (i, place) in out.iter_mut().enumerate().take(self.plane.v.len()) {
            let (x, y) = ((i % picture.w) as isize, (i / picture.w) as isize);
            if self.plane.gone(x, y) {
                *place = 190;
            }
        }
        for r in self.list.iter().flat_map(|b| &b.runs) {
            for x in r.x0..=r.x1 {
                let i = r.y as usize * picture.w + x as usize;
                let back = self.plane.v.get(i).is_some_and(|v| v & BACK != 0);
                out[i] = if back { 100 } else { 0 };
            }
        }
        out
    }

    /// The box of a blob in a frame of the page.
    pub fn span(&self, picture: &Picture, blob: usize, frame: &Frame) -> Span {
        let blob = self.list.get(blob);
        blob.map_or(Span::NOTHING, |b| b.span(picture, frame))
    }

    /// What the readers get for a sign that is made of these blobs, and of `more` ink. None: it has no ink.
    pub fn seen(
        &self,
        picture: &Picture,
        blobs: &[usize],
        more: Option<&Blob>,
        frame: &Frame,
        lines: &Lines,
    ) -> Option<[f32; INPUT]> {
        let own = blobs.iter().filter_map(|b| self.list.get(*b));
        let own: Vec<&Blob> = own.chain(more).collect();
        let span = own
            .iter()
            .fold(Span::NOTHING, |a, b| a.and(&b.span(picture, frame)));
        let sides = own.iter().map(|b| b.sides()).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        // The blobs alone, with one pixel around them: 1 where a pixel is theirs or touches one of theirs.
        let [x0, y0] = [sides[0] as usize, sides[1] as usize];
        let (w, h) = (
            (sides[2] - sides[0]) as usize + 3,
            (sides[3] - sides[1]) as usize + 3,
        );
        let mut mine = vec![false; w * h];
        for r in own.iter().flat_map(|b| &b.runs) {
            for y in r.y as usize - y0..=r.y as usize - y0 + 2 {
                mine[y * w + r.x0 as usize - x0..=y * w + r.x1 as usize - x0 + 2].fill(true);
            }
        }
        let mut local = Grid::new(w, h);
        // How dark the ink of this sign is: a sign in a lighter ink than the lines is as much a sign.
        let grey = self.grey(picture);
        let runs = own.iter().flat_map(|b| &b.runs);
        let mut darks: Vec<u8> = runs
            .flat_map(|r| {
                &grey[r.y as usize * picture.w + r.x0 as usize
                    ..=r.y as usize * picture.w + r.x1 as usize]
            })
            .copied()
            .collect();
        let fifth = darks.len() / 5;
        let dark = match darks.is_empty() {
            true => self.ink,
            false => f64::from(*darks.select_nth_unstable(fifth).1),
        };
        let whole = (self.paper - self.ink).max(1.0);
        let depth = (self.paper - dark).clamp(FAINTEST * whole, whole);
        for (i, place) in local.v.iter_mut().enumerate() {
            let (x, y) = ((i % w + x0) as isize - 1, (i / w + y0) as isize - 1);
            let inside = x >= 0 && y >= 0 && (x as usize) < picture.w && (y as usize) < picture.h;
            if mine[i] && inside {
                let here = f64::from(grey[y as usize * picture.w + x as usize]);
                *place = ((self.paper - here) / depth).clamp(0.0, 1.0) as f32;
            }
        }
        // From the small picture back to the pixels: the frame, the page, the picture, and its corner.
        let to_frame = Map(picture.to_page)
            .followed_by(&frame.map())
            .followed_by(&window(&span, lines));
        let back = to_frame.back()?;
        let fine = (1.0 / to_frame.scale()).ceil().clamp(1.0, 4.0) as usize;
        let mut grid = Grid::new(SIDE, SIDE);
        for (i, place) in grid.v.iter_mut().enumerate() {
            let mut sum = 0.0;
            for k in 0..fine * fine {
                let (dx, dy) = (
                    ((k % fine) as f64 + 0.5) / fine as f64,
                    ((k / fine) as f64 + 0.5) / fine as f64,
                );
                let [px, py] = back.of([(i % SIDE) as f64 + dx, (i / SIDE) as f64 + dy]);
                sum += local.at(px - x0 as f64 + 1.5, py - y0 as f64 + 1.5);
            }
            *place = sum / (fine * fine) as f32;
        }
        Some(input(&grid, beside(&span, lines)))
    }
}

impl Blob {
    /// Its box in a frame of the page.
    fn span(&self, picture: &Picture, frame: &Frame) -> Span {
        let mut all = Span::NOTHING;
        for r in &self.runs {
            for (x, y) in [
                (f64::from(r.x0) - 0.5, -0.5),
                (f64::from(r.x0) - 0.5, 0.5),
                (f64::from(r.x1) + 0.5, -0.5),
                (f64::from(r.x1) + 0.5, 0.5),
            ] {
                all = all.with(frame.of(picture.at(x, f64::from(r.y) + y)), 0.0);
            }
        }
        all
    }

    /// The first and the last pixel across and down: x0, y0, x1, y1.
    pub fn sides(&self) -> [u32; 4] {
        let none = [u32::MAX, u32::MAX, 0, 0];
        self.runs.iter().fold(none, |s, r| {
            [s[0].min(r.x0), s[1].min(r.y), s[2].max(r.x1), s[3].max(r.y)]
        })
    }
}

fn root(parents: &mut [u32], mut i: u32) -> u32 {
    while parents[i as usize] != i {
        parents[i as usize] = parents[parents[i as usize] as usize];
        i = parents[i as usize];
    }
    i
}
