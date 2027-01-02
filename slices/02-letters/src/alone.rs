//! What the whole page says about ink that no row and no text leads: a bar or a shape that stands alone and is as high as
//! the capitals of the page is handed on with a mark (a 1 in a field of a table, two digits that touch); a bar that lies
//! in one line with another bar is a dash of a line. And a text beside ink that was not read gets a mark.
//! Provenance: original code.

use crate::doubt::{Doubt, named};
use crate::read::Found;
use pdf2sc_sheet::{Area, Slice, What};

/// A sign alone is as high as the capitals of the page when it has between these parts of their usual height.
const LIKE: [f64; 2] = [0.8, 1.25];
/// A shape alone that is no bar is handed on in a wider band: two digits that touch, or that hang on their line, are
/// higher than one.
const SHAPE: [f64; 2] = [0.7, 2.2];
/// What is left of a sign of which a part is gone is lower. It is handed on from this part of the usual height on, where no
/// line of the drawing touches it and it is no dash.
const PART: f64 = 0.25;
const DASH: f64 = 2.5;
/// A shape that a line of the drawing touches can be two digits that hang together by it. They are about as wide as they are
/// high, and are handed on from a lower height on than another shape.
const COMPACT: f64 = 1.6;
const CROSSED: f64 = 0.55;
/// Two bars are dashes of one line when they lie at most this many of their lengths apart, and this part of a length
/// beside each other.
const DASHES: f64 = 3.0;
const IN_LINE: f64 = 0.3;
/// One or two signs alone are letters of the page when their capitals have between these parts of the usual height.
const UNLIKE: [f64; 2] = [0.6, 2.5];
/// Ink that was not read counts for the text beside it when it is at most this far away and at most this large, in
/// heights of a capital of the text.
pub const NEAR: f64 = 0.5;
const HIGH: f64 = 2.2;

/// A sign that stands alone and that nothing leads, as it would be handed on.
pub struct Alone {
    pub found: Found,
    /// How high it is, the way it was read.
    pub size: f64,
    /// A bare bar: a 1, or a line of the drawing.
    pub bar: bool,
}

/// The usual height of a capital on the page: the middle one of its rows and named texts.
pub fn usual(caps: &[f64]) -> Option<f64> {
    let mut all: Vec<f64> = caps.iter().copied().filter(|c| *c > 0.0).collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}

fn length(a: &Area) -> f64 {
    (a.right - a.left).max(a.bottom - a.top)
}

/// Two bars that lie in one line, one behind the other: dashes.
fn dashes(a: &Area, b: &Area) -> bool {
    let (long, upright) = (
        length(a).max(length(b)),
        a.bottom - a.top > a.right - a.left,
    );
    if upright != (b.bottom - b.top > b.right - b.left) {
        return false;
    }
    let (across, along) = match upright {
        true => (
            ((a.left + a.right) - (b.left + b.right)).abs() / 2.0,
            (b.top - a.bottom).max(a.top - b.bottom),
        ),
        false => (
            ((a.top + a.bottom) - (b.top + b.bottom)).abs() / 2.0,
            (b.left - a.right).max(a.left - b.right),
        ),
    };
    across <= IN_LINE * long && along <= DASHES * long
}

/// (the signs alone that are handed on, where the shapes are that are not)
pub fn kept(alone: Vec<Alone>, usual: Option<f64>) -> (Vec<Found>, Vec<Area>) {
    let bars: Vec<Area> = alone
        .iter()
        .filter(|a| a.bar)
        .map(|a| a.found.claim.value().area)
        .collect();
    let (mut texts, mut shapes) = (Vec::new(), Vec::new());
    for one in alone {
        let area = one.found.claim.value().area;
        let long = length(&area);
        let across = (area.right - area.left).min(area.bottom - area.top);
        let crossed = named(&one.found.claim).any(|d| d == Doubt::Crossed);
        let part = !crossed && long < DASH * across;
        let band = match (one.bar, part) {
            (true, _) => LIKE,
            (_, true) => [PART, SHAPE[1]],
            _ if crossed && long < COMPACT * across => [CROSSED, SHAPE[1]],
            _ => SHAPE,
        };
        let like = usual.is_some_and(|u| (band[0] * u..=band[1] * u).contains(&one.size));
        let others = || bars.iter().filter(|b| **b != area);
        let dash = one.bar && others().any(|b| dashes(&area, b));
        match (like && !dash, one.bar) {
            (true, _) => texts.push(one.found),
            (false, false) => shapes.push(area),
            (false, true) => {}
        }
    }
    (texts, shapes)
}

/// One or two signs that are much higher or much lower than the letters of the page: a leader with its shelf looks like
/// a 7, two specks like a point and a 1. They are handed on, and marked. `before`: how high the letters are that were read before
/// (`Page::usual`). What is left beside them can be scraps, and by those a number is too high.
pub fn unlike(texts: &mut [Found], caps: &[f64], usual: Option<f64>, before: Option<f64>) {
    let Some(usual) = usual else {
        return;
    };
    let most = UNLIKE[1] * before.map_or(usual, |b| b.max(usual));
    for (text, cap) in texts.iter_mut().zip(caps).filter(|(t, _)| !t.named) {
        let signs = text.claim.value().letters.chars();
        let few = signs.filter(|c| !c.is_whitespace()).count() <= 2;
        let fits = (UNLIKE[0] * usual..=most).contains(cap);
        let bare = What::Doubt(Doubt::Bare);
        let marked = text.claim.doubts().iter().any(|d| d.what == bare);
        if few && !fits && *cap > 0.0 && !marked {
            text.claim.doubt(Slice::Letters, Doubt::Bare);
        }
    }
}

/// Where one or two signs stand that a line crossed: what is left of a digit can be read as a sign that lies on its side, and
/// is no text of the row beside it then.
pub fn torn(texts: &[Found]) -> Vec<Area> {
    let few = |t: &&Found| t.claim.value().letters.chars().count() <= 2;
    let crossed = |t: &&Found| named(&t.claim).any(|d| d == Doubt::Crossed);
    let torn = texts.iter().filter(few).filter(crossed);
    torn.map(|t| t.claim.value().area).collect()
}

/// Ink of the size of a sign that was not read and stands at a text that was: the text may go on in it. `near`: how far away
/// it counts, in heights of a capital.
pub fn beside(texts: &mut [Found], caps: &[f64], shapes: &[Area], near: f64) {
    for (text, cap) in texts.iter_mut().zip(caps).filter(|(t, _)| !t.named) {
        let own = text.claim.value().area;
        let at = |s: &&Area| {
            let apart = (s.left - own.right).max(own.left - s.right);
            let off = (s.top - own.bottom).max(own.top - s.bottom);
            // not a sign of the text itself
            let own_sign = s.left >= own.left
                && s.right <= own.right
                && s.top >= own.top
                && s.bottom <= own.bottom;
            let size = (0.3 * cap..=HIGH * cap).contains(&length(s));
            size && !own_sign && apart.max(off) <= near * cap
        };
        if shapes.iter().any(|s| at(&s)) {
            text.claim.doubt(Slice::Letters, Doubt::Beside);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf2sc_sheet::{Claim, Text};

    fn found(letters: &str, sides: [f64; 4]) -> Found {
        let text = Text {
            letters: letters.to_string(),
            area: Area::of(sides),
            alts: Vec::new(),
        };
        Found {
            claim: Claim::only(text),
            turned: 0.0,
            named: false,
            unread: Vec::new(),
            wide: Vec::new(),
            pieces: Vec::new(),
            fractions: Vec::new(),
        }
    }

    fn bar(sides: [f64; 4]) -> Alone {
        Alone {
            found: found("1", sides),
            size: (sides[2] - sides[0]).max(sides[3] - sides[1]),
            bar: true,
        }
    }

    #[test]
    fn a_bar_as_high_as_the_letters_of_the_page_is_handed_on_and_a_dash_is_not() {
        let (one, long) = (bar([10.0, 10.0, 10.5, 20.0]), bar([50.0, 10.0, 50.5, 40.0]));
        let (texts, shapes) = kept(vec![one, long], Some(10.0));
        assert_eq!((texts.len(), shapes.len()), (1, 0), "a long bar is a line");
        let all = vec![
            bar([10.0, 10.0, 10.5, 20.0]),
            bar([80.0, 10.0, 80.5, 20.0]),
            bar([80.0, 25.0, 80.5, 35.0]),
        ];
        let (texts, _) = kept(all, Some(10.0));
        assert_eq!(texts.len(), 1);
        assert_eq!(texts[0].claim.value().area.left, 10.0);
        let (texts, _) = kept(vec![bar([10.0, 10.0, 10.5, 20.0])], None);
        assert!(texts.is_empty(), "a page without a text has no letters");
    }

    #[test]
    fn a_number_among_scraps_is_judged_by_the_letters_that_were_read_before() {
        let marked = |cap: f64, before: Option<f64>| {
            let mut texts = [found("70", [10.0, 10.0, 30.0, 10.0 + cap])];
            unlike(&mut texts, &[cap], Some(4.0), before);
            !texts[0].claim.doubts().is_empty()
        };
        assert!(marked(13.0, None) && !marked(13.0, Some(6.0)));
        assert!(marked(16.0, Some(6.0)) && marked(2.0, Some(6.0)));
        // They make no number too high that fits what is left.
        assert!(!marked(9.0, Some(2.0)));
    }

    #[test]
    fn what_is_left_of_a_sign_is_handed_on_and_a_scrap_of_a_line_is_not() {
        let shape = |sides: [f64; 4], crossed: bool| {
            let mut one = bar(sides);
            one.bar = false;
            one.size = sides[3] - sides[1];
            if crossed {
                one.found.claim.doubt(Slice::Letters, Doubt::Crossed);
            }
            one
        };
        let half = || shape([10.0, 10.0, 14.0, 13.0], false);
        let all = vec![
            half(),
            shape([30.0, 10.0, 34.0, 13.0], true),
            shape([50.0, 10.0, 60.0, 13.0], false),
            shape([70.0, 10.0, 71.0, 11.0], false),
        ];
        let (texts, shapes) = kept(all, Some(10.0));
        assert_eq!((texts.len(), shapes.len()), (1, 3));
        assert_eq!(texts[0].claim.value().area.left, 10.0);
    }

    #[test]
    fn a_text_beside_ink_that_was_not_read_gets_a_mark() {
        let mut texts = vec![
            found("3", [10.0, 10.0, 16.0, 20.0]),
            found("7", [100.0, 10.0, 106.0, 20.0]),
        ];
        beside(
            &mut texts,
            &[10.0, 10.0],
            &[Area::of([18.0, 8.0, 30.0, 22.0])],
            NEAR,
        );
        assert_eq!(texts[0].claim.doubts().len(), 1);
        assert!(texts[1].claim.doubts().is_empty());
        assert_eq!(usual(&[0.0, 8.0, 10.0, 30.0]), Some(10.0));
    }

    #[test]
    fn what_is_left_of_a_crossed_digit_marks_its_number_whichever_way_it_was_read() {
        let mut texts = vec![
            found("M12X1.7", [10.0, 10.0, 60.0, 20.0]),
            found("n", [61.0, 10.0, 66.0, 20.0]),
        ];
        assert!(torn(&texts).is_empty());
        texts[1].turned = 90.0;
        texts[1].claim.doubt(Slice::Letters, Doubt::Crossed);
        let areas = torn(&texts);
        beside(&mut texts, &[10.0, 5.0], &areas, NEAR);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(marks, [1, 1]);
    }

    #[test]
    fn a_sign_alone_that_is_far_larger_than_the_letters_of_the_page_is_marked() {
        let mut texts = vec![
            found("7", [10.0, 10.0, 40.0, 57.0]),
            found("25", [100.0, 10.0, 112.0, 20.0]),
            found("OVERALL", [100.0, 40.0, 300.0, 87.0]),
        ];
        unlike(&mut texts, &[47.0, 10.0, 47.0], Some(10.0), None);
        let marks: Vec<usize> = texts.iter().map(|t| t.claim.doubts().len()).collect();
        assert_eq!(
            marks,
            [1, 0, 0],
            "a large word is a title, a large 7 can be a leader"
        );
    }
}
