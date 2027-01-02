//! What the made-up shapes are drawn with: numbers by a seed, rounds and ovals as curves or strokes, and a small PDF around them.
//! Provenance: original code; the handles of a curve for a part of a circle are 4/3 tan(a/4), plane geometry.

use std::f64::consts::TAU;
use std::fmt::Write;

pub type P = [f64; 2];
/// Points: each side of the sheet.
pub const SHEET: f64 = 1600.0;

/// Numbers by a seed, the same on each computer (SplitMix64, public domain).
pub struct Rand {
    state: u64,
    /// So many digits stand behind the point of each number in the file.
    pub digits: usize,
}

impl Rand {
    pub fn new(seed: u64) -> Self {
        let mut out = Self {
            state: seed.wrapping_mul(0x2545_F491_4F6C_DD1D),
            digits: 0,
        };
        out.digits = out.whole(0, 3);
        out
    }

    fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.state ^ (self.state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn from(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    /// Both ends too.
    pub fn whole(&mut self, a: usize, b: usize) -> usize {
        (a + (self.next() * (b + 1 - a) as f64) as usize).min(b)
    }

    pub fn coin(&mut self) -> bool {
        self.next() < 0.5
    }

    pub fn angle(&mut self) -> f64 {
        self.from(0.0, TAU)
    }

    /// How wide a step of the numbers in the file is.
    pub fn grid(&self) -> f64 {
        0.1_f64.powi(self.digits as i32)
    }

    /// Small ones as often as large ones, and none that the steps of the file cannot show.
    pub fn radius(&mut self, least: f64, most: f64) -> f64 {
        let least = least.max(8.0 * self.grid()).min(most);
        (self.from(least.ln(), most.ln())).exp()
    }

    pub fn shuffle<T>(&mut self, all: &mut [T]) {
        for i in (1..all.len()).rev() {
            all.swap(i, self.whole(0, i));
        }
    }
}

/// A round, or an oval when its two halves are not equally long.
#[derive(Clone, Copy)]
pub struct Oval {
    pub centre: P,
    pub half: [f64; 2],
    pub tilt: f64,
}

impl Oval {
    /// A place by its angle; `k`: so much farther out.
    pub fn at(&self, t: f64, k: f64) -> P {
        let (x, y) = (self.half[0] * k * t.cos(), self.half[1] * k * t.sin());
        let (sin, cos) = self.tilt.sin_cos();
        [
            self.centre[0] + x * cos - y * sin,
            self.centre[1] + x * sin + y * cos,
        ]
    }
}

#[derive(Clone, Copy)]
pub enum Step {
    Line(P),
    Curve([P; 3]),
}

impl Step {
    fn end(&self) -> P {
        match self {
            Step::Line(p) | Step::Curve([_, _, p]) => *p,
        }
    }
}

/// How a part of a round is written: in so many curves or strokes.
#[derive(Clone, Copy)]
pub enum By {
    Curves(usize),
    Strokes(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pen {
    Edge,
    Thin,
    Dashed,
    Chain,
}

#[derive(Clone)]
pub struct Path {
    pub start: P,
    pub steps: Vec<Step>,
    pub pen: Pen,
}

impl Path {
    pub fn new(points: &[P]) -> Self {
        Self {
            start: points[0],
            steps: points[1..].iter().map(|p| Step::Line(*p)).collect(),
            pen: Pen::Edge,
        }
    }

    pub fn round(oval: &Oval, from: f64, sweep: f64, by: By) -> Self {
        let (By::Curves(n) | By::Strokes(n)) = by;
        let a = sweep / n as f64;
        let long = 4.0 / 3.0 * (a / 4.0).tan();
        let steps = (0..n).map(|i| {
            let (t, u) = (from + a * i as f64, from + a * (i + 1) as f64);
            let end = oval.at(u, 1.0);
            if matches!(by, By::Strokes(_)) {
                return Step::Line(end);
            }
            // A handle goes along the round: to a place that is a quarter of a turn farther.
            let handle = |t: f64, by: f64| {
                let (p, q) = (oval.at(t, 1.0), oval.at(t + TAU / 4.0, 1.0));
                [0, 1].map(|k| p[k] + by * (q[k] - oval.centre[k]))
            };
            Step::Curve([handle(t, long), handle(u, -long), end])
        });
        Self {
            start: oval.at(from, 1.0),
            steps: steps.collect(),
            pen: Pen::Edge,
        }
    }

    pub fn pen(mut self, pen: Pen) -> Self {
        self.pen = pen;
        self
    }

    /// This one and then the next, as one path.
    pub fn then(mut self, next: &Path) -> Self {
        let end = self.steps.last().map_or(self.start, Step::end);
        if (end[0] - next.start[0]).hypot(end[1] - next.start[1]) > 1e-6 {
            self.steps.push(Step::Line(next.start));
        }
        self.steps.extend(&next.steps);
        self
    }

    pub fn closed(mut self) -> Self {
        let start = Path::new(&[self.start]);
        self = self.then(&start);
        self
    }

    /// Each step a path of its own, some of them backwards, in any order.
    pub fn apart(&self, r: &mut Rand) -> Vec<Path> {
        let mut at = self.start;
        let mut out = Vec::new();
        for step in &self.steps {
            let (end, back) = (step.end(), r.coin());
            let turned = match *step {
                Step::Line(_) => Step::Line(at),
                Step::Curve([a, b, _]) => Step::Curve([b, a, at]),
            };
            out.push(Path {
                start: if back { end } else { at },
                steps: vec![if back { turned } else { *step }],
                pen: self.pen,
            });
            at = end;
        }
        r.shuffle(&mut out);
        out
    }
}

/// A PDF with these paths, and one wide line far from them: a sheet has edges too.
pub fn pdf(paths: &[Path], digits: usize) -> Vec<u8> {
    let at = |p: &P| format!("{:.digits$} {:.digits$}", p[0], p[1]);
    let mut ink = String::from("2 w 20 20 m 500 20 l S\n");
    for path in paths {
        ink += match path.pen {
            Pen::Edge => "[] 0 d 1 w ",
            Pen::Thin => "[] 0 d .35 w ",
            Pen::Dashed => "[3 2] 0 d .35 w ",
            Pen::Chain => "[9 2 2 2] 0 d .35 w ",
        };
        let _ = write!(ink, "{} m ", at(&path.start));
        for step in &path.steps {
            let _ = match step {
                Step::Line(p) => write!(ink, "{} l ", at(p)),
                Step::Curve([a, b, c]) => write!(ink, "{} {} {} c ", at(a), at(b), at(c)),
            };
        }
        ink += "S\n";
    }
    let box_ = format!("/MediaBox[0 0 {SHEET} {SHEET}]");
    let objects = [
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned(),
        format!("<</Type/Page/Parent 2 0 R{box_}/Resources<<>>/Contents 4 0 R>>"),
        format!("<</Length {}>>stream\n{ink}endstream", ink.len()),
    ];
    let (mut out, mut places) = (String::from("%PDF-1.4\n"), String::new());
    for (i, object) in objects.iter().enumerate() {
        let _ = writeln!(places, "{:010} 00000 n ", out.len());
        let _ = writeln!(out, "{} 0 obj{object}endobj", i + 1);
    }
    let table = out.len();
    let _ = write!(out, "xref\n0 5\n0000000000 65535 f \n{places}");
    let _ = write!(
        out,
        "trailer<</Size 5/Root 1 0 R>>\nstartxref\n{table}\n%%EOF"
    );
    out.into_bytes()
}
