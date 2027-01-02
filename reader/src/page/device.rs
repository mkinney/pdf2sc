//! Takes down what the operators of a page draw: paths, letters, pictures, and what cuts or hides them.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0); it was a part of page.rs.

use super::Page;
use crate::numbered::of_file;
use crate::pen::Pen;
use crate::shapes;
use crate::sight::{Letter, Sight};
use crate::thin::dots;
use hayro_interpret::font::{Glyph, GlyphRun};
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::hayro_syntax::object::dict::keys::{OCMD, TYPE};
use hayro_interpret::hayro_syntax::object::{Dict, Name};
use hayro_interpret::kurbo::{BezPath, Cap, Rect, Shape};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};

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
        let runs = shapes::runs(path, props.transform);
        let letters = self.shapes_of(&runs, &props, mode);
        if fill {
            self.loosen(&runs, &letters, sight);
        }
        if let Some(stroke) = stroke.filter(|s| s.line_cap != Cap::Butt) {
            let pen = Pen::of(stroke, props.transform, &props.paint);
            let is_round = stroke.line_cap == Cap::Round;
            self.dots(&dots(path, props.transform), &pen, is_round, sight);
        }
        let is_outlined = fill && stroke.is_some();
        let mut marks = Vec::new();
        for run in runs {
            if !letters.is_empty() {
                marks.push(self.mark(is_outlined));
            }
            self.draw(
                run,
                fill,
                stroke.map(|s| Pen::of(s, props.transform, &props.paint)),
                sight,
            );
        }
        if !letters.is_empty() {
            marks.push(self.mark(is_outlined));
            self.keep(letters, &marks);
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
            if !letter.is_readable() {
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
            let [x0, y0, x1, y1] = its;
            self.thin.loosen(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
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
