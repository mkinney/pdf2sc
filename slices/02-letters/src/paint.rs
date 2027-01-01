//! Paints strokes and filled shapes into a small grey picture: how much of each place is ink, from 0 to 1.
//! Provenance: original code. A stroke is painted by the distance of each place to its line; a filled shape by counting the
//! outlines that a ray crosses (nonzero winding, as the PDF operator `f`), four rays for each row: both are textbook ways.

use pdf2sc_sheet::Point;

/// A grey picture, row by row. 1 is ink.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}

/// From a place of the page to a place of a picture: `x, y` goes to `a x + c y + e`, `b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Map(pub [f64; 6]);

impl Map {
    pub fn of(&self, p: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f]
    }

    /// How many places of the picture one point of the page is long.
    pub fn scale(&self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }

    /// First `self`, then `next`.
    pub fn followed_by(&self, next: &Map) -> Map {
        let [a, b, c, d, e, f] = self.0;
        let [p, q] = next.of([e, f]);
        let [n, m, o, r, ..] = next.0;
        Map([
            n * a + o * b,
            m * a + r * b,
            n * c + o * d,
            m * c + r * d,
            p,
            q,
        ])
    }

    /// The way back. None: the map is flat.
    pub fn back(&self) -> Option<Map> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        if det.abs() < 1e-12 {
            return None;
        }
        let [a, b, c, d] = [d / det, -b / det, -c / det, a / det];
        Some(Map([a, b, c, d, -(a * e + c * f), -(b * e + d * f)]))
    }
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            v: vec![0.0; w * h],
        }
    }

    /// A line through `points`, which are places of this picture, `half` its width to each side.
    pub fn stroke(&mut self, points: &[Point], half: f64) {
        let half = half.max(0.35);
        let alone = [points.first().copied().unwrap_or_default(); 2];
        let pairs = points.windows(2).map(|w| [w[0], w[1]]);
        for [p, q] in pairs.chain((points.len() == 1).then_some(alone)) {
            let reach = half + 1.0;
            let low = |a: f64, b: f64| (a.min(b) - reach).floor().max(0.0) as usize;
            let high = |a: f64, b: f64, most: usize| {
                ((a.max(b) + reach).ceil().max(0.0) as usize).min(most)
            };
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let long = dx * dx + dy * dy;
            for y in low(p[1], q[1])..high(p[1], q[1], self.h) {
                for x in low(p[0], q[0])..high(p[0], q[0], self.w) {
                    let (cx, cy) = (x as f64 + 0.5 - p[0], y as f64 + 0.5 - p[1]);
                    let t = if long > 0.0 {
                        ((cx * dx + cy * dy) / long).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let away = (cx - t * dx).hypot(cy - t * dy);
                    let ink = (half - away + 0.5).clamp(0.0, 1.0) as f32;
                    let place = &mut self.v[y * self.w + x];
                    *place = place.max(ink);
                }
            }
        }
    }

    /// A filled shape: its outlines as places of this picture.
    pub fn fill(&mut self, rings: &[Vec<Point>]) {
        const RAYS: usize = 4;
        let mut cuts: Vec<(f64, i32)> = Vec::new();
        for row in 0..self.h * RAYS {
            let y = (row as f64 + 0.5) / RAYS as f64;
            cuts.clear();
            for ring in rings {
                let closed = ring.iter().zip(ring.iter().cycle().skip(1));
                for (p, q) in closed.filter(|(p, q)| (p[1] <= y) != (q[1] <= y)) {
                    let x = p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]);
                    cuts.push((x, if q[1] > p[1] { 1 } else { -1 }));
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut turns = 0;
            for pair in cuts.windows(2) {
                turns += pair[0].1;
                if turns != 0 {
                    self.span(row / RAYS, pair[0].0, pair[1].0, 1.0 / RAYS as f32);
                }
            }
        }
    }

    /// Ink from `x0` to `x1` in one row, `much` of it for a place that is covered whole.
    fn span(&mut self, y: usize, x0: f64, x1: f64, much: f32) {
        let (x0, x1) = (x0.max(0.0), x1.min(self.w as f64));
        let mut x = x0.floor() as usize;
        while (x as f64) < x1 && x < self.w {
            let part = (x1.min(x as f64 + 1.0) - x0.max(x as f64)).max(0.0) as f32;
            let place = &mut self.v[y * self.w + x];
            *place = (*place + part * much).min(1.0);
            x += 1;
        }
    }

    /// The ink at a place between the middles of four places; beside the picture there is none.
    pub fn at(&self, x: f64, y: f64) -> f32 {
        let (x, y) = (x - 0.5, y - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (s, t) = ((x - i) as f32, (y - j) as f32);
        let get = |i: f64, j: f64| {
            let inside = i >= 0.0 && j >= 0.0 && i < self.w as f64 && j < self.h as f64;
            if inside {
                self.v[j as usize * self.w + i as usize]
            } else {
                0.0
            }
        };
        let (top, low) = (
            get(i, j) * (1.0 - s) + get(i + 1.0, j) * s,
            get(i, j + 1.0) * (1.0 - s) + get(i + 1.0, j + 1.0) * s,
        );
        top * (1.0 - t) + low * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(g: &Grid) -> f32 {
        g.v.iter().sum()
    }

    #[test]
    fn a_stroke_is_as_wide_as_its_pen() {
        let mut g = Grid::new(20, 20);
        g.stroke(&[[2.0, 10.0], [18.0, 10.0]], 1.5);
        // 16 long and 3 wide, with round ends
        assert!((sum(&g) - (48.0 + 7.07)).abs() < 2.0, "{}", sum(&g));
        assert_eq!(g.v[10 * 20 + 10], 1.0);
        assert_eq!(g.v[5 * 20 + 10], 0.0);
    }

    #[test]
    fn a_hole_stays_open_and_a_shape_drawn_twice_stays_full() {
        let outer = vec![[2.0, 2.0], [18.0, 2.0], [18.0, 18.0], [2.0, 18.0]];
        let hole = vec![[6.0, 6.0], [6.0, 14.0], [14.0, 14.0], [14.0, 6.0]];
        let mut ring = Grid::new(20, 20);
        ring.fill(&[outer.clone(), hole]);
        assert!((sum(&ring) - (256.0 - 64.0)).abs() < 0.01, "{}", sum(&ring));
        let mut twice = Grid::new(20, 20);
        twice.fill(&[outer.clone(), outer]);
        assert!((sum(&twice) - 256.0).abs() < 0.01);
    }

    #[test]
    fn a_map_and_its_way_back() {
        let turn = Map([0.0, 2.0, -2.0, 0.0, 5.0, 1.0]);
        let back = turn.back().unwrap();
        let p = back.of(turn.of([3.0, 4.0]));
        assert!((p[0] - 3.0).abs() < 1e-9 && (p[1] - 4.0).abs() < 1e-9);
        assert_eq!(
            turn.followed_by(&back).of([7.0, 8.0]).map(|n| n.round()),
            [7.0, 8.0]
        );
        assert_eq!(turn.scale(), 2.0);
        assert!(Map([1.0, 2.0, 2.0, 4.0, 0.0, 0.0]).back().is_none());
    }

    #[test]
    fn between_four_places() {
        let mut g = Grid::new(2, 1);
        g.v = vec![0.0, 1.0];
        assert_eq!(g.at(1.0, 0.5), 0.5);
        assert_eq!(g.at(1.5, 0.5), 1.0);
    }
}
