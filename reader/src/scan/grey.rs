//! A picture in grey, and which of its pixels are ink.
//! Provenance: port of `isDark`, `through`, `turnedLight` and `pieces` in `web/page/scan-picture.js`, of this repository.
//! Textbook image processing (threshold, connected components).

/// A byte for each pixel: 0 is black, 255 is white.
#[derive(Clone)]
pub struct Grey {
    pub w: usize,
    pub h: usize,
    pub g: Vec<u8>,
}

/// 1 where there is ink. The outermost pixels are never ink.
pub struct Ink {
    pub w: usize,
    pub h: usize,
    pub b: Vec<u8>,
}

/// Ink that hangs together, also over a corner: the box around it, and how many pixels it has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Piece {
    /// From 1.
    pub id: u16,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub n: usize,
}

impl Piece {
    pub fn wide(&self) -> usize {
        self.x1 - self.x0 + 1
    }

    pub fn high(&self) -> usize {
        self.y1 - self.y0 + 1
    }
}

/// The number of its piece for each pixel, and 0 on the paper.
pub struct Pieces {
    pub id: Vec<u16>,
    pub list: Vec<Piece>,
}

/// With more pieces it is no drawing, or full of dust.
const MOST_PIECES: usize = 60_000;
/// In each tile ink is what is so far from the most of it.
const FAR: usize = 30;
/// What is hardly darker than the paper, such as a grid or the shadow of a line in a packed picture, is none.
const FAINT: u8 = 30;
/// How dark ink is, in hundredths of the darkest place beside it.
const SHARE: u16 = 45;

impl Grey {
    pub fn histogram(&self) -> [usize; 256] {
        let mut seen = [0; 256];
        for v in &self.g {
            seen[usize::from(*v)] += 1;
        }
        seen
    }

    /// Is it in two tones only, as a scan in pure black and white?
    pub fn has_no_grey(&self) -> bool {
        self.histogram().iter().filter(|n| **n > 0).count() <= 2
    }

    /// Is it light on dark, as many screens of CAD programs are? A shadow or a dark table around a sheet stands in few tiles.
    pub fn is_dark(&self) -> bool {
        let size = (self.w.max(self.h) / 60).max(16);
        let (mut dark, mut lighter, mut darker, mut tiles) = (0, 0, 0, 0);
        for y0 in (0..self.h).step_by(size) {
            for x0 in (0..self.w).step_by(size) {
                let mut seen = [0_usize; 256];
                let mut n = 0;
                for y in y0..self.h.min(y0 + size) {
                    let row = &self.g[y * self.w..(y + 1) * self.w];
                    for v in &row[x0..self.w.min(x0 + size)] {
                        seen[usize::from(*v)] += 1;
                        n += 1;
                    }
                }
                let mut before = 0;
                let middle = seen.iter().position(|s| {
                    before += s;
                    2 * before >= n
                });
                let middle = middle.unwrap_or(255);
                tiles += 1;
                dark += usize::from(middle < 110);
                lighter += seen.iter().skip(middle + FAR + 1).sum::<usize>();
                darker += seen.iter().take(middle.saturating_sub(FAR)).sum::<usize>();
            }
        }
        2 * dark > tiles && lighter > 2 * darker
    }

    /// What is off the picture is paper.
    pub fn at(&self, x: isize, y: isize) -> f64 {
        if x < 0 || y < 0 || x >= self.w as isize || y >= self.h as isize {
            return 255.0;
        }
        f64::from(self.g[y as usize * self.w + x as usize])
    }

    /// The grey between the pixels, mixed from the four around the place.
    pub fn between(&self, u: f64, v: f64) -> f64 {
        let (left, top) = (u.floor(), v.floor());
        let (s, t) = (u - left, v - top);
        let (i, j) = (left as isize, top as isize);
        let above = self.at(i, j) * (1.0 - s) + self.at(i + 1, j) * s;
        let below = self.at(i, j + 1) * (1.0 - s) + self.at(i + 1, j + 1) * s;
        above * (1.0 - t) + below * t
    }

    /// `k` times as large.
    pub fn enlarged(&self, k: f64) -> Grey {
        let [w, h] = [self.w, self.h].map(|n| (n as f64 * k).round() as usize);
        let mut g = Vec::with_capacity(w * h);
        let old = |n: usize| (n as f64 + 0.5) / k - 0.5;
        for y in 0..h {
            g.extend((0..w).map(|x| (self.between(old(x), old(y)) + 0.5) as u8));
        }
        Grey { w, h, g }
    }

    /// The most common light grey. `None`: none is common enough, as in a photo.
    pub fn paper(&self) -> Option<u8> {
        let seen = self.histogram();
        let near = |v: usize| {
            seen[v.saturating_sub(4)..(v + 5).min(256)]
                .iter()
                .sum::<usize>()
        };
        let best = (150..256).max_by_key(|v| near(*v))?;
        (near(best) * 2 > self.g.len()).then_some(best as u8)
    }

    /// How far the paper is from its most common grey, as nine of ten of its places are.
    fn noise(&self, paper: u8) -> u8 {
        let seen = self.histogram();
        let paper = usize::from(paper);
        let of = |far: usize| {
            seen[paper.saturating_sub(far)..(paper + far + 1).min(256)]
                .iter()
                .sum::<usize>()
        };
        let all = of(40);
        (0..40).find(|far| 10 * of(*far) >= 9 * all).unwrap_or(40) as u8
    }

    /// Ink is what is nearly as dark as the darkest place beside it, up to `reach` pixels away: so a pale line counts like a black
    /// one, and a black one is not wider than it is.
    pub fn ink(&self, paper: u8, reach: usize) -> Ink {
        let (w, h) = (self.w, self.h);
        let least = FAINT.max(self.noise(paper).saturating_mul(4));
        let dark = |g: u8| paper.saturating_sub(g);
        // The darkest of the places around, first along the rows, then along the columns.
        let mut row = vec![0_u8; w];
        let mut along = vec![0_u8; w * h];
        for (y, out) in along.chunks_mut(w).enumerate() {
            for (to, g) in row.iter_mut().zip(&self.g[y * w..]) {
                *to = dark(*g);
            }
            for (x, to) in out.iter_mut().enumerate() {
                let near = &row[x.saturating_sub(reach)..(x + reach + 1).min(w)];
                *to = near.iter().copied().max().unwrap_or(0);
            }
        }
        let mut b = vec![0_u8; w * h];
        for y in 1..h.saturating_sub(1) {
            row.fill(0);
            for j in y.saturating_sub(reach)..(y + reach + 1).min(h) {
                for (to, v) in row.iter_mut().zip(&along[j * w..(j + 1) * w]) {
                    *to = (*to).max(*v);
                }
            }
            for x in 1..w.saturating_sub(1) {
                let own = dark(self.g[y * w + x]);
                let is = own >= least && u16::from(own) * 100 >= u16::from(row[x]) * SHARE;
                b[y * w + x] = u8::from(is);
            }
        }
        Ink { w, h, b }
    }

    /// Median transition width across ink edges, in pixels: about 1 on a sharp picture and larger when blurred.
    pub fn edge_blur(&self, ink: &Ink, paper: u8) -> f64 {
        let (w, h) = (self.w, self.h);
        if w < 5 || h < 5 {
            return 1.0;
        }
        let mut widths: Vec<f64> = Vec::new();
        let dark = |i: usize| paper.saturating_sub(self.g[i]);
        let step_of = |a: usize, b: usize| self.g[a].abs_diff(self.g[b]);
        for y in 2..h - 2 {
            let row = y * w;
            for x in 2..w - 2 {
                let i = row + x;
                if ink.b[i] == 0 {
                    continue;
                }
                let border = ink.b[i - 1] == 0
                    || ink.b[i + 1] == 0
                    || ink.b[i - w] == 0
                    || ink.b[i + w] == 0;
                if !border {
                    continue;
                }
                let peak = [
                    i - 2,
                    i - 1,
                    i,
                    i + 1,
                    i + 2,
                    i - 2 * w,
                    i - w,
                    i + w,
                    i + 2 * w,
                ]
                .into_iter()
                .map(dark)
                .max()
                .unwrap_or(0);
                if peak < FAINT {
                    continue;
                }
                let step = [
                    step_of(i - 2, i - 1),
                    step_of(i - 1, i),
                    step_of(i, i + 1),
                    step_of(i + 1, i + 2),
                    step_of(i - 2 * w, i - w),
                    step_of(i - w, i),
                    step_of(i, i + w),
                    step_of(i + w, i + 2 * w),
                ]
                .into_iter()
                .max()
                .unwrap_or(1)
                .max(1);
                widths.push((f64::from(peak) / f64::from(step)).clamp(0.5, 5.0));
            }
        }
        if widths.is_empty() {
            return 1.0;
        }
        widths.sort_by(f64::total_cmp);
        widths[widths.len() / 2]
    }
}

impl Ink {
    pub fn is(&self, x: f64, y: f64) -> bool {
        let (x, y) = (x.round(), y.round());
        x >= 0.0
            && y >= 0.0
            && (x as usize) < self.w
            && (y as usize) < self.h
            && self.b[y as usize * self.w + x as usize] == 1
    }

    /// Is there ink at this place, or right beside it?
    pub fn near(&self, x: f64, y: f64) -> bool {
        (-1..=1).any(|j| (-1..=1).any(|i| self.is(x + f64::from(i), y + f64::from(j))))
    }

    /// The same ink without the level and upright lines that are longer than this: a number that touches its line stands free then.
    pub fn without_lines(&self, long: usize) -> Ink {
        let mut b = self.b.clone();
        let mut clear = |start: usize, step: usize, n: usize| {
            let mut from = 0;
            for k in 0..=n {
                if k < n && self.b[start + k * step] == 1 {
                    continue;
                }
                if k - from >= long {
                    (from..k).for_each(|i| b[start + i * step] = 0);
                }
                from = k + 1;
            }
        };
        (0..self.h).for_each(|y| clear(y * self.w, 1, self.w));
        (0..self.w).for_each(|x| clear(x, self.w, self.h));
        self.crossed(&mut b, long / 5);
        Ink {
            w: self.w,
            h: self.h,
            b,
        }
    }

    /// Puts back what a stroke crosses of a line that was taken out, so that a line through a number does not cut it in halves.
    /// Where more than this lies at the line on both sides it is no stroke of a letter: an arrow.
    fn crossed(&self, b: &mut [u8], most: usize) {
        let mut back: Vec<usize> = Vec::new();
        // A speck beside the line is no stroke, and the barb of an arrow does not reach so far.
        let deep = (most * 2 / 3).max(1);
        for [along, across, long, wide] in
            [[1, self.w, self.w, self.h], [self.w, 1, self.h, self.w]]
        {
            // A stroke that goes on from here, straight or aslant.
            let goes_on = |b: &[u8], u: usize, v: usize, down: bool| {
                let mut u = u;
                (0..deep).all(|k| {
                    let row = if down { Some(v + k) } else { v.checked_sub(k) };
                    let Some(row) = row.filter(|r| *r < wide) else {
                        return false;
                    };
                    let is = |u: &usize| *u < long && b[row * across + u * along] == 1;
                    let next = [Some(u), u.checked_sub(1), Some(u + 1)];
                    let next = next.into_iter().flatten().find(is);
                    u = next.unwrap_or(u);
                    next.is_some()
                })
            };
            for v in 1..wide {
                // Where the line begins below this row: how far it is through it to ink again.
                let through = |u: usize| {
                    let i = v * across + u * along;
                    let gone = |i: usize| self.b[i] == 1 && b[i] == 0;
                    if !gone(i) || b[i - across] == 0 {
                        return None;
                    }
                    let n = (0..=most.min(wide - v - 1)).find(|n| !gone(i + n * across))?;
                    let is = v + n < wide && b[i + n * across] == 1;
                    let deep = is && goes_on(b, u, v - 1, false) && goes_on(b, u, v + n, true);
                    is.then_some((n, deep))
                };
                let mut run: Vec<(usize, usize)> = Vec::new();
                let mut is_stroke = false;
                for u in 0..=long {
                    if let Some((n, deep)) = (u < long).then(|| through(u)).flatten() {
                        run.push((v * across + u * along, n));
                        is_stroke |= deep;
                        continue;
                    }
                    if is_stroke && run.len() <= most {
                        back.extend(
                            run.iter()
                                .flat_map(|(i, n)| (0..*n).map(move |k| i + k * across)),
                        );
                    }
                    run.clear();
                    is_stroke = false;
                }
            }
        }
        back.into_iter().for_each(|i| b[i] = 1);
    }

    /// `None`: far too many.
    pub fn pieces(&self) -> Option<Pieces> {
        let w = self.w as isize;
        let around = [-w - 1, -w, -w + 1, -1, 1, w - 1, w, w + 1];
        let mut id = vec![0_u16; self.b.len()];
        let mut list: Vec<Piece> = Vec::new();
        let mut todo: Vec<u32> = Vec::new();
        for start in 0..self.b.len() {
            if self.b[start] == 0 || id[start] != 0 {
                continue;
            }
            if list.len() >= MOST_PIECES {
                return None;
            }
            let number = (list.len() + 1) as u16;
            let mut p = Piece {
                id: number,
                x0: self.w,
                y0: self.h,
                ..Piece::default()
            };
            id[start] = number;
            todo.push(start as u32);
            while let Some(i) = todo.pop() {
                let i = i as usize;
                let (x, y) = (i % self.w, i / self.w);
                p.n += 1;
                (p.x0, p.x1) = (p.x0.min(x), p.x1.max(x));
                (p.y0, p.y1) = (p.y0.min(y), p.y1.max(y));
                // No pixel on the edge is ink, so no neighbour is off the picture.
                for d in around {
                    let k = (i as isize + d) as usize;
                    if self.b[k] == 1 && id[k] == 0 {
                        id[k] = number;
                        todo.push(k as u32);
                    }
                }
            }
            list.push(p);
        }
        Some(Pieces { id, list })
    }
}
