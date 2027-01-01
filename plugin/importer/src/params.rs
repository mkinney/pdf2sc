//! The sizes of the drawing as parameters of the design, each with what is asked about it, or why that is not asked any more.
//! Provenance: original code.

use crate::ask::Question;
use crate::part::{Doubts, Why};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::row::Row;
use pdf2sc_plugin::{ASKED, CHECK, short};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// One question about a size that is marked "check this".
#[derive(Clone, Debug)]
pub struct Check {
    /// `Ø9 mm`
    pub size: String,
    /// Its name in Parameters.
    pub name: String,
    /// The question in short.
    pub ask: String,
    pub whole: String,
}

impl Check {
    /// Its row in the report.
    pub fn row(&self) -> String {
        format!("Check {}: {}", self.size, self.ask)
    }
}

/// The sizes as parameters of the design.
pub struct Params {
    pub all: Vec<Value>,
    /// By the number of the size in the file.
    pub names: Vec<Option<String>>,
    /// In mm or degrees.
    pub values: Vec<f64>,
    /// What is asked about those that are marked "check this".
    pub checks: Vec<Check>,
    /// All that is asked about each size that is marked so, by its number in the file. The drill of a thread is among them.
    pub asked: BTreeMap<usize, Vec<String>>,
}

impl Params {
    /// Why something is not asked any more: it stands behind the comment of its size.
    pub fn tell(&mut self, closed: &[(usize, String)]) {
        for (i, why) in closed {
            let Some(name) = self.names.get(*i).cloned().flatten() else {
                continue;
            };
            for its in self.all.iter_mut().filter(|p| p["name"] == name) {
                let comment = its["comment"].as_str().unwrap_or_default();
                its["comment"] = json!(format!("{comment} {why}").trim());
            }
        }
    }
}

/// `wanted`: the numbers of the sizes that become parameters; `None` for all that can.
pub fn params(
    kept: &Kept,
    rows: &[Row],
    doubts: &Doubts,
    wanted: Option<&BTreeSet<usize>>,
) -> Result<Params, Why> {
    let mut out = Params {
        all: Vec::new(),
        names: vec![None; rows.len()],
        // A size that is no parameter has no value: a formula that needs one is found out.
        values: vec![f64::NAN; rows.len()],
        checks: Vec::new(),
        asked: BTreeMap::new(),
    };
    for (i, row) in rows.iter().enumerate() {
        if wanted.is_some_and(|w| !w.contains(&i)) {
            continue;
        }
        let call = row.call.as_ref().filter(|_| row.is_new());
        let Some((call, value)) = call.and_then(|c| Some((c, c.value?))) else {
            if wanted.is_none() {
                continue;
            }
            return Err(Why {
                about: format!("{}: {}", row.size, row.remark),
                ..Why::new("a size that it needs cannot be used")
            });
        };
        let mut why: Vec<Question> = doubts.get(&i).cloned().unwrap_or_default();
        if let Some(tap) = kept.sizes[i].tap.as_ref().filter(|t| t.assumed) {
            let drill = call.args["expression"].as_str().unwrap_or_default();
            why.insert(
                0,
                Question::new(
                    format!("is it the right drill for {}?", tap.name),
                    format!(
                        "The drawing does not say the drill: {drill} is the usual one for {}.",
                        tap.name
                    ),
                ),
            );
        }
        let mark = call.args["comment"].as_str().unwrap_or_default();
        let comment = if why.is_empty() {
            mark.to_string()
        } else {
            let all: Vec<String> = why.iter().map(|q| q.whole.clone()).collect();
            let whole = all.join(" ");
            out.asked.insert(i, all);
            let name = call.args["name"].as_str().unwrap_or_default();
            // That the name of a section stands near it is asked only when nothing else is.
            let own = || why.iter().filter(|q| !q.of_all && !q.pictured);
            let only_mild = own().all(|q| q.mild);
            for q in own().filter(|q| only_mild || !q.mild) {
                out.checks.push(Check {
                    size: row.size.clone(),
                    name: name.into(),
                    ask: q.short.clone(),
                    whole: whole.clone(),
                });
            }
            format!("{CHECK}{} {mark}", short(&whole, ASKED))
        };
        out.all.push(json!({
            "name": call.args["name"], "expr": call.args["expression"], "unit": call.args["unit"], "comment": comment,
        }));
        out.names[i] = call.args["name"].as_str().map(String::from);
        out.values[i] = value;
    }
    Ok(out)
}
