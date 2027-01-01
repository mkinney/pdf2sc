//! What the operators of a page draw, taken down as texts, lines, arcs and filled shapes.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0); the rules are those of `shapes`
//! in `web/page/content.js`.

use crate::clip;
use crate::comments::Comment;
use crate::numbered::{Numbered, of_file};
use crate::opaque::Opaque;
use crate::own_letters::OwnLetters;
use crate::pen::Pen;
use crate::shapes::{self, Arc, Found, Point, Run, distance};
use crate::sight::{Letter, Rows, Sight, Text, is_clear};
use hayro_interpret::font::{Glyph, GlyphRun};
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::hayro_syntax::object::dict::keys::{OCMD, TYPE};
use hayro_interpret::hayro_syntax::object::{Dict, Name};
use hayro_interpret::kurbo::{Affine, BezPath, Rect, Shape};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};

/// A page with more than this is no drawing of one part, or it is hostile (as MOST in content.js).
const MOST_TEXTS: usize = 6000;
const MOST_LETTERS: usize = 100_000;
const MOST_LINES: usize = 60_000;
/// Points: a line that ends farther away than this ends nowhere (as LONGEST in lib.rs, on both sides).
const FARTHEST: f64 = 100_000.0;

#[derive(Default)]
pub struct Page {
    pub width: f64,
    pub height: f64,
    pub texts: Vec<Text>,
    /// One without a pen was drawn as a thin filled box.
    pub lines: Vec<([Point; 2], Option<Pen>)>,
    pub arcs: Vec<(Arc, Pen)>,
    /// Only their color says which lines are thinner than the edges (by_color.rs).
    pub by_color: bool,
    /// How many lines of the sizes were told from the edges by their arrows, because one pen draws both (one_pen.rs).
    pub one_pen: usize,
    pub fills: Vec<Vec<Point>>,
    /// The boxes of small filled shapes with too many corners to be kept: a letter that is drawn is one.
    pub blots: Vec<[f64; 4]>,
    /// The corners of each of them, or none when they are too many for a sign.
    pub(crate) blot_shapes: Vec<Vec<Point>>,
    /// The boxes of what nobody looks into: pictures, and filled shapes with too many corners.
    pub opaque: Opaque,
    /// The boxes of the pictures alone.
    pub picture_boxes: Opaque,
    /// How many of them have their edges drawn over them as lines, which were left out.
    pub drawn_over: usize,
    /// How many texts nobody sees, or not all of them, and how many pictures there are.
    pub unseen: usize,
    pub images: usize,
    /// How much of the page the largest picture covers, from 0 to 1.
    pub pictured: f64,
    /// Comments, stamps and form fields that lie on the page. Their own texts are in none of the others.
    pub comments: Vec<Comment>,
    /// How many more there are, that are too many or have no place that can be read.
    pub comments_left: usize,
    /// How many of the lines, arcs and filled shapes may be hidden, or have no place: nobody can say for sure.
    pub unsure: usize,
    /// A font could not be read: texts can be missing.
    pub font_missing: bool,
    /// The PDF is damaged at one place, or a piece of it is lost: something is missing, here and in the picture.
    pub damaged: bool,
    /// The page is a picture that was read, and no page of a PDF. Which signs were not clear stands at its texts.
    pub scanned: bool,
    /// How sure the lines traced from a picture are. `None`: it is a page of a PDF.
    pub quality: Option<crate::scan::Quality>,
    /// The grey of that picture.
    pub light: Option<crate::scan::Light>,
    /// A picture with too many pieces of lines: so many short ones were left out.
    pub lines_left: usize,
    /// Such a picture had a watermark, or wide faces in one pale grey, which were taken out before it was read (scan/wash.rs).
    pub washed: bool,
    /// The texts of such a picture that lie outside of the frame of its sheet: no size is looked for in them.
    pub outside: Vec<Text>,
    /// The tips of arrow heads of a picture that only its grey shows: too slim, small or blurred for the ink alone.
    pub faint_heads: Vec<Point>,
    pub(crate) too_much: bool,
    /// Smooth staircases (`stairs.rs`), and a width for a thin box. The importer does without (#303).
    pub(crate) fine: bool,
    rows: Rows,
    numbered: Numbered,
    pub(crate) taken_out: crate::pen::TakenOut,
    pub(crate) own_letters: OwnLetters,
    clips: Vec<Rect>,
    /// How many lines and shapes nobody sees. They count for the limit too.
    hidden: usize,
    /// Of each transparency group: how much of it can be seen?
    groups: Vec<Sight>,
    /// Of each marked content: does it stand on a layer whose rule hayro may not know?
    layers: Vec<bool>,
    row: Option<(Run, Pen)>,
    /// Where the first letter of the last text that was filled stands, and how it is seen: its outline follows as a second text.
    filled: Option<(Affine, usize, Sight)>,
}

impl Page {
    /// `doubtful`: it is not known which layers of the file are seen.
    pub(crate) fn new(width: f64, height: f64, doubtful: bool) -> Self {
        Self {
            width,
            height,
            // A text beside the page is not seen either.
            clips: vec![Rect::new(0.0, 0.0, width, height)],
            layers: vec![doubtful],
            ..Self::default()
        }
    }

    pub(crate) fn finish(&mut self) {
        self.flush();
        let (texts, unseen) = std::mem::take(&mut self.rows).finish();
        self.texts = texts;
        std::mem::take(&mut self.numbered).finish(&mut self.texts);
        self.unseen += unseen;
    }

    fn stroked(&mut self, run: &Run, pen: &Pen) {
        let mut found = Found::default();
        shapes::split(run, self.fine, &mut found);
        self.lines
            .extend(found.lines.into_iter().map(|l| (l, Some(pen.clone()))));
        self.arcs
            .extend(found.arcs.into_iter().map(|a| (a, pen.clone())));
    }

    fn flush(&mut self) {
        if let Some((run, pen)) = self.row.take() {
            self.stroked(&run, &pen);
        }
    }

    /// Single straight strokes that go on end to end are one run: a round can be written like that (#89).
    fn stroke(&mut self, run: Run, pen: Pen) {
        let one = run.points.len() == 2 && !run.bent[0];
        if one
            && let Some((row, with)) = &mut self.row
            && *with == pen
            && row
                .points
                .last()
                .is_some_and(|p| distance(*p, run.points[0]) < 0.01)
        {
            row.points.push(run.points[1]);
            row.bent.push(false);
            return;
        }
        self.flush();
        if one {
            self.row = Some((run, pen));
        } else {
            self.stroked(&run, &pen);
        }
    }

    fn clip(&self) -> Rect {
        self.clips.last().copied().unwrap_or(Rect::ZERO)
    }

    /// Can a person see what is painted like this, wherever it is? What a soft mask leaves of it is not worked out.
    fn sight(&self, props: &DrawProps<'_>) -> Sight {
        if is_clear(&props.paint) || self.groups.contains(&Sight::Hidden) {
            Sight::Hidden
        } else if props.soft_mask.is_some()
            || self.groups.contains(&Sight::Unsure)
            || self.layers.contains(&true)
        {
            Sight::Unsure
        } else {
            Sight::Seen
        }
    }

    /// One run with a fill or a stroke or both, already on the page.
    fn draw(&mut self, run: Run, fill: bool, pen: Option<Pen>, sight: Sight) {
        let nowhere = |n: &f64| !(-FARTHEST..=FARTHEST).contains(n);
        if run.points.iter().flatten().any(nowhere) {
            self.hidden += 1;
            self.unsure += usize::from(sight != Sight::Hidden);
            return;
        }
        let clip = self.clip();
        let mut drawn = false;
        if sight != Sight::Hidden && !clip.is_zero_area() {
            if fill && clip::touches(&run, clip) {
                self.fill(&run, clip);
                drawn = true;
            }
            if let Some(pen) = pen {
                // A line on the edge is seen with half of its width.
                let half = pen.width / 2.0 + 0.01;
                let mut left = run.lines();
                for piece in clip::seen(&run, clip.inflate(half, half)) {
                    left = left.saturating_sub(piece.lines());
                    self.stroke(piece, pen.clone());
                    drawn = true;
                }
                self.hidden += if drawn { left } else { 0 };
            }
        }
        if drawn {
            self.unsure += usize::from(sight == Sight::Unsure);
        } else {
            let mut found = Found::default();
            shapes::split(&run, self.fine, &mut found);
            self.hidden += found.lines.len() + found.arcs.len() + 1;
        }
    }

    fn fill(&mut self, run: &Run, clip: Rect) {
        let mut thin = Vec::new();
        let before = self.fills.len();
        self.opaque
            .add(shapes::filled(run, &mut thin, &mut self.fills));
        if thin.is_empty() && self.fills.len() == before {
            self.blot(run);
        }
        for ([a, b], width) in thin {
            let pen = self.fine.then(|| Pen::of_box(width));
            let line = Run {
                points: vec![a, b],
                bent: vec![false],
            };
            for piece in clip::seen(&line, clip.inflate(1.0, 1.0)) {
                self.lines
                    .push(([piece.points[0], piece.points[1]], pen.clone()));
            }
        }
    }

    fn is_too_much(&self) -> bool {
        let row = self.row.as_ref().map_or(0, |(run, _)| run.points.len());
        self.lines.len() + self.arcs.len() + self.fills.len() + self.hidden + row > MOST_LINES
            || self.rows.len() > MOST_TEXTS
            || self.rows.letters() > MOST_LETTERS
    }
}

impl<'a> Device<'a> for Page {
    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, mode: &DrawMode) {
        let (fill, stroke) = match mode {
            DrawMode::Fill(_) => (true, None),
            DrawMode::Stroke(s) => (false, Some(s)),
            DrawMode::FillAndStroke(_, s) => (true, Some(s)),
            DrawMode::Invisible => return,
        };
        if self.too_much {
            return;
        }
        let sight = self.sight(&props);
        for run in shapes::runs(path, props.transform) {
            self.draw(
                run,
                fill,
                stroke.map(|s| Pen::of(s, props.transform, &props.paint)),
                sight,
            );
        }
        self.too_much = self.is_too_much();
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, mode: &DrawMode) {
        if self.too_much {
            return;
        }
        let whole = match mode {
            DrawMode::Invisible => Sight::Hidden,
            _ => self.sight(&props),
        };
        // Letters with a fill and an outline come twice, one after the other. The fill can be the one that nobody sees.
        let first = run.glyphs().first().map(|g| {
            let at = props.transform * g.transform();
            (at, run.glyphs().len(), whole)
        });
        let before = self.filled.take();
        if matches!(mode, DrawMode::Stroke(_))
            && let Some((at, letters, fill)) = before
            && first.is_some_and(|f| (f.0, f.1) == (at, letters))
        {
            if fill <= whole {
                return;
            }
            self.rows.forget();
        }
        self.rows.release();
        let is_fill = matches!(mode, DrawMode::Fill(_));
        if is_fill {
            self.filled = first;
        }
        for glyph in run.glyphs() {
            let mut by_shape = false;
            let text = match glyph.as_unicode() {
                Some(BfString::Char(c)) => of_file(c).to_string(),
                Some(BfString::String(s)) => s.chars().map(of_file).collect(),
                None => match &**glyph {
                    Glyph::Outline(g) => {
                        let font = g.identifier().font_key();
                        let own = self.own_letters.letter(g);
                        by_shape = own.is_some_and(|o| o.only_by_shape);
                        let unknown = || self.numbered.add(font, g.glyph_id().to_u32());
                        own.map_or_else(unknown, |o| o.letter).to_string()
                    }
                    Glyph::Type3(_) => "\u{fffd}".into(),
                },
            };
            let advance = match &**glyph {
                Glyph::Outline(g) => g.advance_width(),
                Glyph::Type3(g) => g.advance_width(),
            };
            let [a, b, c, d, x, y] = (props.transform * glyph.transform()).as_coeffs();
            let wide = a.hypot(b);
            let letter = Letter {
                text,
                at: [x, y],
                along: [a / wide, b / wide],
                width: f64::from(advance.unwrap_or(0.0)) * wide,
                height: c.hypot(d) * 1000.0,
                em: wide * 1000.0,
                by_shape,
            };
            // Too small or too large to be read, or at no place at all.
            if !(wide > 0.0 && letter.height > 0.5 && letter.height < 500.0)
                || ![x, y, letter.width].iter().all(|n| n.is_finite())
            {
                self.unseen += 1;
                continue;
            }
            let sight = whole.max(letter.through(self.clip()));
            if is_fill && whole == Sight::Hidden {
                self.rows.hold(letter);
            } else {
                self.rows.add(letter, sight);
            }
        }
        self.too_much = self.is_too_much();
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        self.images += 1;
        let whole = Rect::new(0.0, 0.0, image.width().into(), image.height().into());
        let seen = props.transform.transform_rect_bbox(whole);
        let seen = seen.intersect(self.clip());
        if !self.groups.contains(&Sight::Hidden) {
            let share = seen.area() / (self.width * self.height);
            self.pictured = self.pictured.max(share);
            let its = [seen.x0, seen.y0, seen.x1, seen.y1];
            self.opaque.add([its]);
            self.picture_boxes.add([its]);
        }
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
        opacity: f32,
        mask: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
        self.groups.push(match mask {
            _ if opacity <= 0.0 => Sight::Hidden,
            Some(_) => Sight::Unsure,
            None => Sight::Seen,
        });
    }

    fn pop_transparency_group(&mut self) {
        self.groups.pop();
    }

    fn begin_marked_content(&mut self, tag: &[u8], properties: Option<&Dict<'_>>) {
        // hayro takes a membership dictionary (OCMD) that stands in the resources themselves for one that is on.
        let rule = tag == b"OC"
            && properties
                .and_then(|p| p.get::<Name<'_>>(TYPE))
                .is_some_and(|t| t.as_ref() == OCMD);
        self.layers.push(rule);
    }

    fn end_marked_content(&mut self) {
        // The first one is that of the whole file.
        if self.layers.len() > 1 {
            self.layers.pop();
        }
    }
}
