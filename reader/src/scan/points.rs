//! Where a decimal point can be lost between two digits: it is the smallest sign of all, and a pale one is no ink any more.
//! Provenance: original code.

use super::sheet::Doubtful;
use super::text::{Row, Sign};

/// Two digits that stand so far apart can have lost a point between them; and so far, when something dark is at their feet.
const ROOM: f64 = 0.34;
const SPOT: f64 = 0.2;
impl Row<'_> {
    /// How dark the paper is at the darkest place in this part of the row, whatever is said to be ink.
    fn darkest(&self, u: [usize; 2], v: [f64; 2]) -> f64 {
        let (pic, paper) = (self.sheet.pic, f64::from(self.sheet.paper));
        let all = (u[0]..=u[1]).flat_map(|u| {
            let [low, high] = v.map(|v| v.max(0.0).round() as usize);
            (low..=high).map(move |v| self.place(u as f64, v as f64))
        });
        all.map(|[x, y]| paper - pic.at(x as isize, y as isize))
            .fold(0.0, f64::max)
    }

    /// Is there room for a decimal point between these two digits, with something dark at their feet, or more room than digits
    /// have between them?
    pub fn has_room(&self, a: &Sign, b: &Sign) -> bool {
        let gap = b.span.u0 as f64 - a.span.u1 as f64 - 1.0;
        if gap > ROOM * self.cap && ![a, b].iter().any(|s| s.c == '1') {
            return true;
        }
        let side = (0.06 * self.cap).ceil() as usize;
        let between = [a.span.u1 + 1 + side, b.span.u0.saturating_sub(1 + side)];
        if gap < SPOT * self.cap || between[0] > between[1] {
            return false;
        }
        let [head, foot] = self.line;
        let at_foot = self.darkest(between, [foot - 0.2 * self.cap, foot]);
        let above = self.darkest(between, [head + 0.1 * self.cap, foot - 0.4 * self.cap]);
        let digit = self.darkest([a.span.u0, a.span.u1], [head, foot]);
        at_foot > above + 0.08 * digit
    }

    pub fn lost_point(&self, a: &Sign, b: &Sign) -> Doubtful {
        let u = (a.span.u1 + b.span.u0) as f64 / 2.0;
        Doubtful {
            at: self.place(u, (self.line[0] + self.line[1]) / 2.0),
            sign: '.',
            other: None,
            lost: true,
            second: false,
        }
    }
}
