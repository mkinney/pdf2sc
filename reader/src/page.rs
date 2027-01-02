//! What the operators of a page draw, taken down as texts, lines, arcs and filled shapes.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0); the rules are those of `shapes`
//! in `web/page/content.js`.

mod device;

use crate::clip;
use crate::comments::Comment;
use crate::numbered::Numbered;
use crate::opaque::Opaque;
use crate::own_letters::OwnLetters;
use crate::pen::Pen;
use crate::shape::Shapes;
use crate::shapes::{self, Arc, Found, Point, Run, distance};
use crate::sight::{Rows, Sight, Text, is_clear};
use crate::thin::Thin;
use hayro_interpret::DrawProps;
use hayro_interpret::kurbo::{Affine, Rect};

/// A page with more than this is no drawing of one part, or it is hostile (as MOST in content.js).
const MOST_TEXTS: usize = 6000;
const MOST_LETTERS: usize = 100_000;
const MOST_LINES: usize = 60_000;
/// Points: a line that ends farther away than this ends nowhere (as LONGEST in lib.rs, on both sides).
const FARTHEST: f64 = 100_000.0;

#[derive(Clone, Default)]
pub struct Page {
    pub width: f64,
    pub height: f64,
    pub texts: Vec<Text>,
    /// One without a pen was drawn as a thin filled box.
    pub lines: Vec<([Point; 2], Option<Pen>)>,
    pub arcs: Vec<(Arc, Pen)>,
    /// Only their color says which lines are thinner than the edges (by_color.rs).
    pub by_color: bool,
    /// They were left out, because no part came of what they say (by_color.rs).
    pub without_colors: bool,
    /// A picture in color on which only the views kept the pen of the edges (views_alone.rs).
    pub alone_in_color: bool,
    /// How many lines of the sizes were told from the edges by their arrows, because one pen draws both (one_pen.rs).
    pub one_pen: usize,
    /// Each stroke of a dashed line stays a line of its own: put together they gave no part (strokes.rs).
    pub strokes_apart: bool,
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
    /// The grey of that picture. The page is copied for a second look (by_color.rs), the picture is not.
    pub light: Option<std::sync::Arc<crate::scan::Light>>,
    /// A picture with too many pieces of lines: so many short ones were left out.
    pub lines_left: usize,
    /// Such a picture had a watermark, or wide faces in one pale grey, which were taken out before it was read (scan/wash.rs).
    pub washed: bool,
    /// The texts of such a picture that lie outside of the frame of its sheet: no size is looked for in them.
    pub outside: Vec<Text>,
    /// The tips of arrow heads of a picture that only its grey shows: too slim, small or blurred for the ink alone.
    pub faint_heads: Vec<Point>,
    /// The boxes of the ink of a picture in color that is no line, arrow or letter for the reader (scan/leftover.rs).
    pub unexplained: Vec<[f64; 4]>,
    /// The boxes of what is as large as letters on a picture, and that nobody read.
    pub unread: Vec<[f64; 4]>,
    /// On a picture: the two ends of each dimension line that has a number and no arrows.
    pub bare: Vec<[Point; 2]>,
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
    /// The strokes that go on end to end, and whether a person sees them for sure.
    row: Option<(Run, Pen, bool)>,
    /// The small filled paths, each of which can be a letter that is drawn (shape.rs).
    pub(crate) shapes: Shapes,
    /// The short strokes, a few of which can be a letter (thin.rs).
    pub(crate) thin: Thin,
    /// So many texts were read from such letters (drawn_sheet.rs).
    pub drawn_letters: Option<usize>,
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
        self.keep_ovals();
        let (texts, unseen) = std::mem::take(&mut self.rows).finish();
        self.texts = texts;
        std::mem::take(&mut self.numbered).finish(&mut self.texts);
        self.unseen += unseen;
    }

    fn stroked(&mut self, run: &Run, pen: &Pen, is_seen: bool) {
        let before = (self.lines.len(), self.arcs.len());
        let mut found = Found::default();
        shapes::split(run, self.fine, &mut found);
        // A flat ring can become its strokes again, so they count for the limit.
        let rings = found.arcs.iter().filter_map(|a| a.flat.as_ref());
        self.hidden += rings.map(|f| f.ring.len()).sum::<usize>();
        self.lines
            .extend(found.lines.into_iter().map(|l| (l, Some(pen.clone()))));
        self.arcs
            .extend(found.arcs.into_iter().map(|a| (a, pen.clone())));
        if is_seen {
            let (lines, arcs) = (before.0..self.lines.len(), before.1..self.arcs.len());
            self.thin.keep(&run.points, pen, lines, arcs);
        } else {
            self.thin.loosen(&run.points);
        }
    }

    pub(crate) fn flush(&mut self) {
        if let Some((run, pen, is_seen)) = self.row.take() {
            self.stroked(&run, &pen, is_seen);
        }
    }

    /// Single straight strokes that go on end to end are one run: a round can be written like that (#89).
    fn stroke(&mut self, run: Run, pen: Pen, is_seen: bool) {
        let one = run.points.len() == 2 && !run.bent[0];
        if one
            && let Some((row, with, is_sure)) = &mut self.row
            && *with == pen
            && row
                .points
                .last()
                .is_some_and(|p| distance(*p, run.points[0]) < 0.01)
        {
            row.points.push(run.points[1]);
            row.bent.push(false);
            *is_sure &= is_seen;
            return;
        }
        self.flush();
        if one {
            self.row = Some((run, pen, is_seen));
        } else {
            self.stroked(&run, &pen, is_seen);
        }
    }

    pub(crate) fn clip(&self) -> Rect {
        self.clips.last().copied().unwrap_or(Rect::ZERO)
    }

    /// Can a person see what is painted like this, wherever it is? What a soft mask leaves of it is not worked out.
    pub(crate) fn sight(&self, props: &DrawProps<'_>) -> Sight {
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
                    self.stroke(piece, pen.clone(), sight == Sight::Seen);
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
        let row = self.row.as_ref().map_or(0, |(run, ..)| run.points.len());
        self.lines.len() + self.arcs.len() + self.fills.len() + self.hidden + row > MOST_LINES
            || self.rows.len() > MOST_TEXTS
            || self.rows.letters() > MOST_LETTERS
    }
}
