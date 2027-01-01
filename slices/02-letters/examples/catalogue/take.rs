//! From one page of a PDF to its marks: each small filled shape and each small group of strokes that hangs together, as it was
//! drawn and as it lies on the page. Letters that the file names are only counted.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0).

use hayro::hayro_interpret::font::GlyphRun;
use hayro::hayro_interpret::hayro_syntax::Pdf;
use hayro::hayro_interpret::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape, flatten};
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, TransformExt, interpret_page,
};

pub const MOST_BYTES: u64 = 64 << 20;
/// A page with more paths than this is no drawing of one part, or it is hostile.
const MOST_PATHS: usize = 60_000;
/// Points: no letter of a drawing is larger, and what is smaller is dust.
const LARGEST: f64 = 40.0;
const SMALLEST: f64 = 0.3;
/// Points: strokes that are nearer than this hang together.
const TOUCH: f64 = 0.12;

/// One mark of the page. `path`: in the units in which it was drawn; `to_page`: from there to points of the page, y down.
#[derive(Clone)]
pub struct Mark {
    pub path: BezPath,
    pub to_page: Affine,
    pub filled: bool,
    pub pen: f64,
    /// Drawn in units of the font: one em is one unit, and the matrix says how large and how turned.
    pub em: bool,
}

#[derive(Default)]
pub struct Taken {
    pub marks: Vec<Mark>,
    /// Letters that the file names, pictures, and marks that were left out because they are an arrow head.
    pub named: usize,
    pub pictures: usize,
    pub heads: usize,
    /// What is no letter: lines that are longer than one, and the heads of arrows. The catalogue does not use them; the values
    /// (`examples/values`, #525) do.
    pub lines: Vec<Mark>,
    /// Every stroke that is no longer than a letter, before those that touch are joined.
    pub strokes: Vec<Mark>,
    too_much: bool,
    paths: usize,
    clips: Vec<Rect>,
}

impl Mark {
    pub fn on_page(&self) -> BezPath {
        self.to_page * self.path.clone()
    }
}

/// Is the path in units of a font? Its box is about one em, and the matrix makes it larger and does not mirror it.
fn is_em(path: &BezPath, to_page: Affine) -> bool {
    let b = path.bounding_box();
    let [a, c, d, e, ..] = to_page.as_coeffs();
    let (wide, high) = (a.hypot(c), d.hypot(e));
    let within = b.x0 > -1.0 && b.y0 > -1.0 && b.x1 < 2.5 && b.y1 < 2.0;
    within && wide > 1.5 && high > 1.5 && to_page.determinant() < 0.0
}

/// The pieces of a path, each from its `MoveTo` on.
pub fn pieces(path: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        if let Some(last) = out.last_mut() {
            last.push(*el);
        }
    }
    out.retain(|p| p.elements().len() > 1);
    out
}

/// The corners of a path as straight lines, in the units of the path, one list for each piece.
pub fn corners(path: &BezPath, fine: f64) -> Vec<Vec<Point>> {
    let mut out: Vec<Vec<Point>> = Vec::new();
    flatten(path, fine, |el| match el {
        PathEl::MoveTo(p) => out.push(vec![p]),
        PathEl::LineTo(p) => out.iter_mut().last().into_iter().for_each(|l| l.push(p)),
        PathEl::ClosePath => {
            if let Some(line) = out.last_mut()
                && let Some(first) = line.first().copied()
            {
                line.push(first);
            }
        }
        _ => {}
    });
    out
}

/// A filled shape of three straight sides: the head of an arrow, or a datum triangle.
fn is_head(path: &BezPath) -> bool {
    let mut points: Vec<Point> = Vec::new();
    for el in path.elements() {
        match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push(*p),
            PathEl::ClosePath => {}
            _ => return false,
        }
    }
    let size = path.bounding_box().size().max_side();
    points.dedup_by(|a, b| a.distance(*b) < 0.01 * size);
    if points.len() > 1 && points[0].distance(points[points.len() - 1]) < 0.01 * size {
        points.pop();
    }
    points.len() == 3
}

/// Filled shapes that were drawn as one path but stand side by side are more than one letter: one for each column.
fn columns(path: &BezPath) -> Vec<BezPath> {
    let b = path.bounding_box();
    if b.width() < 1.8 * b.height() {
        return vec![path.clone()];
    }
    let mut parts: Vec<(Rect, BezPath)> = pieces(path)
        .into_iter()
        .map(|p| (p.bounding_box(), p))
        .collect();
    parts.sort_by(|a, b| a.0.x0.total_cmp(&b.0.x0));
    let mut out: Vec<(Rect, BezPath)> = Vec::new();
    for (area, piece) in parts {
        match out.last_mut() {
            Some((all, path)) if area.x0 <= all.x1 => {
                *all = all.union(area);
                path.extend(piece);
            }
            _ => out.push((area, piece)),
        }
    }
    out.into_iter().map(|(_, p)| p).collect()
}

fn fits(area: Rect) -> bool {
    let long = area.width().max(area.height());
    (SMALLEST..=LARGEST).contains(&long)
}

fn near(a: &[Vec<Point>], b: &[Vec<Point>]) -> bool {
    let ends = |x: &[Vec<Point>], y: &[Vec<Point>]| {
        x.iter().flatten().any(|p| {
            let sides = y.iter().flat_map(|l| l.windows(2));
            sides.into_iter().any(|w| to_side(*p, w[0], w[1]) < TOUCH)
        })
    };
    ends(a, b) || ends(b, a) || crossing(a, b)
}

/// Does a stroke of one cross a stroke of the other, as the two of a plus do? Their ends are not near each other.
fn crossing(a: &[Vec<Point>], b: &[Vec<Point>]) -> bool {
    let sides = |x: &[Vec<Point>]| -> Vec<[Point; 2]> {
        let all = x.iter().flat_map(|l| l.windows(2));
        all.map(|w| [w[0], w[1]]).collect()
    };
    let apart = |[a, b]: [Point; 2], [p, q]: [Point; 2]| {
        let (one, two) = ((b - a).cross(p - a), (b - a).cross(q - a));
        one * two < 0.0
    };
    let others = sides(b);
    let meets = |s: &[Point; 2]| others.iter().any(|o| apart(*s, *o) && apart(*o, *s));
    sides(a).iter().any(meets)
}

pub fn to_side(p: Point, a: Point, b: Point) -> f64 {
    let way = b - a;
    let t = ((p - a).dot(way) / way.hypot2().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + way * t)
}

/// Strokes that touch are one mark. Their paths are on the page already, unless one path in units of a font is the whole mark.
/// The second list is what is too large for a letter when it is joined.
fn joined(strokes: Vec<Mark>) -> (Vec<Mark>, Vec<Mark>) {
    let lines: Vec<Vec<Vec<Point>>> = strokes
        .iter()
        .map(|m| corners(&m.on_page(), 0.05))
        .collect();
    let boxes: Vec<Rect> = strokes.iter().map(|m| m.on_page().bounding_box()).collect();
    let mut group: Vec<usize> = (0..strokes.len()).collect();
    for i in 0..strokes.len() {
        for j in 0..i {
            let (a, b) = (boxes[i].inflate(TOUCH, TOUCH), boxes[j]);
            let apart = a.x1 < b.x0 || b.x1 < a.x0 || a.y1 < b.y0 || b.y1 < a.y0;
            if group[i] != group[j] && !apart && near(&lines[i], &lines[j]) {
                let (from, to) = (group[i], group[j]);
                group
                    .iter_mut()
                    .filter(|g| **g == from)
                    .for_each(|g| *g = to);
            }
        }
    }
    let mut out = Vec::new();
    for g in 0..strokes.len() {
        let own: Vec<&Mark> = (0..strokes.len())
            .filter(|i| group[*i] == g)
            .map(|i| &strokes[i])
            .collect();
        match own.as_slice() {
            [] => {}
            [one] => out.push((*one).clone()),
            [first, ..] => {
                let same = own.iter().all(|m| m.em && m.to_page == first.to_page);
                let mut path = BezPath::new();
                for m in &own {
                    path.extend(if same { m.path.clone() } else { m.on_page() });
                }
                let to_page = if same {
                    first.to_page
                } else {
                    Affine::IDENTITY
                };
                out.push(Mark {
                    path,
                    to_page,
                    filled: false,
                    pen: first.pen,
                    em: same,
                });
            }
        }
    }
    out.into_iter()
        .partition(|m| fits(m.on_page().bounding_box()))
}

impl<'a> Device<'a> for Taken {
    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, mode: &DrawMode) {
        self.paths += 1;
        self.too_much |= self.paths > MOST_PATHS;
        let (fill, pen) = match mode {
            DrawMode::Fill(_) => (true, None),
            DrawMode::Stroke(s) => (false, Some(f64::from(s.line_width))),
            DrawMode::FillAndStroke(_, s) => (true, Some(f64::from(s.line_width))),
            DrawMode::Invisible => return,
        };
        let area = (props.transform * path.clone()).bounding_box();
        let clip = self.clips.last().copied();
        let unseen = clip.is_some_and(|c| c.intersect(area).area() <= 0.0 && area.area() > 0.0);
        if self.too_much || unseen || !area.is_finite() {
            return;
        }
        let em = is_em(path, props.transform);
        let [a, b, ..] = props.transform.as_coeffs();
        let mark = |path: BezPath, filled: bool| Mark {
            path,
            to_page: props.transform,
            filled,
            pen: pen.unwrap_or(0.0) * a.hypot(b),
            em,
        };
        if fill {
            for one in columns(path) {
                if !fits((props.transform * one.clone()).bounding_box()) {
                    continue;
                }
                if is_head(&one) {
                    self.heads += 1;
                    self.lines.push(mark(one, true));
                } else {
                    self.marks.push(mark(one, true));
                }
            }
        } else if pen.is_some() {
            let small = |p: &BezPath| {
                let b = (props.transform * p.clone()).bounding_box();
                b.width().max(b.height()) <= LARGEST
            };
            let (short, long): (Vec<BezPath>, Vec<BezPath>) =
                pieces(path).into_iter().partition(small);
            self.marks.extend(short.into_iter().map(|p| mark(p, false)));
            self.lines.extend(long.into_iter().map(|p| mark(p, false)));
        }
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {
        self.named += run.glyphs().len();
    }

    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {
        self.pictures += 1;
    }

    fn push_clip_path(&mut self, clip: &ClipPath) {
        let own = clip.path.bounding_box();
        let own = self.clips.last().map_or(own, |c| c.intersect(own));
        self.clips.push(own);
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }

    fn pop_transparency_group(&mut self) {}
}

/// The marks of the first page of a file.
pub fn take(file: &str) -> Result<Taken, String> {
    let size = std::fs::metadata(file).map_err(|e| format!("cannot be opened: {e}"))?;
    if size.len() > MOST_BYTES {
        return Err("the file is too large".into());
    }
    let bytes = std::fs::read(file).map_err(|e| format!("cannot be opened: {e}"))?;
    let pdf = Pdf::new(bytes).map_err(|_| "the file is no PDF, or it is broken")?;
    let page = pdf.pages().first().ok_or("the file has no page")?;
    let (width, height) = page.render_dimensions();
    let area = Rect::new(0.0, 0.0, width.into(), height.into());
    let start = page.initial_transform(true).to_kurbo();
    let cache = InterpreterCache::new();
    let settings = InterpreterSettings::default();
    let mut context = Context::new(start, area, &cache, pdf.xref(), settings);
    let mut out = Taken::default();
    interpret_page(page, &mut context, &mut out);
    if out.too_much {
        return Err("the page has too much on it".into());
    }
    let (fills, strokes) = std::mem::take(&mut out.marks)
        .into_iter()
        .partition::<Vec<Mark>, _>(|m| m.filled);
    out.marks = fills;
    out.strokes = Vec::clone(&strokes);
    let (small, large) = joined(strokes);
    out.marks.extend(small);
    out.lines.extend(large);
    Ok(out)
}
