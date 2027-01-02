//! One whole sheet goes through the program, as it is and with each choice of true answers.
//! Provenance: original code.

use super::{Known, WAYS, list};
use pdf2sc_importer::Want;
use pdf2sc_importer::score::{End, from_pdf};
use pdf2sc_reader::sizes::Unit;
use serde_json::{Value, json};
use std::collections::HashSet;

pub fn ended(end: End) -> Value {
    match end {
        Ok(made) => made.json(),
        Err(why) => json!({"rule": why.rule, "about": why.about}),
    }
}

/// One sheet with each choice of slices whose true answer is put in.
pub fn sheet(job: &Value) -> Value {
    let file = |v: &Value| v["pdf"].as_str().and_then(|p| std::fs::read(p).ok());
    let Some(bytes) = file(job) else {
        return json!({"name": job["name"], "fault": "no file"});
    };
    // The same sheet, drawn so that slice 1 or 2 has nothing to find out. Most sheets are like that already.
    let twins = ["1", "2"].map(|slice| (slice, &job["plain"][slice]));
    let twins = twins.map(|(slice, twin)| (slice, file(twin), &twin["truth"]));
    let each = list(job, "with").map(|of| {
        let of: HashSet<&str> = of
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let twin = twins
            .iter()
            .find(|(slice, bytes, _)| of.contains(slice) && bytes.is_some());
        let (bytes, truth) = match twin {
            Some((_, Some(bytes), truth)) => (bytes, *truth),
            _ => (&bytes, &job["truth"]),
        };
        let several = ["4", "5", "9", "10"].iter().any(|s| of.contains(s));
        let ways = if several { WAYS } else { 1 };
        let all: Vec<Value> = (0..ways)
            .map(|way| {
                let mut want = Want::default();
                if of.contains("8") {
                    want.unit = match truth["unit"].as_str() {
                        Some("inch") => Some(Unit::Inch),
                        Some("mm") => Some(Unit::Mm),
                        _ => None,
                    };
                }
                if of.contains("9") {
                    want.answers.thickness = truth["thickness"].as_f64();
                }
                let known = Known {
                    truth,
                    of: of.clone(),
                    way,
                };
                ended(from_pdf(bytes.clone(), want, &known))
            })
            .collect();
        json!(all)
    });
    json!({"name": job["name"], "ends": each.collect::<Vec<_>>()})
}
