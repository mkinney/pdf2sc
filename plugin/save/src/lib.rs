//! The part that the sizes of a drawing make, as a SolidCraft file (#189), or without a part its views and sizes (#201). How the part follows from the sizes, and the look at
//! it before anything is written, are those of the plugin and of the importer: their code is used here, not repeated.
//! Provenance: original code; the file is that of SolidCraft v0.75.0 (design.rs, zip.rs).

mod again;
mod design;
mod png;
mod zip;

// The importer's own modules, unchanged. They stand in its folder until both share a crate (docs/decisions/189-page-saves-sc.md).
#[allow(dead_code)] // `middle` is for two ways through a drawing, which only the importer has
#[path = "../../importer/src/curves.rs"]
mod curves;
#[path = "../../importer/src/cutters.rs"]
mod cutters;
#[path = "../../importer/src/edges.rs"]
mod edges;
#[path = "../../importer/src/features.rs"]
mod features;
#[path = "../../importer/src/formula.rs"]
mod formula;
#[path = "../../importer/src/meet.rs"]
mod meet;
#[path = "../../importer/src/model.rs"]
mod model;
#[path = "../../importer/src/not_to_scale.rs"]
mod not_to_scale;
#[allow(dead_code)] // the rows of the report are the importer's
#[path = "../../importer/src/params.rs"]
mod params;
#[allow(dead_code)] // `refusal` is a way of the importer only
#[path = "../../importer/src/part.rs"]
mod part;
#[path = "../../importer/src/path.rs"]
mod path;
#[path = "../../importer/src/sha256.rs"]
mod sha256;
#[path = "../../importer/src/shot.rs"]
mod shot;
#[allow(dead_code)] // `volume` is for SolidCraft's answer, which only the importer has
#[path = "../../importer/src/solid.rs"]
mod solid;
#[allow(dead_code)] // `lying` is for SolidCraft's answer too
#[path = "../../importer/src/stands.rs"]
mod stands;
#[path = "../../importer/src/surfaces.rs"]
mod surfaces;

/// What is not sure about a size, as the importer's `part.rs` takes it. There the reader asks, here the page has its sentence.
mod ask {
    #[derive(Clone, Debug)]
    pub struct Question {
        pub short: String,
        pub whole: String,
        pub mild: bool,
        /// About all sizes at once. The page asks for the unit itself, so none is.
        pub of_all: bool,
        /// From a picture, as the importer reads one. The page asks about each size of a scan itself, so none is.
        pub pictured: bool,
    }

    impl Question {
        pub fn new(question: impl Into<String>, whole: impl Into<String>) -> Self {
            Question {
                short: question.into(),
                whole: whole.into(),
                mild: false,
                of_all: false,
                pictured: false,
            }
        }
    }
}

/// As `again`: the page has no marks of the check.
mod again_marks {
    use crate::{again::Again, ask::Question};
    use std::collections::BTreeMap;

    pub fn marks(_: &Again, _: &mut BTreeMap<usize, Vec<Question>>) -> Vec<(usize, String)> {
        Vec::new()
    }
}

/// What the importer's `part.rs` starts from. There it comes from the reader, here from the file of the page.
mod sizes {
    use crate::ask::Question;
    use pdf2sc_plugin::file::File;
    use std::collections::BTreeMap;

    #[derive(Clone)]
    pub struct Read {
        pub file: File,
        /// Why a size is not sure, by its number in the file.
        pub doubts: BTreeMap<usize, Vec<Question>>,
    }
}

use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::alike::ONE_MIDDLE;
use pdf2sc_plugin::build::bites::AS_THE_EDGE;
use pdf2sc_plugin::build::chamfer_note::TWO_SIZES;
use pdf2sc_plugin::build::hole_edges::SMALL;
use pdf2sc_plugin::build::left_lines::of_the_sheet;
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::over_round::OVER_ROUND;
use pdf2sc_plugin::build::page::Line;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::sides::READ;
use pdf2sc_plugin::build::thread_depth::CAN_BE_DEEPER;
use pdf2sc_plugin::build::turned_reading::{NO_SIGN, Round};
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::sketches::{Called, Sketches, above, as_written, rows, title};
use pdf2sc_plugin::unit_named::Named;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// A part that looks like its drawing, and can be saved.
pub struct Ready {
    built: part::Built,
    unit: Named,
    sheet: design::Paper,
    /// Its box: from left to right, up, and from front to back, with the unit of the drawing.
    pub measures: String,
    /// What the drawing does not say and was taken as it usually is.
    pub assumed: Vec<String>,
    /// What stands on the drawing and is not in the part, without the frame of the sheet.
    pub not: Vec<String>,
    /// The note ALL HOLES THROUGH, when a hole goes through by it; or the text why it does not count, which `not` names.
    pub noted: Option<String>,
    /// The sizes of the part that nobody has confirmed, by their numbers in the file.
    pub open: Vec<usize>,
    /// What is to say about the sizes that no text of the drawing gives. Their numbers come behind those of the file.
    pub measured: Vec<String>,
    /// How many sizes the file has.
    pub given: usize,
    /// What was taken for a round part. The page asks before it saves.
    pub round: Option<Round>,
    /// Those that begin with "?? check this:", and why.
    pub check: BTreeMap<usize, Vec<String>>,
}

/// Why there is no part.
#[derive(Debug)]
pub struct Why {
    pub rule: String,
    /// Which size or place it is about.
    pub about: String,
    pub more: String,
    /// The one line that does not fit the others, when a yes builds the part all the same: its ends on the page as it is turned.
    pub odd: Option<Line>,
}

/// What the builder took by itself about one hole. Who opens the design later sees it at the size.
const HOLE: &str = "the hole {";

/// What a drawing has that gives no part: its views as sketches and its sizes as parameters.
pub struct Without {
    title: String,
    sketches: Option<Sketches>,
    params: Vec<Value>,
    unit: Named,
    sheet: design::Paper,
    /// How many of each, and at how many views the scale is not sure.
    pub views: usize,
    pub sizes: usize,
    pub unsure: usize,
    /// Which sizes and places of the sketches do not move or do not agree: each row, and what stands behind it.
    pub told: Vec<[String; 2]>,
    /// The words above them: whether a size moves anything at all.
    pub above: String,
}

/// Above the rows when some are about the views.
const OF_VIEWS: &str = "How the views were taken";

type Doubts = BTreeMap<usize, Vec<String>>;

/// For the parameter that names the unit. What speaks against it the page shows beside the drawing (web/page/unit.js).
fn unit_named(file: &File, against: bool) -> Named {
    let doubt = "something on the drawing speaks against this unit.";
    Named::new(file, against.then_some(doubt))
}

/// Takes all sizes as they stand, and says which of them nobody has confirmed.
fn confirmed(file: &mut File) -> BTreeSet<usize> {
    let all = file.dimensions.iter().enumerate();
    let open = all.filter(|(_, d)| !d.confirmed).map(|(i, _)| i).collect();
    for d in &mut file.dimensions {
        d.confirmed = true;
    }
    open
}

fn read(file: File, doubts: &Doubts) -> sizes::Read {
    let asked = |why: &Vec<String>| why.iter().map(|w| ask::Question::new("", w)).collect();
    let doubts = doubts.iter().map(|(i, why)| (*i, asked(why))).collect();
    sizes::Read { file, doubts }
}

/// Says at each size that nobody has confirmed, and that is not sure either way, that it is not checked.
fn unchecked(params: &mut part::Params, open: &[usize]) {
    let plain = open.iter().filter(|i| !params.asked.contains_key(i));
    let plain = plain.filter_map(|i| params.names.get(*i).cloned().flatten());
    let plain: BTreeSet<String> = plain.collect();
    for p in &mut params.all {
        if p["name"].as_str().is_some_and(|n| plain.contains(n)) {
            let mark = p["comment"].as_str().unwrap_or_default();
            p["comment"] = json!(format!("not checked yet {mark}"));
        }
    }
}

/// For a file whose sizes make no part. None when it has neither a view nor a size. `against`: something on the drawing speaks
/// against its unit.
pub fn without(mut file: File, mut doubts: Doubts, against: bool) -> Option<Without> {
    let open: Vec<usize> = confirmed(&mut file).into_iter().collect();
    doubts.retain(|_, why| !why.is_empty());
    let sketches = Sketches::new(&file, against);
    let sheet = design::Paper::new(&file);
    let title = title(file.drawing.file_name.as_deref());
    let unit = unit_named(&file, against);
    let mut params = part::review(read(file.clone(), &doubts)).ok().map(|r| r.0);
    let mut called = Called::default();
    if let Some(params) = &mut params {
        unchecked(params, &open);
        (called.names, called.asked) = (params.names.clone(), params.asked.clone());
        for i in open {
            let why = || vec!["Nobody has checked this size yet.".to_string()];
            called.asked.entry(i).or_insert_with(why);
        }
    }
    let sketches = sketches.map(|s| s.with_sizes(&file, called));
    let inch = file.drawing.unit == Some(Unit::Inch);
    let told = sketches.as_ref().zip(params.as_ref()).map(|(s, p)| {
        let size = |i: usize| as_written(&p.names, &p.all, i);
        let told = s.told();
        (rows(&told, &size, inch), above(&told).to_string())
    });
    let (mut told, mut above) = told.unwrap_or_default();
    // Which views are of one part comes first, also when no size is there (#360).
    let of_views = sketches.as_ref().map_or(&[][..], Sketches::of_views);
    if !of_views.is_empty() {
        above = match told.is_empty() {
            true => format!("{OF_VIEWS}:"),
            false => format!("{OF_VIEWS}. {above}"),
        };
        told.splice(0..0, of_views.iter().cloned());
    }
    let params = params.map_or(Vec::new(), |p| p.all);
    let out = Without {
        views: sketches.as_ref().map_or(0, Sketches::count),
        unsure: sketches.as_ref().map_or(0, Sketches::unsure),
        sizes: params.len(),
        told,
        above,
        title,
        sketches,
        params,
        unit,
        sheet,
    };
    (out.views + out.sizes > 0).then_some(out)
}

/// The part of this file, when its sizes make one that looks like the drawing. A size that nobody has confirmed does not stop
/// it, and says so in the design. `doubts`: why the page is not sure about a size, by its number. `against`: as above.
/// `middle`: a hole that is drawn in the middle may be put there.
pub fn ready(
    mut file: File,
    mut doubts: Doubts,
    against: bool,
    middle: bool,
) -> Result<Ready, Why> {
    let open = confirmed(&mut file);
    // The depths in the notes of threads stand behind the sizes of the page, which does not know them.
    let given = file.dimensions.iter().filter(|d| !d.of_thread).count();
    for i in given..file.dimensions.len() {
        let its = file.dimensions[i].note_of(&file);
        if let Some(why) = its.and_then(|n| doubts.get(&n)).cloned() {
            doubts.insert(i, why);
        }
    }
    // Without a part the reason stands below, where all of them do.
    let taken = assume(&mut file, middle).unwrap_or_default();
    let mut measured = Vec::new();
    for t in taken {
        if t.size >= given {
            measured.push(t.whole.clone());
        }
        doubts.entry(t.size).or_default().push(t.whole);
    }
    let mut round = None;
    if let Ok(plan) = plan_with(&file, Which::None) {
        round = Round::taken(&plan.assumed);
        let text = |i: usize| file.dimensions[i].text.clone().unwrap_or_default();
        // A window is no hole, and goes through by the same rule (open_windows.rs).
        let is_taken = |t: &&String| {
            let of_round = t.contains(ONE_MIDDLE) || t.ends_with(OVER_ROUND);
            let ends = [ONLY_END, AS_THE_EDGE, NO_SIGN, SMALL];
            let by_its_end = ends.iter().any(|end| t.ends_with(end));
            t.starts_with(HOLE) || by_its_end || of_round
        };
        for told in plan.assumed.iter().filter(is_taken) {
            let many = if told.ends_with(CAN_BE_DEEPER) { 2 } else { 1 };
            for i in sizes_in(told).take(many) {
                let all = doubts.entry(i).or_default();
                all.push(format!("Taken so: {}.", named(told, text)));
            }
        }
        for (i, _) in plan.chamfers.iter().filter(|(_, note)| note.pair) {
            doubts.entry(*i).or_default().push(TWO_SIZES.into());
        }
    }
    let sheet = design::Paper::new(&file);
    let (unit, named_unit) = (file.drawing.unit, unit_named(&file, against));
    let mut built = not_to_scale::part(read(file, &doubts)).map_err(|why| Why {
        rule: why.rule,
        about: why.about,
        more: why.more,
        odd: why.odd,
    })?;
    let name = |i: &usize| built.params.names.get(*i).cloned().flatten();
    let mut open: Vec<usize> = open.into_iter().filter(|i| name(i).is_some()).collect();
    // With what the importer's part.rs asks by itself, such as the drill of a thread.
    let check = built.params.asked.clone();
    unchecked(&mut built.params, &open);
    open.retain(|i| *i < given);
    let [low, high] = built.ends();
    let (by, sign, digits) = match unit {
        Some(Unit::Inch) => (25.4, "in", 4),
        _ => (1.0, "mm", 3),
    };
    let long = READ.map(|k| tidy((high[k] - low[k]) / by, digits).to_string());
    let not = built.odd.iter().chain(&built.not);
    let not = not.filter(|t| !of_the_sheet(t));
    let not = not.cloned().collect();
    Ok(Ready {
        measures: format!("{} {sign}", long.join(" x ")),
        assumed: built.assumed.clone(),
        noted: built.noted.clone(),
        not,
        built,
        unit: named_unit,
        sheet,
        open,
        measured,
        given,
        round,
        check,
    })
}

impl Ready {
    /// The SolidCraft file. `picture`: the drawing as a PNG file; what it has more in height than the page stands above it.
    pub fn save(&self, picture: Option<&[u8]>) -> Result<Vec<u8>, String> {
        let picture = picture.map(png::Picture::new).transpose()?;
        let design = design::design(&self.built, &self.unit, &self.sheet, picture.as_ref());
        packed(&design, picture)
    }
}

impl Without {
    /// The same for the views and the sizes.
    pub fn save(&self, picture: Option<&[u8]>) -> Result<Vec<u8>, String> {
        let picture = picture.map(png::Picture::new).transpose()?;
        let sketches = self.sketches.as_ref();
        let design = design::without_part(
            &self.title,
            sketches,
            &self.params,
            &self.unit,
            &self.sheet,
            picture.as_ref(),
        );
        packed(&design, picture)
    }
}

fn packed(design: &Value, picture: Option<png::Picture>) -> Result<Vec<u8>, String> {
    let container = json!({
        "format": "solidcraft-container/1",
        "generator": {"name": "pdf2sc", "version": env!("CARGO_PKG_VERSION")},
    });
    let mut files = vec![
        (
            "container.json".to_string(),
            container.to_string().into_bytes(),
        ),
        ("document.json".to_string(), design.to_string().into_bytes()),
    ];
    files.extend(picture.map(|p| (p.name, p.png.to_vec())));
    zip::zip(&files)
}
