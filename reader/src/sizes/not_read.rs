//! Places of a picture with something as large as letters that nobody read, in words by which a person finds them (#163). On a sheet whose
//! letters are drawn: the notes with ink in their row that was not read (#492). A size says that itself.
//! Provenance: original code.

use super::areas::Why;
use super::asides::{Aside, Topic, named, plain};
use super::geometry::{box_of, holds};
use super::unsaid::shown;
use super::{Left, Sizes};
use crate::{Page, Text};

/// Heights of a letter: so near a text is named.
const NEAR: f64 = 4.0;

/// How far two boxes are apart.
fn apart(a: [f64; 4], b: [f64; 4]) -> f64 {
    let by = |k: usize| (a[k] - b[k + 2]).max(b[k] - a[k + 2]).max(0.0);
    by(0).hypot(by(1))
}

/// "beside \"62.5\"", or in which part of the sheet it is.
fn in_words(page: &Page, place: [f64; 4]) -> String {
    let texts = page.texts.iter().map(|t| {
        let ([x, y], [a, b]) = (t.at, t.along);
        // From where it begins to where it ends, and up by a letter.
        let ends = [x + a * t.width, y + b * t.width];
        let tops = [x + b * t.height, y - a * t.height];
        let low = |k: usize| [x, y][k].min(ends[k]).min(tops[k]);
        let high = |k: usize| [x, y][k].max(ends[k]).max(tops[k]);
        let far = apart(place, [low(0), low(1), high(0), high(1)]);
        (far / t.height, t)
    });
    let nearest = texts.min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, t)) = nearest.filter(|(far, _)| *far < NEAR) {
        return format!("beside \"{}\"", shown(&t.text));
    }
    let third = |k: usize, long: f64| {
        let middle = (place[k] + place[k + 2]) / 2.0;
        (3.0 * middle / long.max(1.0)).clamp(0.0, 2.0) as usize
    };
    let across = ["left", "", "right"][third(0, page.width)];
    let down = ["at the top", "", "at the bottom"][third(1, page.height)];
    match (down, across) {
        ("", "") => "in the middle".into(),
        ("", side) => format!("at the {side}"),
        (_, "") => down.into(),
        _ => format!("{down} {across}"),
    }
}

/// Each place once, from the top of the sheet to its bottom, with how many there are.
fn places(page: &Page) -> Vec<String> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for place in &page.unread {
        let words = in_words(page, *place);
        match out.iter_mut().find(|o| o.0 == words) {
            Some(o) => o.1 += 1,
            None => out.push((words, 1)),
        }
    }
    let one = |(words, n): (String, usize)| match n {
        1 => words,
        n => format!("{words} ({n})"),
    };
    out.into_iter().map(one).collect()
}

/// The notes of drawn letters of which a sign can be lost, each once: 25 THICK with its 2 at a line is 5 THICK.
fn open_notes(page: &Page, sizes: &Sizes) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if page.drawn_letters.is_none() {
        return out;
    }
    let is_open = |t: &&Text| t.unclear.iter().any(|d| d.sign == '.');
    let is_note = |l: &&Left| matches!(l.why, Why::Note | Why::Strange);
    for t in page.texts.iter().filter(is_open) {
        let [x0, y0, x1, y1] = t.area();
        let at = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        let mut notes = sizes.left.iter().filter(is_note);
        if let Some(l) = notes.find(|l| holds(box_of(&l.corners), at, 1.0)) {
            let words = format!("beside \"{}\"", shown(&l.text));
            if !out.contains(&words) {
                out.push(words);
            }
        }
    }
    out
}

/// Where a number can be that nobody read.
pub fn not_read(page: &Page, sizes: &Sizes) -> Option<Aside> {
    let mut each = places(page);
    each.extend(open_notes(page, sizes));
    let where_ = named(&each)?;
    Some(Aside {
        topic: Topic::Unread,
        text: format!(
            "Something as large as letters is there that could not be read: {where_}. Look on the drawing whether it is a size."
        ),
        each: plain(each),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Text;

    #[test]
    fn a_place_is_named_after_the_text_beside_it_or_by_its_part_of_the_sheet() {
        let mut page = Page::new(300.0, 200.0, false);
        page.texts.push(Text {
            text: "62.5".into(),
            at: [100.0, 100.0],
            along: [1.0, 0.0],
            width: 20.0,
            height: 9.0,
            unsure: false,
            parts: Vec::new(),
            by_shape: Vec::new(),
            unclear: Vec::new(),
        });
        page.unread = vec![
            [130.0, 92.0, 140.0, 100.0],
            [5.0, 5.0, 12.0, 14.0],
            [20.0, 5.0, 28.0, 14.0],
            [280.0, 190.0, 290.0, 199.0],
            [280.0, 90.0, 290.0, 99.0],
        ];
        let want = [
            "beside \"62.5\"",
            "at the top left (2)",
            "at the bottom right",
            "at the right",
        ];
        assert_eq!(places(&page), want);
    }
}
