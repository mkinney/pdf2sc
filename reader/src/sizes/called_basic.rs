//! What a note such as UNTOLERANCED DIMENSIONS ARE BASIC (untoleranced.rs) does: no general tolerance holds, and each plain size is an
//! exact one (#430). When anything on the sheet speaks against it, it is asked, and does nothing.
//! Provenance: original code; the rule is number 83 of docs/standards/RULES.md, with its source.

use super::Size;
use super::doubt::{Doubt, Word};
use super::gather::{is_whole, short};
use super::general::{ASKED, General, Open, Question};
use super::letters::tidy;
use super::pattern::patterns;
use super::untoleranced::{Note, Says, sentences};

patterns! {
    OF_PLAIN = any_case(r"(?:UN-?|NON-?)TOLERANCED|WITHOUT (?:AN? |ANY )?(?:[A-Z]+ )?TOL");
    /// It has limits of its own: H7, MAX.
    LIMITED = any_case(r"(?<![A-Z\d])(?:[A-Z]{{1,2}}(?:[4-9]|1[0-6])(?![\w.])|(?:MAX|MIN)(?![A-Z]))");
}

/// Does this doubt say that something about all sizes, or about some of them, is not understood? Then nobody knows whether the note
/// or that text counts. Two values, a unit or an empty row are only about the general tolerance, which holds for nothing now.
fn stays(q: &Question) -> bool {
    !matches!(q.why, Open::Two | Open::Unit | Open::Empty)
}

/// `g`: what the sheet says about its general tolerance without the note.
pub fn settled(mut g: General, note: Note) -> General {
    let ask = |text: &str, why| Question {
        text: short(text),
        why,
        says: None,
        from: match is_whole(text) {
            true => note.from.clone(),
            false => Vec::new(),
        },
    };
    let mut open: Vec<Question> = g.questions.iter().filter(|q| stays(q)).cloned().collect();
    let alone = g.alone.iter().map(|text| Question {
        text: text.clone(),
        why: Open::Alone,
        says: None,
        from: Vec::new(),
    });
    open.extend(alone);
    // UNTOLERANCED DIMENSIONS ±0.1 says the opposite of the note.
    let both = tidy(&g.text);
    if sentences(&both).iter().any(|s| OF_PLAIN.is(s)) {
        open.push(ask(&both, Open::Two));
    }
    let why = match note.says {
        Says::Open(why) => Some(why),
        Says::Basic if !open.is_empty() => Some(Open::Two),
        Says::Basic => None,
    };
    if let Some(why) = why {
        open.insert(0, ask(&note.text, why));
        open.truncate(ASKED);
        g.from.extend(open.iter().flat_map(|q| q.from.clone()));
        g.questions = open;
        return g;
    }
    if g.text.is_empty() {
        let all = g.questions.iter().take(ASKED);
        let all: Vec<&str> = all.map(|q| q.text.as_str()).collect();
        g.text = all.join("; ");
    }
    g.from.extend(&note.from);
    General {
        basic: Some(short(&note.text)),
        rules: Vec::new(),
        standard: None,
        in_part: false,
        questions: Vec::new(),
        ..g
    }
}

/// Is it a plain size, without limits of its own and not only for reference?
pub(super) fn is_plain(s: &Size) -> bool {
    let has_limits = |d: &Doubt| {
        matches!(
            d,
            Doubt::Tolerance(_)
                | Doubt::MoreTolerances(_)
                | Doubt::OneLimit(_)
                | Doubt::TwoLimits(..)
                | Doubt::MaybeLimits(_)
                | Doubt::TwoSides(_)
                | Doubt::Fit(_)
                | Doubt::Word(Word::AtMost | Word::AtLeast)
        )
    };
    s.tolerance.is_none()
        && !s.reference
        && !s.doubts.iter().any(has_limits)
        && !s.words.iter().any(|w| LIMITED.is(w))
}

/// Each plain size is a basic one when the sheet says so. An angle is not when a text about angles was not understood.
pub fn call_basic(sizes: &mut super::Sizes) {
    let general = &sizes.general;
    if general.basic.is_none() {
        return;
    }
    let no_angles = !general.angles.is_empty();
    let plain = sizes.sizes.iter_mut().filter(|s| is_plain(s));
    for s in plain.filter(|s| !(no_angles && s.kind == super::Kind::Angle)) {
        s.basic = true;
    }
}
