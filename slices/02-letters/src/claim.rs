//! From the signs of a row as they were read to what the slice hands on: the letters, what else each sign can be, the other
//! readings of the whole text, how clear the choice is, and each doubt. Nothing that was doubtful is left out here.
//! Provenance: original code. The form of the claim is that of the crate `sheet` (docs/decisions/301-slices.md).

use crate::doubt::Doubt;
use crate::form::bar;
use crate::judge::Sign;
use crate::line::letters;
use crate::net::NONE;
use crate::signs::small;
use pdf2sc_sheet::{Alt, Area, Claim, Margin, Slice, Text};

/// A gap before a digit that is wider than this part of a capital has room for a point.
const ROOM: f64 = 0.3;
/// A blank between two digits that is narrower than this part of a capital can be the room of one number: `3 4` and 34.
const LOOSE: f64 = 0.9;
/// A 1 and a 3 with less than this part of a capital between them can be the two halves of a B of a stencil.
const CUT: f64 = 0.1;

/// A row as it was read, and what is known about how it was read.
pub struct Said<'a> {
    pub signs: &'a [Sign],
    pub breaks: &'a [bool],
    /// The gap before each sign, in heights of a capital.
    pub gaps: &'a [f64],
    /// Which signs are of a fraction with a level bar: the gaps between them say nothing.
    pub stacked: &'a [bool],
    pub area: Area,
    /// What the row says when it is read from its other end, where that is a reading too.
    pub other: Option<String>,
    pub coarse: bool,
    /// The picture is so coarse that a point can be lost in it.
    pub faint: bool,
    pub framed: bool,
    /// Small marks that stood at the row are handed on apart from it.
    pub parted: bool,
    pub crossed: bool,
    /// It has a fraction that no rule in inches has.
    pub odd: bool,
    /// A small mark at a level bar can belong to one of the two numbers there, or can be lost in the picture.
    pub marked: bool,
}

impl Said<'_> {
    /// The gap before a sign; none before a sign of a fraction.
    fn gap(&self, i: usize) -> Option<f64> {
        let stacked = self.stacked.get(i).copied().unwrap_or(false);
        self.gaps.get(i).copied().filter(|_| !stacked)
    }
}

/// The text with a point in each gap before a digit where one can have been lost; none when there is no such gap.
fn with_points(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let (before, here) = (said.signs[i - 1].letter, said.signs[i].letter);
        let room = said.gap(i).is_some_and(|g| g > ROOM);
        if !(room && here.is_ascii_digit() && !".,".contains(before)) {
            continue;
        }
        found = true;
        match (said.breaks[i], places[i].checked_sub(1)) {
            (true, Some(blank)) => out[blank] = '.',
            _ => out.insert(places[i], '.'),
        }
    }
    found.then(|| out.into_iter().collect())
}

/// The text without the blanks between two digits that can be one number; none when there is no such blank.
fn without_blanks(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let digit = |i: usize| said.signs[i].letter.is_ascii_digit();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let near = said.gap(i).is_some_and(|g| g < LOOSE);
        if said.breaks[i] && near && digit(i - 1) && digit(i) {
            out.remove(places[i] - 1);
            found = true;
        }
    }
    found.then(|| out.into_iter().collect())
}

/// The text with a B for each 1 that stands close at a 3; none when there is no such pair.
fn with_b(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let close = said.gap(i).is_some_and(|g| g < CUT);
        if close && bar(said.signs[i - 1].letter) && said.signs[i].letter == '3' {
            out[places[i]] = 'B';
            out.remove(places[i - 1]);
            found = true;
        }
    }
    found.then(|| out.into_iter().collect())
}

pub fn claim(said: &Said) -> Claim<Text, Doubt> {
    let (text, places) = letters(said.signs, said.breaks);
    let narrow = said.signs.iter().any(|s| !s.sure || s.open);
    let mut alts = Vec::new();
    let mut second: Vec<char> = text.chars().collect();
    for (sign, at) in said.signs.iter().zip(&places) {
        alts.extend(sign.alts.iter().map(|letter| Alt {
            at: *at,
            letter: *letter,
        }));
        let counts = !narrow || !sign.sure || sign.open;
        let next = sign.alts.first().filter(|_| counts);
        if let (Some(next), Some(place)) = (next, second.get_mut(*at)) {
            *place = *next;
        }
    }
    let second: String = second.into_iter().collect();
    let pointed = with_points(said, &text, &places).filter(|_| said.faint);
    let whole = without_blanks(said, &text, &places);
    let cut = with_b(said, &text, &places);
    let area = said.area;
    let as_text = |letters: String| Text {
        letters,
        area,
        alts: Vec::new(),
    };
    let mut others: Vec<Text> = Vec::new();
    others.extend(said.other.clone().map(as_text));
    others.extend(pointed.clone().map(as_text));
    others.extend(whole.clone().map(as_text));
    others.extend(cut.clone().map(as_text));
    others.extend(Some(second).filter(|s| *s != text).map(as_text));
    let lost = said
        .signs
        .iter()
        .any(|s| s.letter == NONE || ((!s.sure || s.open) && s.alts.is_empty()));
    let number = said.signs.iter().any(|s| s.letter.is_ascii_digit());
    let bare = said.signs.iter().all(|s| s.bare || small(s.letter));
    let margin = match narrow || pointed.is_some() || whole.is_some() || cut.is_some() {
        true => Margin::Narrow,
        false => Margin::Clear,
    };
    let value = Text {
        letters: text,
        area,
        alts,
    };
    let mut claim = Claim::among(Slice::Letters, value, others, margin);
    let doubts = [
        (lost, Doubt::Unknown),
        (bare, Doubt::Bare),
        (said.other.is_some(), Doubt::Turned),
        (said.coarse, Doubt::Coarse),
        (pointed.is_some() || number && said.parted, Doubt::Point),
        (said.framed, Doubt::Framed),
        (said.crossed, Doubt::Crossed),
        (said.odd, Doubt::Fraction),
        (said.marked, Doubt::AtBar),
    ];
    for (_, doubt) in doubts.into_iter().filter(|(is, _)| *is) {
        claim.doubt(Slice::Letters, doubt);
    }
    claim
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf2sc_sheet::What;

    fn sign(letter: char, sure: bool, alts: &[char]) -> Sign {
        Sign {
            letter,
            alts: alts.to_vec(),
            sure,
            open: false,
            bare: false,
            nothing: false,
        }
    }

    fn said<'a>(signs: &'a [Sign], breaks: &'a [bool], gaps: &'a [f64]) -> Said<'a> {
        Said {
            signs,
            breaks,
            gaps,
            stacked: &[],
            area: Area::of([0.0, 0.0, 1.0, 1.0]),
            other: None,
            coarse: false,
            faint: false,
            framed: false,
            parted: false,
            crossed: false,
            odd: false,
            marked: false,
        }
    }

    #[test]
    fn a_sure_row_is_clear_and_an_unsure_sign_makes_it_narrow_with_its_candidates() {
        let signs = [sign('1', true, &[]), sign('7', true, &[])];
        let sure = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(
            (sure.value().letters.as_str(), sure.margin()),
            ("17", Margin::Only)
        );
        assert!(sure.doubts().is_empty() && sure.others().is_empty());
        let signs = [sign('1', false, &['7']), sign('7', true, &['1'])];
        let open = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(open.margin(), Margin::Narrow);
        assert_eq!(
            open.others()[0].letters,
            "77",
            "only the unsure sign changes in the second reading"
        );
        assert_eq!(open.value().alts.len(), 2);
    }

    #[test]
    fn a_sign_that_is_not_known_is_a_doubt() {
        let signs = [sign('2', true, &[]), sign(NONE, false, &[])];
        let lost = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(lost.value().letters, "2\u{fffd}");
        assert!(
            lost.doubts()
                .iter()
                .any(|d| d.what == What::Doubt(Doubt::Unknown))
        );
    }

    #[test]
    fn an_open_sign_without_a_candidate_keeps_its_doubt() {
        let mut signs = [sign('A', true, &[]), sign('s', true, &[])];
        signs[1].open = true;
        let open = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert!(!open.doubts().is_empty());
    }

    #[test]
    fn a_gap_before_a_digit_in_a_coarse_picture_can_hide_a_point() {
        let signs: Vec<Sign> = "R25".chars().map(|c| sign(c, true, &[])).collect();
        let mut row = said(&signs, &[false, true, false], &[0.0, 0.6, 0.4]);
        assert!(
            claim(&row).doubts().is_empty(),
            "a fine picture shows its points"
        );
        row.faint = true;
        let faint = claim(&row);
        assert_eq!(faint.value().letters, "R 25");
        assert_eq!(faint.others()[0].letters, "R.2.5");
        assert_eq!(faint.margin(), Margin::Narrow);
        assert!(
            faint
                .doubts()
                .iter()
                .any(|d| d.what == What::Doubt(Doubt::Point))
        );
        let signs: Vec<Sign> = "2.5".chars().map(|c| sign(c, true, &[])).collect();
        let mut row = said(&signs, &[false; 3], &[0.0, 0.1, 0.4]);
        row.faint = true;
        assert!(claim(&row).doubts().is_empty(), "the point is there");
    }

    #[test]
    fn a_number_whose_marks_went_elsewhere_is_marked() {
        let has = |letters: &str| {
            let signs: Vec<Sign> = letters.chars().map(|c| sign(c, true, &[])).collect();
            let mut row = said(&signs, &[false; 4][..signs.len()], &[0.1; 4][..signs.len()]);
            row.parted = true;
            !claim(&row).doubts().is_empty()
        };
        assert!(has("1500") && !has("THRU"));
    }

    #[test]
    fn a_blank_between_two_digits_can_be_none() {
        let signs: Vec<Sign> = "34".chars().map(|c| sign(c, true, &[])).collect();
        let loose = claim(&said(&signs, &[false, true], &[0.0, 0.5]));
        assert_eq!(loose.value().letters, "3 4");
        assert_eq!(loose.margin(), Margin::Narrow);
        assert_eq!(loose.others()[0].letters, "34");
        let two = claim(&said(&signs, &[false, true], &[0.0, 1.2]));
        assert!(two.others().is_empty() && two.margin() != Margin::Narrow);
    }

    #[test]
    fn a_one_close_at_a_three_can_be_a_b_of_a_stencil() {
        let signs: Vec<Sign> = "213".chars().map(|c| sign(c, true, &[])).collect();
        let close = claim(&said(&signs, &[false; 3], &[0.0, 0.2, 0.05]));
        assert_eq!(close.margin(), Margin::Narrow);
        assert_eq!(close.others()[0].letters, "2B");
        let number = claim(&said(&signs, &[false; 3], &[0.0, 0.2, 0.2]));
        assert!(number.others().is_empty());
    }

    #[test]
    fn a_ring_a_line_and_the_other_end_are_doubts() {
        let signs = [sign('M', true, &[])];
        let mut row = said(&signs, &[false], &[0.0]);
        (row.framed, row.crossed, row.other) = (true, true, Some("W".to_string()));
        let all = claim(&row);
        let has = |d: Doubt| all.doubts().iter().any(|x| x.what == What::Doubt(d));
        assert!(has(Doubt::Framed) && has(Doubt::Crossed) && has(Doubt::Turned));
        assert_eq!(all.others()[0].letters, "W");
    }
}
