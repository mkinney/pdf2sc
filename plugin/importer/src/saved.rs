//! The way with a file that the web page saved (docs/format.md): the part from the sizes that a person confirmed there, as a new
//! design, or without a part the sizes alone. There is no sheet: the file has only its lines.
//! Provenance: original code; the rules are those of the plugin that worked in the open design (plugin/src).

use crate::as_drawn::{GAP, as_drawn, out_of_line};
use crate::ask::Question;
use crate::compare::Host;
use crate::design::{More, design};
use crate::guesses::Guesses;
use crate::kept::Kept;
use crate::one_or_several;
use crate::report::{Report, Said};
use crate::sheet::About;
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, tried};
use crate::without::{CLOSED, Without};
use crate::{Opened, built};
use pdf2sc_plugin::build::in_line::{numbered, set_in_line};
use pdf2sc_plugin::build::views;
use pdf2sc_plugin::file::{self, Refused};
use serde_json::Value;

/// One more than such a file may have: no more of it is read, and it is refused.
pub const MOST_BYTES: u64 = file::MAX_BYTES as u64 + 1;

/// The file, with the views that the person chose, and what the person doubted on the page. Also all views with their numbers, when
/// one was set in line: only the person can say that it is of another part.
pub fn read(bytes: &[u8], options: &Value) -> Result<(Read, Option<String>), String> {
    read_with(bytes, options, Answers::new(options).doubt)
}

/// `doubt`: whether a gap in the edges of a view may be closed.
fn read_with(
    bytes: &[u8],
    options: &Value,
    doubt: Doubt,
) -> Result<(Read, Option<String>), String> {
    let mut file = file::read(bytes).map_err(|why| {
        let (Refused::Broken(why) | Refused::NotForUs(why)) = why;
        why
    })?;
    let text = options.get("views").and_then(Value::as_str);
    file.picked = views::typed(text.unwrap_or_default())?;
    let drawn = numbered(&file);
    let rows = as_drawn(&mut file, doubt);
    let moved = set_in_line(&mut file);
    let several = one_or_several::weighed(&file);
    let is_guess = !moved.is_empty() || several.is_some() || rows.iter().any(|a| a.row[0] == GAP);
    let drawn = drawn.filter(|_| is_guess || !rows.is_empty());
    let doubtful = file
        .dimensions
        .iter()
        .enumerate()
        .filter(|(_, d)| d.doubtful);
    let ask = Question::new(
        "it is marked as doubtful in the file",
        "It was marked so on the web page.",
    );
    let doubts = doubtful.map(|(i, _)| (i, vec![ask.clone()])).collect();
    let read = Read {
        file,
        doubts,
        unused: Vec::new(),
        unit: None,
        about: rows
            .into_iter()
            // The person has looked at the sheet on the page, so here they count as no guess. A closed gap is one.
            .map(|a| match a.row[0] == GAP {
                true => a,
                false => About::fact(a.row),
            })
            .chain((!moved.is_empty()).then(|| About::assumed(out_of_line(&moved))))
            .chain(several.map(About::assumed))
            .collect(),
        guesses: Guesses {
            of_the_sheet: is_guess,
            ..Guesses::default()
        },
    };
    Ok((read, drawn))
}

/// `options`: as the form has them. An error is a sentence for the person.
pub fn open(bytes: &[u8], options: &str, host: &mut dyn Host) -> Result<Opened, String> {
    let options: Value = serde_json::from_str(options).unwrap_or_default();
    let mut report = Report::of_a_file();
    let mut more = More::default();
    let (sizes, _) = read(bytes, &options)?;
    let said = Said::new(&sizes);
    let whole = |more: &More| design(None, None, more).to_string();
    let name = sizes.file.drawing.file_name.clone();
    let (typed, made) = tried(sizes, Answers::new(&options), &[]);
    report.typed = typed;
    let made = made.and_then(|tried| {
        let with = built(&tried, name.as_deref(), &whole, host)?;
        Ok((tried, with))
    });
    match made {
        Ok((tried, with)) => {
            report.part(&tried);
            more = with;
        }
        Err(why) => {
            // The person confirmed these sizes, and can draw with them.
            let (again, drawn) = read_with(bytes, &options, CLOSED)?;
            let kept = more.without(Without::new(again), name.as_deref());
            report.no_part(&why, Some(&said), Kept { drawn, ..kept });
        }
    }
    Ok(Opened {
        design: whole(&more),
        report: report.json(),
    })
}
