//! What the sheet itself calls not to scale (#301): one size, or the whole drawing. A size counts as it is written, whatever its line
//! says. All others are still compared with the lines: the drawing is looked at as if such a size said what its line says.
//! Provenance: original code; plane geometry. Which words count, and what is still compared: docs/decisions/301-sanity.md.

use super::given::Turn;
use super::page::{dist, near};
use super::plan::Plan;
use super::sane::{Seen, best, is_uneven, seen_all};
use super::true_scale::{is_no_scale, is_not_drawn_so};
use crate::file::{File, Kind, Unit};
use crate::short;
use std::collections::BTreeSet;

/// Words of a text that is about one view only.
const OF_A_VIEW: [&str; 10] = [
    "DETAIL",
    "VIEW",
    "SECTION",
    "ISOMETRIC",
    "ISO",
    "3D",
    "PICTORIAL",
    "ANSICHT",
    "SCHNITT",
    "EINZELHEIT",
];
/// Points: how far the ends of a chain may be from those of its total.
const SAME: f64 = 0.5;

fn upper(word: &str) -> String {
    word.to_uppercase().replace(['.', '(', ')'], "")
}

/// How many words from the first one on say NTS or NOT TO SCALE.
fn says(words: &[String]) -> usize {
    let words: Vec<&str> = words.iter().take(4).map(String::as_str).collect();
    match words[..] {
        ["NTS", ..] => 1,
        ["NOT", "TO", "SCALE", ..] => 3,
        ["NOT", "DRAWN" | "SHOWN", "TO", "SCALE"] => 4,
        _ => 0,
    }
}

/// The words beside a size without those that call it not to scale. None when it has none of these.
pub fn without_it(text: &str) -> Option<String> {
    let all = text.split(|c: char| c.is_whitespace() || ",;".contains(c));
    let all: Vec<&str> = all.filter(|w| !w.is_empty()).collect();
    let words: Vec<String> = all.iter().map(|w| upper(w)).collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < all.len() {
        let many = says(&words[i..]);
        if many == 0 {
            out.push(all[i]);
        }
        i += many.max(1);
    }
    (out.len() < all.len()).then(|| out.join(" "))
}

/// Whether the text says nothing else.
pub fn only_it(text: &str) -> bool {
    without_it(text).is_some_and(|left| left.is_empty())
}

/// The sizes that the sheet calls not to scale, by their numbers.
pub fn sizes(file: &File) -> BTreeSet<usize> {
    let says = |t: Option<&str>| t.is_some_and(|t| without_it(t).is_some());
    let all = file.dimensions.iter().enumerate();
    let its = all.filter(|(i, d)| {
        let is =
            file.not_to_scale.contains(i) || says(d.text.as_deref()) || says(d.words.as_deref());
        d.kind != Kind::Note && is
    });
    its.map(|(i, _)| i).collect()
}

/// The text that calls the whole drawing not to scale. DO NOT SCALE DRAWING does not: it stands on sheets that are to scale. A text
/// about one view does not either.
pub fn whole(file: &File) -> Option<&String> {
    let field = file.drawing.title_block.scale.as_ref();
    let field = field.filter(|t| is_no_scale(t) && is_not_drawn_so(&format!("SCALE {t}")));
    let of_a_view = |t: &str| {
        let mut words = t.split(|c: char| !c.is_alphanumeric());
        words.any(|w| OF_A_VIEW.contains(&w.to_uppercase().as_str()))
    };
    let is = |t: &&String| is_not_drawn_so(t) && !of_a_view(t);
    field.or_else(|| file.texts.iter().find(is))
}

/// Behind the text that calls the drawing not to scale.
pub const NOT_COMPARED: &str = " on the sheet: nobody compared the part with the lines";

/// Behind a size that is alone beside those that are not to scale.
pub const ALONE: &str =
    " is right: no other size says the scale of the lines, so nobody could compare it";

/// The one size that is left as a witness when the sheet calls others not to scale: only itself says the scale, so nothing can
/// contradict it.
fn alone(file: &File) -> Option<usize> {
    let its = sizes(file);
    if its.is_empty() {
        return None;
    }
    let turn = Turn::new(file.drawing.turn).ok()?;
    let mut others = seen_all(file, &turn);
    others.retain(|s| !its.contains(&s.given.size));
    match others.as_slice() {
        [one] => Some(one.given.size),
        _ => None,
    }
}

/// The text of a sheet that calls itself not to scale and whose sizes do not fit its lines. Then these are no witness, and nobody
/// compares the part with them.
pub fn no_witness(file: &File) -> Option<&String> {
    whole(file).filter(|_| is_uneven(file))
}

/// The plan, and in it what nobody could compare. When the lines are no witness, the report says so. When all sizes fit them, the part
/// has to look like the drawing as any other one.
pub fn by_sizes_alone(file: &File, mut plan: Plan) -> Plan {
    if let Some(text) = no_witness(file) {
        let text = short(text, 16).replace(['{', '}', '<', '>'], " ");
        plan.sheet.no_witness = true;
        plan.assumed.push(format!("\"{text}\"{NOT_COMPARED}"));
    } else if let Some(one) = alone(file) {
        plan.assumed.push(format!("{{{one}}}{ALONE}"));
    }
    plan
}

/// From where to where a length goes, and along which of the paper's ways.
fn ends(s: &Seen) -> Option<(usize, f64, f64)> {
    let &[p, q] = s.given.points.as_slice() else {
        return None;
    };
    let k = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3))?;
    Some((k, p[k].min(q[k]), p[k].max(q[k])))
}

fn set(file: &mut File, i: usize, mm: f64) {
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let d = &mut file.dimensions[i];
    d.value = Some(mm / factor);
    d.text = Some((mm / factor).to_string());
    if let Some(words) = d.words.as_deref().and_then(without_it) {
        *d.words = Some(words).filter(|w| !w.is_empty());
    }
}

/// The same drawing with each of these sizes as long as its line, by the scale of the others. A longer size that goes over one of
/// them, and does not fit its line for that reason, changes by as much. None when no other size says the scale.
pub fn as_drawn(file: &File, sizes: &BTreeSet<usize>) -> Option<File> {
    let turn = Turn::new(file.drawing.turn).ok()?;
    let all = seen_all(file, &turn);
    let is_its = |s: &&Seen| sizes.contains(&s.given.size);
    let (its, others): (Vec<&Seen>, Vec<&Seen>) = all.iter().partition(is_its);
    let by = best(&others)?;
    let mm = |s: &Seen| s.points * by.by();
    let mut out = file.clone();
    out.not_to_scale.clear();
    for s in &its {
        set(&mut out, s.given.size, mm(s));
    }
    for s in others.iter().filter(|s| !s.fits(by)) {
        let Some((k, from, to)) = ends(s) else {
            continue;
        };
        let inside = |o: &&&Seen| {
            let its = ends(o);
            its.is_some_and(|(way, a, b)| way == k && from - SAME < a && b < to + SAME)
        };
        let more = its.iter().filter(inside).map(|o| o.given.value - mm(o));
        let long = s.given.value - more.sum::<f64>();
        if long > 0.0 {
            set(&mut out, s.given.size, long);
        }
    }
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    if let Some(scale) = &mut out.drawing.scale {
        scale.distance = dist(scale.from, scale.to) * by.by() / factor;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_that_call_a_size_not_to_scale_are_taken_out() {
        for (text, left) in [
            ("NTS", ""),
            ("THRU, N.T.S.", "THRU"),
            ("(not to scale) TYP", "TYP"),
            ("NOT DRAWN TO SCALE", ""),
        ] {
            assert_eq!(without_it(text).as_deref(), Some(left), "{text}");
        }
        for text in ["THRU", "DO NOT SCALE", "NOT THRU", "TO SCALE", "VENTS"] {
            assert_eq!(without_it(text), None, "{text}");
        }
    }
}
