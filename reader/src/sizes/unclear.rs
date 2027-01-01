//! Which signs of a run were not clear on the picture: they go with its texts, and not with their place (#309).
//! Provenance: original code; the rule is docs/decisions/309-letters-slice.md, "Where it is used".

use super::geometry::box_of;
use super::ground::Ground;
use super::run::Run;
use crate::Text;
use crate::scan::Doubtful;

/// The signs of a run that were not clear, wherever it stands by now: they go with its texts and not with their place, so none is lost
/// where a row is cut, joined or moved (two_lines.rs). `all`: the runs of the page. Of one text that is several runs, each has all the
/// signs. Only a 1 to 9 that this run does not say, and that lies outside of it, is left to the other run that says it.
pub fn doubts_of<'a>(r: &Run, all: &[Run], ground: &'a Ground) -> Vec<&'a Doubtful> {
    let [x0, y0, x1, y1] = box_of(&r.corners(0.0));
    let on = |d: &Doubtful| (x0..=x1).contains(&d.at[0]) && (y0..=y1).contains(&d.at[1]);
    let is_others = |text: usize, d: &Doubtful| {
        let mut others = all.iter().filter(|o| o.from.contains(&text));
        ('1'..='9').contains(&d.sign) && !r.says(d.sign) && !on(d) && others.any(|o| o.says(d.sign))
    };
    let mut out = Vec::new();
    for (k, text) in r.from.iter().enumerate() {
        if !r.from[..k].contains(text) {
            let its = ground.texts[*text].unclear.iter();
            out.extend(its.filter(|d| !is_others(*text, d)));
        }
    }
    out
}

/// Was each sign clear that can change a number of this run?
pub fn has_clear_numbers(r: &Run, all: &[Run], ground: &Ground) -> bool {
    let signs = doubts_of(r, all, ground);
    !signs.into_iter().any(Doubtful::is_of_number)
}

/// Did only the second reader see this text (scan/second.rs)? Each number of it has a doubt.
fn is_second(text: &Text) -> bool {
    text.unclear.iter().any(|d| d.second)
}

/// Has it a text that only the second reader saw? It finds its line when the others have theirs: it takes none from a number that was
/// read. Only the rows from a zero edge are tied all at once (read_steps.rs).
pub fn has_second(r: &Run, ground: &Ground) -> bool {
    r.from.iter().any(|t| is_second(&ground.texts[*t]))
}

/// Are all its texts such ones? Then it does not say the unit of the sheet: a letter of a unit has no doubt that a person would see.
pub fn is_of_second(r: &Run, ground: &Ground) -> bool {
    !r.from.is_empty() && r.from.iter().all(|t| is_second(&ground.texts[*t]))
}
