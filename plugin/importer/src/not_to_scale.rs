//! The part of a sheet that calls one of its sizes not to scale (#301). That size counts as it is written, and is asked about. All
//! others, and the shape, still have to be right by the lines: the part is looked at once with that size as long as its line.
//! Provenance: original code. Which sizes these are says `plugin/src/build/not_to_scale.rs`.

use crate::ask::Question;
use crate::part::{Built, OFF_ITS_LINE, Why, compared};
use crate::sizes::Read;
use pdf2sc_plugin::build::not_to_scale::{as_drawn, only_it, sizes};

/// So the question about such a size calls it, also that of the reader.
const SO: &str = "not to scale";

/// Whether the reader only asks what these very words beside the size mean.
fn is_answered(q: &Question) -> bool {
    let of = ["Near it stands ", "Other words stand beside it: "];
    let words = of.iter().find_map(|w| q.whole.strip_prefix(w));
    let words = words.and_then(|w| w.split(". It is not known").next());
    words.is_some_and(only_it)
}

/// The part, or why there is none.
pub fn part(mut read: Read) -> Result<Built, Why> {
    let its = sizes(&read.file);
    if its.is_empty() {
        return compared(read, false);
    }
    for i in &its {
        let all = read.doubts.entry(*i).or_default();
        all.retain(|q| !q.whole.contains(OFF_ITS_LINE) && !is_answered(q));
        if !all.iter().any(|q| q.whole.contains(SO)) {
            let whole = "The sheet calls this size not to scale. It was taken as it is written.";
            all.push(Question::new(
                "the sheet calls it not to scale. Is it right?",
                whole,
            ));
        }
    }
    let drawn = as_drawn(&read.file, &its).map(|mut file| {
        (file.despite, file.past_unread) = (None, false);
        compared(
            Read {
                file,
                ..read.clone()
            },
            false,
        )
    });
    compared(read, matches!(drawn, Some(Ok(_))))
}
