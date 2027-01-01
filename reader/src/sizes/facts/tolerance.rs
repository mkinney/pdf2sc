//! The general tolerance of a sheet as a fact: what general.rs read, and how sure it is.
//! Provenance: original code (#311).

use super::{Fact, GeneralSaid, Sure};
use crate::sizes::Sizes;

pub fn tolerance(sizes: &Sizes) -> Fact<GeneralSaid> {
    let g = &sizes.general;
    let value = (!g.rules.is_empty() || g.standard.is_some()).then(|| GeneralSaid {
        rules: g.rules.clone(),
        standard: g.standard.clone(),
    });
    let read = (!g.text.is_empty()).then(|| g.text.clone());
    let asks = g.questions.iter().map(|q| q.text.clone());
    let by: Vec<String> = read.into_iter().chain(asks).collect();
    if let Some(note) = &g.basic {
        let why = "a note calls each size without a tolerance basic, so no general one holds";
        return Fact::new(None, Sure::Sure, vec![note.clone()], why);
    }
    match (g.questions.first(), value.is_some()) {
        (Some(q), _) => {
            let why = format!("\"{}\": {}", q.text, q.why);
            Fact::new(value, Sure::Asked, by, why)
        }
        (None, true) if !g.alone.is_empty() => {
            let why = "a tolerance for angles stands alone: taken for all angles, and it can be of one place";
            Fact::new(value, Sure::Marked, by, why)
        }
        (None, true) => Fact::new(value, Sure::Sure, by, "read from the sheet"),
        (None, false) => Fact::unsaid("no text gives a general tolerance"),
    }
}
