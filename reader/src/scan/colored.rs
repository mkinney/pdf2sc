//! The color of each traced line (#361). Blur and the packing of a JPEG spread the color of a thin line over its rim, but keep its
//! sum: so the color of a line is summed up across it, and set against its ink. Each line then says one color only when nearly all
//! of it has that one.
//! Provenance: original code.

use super::grey::Grey;
use super::lines::Bow;
use super::pens::Drawn;
use super::sheet::Trace;
use super::tint::{CELL, Tint};
use crate::pen::Color;
use crate::shapes::{Point, distance};

/// Pixels: so far to each side the color of a line is spread.
const REACH: i32 = 4;
/// Of 255, across a line in all: with less there is a gap.
const INK: f64 = 60.0;
/// The color of a line, as a part of its ink: above it is a color, below it is black or grey, between them nobody can say it.
const HUE: f64 = 0.12;
const BLACK: f64 = 0.06;
/// Heights of a capital: a line is looked at in steps of this, and a change counts from so many steps on.
const STEP: f64 = 0.4;
const STEPS: usize = 3;
/// So much of a line has its color.
const MOST: f64 = 0.7;
/// The cosine of the angle between two hues that are one: 30 degrees.
const SAME: f64 = 0.866;
/// Heights of a capital: a line changes its color where it crosses another one, when that is so near.
const NEAR: f64 = 0.8;

/// What a step of a line says.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    Black,
    /// The direction of its hue.
    Hue(Point),
    Nothing,
}

impl Says {
    fn is(self, other: Says) -> bool {
        match (self, other) {
            (Says::Black, Says::Black) => true,
            (Says::Hue(a), Says::Hue(b)) => a[0] * b[0] + a[1] * b[1] > SAME,
            _ => false,
        }
    }
}

fn add(a: Point, b: Point, by: f64) -> Point {
    [a[0] + by * b[0], a[1] + by * b[1]]
}

/// The runs of one color along a line: what each says, and its first step and the one behind its last.
fn runs(steps: &[Says]) -> Vec<(Says, usize, usize)> {
    let mut all: Vec<(Says, usize, usize)> = Vec::new();
    for (i, says) in steps.iter().enumerate() {
        match all.last_mut() {
            Some((own, _, to)) if own.is(*says) => *to = i + 1,
            _ => all.push((*says, i, i + 1)),
        }
    }
    // A short one is where another line crosses, or where nobody can say it.
    all.retain(|(says, from, to)| *says != Says::Nothing && to - from >= STEPS);
    let mut out: Vec<(Says, usize, usize)> = Vec::new();
    for run in all {
        match out.last_mut() {
            Some(last) if last.0.is(run.0) => last.2 = run.2,
            _ => out.push(run),
        }
    }
    out
}

/// What nearly all steps say.
fn told(steps: &[Says]) -> Says {
    let heard = steps.iter().filter(|s| **s != Says::Nothing).count();
    let agree = |own: Says| steps.iter().filter(|s| own.is(**s)).count();
    let best = steps.iter().copied().max_by_key(|s| agree(*s));
    match best {
        Some(own) if agree(own) as f64 > MOST * heard as f64 && 2 * heard > steps.len() => own,
        _ => Says::Nothing,
    }
}

/// The hues of a sheet, each as one color: all lines of one color say the same.
#[derive(Default)]
struct Hues(Vec<Point>);

impl Hues {
    fn color(&mut self, says: Says) -> Option<Color> {
        let own = match says {
            Says::Nothing => return None,
            Says::Black => return Some([0; 3]),
            Says::Hue(own) => own,
        };
        let known = self.0.iter().find(|h| Says::Hue(**h).is(says)).copied();
        let [blue, red] = known.unwrap_or_else(|| {
            self.0.push(own);
            own
        });
        // Back from the two values, in a middle light.
        let (blue, red) = (90.0 * blue, 90.0 * red);
        let all = [1.402 * red, -0.344 * blue - 0.714 * red, 1.772 * blue];
        Some(all.map(|v| (110.0 + v).round().clamp(0.0, 255.0) as u8))
    }
}

/// How the picture that was traced lies over the one that came: `k` times as large.
struct Over<'a> {
    tint: &'a Tint,
    pic: &'a Grey,
    paper: f64,
    k: f64,
}

impl Over<'_> {
    /// The color and the ink across a line at one place.
    fn across(&self, at: Point, normal: Point) -> (Point, f64) {
        let (mut color, mut ink) = ([0.0; 2], 0.0);
        let at = at.map(|v| (v + 0.5) / self.k - 0.5);
        for s in -REACH..=REACH {
            let p = add(at, normal, f64::from(s));
            ink += (self.paper - self.pic.between(p[0], p[1])).max(0.0);
            let [x, y] = p.map(|v| (v.round() as isize).div_euclid(CELL as isize));
            if x < 0 || y < 0 || x as usize >= self.tint.w || y as usize >= self.tint.h {
                continue;
            }
            let cell = self.tint.of[y as usize * self.tint.w + x as usize];
            color = [0, 1].map(|i| color[i] + f64::from(cell[i]));
        }
        (color, ink)
    }

    /// `at`: places on a line, a pixel of the picture that came from each other, with the way across. In steps of `n` places.
    fn steps(&self, at: &[(Point, Point)], n: usize) -> Vec<Says> {
        let one = |places: &[(Point, Point)]| {
            let (mut color, mut ink) = ([0.0; 2], 0.0);
            for (p, normal) in places {
                let (c, i) = self.across(*p, *normal);
                (color, ink) = (add(color, c, 1.0), ink + i);
            }
            let far = color[0].hypot(color[1]);
            if ink < INK * places.len() as f64 {
                Says::Nothing
            } else if far > HUE * ink {
                Says::Hue(color.map(|v| v / far))
            } else if far < BLACK * ink {
                Says::Black
            } else {
                Says::Nothing
            }
        };
        at.chunks(n).map(one).collect()
    }

    fn on_line(&self, [a, b]: [Point; 2]) -> Vec<(Point, Point)> {
        let long = distance(a, b).max(1e-9);
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let n = (long / self.k) as usize;
        let at = |i: usize| add(a, way, i as f64 * self.k);
        (0..=n).map(|i| (at(i), [-way[1], way[0]])).collect()
    }

    fn on_bow(&self, b: &Bow) -> Vec<(Point, Point)> {
        let n = (b.sweep * b.circle.radius / self.k).max(1.0) as usize;
        let at = |i: usize| {
            let (y, x) = (b.from + b.sweep * i as f64 / n as f64).sin_cos();
            (add(b.circle.centre, [x, y], b.circle.radius), [x, y])
        };
        (0..=n).map(at).collect()
    }
}

/// Where the line crosses another one or a round, as far from its start as it is.
fn crossings(line: [Point; 2], lines: &[Drawn], bows: &[Bow]) -> Vec<f64> {
    let [a, b] = line;
    let long = distance(a, b).max(1e-9);
    let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let place = |p: Point| {
        let d = [p[0] - a[0], p[1] - a[1]];
        (d[0] * way[0] + d[1] * way[1], d[1] * way[0] - d[0] * way[1])
    };
    let straight = lines.iter().filter_map(|l| {
        let ((s, u), (t, v)) = (place(l.ends[0]), place(l.ends[1]));
        // Also one that ends at the line.
        let apart = v - u;
        let share = -u / apart;
        (apart.abs() > 0.3 * (t - s).abs() && (-0.1..=1.1).contains(&share))
            .then_some(s + share * (t - s))
    });
    let round = bows.iter().flat_map(|b| {
        let (s, u) = place(b.circle.centre);
        let half = (b.circle.radius.powi(2) - u * u).max(0.0).sqrt();
        [s - half, s + half]
    });
    straight.chain(round).collect()
}

impl Tint {
    /// Gives each line and each round of the trace its color. A line that changes it is two: an extension line that goes on in one
    /// line with an edge.
    pub fn tell(&self, trace: &mut Trace, pic: &Grey, paper: u8, k: f64) {
        let over = Over {
            tint: self,
            pic,
            paper: f64::from(paper),
            k,
        };
        let n = ((STEP * trace.cap / k) as usize).max(3);
        let mut lines: Vec<Drawn> = Vec::new();
        let mut says: Vec<Says> = Vec::new();
        for line in &trace.lines {
            let steps = over.steps(&over.on_line(line.ends), n);
            let runs = runs(&steps);
            if line.dash != "none" || runs.len() < 2 {
                says.push(told(&steps));
                lines.push(*line);
                continue;
            }
            let [a, b] = line.ends;
            let long = distance(a, b).max(1e-9);
            let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            let places = crossings(line.ends, &trace.lines, &trace.bows);
            let mut from = a;
            for (i, run) in runs.iter().enumerate() {
                let to = runs.get(i + 1).map_or(b, |next| {
                    let change = (run.2 + next.1) as f64 / 2.0 * n as f64 * k;
                    let off = |s: &&f64| (**s - change).abs();
                    let near = places.iter().filter(|s| off(s) < NEAR * trace.cap);
                    let near = near.min_by(|s, t| off(s).total_cmp(&off(t)));
                    add(a, way, near.copied().unwrap_or(change))
                });
                lines.push(Drawn {
                    ends: [from, to],
                    ..*line
                });
                says.push(run.0);
                from = to;
            }
        }
        // The longest first: its hue stands for those like it.
        let mut order: Vec<usize> = (0..lines.len()).collect();
        let long = |i: &usize| distance(lines[*i].ends[0], lines[*i].ends[1]);
        order.sort_by(|i, j| long(j).total_cmp(&long(i)));
        let mut hues = Hues::default();
        let mut colors = vec![None; lines.len()];
        for i in order {
            colors[i] = hues.color(says[i]);
        }
        let rounds = trace.bows.iter();
        let rounds = rounds.map(|b| hues.color(told(&over.steps(&over.on_bow(b), n))));
        trace.bow_colors = rounds.collect();
        trace.line_colors = colors;
        trace.lines = lines;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tint::Cells;
    use super::*;

    const GREEN: [u8; 4] = [0, 180, 0, 255];
    const INKY: [u8; 4] = [0, 0, 0, 255];
    const WHITE: [u8; 4] = [255; 4];

    /// A level line in row 20 of a picture of 200 x 40, in this color up to a place and then in that one; blurred over three rows
    /// when it is so.
    fn steps(from: [u8; 4], to: [u8; 4], blurred: bool) -> Option<Vec<Says>> {
        let mut cells = Cells::new([200, 40], 1.0);
        let mut pic = Grey {
            w: 200,
            h: 40,
            g: Vec::new(),
        };
        for y in 0..40 {
            let own = |x: usize| if x < 100 { from } else { to };
            let pixel = |x: usize| match (y, blurred) {
                (20, false) => own(x),
                (19..=21, true) => {
                    own(x).map(|v| (255 - (255 - u16::from(v)) / if y == 20 { 2 } else { 4 }) as u8)
                }
                _ => WHITE,
            };
            let row: Vec<[u8; 4]> = (0..200).map(pixel).collect();
            pic.g.extend(row.iter().map(|p| p[0].min(p[1]).min(p[2])));
            cells.row(row.into_iter());
        }
        let tint = cells.finish()?;
        let over = Over {
            tint: &tint,
            pic: &pic,
            paper: 255.0,
            k: 1.0,
        };
        Some(over.steps(&over.on_line([[0.0, 20.0], [199.0, 20.0]]), 8))
    }

    #[test]
    fn a_thin_line_keeps_its_color_when_it_is_blurred() {
        for blurred in [false, true] {
            let steps = steps(GREEN, GREEN, blurred).expect("colors");
            assert!(matches!(told(&steps), Says::Hue(_)), "{steps:?}");
            assert_eq!(runs(&steps).len(), 1);
        }
    }

    #[test]
    fn a_line_that_changes_its_color_is_two() {
        let steps = steps(INKY, GREEN, true).expect("colors");
        let runs = runs(&steps);
        assert!(runs.len() == 2 && runs[0].0 == Says::Black, "{runs:?}");
        assert!((11..=14).contains(&runs[1].1), "{runs:?}");
        assert_eq!(told(&steps), Says::Nothing);
    }

    #[test]
    fn a_picture_in_black_has_no_colors() {
        assert!(steps(INKY, INKY, false).is_none());
    }

    #[test]
    fn hues_that_are_alike_are_one_color() {
        let mut hues = Hues::default();
        let hue = |angle: f64| Says::Hue([angle.cos(), angle.sin()]);
        let first = hues.color(hue(1.0));
        assert_eq!(first, hues.color(hue(1.2)));
        assert_ne!(first, hues.color(hue(2.5)));
        assert_eq!(hues.color(Says::Black), Some([0; 3]));
    }
}
