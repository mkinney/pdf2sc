//! What the plugin keeps between two clicks: the sizes of the opened file, with names and ticks. SolidCraft
//! gives a plugin 64 KiB for that, so only what the table needs is kept, with short keys.
//! Provenance: original code; the limits are SolidCraft's (docs/plugins.md, user-storage, v0.68.0).

use crate::assume::{is_half, is_measured};
use crate::build::chamfer_note;
use crate::build::deep::{Said, depth_of};
use crate::build::plan::{Which, plan_with};
use crate::build::thread_table::between;
use crate::build::threads::Tap;
use crate::comment::HASH;
use crate::file::{About, Dimension, Drawing, File, Kind, Tolerance, Unit, Who};
use crate::general::{For, Role};
use crate::holds::{NOT_CLEAR, Whole, role, whole};
use crate::measure::{misfit, tidy};
use crate::part::Part;
use crate::{number, short, unit};
use serde::{Deserialize, Serialize};

pub const KEY: &str = "sizes";
/// Of SolidCraft's 65,536 bytes; the rest is for the key and its quotes.
const MAX_BYTES: usize = 64_000;
/// A record of another form is of another version of the plugin, and is not read. 6: the part stands up (#153).
const FORM: u32 = 6;

fn no(b: &bool) -> bool {
    !*b
}

/// The thread of a hole whose size is its drill.
#[derive(Serialize, Deserialize, Clone)]
pub struct Tapped {
    #[serde(rename = "n")]
    pub name: String,
    /// The note on the drawing.
    #[serde(rename = "t")]
    pub note: String,
    /// The drawing does not say the drill.
    #[serde(rename = "a", default, skip_serializing_if = "no")]
    pub assumed: bool,
    /// Its core and its outside in mm.
    #[serde(rename = "r")]
    pub range: [f64; 2],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Size {
    #[serde(rename = "i")]
    pub id: String,
    /// What proves that a parameter was made from this very mark.
    #[serde(rename = "j", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "k")]
    pub kind: Kind,
    /// What a note is about.
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none")]
    pub about: Option<About>,
    /// The name in the file, in the words of the person.
    #[serde(rename = "w", default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// What stands beside the number on the drawing.
    #[serde(rename = "b", default, skip_serializing_if = "Option::is_none")]
    pub beside: Option<String>,
    /// It is the depth of a hole.
    #[serde(rename = "h", default, skip_serializing_if = "no")]
    pub deep: bool,
    #[serde(rename = "e", default, skip_serializing_if = "Option::is_none")]
    pub tap: Option<Tapped>,
    /// The parameter's name, from the table.
    #[serde(rename = "n", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The person gave it this name: it is no size that the design may have under another one.
    #[serde(rename = "o", default, skip_serializing_if = "no")]
    pub own: bool,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(rename = "v", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(rename = "u", default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<Unit>,
    #[serde(rename = "l", default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<Tolerance>,
    /// It is for reference, or a basic size: then it has no tolerance.
    #[serde(rename = "q", default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    /// What the general tolerance of the drawing is for it.
    #[serde(rename = "g", default, skip_serializing_if = "Option::is_none")]
    pub general: Option<Whole>,
    #[serde(rename = "c")]
    pub count: u32,
    #[serde(rename = "d", default, skip_serializing_if = "no")]
    pub doubtful: bool,
    #[serde(rename = "y", default, skip_serializing_if = "no")]
    pub confirmed: bool,
    /// It has marks on the drawing.
    #[serde(rename = "p", default, skip_serializing_if = "no")]
    pub placed: bool,
    /// No text gives it. `half`: it is half of a width, and nothing was measured for it.
    #[serde(rename = "z", default, skip_serializing_if = "no")]
    pub measured: bool,
    #[serde(rename = "hw", default, skip_serializing_if = "no")]
    pub half: bool,
    /// What its marks measure, when that does not fit.
    #[serde(rename = "m", default, skip_serializing_if = "Option::is_none")]
    pub misfit: Option<String>,
    /// The other readings of a program.
    #[serde(rename = "r", default, skip_serializing_if = "Option::is_none")]
    pub others: Option<String>,
    /// What was read first, when a person corrected it.
    #[serde(rename = "f", default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    #[serde(rename = "x", default, skip_serializing_if = "no")]
    pub ticked: bool,
    /// What the table last said about the design: a tick is for this and for nothing else.
    #[serde(rename = "s", default)]
    pub seen: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Kept {
    form: u32,
    /// The open design that the table was made for.
    pub design: Option<String>,
    pub hash: String,
    pub page: u32,
    pub drawing: String,
    /// What the person should know about the whole drawing.
    pub about: String,
    pub sizes: Vec<Size>,
    /// The name of the part in the title block.
    pub title: Option<String>,
    /// How the part is built, or why it cannot be.
    pub part: Part,
    /// The body that was built from this table.
    pub built: Option<String>,
}

/// What the file says about the whole drawing and what no row shows. `unit`: the line of unit.rs.
fn about(d: &Drawing, unit: Option<String>) -> String {
    let mut out = Vec::from_iter(unit);
    if d.page.of > 1.0 {
        out.push(format!(
            "This is page {} of {}: a file has the sizes of one page only.",
            d.page.number, d.page.of
        ));
    }
    let t = &d.title_block;
    for (what, text) in [
        ("Part", &t.part_name),
        ("Drawing number", &t.drawing_number),
        ("Revision", &t.revision),
        ("Material", &t.material),
        ("Scale", &t.scale),
    ] {
        let text = text.as_ref().map(|t| short(t, 200));
        if let Some(text) = text.filter(|t| !t.is_empty()) {
            out.push(format!("{what}: {text}."));
        }
    }
    out.extend(d.general_tolerance.as_ref().map(|g| g.line()));
    match (&d.scale, d.unit) {
        (Some(s), Some(unit)) => {
            let wrong = match number::size(&s.text, s.distance, Kind::Length, unit) {
                Ok(read) => read.remark,
                Err(why) => Some(why),
            };
            out.extend(wrong.map(|w| format!("The scale that was set may be wrong. {w}")));
        }
        _ => out.push(
            "The scale was not set on the web page, so no length was compared with the drawing."
                .into(),
        ),
    }
    out.join(" ")
}

/// What a person corrected, in words.
fn corrected(d: &Dimension) -> Option<String> {
    let first = d.corrected_from.as_ref()?;
    let value = first.value.map(|v| v.to_string());
    let was = match (&first.text, &value) {
        _ if first.text == d.text && first.value == d.value => {
            return Some("its tolerance, how many times, or what stands beside it".into());
        }
        (Some(text), Some(value)) if first.text == d.text => format!("\"{text}\" as {value}"),
        (Some(text), _) => format!("\"{text}\""),
        (None, Some(value)) => format!("\"{value}\""),
        (None, None) => "nothing".into(),
    };
    Some(format!("first read as {}", short(&was, 60)))
}

impl Size {
    /// What it is, as the comment of its parameter says it.
    pub fn called(&self) -> &'static str {
        match self.kind {
            _ if self.deep => "a depth",
            Kind::Length => "a length",
            Kind::Diameter => "a diameter",
            Kind::Radius => "a radius",
            Kind::Angle => "an angle",
            Kind::Note => "a note",
        }
    }

    /// Whether nobody but a table says how large it is.
    pub fn assumed(&self) -> bool {
        self.tap.as_ref().is_some_and(|t| t.assumed)
    }

    /// Whether its thread can be cut into a hole of this size, in mm.
    pub fn fits(&self, drill: f64) -> bool {
        let range = self.tap.as_ref().map(|t| t.range);
        range.is_none_or(|[core, outside]| between(core, outside, drill))
    }

    fn new(
        mut d: Dimension,
        drawing: &Drawing,
        tap: Option<&Tap>,
        chamfer: Option<&chamfer_note::Said>,
    ) -> Self {
        // "9 DEEP" at a hole is a size too, though the file has it as a note.
        let depth = drawing.unit.and_then(|u| depth_of(&d, u));
        let deep = depth.is_some();
        let other_unit = depth.as_ref().is_some_and(|said| said.other_unit);
        if let Some(Said { text, value, .. }) = depth {
            (d.kind, d.about, d.unit) = (Kind::Length, None, drawing.unit);
            (d.text, d.value) = (Some(text), Some(value));
        }
        // So is a chamfer whose edges the views show.
        if let Some(said) = chamfer {
            (d.kind, d.about, d.unit) = (Kind::Length, None, drawing.unit);
            (d.text, d.value) = (Some(said.text.clone()), Some(said.value));
        }
        let by_note = deep || chamfer.is_some() || d.read_by.who == Who::Person;
        let is_basic = drawing.all_basic && by_note;
        let role = role(&d).or(is_basic.then_some(Role::Basic));
        let standard = drawing.general_tolerance.as_ref();
        let standard = standard.and_then(|g| g.standard.as_deref());
        let mut rules = drawing.general_tolerance.iter().flat_map(|g| &g.rules);
        let by_decimals = rules.any(|r| r.what == For::Decimals);
        let unlike = chamfer.is_some_and(|c| c.unlike);
        let general = whole(&d, drawing).map(|found| match standard {
            _ if other_unit => Whole::None("its note is in another unit than the drawing".into()),
            Some(iso) if chamfer.is_some() && iso.starts_with("ISO 2768") => Whole::None(format!(
                "{iso} has a table of its own for chamfers: look it up there"
            )),
            _ if by_decimals && unlike => Whole::None(NOT_CLEAR.into()),
            _ => found,
        });
        // The note of a thread gets none, and that is said when it is the only size of its hole.
        let is_thread = d.kind == Kind::Note && tap.is_some();
        let has_one = drawing.general_tolerance.is_some();
        let own = || Whole::None("a thread has limits of its own".into());
        let general = general.or_else(|| (is_thread && has_one).then(own));
        // So is a thread, at a hole that has no other size.
        let tap = tap.map(|t| {
            (d.kind, d.about, d.unit) = (Kind::Diameter, None, Some(t.unit));
            d.value = Some(t.drill);
            let note = d.text.replace(t.text.clone()).unwrap_or_default();
            Tapped {
                name: t.name.clone(),
                note: short(&note, 80),
                assumed: t.assumed,
                range: [t.core, t.major],
            }
        });
        let sign = d.unit.map_or("", |u| u.sign());
        let others: Vec<String> = d
            .other_readings
            .iter()
            .map(|o| format!("\"{o}\""))
            .collect();
        let words = d.words.as_ref().map(|w| short(w, 80));
        Size {
            misfit: misfit(&d, drawing).map(|m| format!("{} {sign}", tidy(m, 2))),
            first: corrected(&d),
            others: (!others.is_empty()).then(|| short(&others.join(" or "), 100)),
            placed: !d.points.is_empty(),
            measured: is_measured(&d),
            half: is_half(&d),
            id: d.id,
            key: d.key,
            kind: d.kind,
            about: d.about,
            words: d.name.map(|n| short(&n, 80)).filter(|n| !n.is_empty()),
            beside: words.filter(|w| !w.is_empty()),
            deep,
            tap,
            name: None,
            own: false,
            text: d.text.map(|t| short(&t, 80)),
            value: d.value,
            unit: d.unit,
            tolerance: d.tolerance,
            role,
            general,
            count: d.count as u32,
            doubtful: d.doubtful,
            confirmed: d.confirmed,
            ticked: false,
            seen: 0,
        }
    }
}

/// How much room the name of a size and what its row says may take.
const NAME: usize = 80;
/// A plan that is shorter than this always has room.
const SHORT: usize = 16_000;

/// The plan of the part, and behind a long one those with fewer tolerances on dimensions.
fn plans(file: &File) -> Vec<Part> {
    let of = |which| match plan_with(file, which) {
        Ok(plan) => Part::Can(Box::new(plan)),
        Err(why) => Part::Cannot(why),
    };
    let mut out = vec![of(Which::All)];
    if serde_json::to_string(&out[0]).is_ok_and(|t| t.len() > SHORT) {
        out.extend([of(Which::Own), of(Which::None)]);
    }
    out
}

impl Kept {
    pub fn new(file: File, design: Option<String>) -> Self {
        let plans = plans(&file);
        Self::with(file, design, plans)
    }

    /// `plans`: the one of the part, and behind it those that are shorter. To make them again takes long (#288).
    pub fn with(file: File, design: Option<String>, mut plans: Vec<Part>) -> Self {
        let unit = unit::line(&file);
        let dimensions: Vec<Size> = file
            .dimensions
            .into_iter()
            .enumerate()
            .map(|(i, d)| {
                let plan = match &plans[0] {
                    Part::Can(plan) => Some(plan),
                    Part::Cannot(_) => None,
                };
                let tap = plan.and_then(|p| p.taps.iter().find(|t| t.0 == i));
                let chamfer = plan.and_then(|p| p.chamfers.iter().find(|c| c.0 == i));
                Size::new(d, &file.drawing, tap.map(|t| &t.1), chamfer.map(|c| &c.1))
            })
            .collect();
        let d = file.drawing;
        let about = about(&d, unit);
        let block = d.title_block;
        let title = block.part_name.as_ref().map(|t| short(t, 60));
        let drawing = [d.file_name, block.drawing_number, block.part_name]
            .into_iter()
            .flatten()
            .map(|n| short(&n, 80))
            .find(|n| !n.is_empty())
            .unwrap_or_default();
        let mut kept = Kept {
            form: FORM,
            design,
            hash: d.sha256.chars().take(HASH).collect(),
            page: d.page.number as u32,
            drawing,
            about,
            sizes: dimensions,
            title: title.filter(|t| !t.is_empty()),
            part: plans.remove(0),
            built: None,
        };
        // The names come later, and need some room too.
        let room = MAX_BYTES.saturating_sub(NAME * kept.sizes.len());
        for mut shorter in plans {
            if serde_json::to_string(&kept).is_ok_and(|t| t.len() <= room) {
                break;
            }
            if let (Part::Can(plan), Part::Can(full)) = (&mut shorter, &kept.part) {
                plan.leaves_off(full);
            }
            kept.part = shorter;
        }
        kept
    }

    /// The record as text, or why it cannot be kept.
    pub fn save(&self) -> Result<String, String> {
        // What the table needs comes first; a drawing with very many lines leaves no room for its plan.
        match serde_json::to_string(self) {
            Ok(text) if text.len() <= MAX_BYTES => Ok(text),
            Ok(_) => Err("The file has too much text for one table. Split it into two files on the web page.".into()),
            Err(e) => Err(format!("The table cannot be kept: {e}")),
        }
    }

    /// The record that `save` made; none when it is of another version.
    pub fn load(text: &str) -> Option<Self> {
        let kept: Self = serde_json::from_str(text).ok()?;
        (kept.form == FORM && kept.sizes.len() <= crate::MAX_ROWS).then_some(kept)
    }
}
