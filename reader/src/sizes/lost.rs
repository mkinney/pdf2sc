//! The check over the whole page: what was read and is in no size stands in the list of what was left out.
//! Provenance: port of `missed` in `web/page/read.js`, of this repository; `only_words` and `outside` are original code.

use super::Left;
use super::apart::is_size;
use super::areas::Why;
use super::doubt::Doubt;
use super::geometry::round;
use super::ground::Ground;
use super::join::Item;
use super::of_sheet;
use super::run::Run;
use crate::shapes::Point;
use crate::{Page, Text};
use std::collections::HashSet;

impl Left {
    /// Whether it is read as something else than a length of the part: it stands between the lines of the title block, all of it is
    /// the scale, it went into the size beside it, it is the number of the sheet or a date at its edge, or it is a few letters or
    /// digits at the edge, in a circle or at a surface. One with a decimal point can be a length, but at the sign of a surface it
    /// says how smooth that is. No word of a note makes it one of these.
    pub fn is_of_the_sheet(&self) -> bool {
        let whole = !self.text.contains(['.', ',']) || self.why == Why::Finish;
        match self.why {
            Why::Title => self.lined,
            Why::Second => true,
            Why::Scale => of_sheet::is_only_scale(&self.text),
            Why::Zone if of_sheet::is_sheet_or_date(&self.text) => true,
            why => why.is_mark() && whole && self.text.chars().count() <= 4,
        }
    }

    pub fn middle(&self) -> Point {
        [0, 1].map(|k| self.corners.iter().map(|p| p[k]).sum::<f64>() / 4.0)
    }
}

/// A box at the first letter.
fn corners(t: &Text) -> [Point; 4] {
    let ([x, y], h) = (t.at, t.height);
    [[x, y], [x + h, y], [x + h, y - h], [x, y - h]].map(round)
}

/// A text that is in no size and in no list is a text that got lost, so it goes into the list.
pub fn missed(runs: &[Run], others: &[Option<Why>], items: &[Item], ground: &Ground) -> Vec<Left> {
    let listed = runs.iter().zip(others).filter(|(_, why)| why.is_some());
    let seen = listed.map(|(r, _)| r).chain(items.iter().map(|i| &i.run));
    let seen: HashSet<usize> = seen.flat_map(|r| r.from.iter().copied()).collect();
    let lost = ground.texts.iter().enumerate();
    lost.filter(|(i, _)| !seen.contains(i))
        .map(|(_, t)| Left {
            text: t.text.clone(),
            why: Why::Note,
            corners: corners(t),
            used: false,
            lined: false,
        })
        .collect()
}

/// What stands outside of the frame of a crowded picture (scan/crowd.rs) is in the list as well.
pub fn outside(page: &Page) -> impl Iterator<Item = Left> {
    page.outside.iter().map(|t| Left {
        text: t.text.clone(),
        why: Why::Outside,
        corners: corners(t),
        used: false,
        lined: false,
    })
}

/// A whole size that is only a word of another one, 6.25 3.75: nobody would look for it there, so it is in the list too (#301).
pub fn only_words(items: &[Item]) -> Vec<Left> {
    let words = |item: &Item| -> Vec<String> {
        let doubts = item.main.doubts.iter();
        let among = doubts.filter_map(|d| match d {
            Doubt::Among(words) => Some(words.split(" ... ")),
            _ => None,
        });
        among
            .flatten()
            .filter(|w| is_size(w))
            .map(String::from)
            .collect()
    };
    let each = items.iter().flat_map(|item| {
        words(item).into_iter().map(|text| Left {
            text,
            why: Why::Note,
            corners: item.run.corners(0.0).map(round),
            used: false,
            lined: false,
        })
    });
    each.collect()
}
