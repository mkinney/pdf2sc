//! From the sizes that were read to the part: the plan of the plugin's builder, the parameters, and the look at what they make,
//! before anything is written. What does not look like the drawing is no part.
//! Provenance: original code; the rules of the builder and of the look are those of `plugin/` of this repository.

use crate::again::{Again, Unchecked, again};
use crate::again_marks::marks;
use crate::ask::Question;
use crate::edges::Skin;
use crate::model::{Feature, features};
pub use crate::params::Params;
use crate::params::params;
use crate::shot::shots;
use crate::sizes::Read;
use crate::solid::{P3, Solid};
use crate::stands::{stood, upright};
use pdf2sc_plugin::build::advice::advice;
use pdf2sc_plugin::build::all_through::{Note, note};
use pdf2sc_plugin::build::levels::Fits;
use pdf2sc_plugin::build::look_hidden::{left_off, some_left_out};
use pdf2sc_plugin::build::look_odd::{Odd, agree};
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::page::Line;
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::build::rounded::{on_the_part, rounded};
use pdf2sc_plugin::build::sane::{Odd as Misfit, odd as misfits, why as probably};
use pdf2sc_plugin::build::turned_reading::LIES;
use pdf2sc_plugin::build::{Stop, flat};
use pdf2sc_plugin::file::{File, Kind, Unit};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::Part as Its;
use pdf2sc_plugin::part::body_name;
use pdf2sc_plugin::row::Row;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_plugin::table;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Why there is no part. words.rs says the reason in plain words.
#[derive(Clone, Debug)]
pub struct Why {
    pub rule: String,
    /// Which size or place it is about.
    pub about: String,
    pub more: String,
    /// The one line that does not fit the others, on the page as it is turned.
    #[allow(dead_code)] // only the page lights it up (plugin/save)
    pub odd: Option<Line>,
    /// A view of the sheet is a section, as far as that is known here.
    pub cut: bool,
}

pub type Doubts = BTreeMap<usize, Vec<Question>>;
/// How the reader says that a size does not fit its line (reader/src/sizes/doubt.rs).
pub const OFF_ITS_LINE: &str = "does not fit the length of its line";

/// The reason of the importer itself (reasons.txt), and a question: a yes builds the part all the same.
pub const ODD: &str = "one line that does not fit the others";
/// The reason when the part and the drawing differ.
pub const UNLIKE: &str = "what its sizes make does not look like the drawing";

impl Why {
    pub fn new(rule: impl Into<String>) -> Self {
        Why {
            rule: rule.into(),
            about: String::new(),
            more: String::new(),
            odd: None,
            cut: false,
        }
    }
}

pub struct Built {
    /// What the check of slice 11 says about it. None when it did not take the part.
    pub again: Option<Again>,
    /// Why it did not. None also when no line of the sheet is a witness: a row of its own says that (rows.rs).
    #[allow(dead_code)] // the page does not run the check (plugin/save)
    pub unchecked: Option<Unchecked>,
    pub params: Params,
    pub features: Vec<Feature>,
    /// The part as it was looked at: a turned one lies along X.
    pub solid: Solid,
    /// Its features have it standing along Z, as the drawing shows it (stands.rs).
    pub stood: bool,
    pub body: String,
    /// What the drawing does not say and was taken as it usually is.
    pub assumed: Vec<String>,
    /// Whether the part has hidden lines that the sheet leaves out.
    pub left_out: bool,
    /// Whether a view of the sheet is a section.
    pub cut: bool,
    /// What stands on the drawing and is not in the part.
    pub not: Vec<String>,
    /// One of these is a line inside of a view that can be an edge.
    pub can_be_edge: bool,
    /// The texts of the sheet that the rows of `not` name, whole.
    pub texts: Vec<String>,
    /// The line that does not fit, when the part is built all the same.
    pub odd: Option<String>,
    /// The note ALL HOLES THROUGH, when a hole of the part goes through by it; or the text why it does not count, which `not` names.
    pub noted: Option<String>,
    /// Which other parts with places of different height the views fit too (levels.rs).
    pub levels: Option<Fits>,
}

impl Built {
    /// Its least and its greatest place in the design.
    pub fn ends(&self) -> [P3; 2] {
        if self.stood {
            upright(self.solid.ends)
        } else {
            self.solid.ends
        }
    }
}

/// What stands on the drawing, in the place of `{3}` in a text about size 3.
fn told(text: &str, rows: &[Row]) -> String {
    let size = |i: usize| rows.get(i).map_or(String::new(), |r| r.size.clone());
    named(text, size)
}

fn refused(stop: &Stop, rows: &[Row]) -> Why {
    let about = told(&stop.about, rows);
    Why {
        rule: stop.rule.clone(),
        about: if about.is_empty() {
            about
        } else {
            format!("{about}.")
        },
        more: advice(&stop.rule).into(),
        odd: None,
        cut: false,
    }
}

/// Behind the reason, which size is probably the wrong one (sane.rs).
fn and_probably(mut why: Why, size: &str, rows: &[Row]) -> Why {
    if !size.is_empty() {
        why.about = format!("{} {}.", why.about, told(size, rows));
        why.about = why.about.trim_start().into();
    }
    why
}

/// The doubts of the reader, with the sizes that do not fit their lines, and those that add up only as after rounding.
fn with_misfits(mut doubts: Doubts, misfits: &[Misfit], plan: &Plan, rows: &[Row]) -> Doubts {
    let mut ask = |i: usize, short: String, whole: &str| {
        let all = doubts.entry(i).or_default();
        // The reader has seen it already.
        if !all.iter().any(|q| q.whole.contains(OFF_ITS_LINE)) {
            all.push(Question::new(short, format!("{}.", told(whole, rows))));
        }
    };
    for odd in misfits {
        odd.sizes().for_each(|i| ask(i, odd.ask(), &odd.told()));
    }
    for (i, whole) in &plan.rounded {
        // Also where the reader has seen that it is off its line: that does not say how long it is built.
        let short = "its chain adds up only nearly. Is it right?";
        let ask = Question::new(short, format!("{}.", told(whole, rows)));
        doubts.entry(*i).or_default().push(ask);
    }
    doubts
}

/// Why the builder makes nothing from this file, with the sizes as the drawing has them.
pub fn refusal(file: File, stop: &Stop) -> Why {
    let probably = probably(&file);
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    and_probably(refused(stop, &rows), &probably, &rows)
}

/// All sizes as parameters, for a person who wants to see them before there is a part.
/// Also what stands on the drawing and is none of them.
pub fn review(read: Read) -> Result<(Params, Vec<String>), Why> {
    let mut kept = Kept::new(read.file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let params = params(&kept, &rows, &read.doubts, None)?;
    let without = (0..rows.len()).filter(|i| params.names[*i].is_none());
    let not = without.map(|i| match kept.sizes[i].kind {
        Kind::Note => format!("the note \"{}\"", rows[i].size),
        _ => format!("{} ({})", rows[i].size, rows[i].remark),
    });
    let not = not.collect();
    Ok((params, not))
}

/// The part with its parameters, or why there is none. `seen`: that it looks like the drawing is known already (not_to_scale.rs).
pub fn compared(read: Read, seen: bool) -> Result<Built, Why> {
    let yes = read.file.despite;
    let its_unit = read.file.drawing.unit.unwrap_or(Unit::Mm);
    let unit = (its_unit.factor(), its_unit.sign());
    let (misfits, probably) = (misfits(&read.file), probably(&read.file));
    // Without dimensions that only carry a tolerance: the comments of the parameters have them all.
    let plan = plan_with(&read.file, Which::None);
    let ways = [", through", " from end to end"];
    let is_through = |w: &String| ways.iter().any(|way| w.contains(way));
    let through = |plan: &Plan| plan.will.iter().any(is_through);
    let noted = match (note(&read.file), &plan) {
        (Note::Counts(text), Ok(plan)) if through(plan) => Some(text.to_string()),
        (Note::Open(doubt), Ok(plan)) if plan.not.contains(&doubt.row) => Some(doubt.text),
        _ => None,
    };
    let views = plan
        .as_ref()
        .ok()
        .and_then(|_| Sketches::new(&read.file, false));
    let text = |odd: &Odd| odd.text(views.as_ref().and_then(|v| v.number_at(odd.middle())));
    let plan = match plan {
        Ok(plan) => Its::Can(Box::new(plan)),
        Err(stop) => Its::Cannot(stop),
    };
    let file = read.file.clone();
    let mut kept = Kept::with(read.file, None, vec![plan]);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let plan: &Plan = match &kept.part {
        Its::Can(plan) => plan,
        Its::Cannot(stop) => return Err(and_probably(refused(stop, &rows), &probably, &rows)),
    };
    let texts = plan.steps.iter().map(|s| s.1.to_string());
    let mut needed: BTreeSet<usize> = texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect();
    // No step goes by a size that follows from its chain, and it has a mark (#431).
    needed.extend(plan.sizes.iter().chain(plan.rounded.iter().map(|r| &r.0)));
    let doubts = with_misfits(read.doubts, &misfits, plan, &rows);
    let first = params(&kept, &rows, &doubts, Some(&needed))?;
    let unknown = || {
        let why = Why::new("it has a shape that cannot be checked");
        and_probably(why, &probably, &rows)
    };
    let features = features(&plan.steps, &first.values).ok_or_else(unknown)?;
    let solid = Solid::new(&features).ok_or_else(unknown)?;
    let ends = Skin::new(&solid).ends().ok_or_else(unknown)?;
    let shots = shots(&solid, &plan.sheet).ok_or_else(unknown)?;
    let whole = json!({"bbox": {"min": ends[0], "max": ends[1]}});
    let mut sheet = plan.sheet.clone();
    sheet.no_witness |= seen;
    let looks = flat::thick(&sheet, &whole).map_err(|why| (why, None));
    let odd = looks.and_then(|()| agree(&sheet, &shots, unit, yes));
    let unlike = |(why, odd): (String, Option<Odd>)| match odd {
        None => Why {
            about: format!("{}.", told(&why, &rows)),
            cut: sheet.cut,
            ..Why::new(UNLIKE)
        },
        Some(odd) => Why {
            about: format!("{}.", text(&odd)),
            odd: Some(odd.line),
            cut: sheet.cut,
            ..Why::new(ODD)
        },
    };
    let (odd, looked) = odd.map_err(|why| and_probably(unlike(why), &probably, &rows))?;
    // Nothing was looked at when the sheet is no witness: not_to_scale.rs has looked at it in another way.
    let known = (first.values.as_slice(), rows.as_slice());
    let again = looked.map(|its| again(&file, plan, (&features, &solid, &its), &needed, known));
    let unchecked = again.as_ref().and_then(|a| a.as_ref().err().copied());
    let again = again.and_then(Result::ok);
    let mut asks: Vec<(usize, Question)> = Vec::new();
    if let Some(odd) = &odd {
        let whole = format!("One line does not fit the others. {}.", text(odd));
        let ask = Question::new("one line does not fit it. Is it right?", whole);
        asks.extend(odd.sizes.iter().map(|i| (*i, ask.clone())));
    }
    for (i, mm) in rounded(&plan.sheet, &shots) {
        let its = on_the_part(mm, its_unit);
        let whole = format!(
            "The number can be rounded: {its}, by the other sizes. To change this place, change those."
        );
        asks.push((i, Question::new(format!("rounded? {its}"), whole)));
    }
    let mut doubts = doubts;
    for (i, ask) in asks {
        doubts.entry(i).or_default().push(ask);
    }
    let closed = again.as_ref().map(|its| marks(its, &mut doubts));
    let mut params = params(&kept, &rows, &doubts, Some(&needed))?;
    params.tell(&closed.unwrap_or_default());
    let odd = odd.map(|odd| told(&text(&odd), &rows));
    let all = |list: &[String]| list.iter().map(|t| told(t, &rows)).collect::<Vec<_>>();
    let up = plan.stands.then(|| stood(&features)).flatten();
    let lies = (plan.stands && up.is_none()).then(|| LIES.to_string());
    let assumed: Vec<String> = plan.assumed.iter().cloned().chain(lies).collect();
    Ok(Built {
        again,
        unchecked,
        body: body_name(&kept, &[]),
        assumed: all(&[assumed, left_off(&plan.sheet, &shots)].concat()),
        left_out: some_left_out(&plan.sheet, &shots),
        cut: plan.sheet.cut,
        not: all(&[plan.not.as_slice(), &plan.over].concat()),
        can_be_edge: plan.can_be_edge,
        texts: plan.texts.clone(),
        odd,
        noted,
        levels: plan.levels.clone(),
        params,
        stood: up.is_some(),
        features: up.unwrap_or(features),
        solid,
    })
}
