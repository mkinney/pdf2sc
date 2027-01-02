//! A page whose unit is not a point: `UserUnit` says how many points one unit is.
//! Provenance: original code.

use crate::Page;
use crate::shapes::Point;

impl Page {
    /// Makes all of it larger: `UserUnit` says how many points one unit of the page is.
    pub(crate) fn enlarge(&mut self, by: f64) {
        let on = |p: &mut Point| *p = p.map(|n| n * by);
        self.width *= by;
        self.height *= by;
        for text in &mut self.texts {
            on(&mut text.at);
            text.width *= by;
            text.height *= by;
            for part in &mut text.parts {
                part.from *= by;
                part.to *= by;
                part.height *= by;
            }
        }
        for comment in &mut self.comments {
            comment.corners.iter_mut().for_each(on);
        }
        for (line, pen) in &mut self.lines {
            line.iter_mut().for_each(on);
            if let Some(pen) = pen {
                pen.width *= by;
            }
        }
        for (arc, pen) in &mut self.arcs {
            on(&mut arc.centre);
            arc.radius *= by;
            if let Some(flat) = &mut arc.flat {
                flat.ring.iter_mut().for_each(on);
                flat.long *= by;
                flat.short *= by;
            }
            pen.width *= by;
        }
        let letters = self.shapes.all.iter_mut().flat_map(|s| &mut s.rings);
        letters.flatten().for_each(on);
        self.thin.enlarge(by);
        let shapes = self.fills.iter_mut().chain(&mut self.blot_shapes);
        shapes.flatten().for_each(on);
        let opaque = self.opaque.0.iter_mut().chain(&mut self.picture_boxes.0);
        let boxes = self.blots.iter_mut().chain(opaque);
        boxes.flatten().for_each(|n| *n *= by);
    }
}
