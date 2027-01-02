//! What a line of the drawing can hide that was taken out of a picture: that it ran through a row, and the ink of a sign
//! that lay under it. The side of a 6 on which a line runs goes with the line; seen once more with the ink of the line
//! beside it, the sign is a 6 again. Which of both it is, the two witnesses say, and the row keeps its mark.
//! Provenance: original code (#530).

use crate::blobs::{Blob, Blobs, Run};
use crate::frame::{Frame, Span};
use crate::ink::Picture;
use crate::lines::{ACROSS, DOWN};
use crate::paint::Map;

/// A line lies at most this part of a capital beside the sign of which it hides a stroke.
const BESIDE: f64 = 0.25;

impl Blobs {
    /// Was a line taken out of the picture inside this box of a row?
    pub fn lines_in(&self, picture: &Picture, frame: &Frame, area: &Span) -> bool {
        let Some(back) = Map(picture.to_page)
            .back()
            .filter(|_| !self.plane.v.is_empty())
        else {
            return false;
        };
        let corners = [
            [area.u0, area.v0],
            [area.u1, area.v0],
            [area.u0, area.v1],
            [area.u1, area.v1],
        ];
        // Back from the frame to the page: a frame only turns.
        let [dx, dy] = frame.dir;
        let on = corners.map(|[u, v]| back.of([u * dx - v * dy, u * dy + v * dx]));
        let reach = |k: usize, most: usize| {
            let all = || on.iter().map(|p| p[k]);
            let (from, to) = (
                all().fold(f64::MAX, f64::min),
                all().fold(f64::MIN, f64::max),
            );
            from.floor().max(0.0) as usize..(to.ceil().max(0.0) as usize + 1).min(most)
        };
        let inside = |x: usize, y: usize| {
            let [u, v] = frame.of(picture.at(x as f64, y as f64));
            (area.u0..area.u1).contains(&u) && (area.v0..area.v1).contains(&v)
        };
        reach(1, picture.h).any(|y| {
            let mut xs = reach(0, picture.w);
            xs.any(|x| self.plane.gone(x as isize, y as isize) && inside(x, y))
        })
    }

    /// The ink of lines that was taken out at these blobs: as far as they reach along it, and where `row` says which part of
    /// the page its row is, from head to foot of the row. None: there is none. `cap`: pixels.
    pub fn hidden(
        &self,
        blobs: &[usize],
        cap: f64,
        row: Option<&dyn Fn(f64, f64) -> bool>,
    ) -> Option<Blob> {
        let sides = blobs.iter().filter_map(|b| self.list.get(*b));
        let sides = sides.map(Blob::sides).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        if self.plane.v.is_empty() {
            return None;
        }
        let [x0, y0, x1, y1] = sides.map(|v| v as usize);
        let room = (BESIDE * cap).ceil() as usize;
        // Along the line it can reach farther than what is left of it.
        let far = if row.is_some() {
            cap.ceil() as usize
        } else {
            room
        };
        let (right, foot) = (
            (x1 + far).min(self.plane.w - 1),
            (y1 + far).min(self.plane.h - 1),
        );
        let is_hidden = |x: usize, y: usize| {
            let flag = self.plane.v[y * self.plane.w + x];
            let near =
                |n: usize, a: usize, b: usize| (a.saturating_sub(room)..=b + room).contains(&n);
            let in_row = || row.is_some_and(|row| row(x as f64, y as f64));
            let along = flag & DOWN != 0 && near(x, x0, x1) && ((y0..=y1).contains(&y) || in_row())
                || flag & ACROSS != 0 && near(y, y0, y1) && ((x0..=x1).contains(&x) || in_row());
            along && self.plane.gone(x as isize, y as isize)
        };
        let mut runs: Vec<Run> = Vec::new();
        for y in y0.saturating_sub(far)..=foot {
            for x in (x0.saturating_sub(far)..=right).filter(|x| is_hidden(*x, y)) {
                let (x, y) = (x as u32, y as u32);
                match runs.last_mut() {
                    Some(r) if r.y == y && r.x1 + 1 == x => r.x1 = x,
                    _ => runs.push(Run { y, x0: x, x1: x }),
                }
            }
        }
        (!runs.is_empty()).then_some(Blob { runs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::LEVEL;
    use crate::short::Bars;

    /// A C of 40 pixels with a line along its back, 200 high, in a picture of 100 by 220 pixels.
    fn sheet() -> (Picture, Blobs) {
        let (w, h) = (100, 220);
        let ink = |x: usize, y: usize| {
            let line = (40..43).contains(&x) && (10..210).contains(&y);
            let bars = (40..70).contains(&x) && ((90..94).contains(&y) || (126..130).contains(&y));
            line || bars
        };
        let picture = Picture {
            w,
            h,
            grey: (0..w * h)
                .map(|i| if ink(i % w, i / w) { 0 } else { 255 })
                .collect(),
            to_page: [1.0, 0.0, 0.0, 1.0, 0.5, 0.5],
        };
        let blobs = Blobs::of(&picture, 72.0, Some(40.0), Bars::Out);
        (picture, blobs)
    }

    #[test]
    fn the_back_of_a_letter_comes_back_from_the_line_that_hid_it() {
        let (_, blobs) = sheet();
        assert_eq!(blobs.list.len(), 2, "the two bars");
        let hidden = blobs.hidden(&[0, 1], 40.0, None).unwrap();
        let [x0, y0, x1, y1] = hidden.sides();
        assert!(x0 == 40 && (42..46).contains(&x1), "{x0} to {x1}");
        assert_eq!([y0, y1], [90, 129], "as far as the letter reaches");
        let row = |_: f64, y: f64| (80.0..130.0).contains(&y);
        let hidden = blobs.hidden(&[0, 1], 40.0, Some(&row)).unwrap();
        assert_eq!(hidden.sides()[1], 80, "or as its row does");
    }

    #[test]
    fn a_row_knows_that_a_line_ran_through_it() {
        let (picture, blobs) = sheet();
        let at = |u0: f64, u1: f64| {
            let area = Span {
                u0,
                u1,
                v0: 90.0,
                v1: 130.0,
            };
            blobs.lines_in(&picture, &LEVEL, &area)
        };
        assert!(at(20.0, 60.0));
        assert!(!at(60.0, 90.0));
    }
}
