//! What stands in the file and the steps do not go by: it is named, and a depth that no hole has is a question (#78).
//! Provenance: original code.

use super::all_through::{doubt, says_all_through};
use super::flat::says_thickness;
use super::num::{plain, sizes_in};
use super::one_width::{NOT_LOOKED_FOR, Widths};
use super::scale::on_part;
use super::slots::is_full_round;
use super::steps::Step;
use super::views::Chosen;
use super::{Given, Res, stop};
use crate::file::{About, File, Kind};
use crate::short;
use std::collections::BTreeSet;

/// The sizes that the steps go by.
pub fn used_in(steps: &[Step]) -> BTreeSet<usize> {
    let texts = steps.iter().map(|s| s.1.to_string());
    texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect()
}

/// Every depth has to be that of a hole, or say it once more.
pub fn each_depth_used(sizes: &[Given], steps: &[Step]) -> Res<()> {
    let used = used_in(steps);
    let deep = || sizes.iter().filter_map(|s| Some((s, s.depth.as_ref()?)));
    let known = |s: &Given, value: f64| {
        let same = |o: &Given| (o.kind, o.value) == (s.kind, s.value);
        deep().any(|(o, d)| used.contains(&d.size) && d.value == value && same(o))
    };
    match deep().find(|(s, d)| !known(s, d.value)) {
        None => Ok(()),
        Some((s, d)) => {
            let about = format!("{{{}}} at {}", d.size, s.name());
            Err(stop("a depth that no hole of the part has", &about))
        }
    }
}

/// What stands in the file and is not built.
pub struct Left {
    /// One line for each. A long text is cut there.
    pub rows: Vec<String>,
    /// The texts of the sheet that the rows name, whole: `1/8" X 45° CHAMFER`.
    pub texts: Vec<String>,
}

/// `aside`: the sizes for reference, and what is said about them (aside.rs). `taken`: what was taken for the holes.
pub fn left_out(
    file: &File,
    chosen: &Chosen,
    sizes: &[Given],
    aside: (&[&Given], Vec<String>),
    steps: &[Step],
    taken: &[String],
) -> Left {
    // What the views say names lengths of the page: here they become lengths of the part.
    let told = chosen.told.iter().map(|t| on_part(t, &file.drawing));
    let (mut out, mut texts) = (told.collect::<Vec<String>>(), Vec::new());
    if chosen.widths == Widths::TooMany {
        out.push(NOT_LOOKED_FOR.into());
    }
    // The text why ALL HOLES THROUGH does not count is named here, and nowhere else.
    let doubt = doubt(file, taken);
    let named = doubt.as_ref().and_then(|d| d.at);
    if let Some(doubt) = doubt {
        out.push(doubt.row);
        texts.push(doubt.text);
    }
    let has_slot = steps
        .iter()
        .any(|s| s.1["name"].as_str().is_some_and(|n| n.contains(", slot ")));
    for (i, d) in file.dimensions.iter().enumerate() {
        if sizes.iter().any(|s| s.size == i) || chosen.skip.contains(&i) || named == Some(i) {
            continue;
        }
        let text = plain(&short(d.text.as_deref().unwrap_or(""), 60));
        // The holes go by it, or the ends of a slot are as it says.
        let is_used = says_all_through(&text) && sizes.iter().any(|s| s.noted)
            || is_full_round(&text) && has_slot;
        if d.kind == Kind::Note && d.about != Some(About::Depth) && !is_used {
            out.push(format!("the note \"{text}\""));
            texts.extend(d.text.clone());
        }
    }
    // Only at a hole THRU says something that the builder goes by. The thickness of a flat plate has it from the person.
    let is_plate = |s: &Given| file.plate.is_some() && says_thickness(&file.dimensions[s.size]);
    for s in sizes
        .iter()
        .filter(|s| s.through && s.kind != Kind::Diameter && !is_plate(s))
    {
        out.push(format!("\"THRU\" beside {}", s.name()));
        texts.push("THRU".into());
    }
    for s in sizes.iter().filter(|s| named != Some(s.size)) {
        if let Some(words) = s.other.as_ref().filter(|w| !(has_slot && is_full_round(w))) {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
            texts.push(words.clone());
        }
    }
    let (for_reference, said) = aside;
    out.extend(said);
    for s in for_reference {
        texts.extend(s.centered.iter().chain(&s.other).cloned());
        texts.extend(s.through.then(|| "THRU".into()));
    }
    let used = used_in(steps);
    let all = sizes.iter().flat_map(Given::own_sizes);
    let idle: Vec<String> = all
        .flatten()
        .filter(|i| !used.contains(i))
        .map(|i| format!("{{{i}}}"))
        .collect();
    if !idle.is_empty() {
        out.push(format!(
            "a change of {}: that follows from the other sizes, and the part does not go by it",
            idle.join(", ")
        ));
    }
    Left { rows: out, texts }
}
