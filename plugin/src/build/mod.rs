//! From the confirmed sizes and the lines of a drawing to the steps that build its part (#7): plates,
//! brackets and stepped blocks with holes and windows, and turned parts. What it does not know, what is
//! missing and what could mean two things ends with a reason that names the size or the place.
//! Provenance: original code, the same rules as tools/roundtrip of this repository; what each means is in
//! docs/results.md.

mod about;
mod across;
pub mod advice;
pub mod alike;
pub mod all_through;
pub mod angles;
pub mod apart;
mod apart_curves;
pub mod aside;
mod axes;
pub mod axis_holes;
pub mod behind;
pub mod bent;
pub mod beside;
pub mod beyond;
pub mod bites;
pub mod bolt_circle;
pub mod bridges;
pub mod broken;
pub mod by_kind;
pub mod chamfer_note;
pub mod chamfers;
pub mod closed;
pub mod corners;
pub mod counts;
mod cross_build;
mod cross_holes;
mod cross_sizes;
pub mod cut;
pub mod dashes;
pub mod deep;
mod detail;
mod diagonal;
pub mod diameters;
pub mod divided;
pub mod drawn_holes;
mod drawn_turns;
mod drill_points;
pub mod ends;
pub mod enlarged;
pub mod equal;
pub mod equal_chamfers;
pub mod explain;
mod faces;
pub mod far_side;
pub mod far_wall;
pub mod fine_sides;
mod fine_steps;
pub mod flat;
pub mod flat_holes;
pub mod flat_plan;
pub mod floors;
pub mod follows;
pub mod frame;
pub mod from_lines;
pub mod gaps;
pub mod given;
pub mod harmless;
pub mod hatched;
mod heads;
pub mod heaps;
pub mod heard;
pub mod hole_edges;
mod hole_ends;
mod hollows;
pub mod in_line;
mod in_pieces;
mod in_rows;
mod inside;
pub mod known;
pub mod lack;
pub mod left_lines;
mod lengths;
pub mod letters;
pub mod levels;
pub mod look;
pub mod look_ask;
mod look_bend;
pub mod look_chain;
mod look_curve;
pub mod look_hidden;
mod look_lines;
pub mod look_middle;
mod look_mouth;
pub mod look_odd;
mod look_rounded;
pub mod look_thread;
pub mod looked;
pub mod lost;
pub mod meets;
mod middle_line;
mod mouth_cuts;
mod mouths;
pub mod net;
mod no_drill;
mod no_flat_side;
pub mod no_round;
pub mod not_to_scale;
mod noted_turns;
pub mod num;
pub mod of_a_size;
pub mod off_line;
mod one_plate;
pub mod one_scale;
pub mod one_width;
pub mod open_notes;
pub mod open_windows;
mod other_scale;
pub mod outer;
mod ovals;
pub mod over;
pub mod over_round;
pub mod own;
pub mod page;
pub mod pictures;
pub mod places;
pub mod plan;
mod plan_told;
mod plate_side;
pub mod prism;
pub mod readings;
mod ready;
pub mod reference;
pub mod rims;
mod round_edges;
pub mod round_sizes;
pub mod rounded;
mod rounding;
pub mod sane;
pub mod scale;
pub mod settled;
pub mod sheet;
mod side_drill;
pub mod side_holes;
mod side_walls;
pub mod sides;
pub mod signs;
mod slots;
pub mod small_lines;
pub mod small_sides;
pub mod speaks;
pub mod steps;
mod stopped;
mod straight;
pub mod strokes;
mod sure_scale;
pub mod tap_drill;
pub mod tap_lines;
mod tap_marks;
pub mod tap_words;
pub mod thread_depth;
pub mod thread_groups;
mod thread_note;
pub mod thread_table;
mod thread_words;
pub mod threads;
mod title_block;
pub mod together;
pub mod tolerances;
mod too_full;
pub mod true_scale;
pub mod turned;
pub mod turned_reading;
mod twice;
pub mod unplaced;
pub mod unseen;
pub mod unused;
pub mod views;
pub mod walls;
pub mod which_end;
mod which_side;
mod wide_view;
pub mod windows;
pub mod witnesses;
pub mod work;
mod zigzag;
mod zigzag_index;

use crate::file::{File, Kind};
pub use num::Depth;
use num::Num;
use std::collections::{BTreeMap, BTreeSet};
use stopped::measured;
pub use stopped::{Gap, Res, Stop, stop};

/// Closes the gaps in the edges of the views (gaps.rs), and says where each was, as large as it is on the part.
pub fn gaps_closed(file: &mut File) -> Vec<String> {
    let told = gaps::close_gaps(file);
    told.iter()
        .map(|t| scale::on_part(t, &file.drawing))
        .collect()
}

/// A confirmed size of the drawing.
#[derive(Clone, Debug)]
pub struct Given {
    /// Its number in the file.
    pub size: usize,
    pub kind: Kind,
    /// In mm.
    pub value: f64,
    /// It belongs to a chain that adds up only nearly: its number with its part of what lacks (rounding.rs).
    pub shared: Option<Num>,
    /// THRU stands beside it.
    pub through: bool,
    /// A note of the sheet says it of all holes, nothing on the sheet could speak against it, and this one has no depth of its own
    /// (all_through.rs).
    pub noted: bool,
    /// The other words beside it, as a text may show them.
    pub other: Option<String>,
    pub count: u32,
    /// None when it has no place on the drawing (unplaced.rs).
    pub points: Vec<page::P>,
    pub depth: Option<Depth>,
    /// TYP stands beside it: it counts for all equal rounds of its view.
    pub typical: bool,
    /// CENTERED stands beside this length: the words as they are.
    pub centered: Option<String>,
    /// It is the wide end of a counterbored hole.
    pub wider: bool,
    /// The thread of a hole whose size is its drill.
    pub tap: Option<threads::Tap>,
    /// How a view shows the drilled hole of its thread from the side.
    pub drilled: Option<tap_drill::Drilled>,
    /// Its tolerance, fit or role, when SolidCraft can take it.
    pub own: Option<own::Own>,
    /// The tolerance is the general one of the drawing.
    pub general: bool,
    /// Its two limits stand there, or it may be off one way only: so many mm it may be less, and more.
    pub limits: Option<[f64; 2]>,
    /// How far its number can be rounded (one_scale.rs).
    pub half: one_scale::Half,
    /// It was measured from the lines (assume.rs).
    pub measured: bool,
    /// Its text can be read in one way only.
    pub one_reading: bool,
    /// The drawing has it for reference only. `own` can be taken off, and this stays.
    pub reference: bool,
    /// It is the one of holes around the axis, or of the circle through their middles.
    pub bolt: Option<bolt_circle::Bolt>,
}

impl Given {
    /// One that says nothing yet.
    fn new(size: usize, kind: Kind) -> Self {
        Given {
            size,
            kind,
            value: 0.0,
            shared: None,
            through: false,
            noted: false,
            other: None,
            count: 1,
            points: Vec::new(),
            depth: None,
            typical: false,
            centered: None,
            wider: false,
            tap: None,
            drilled: None,
            own: None,
            general: false,
            limits: None,
            half: one_scale::Half::default(),
            measured: false,
            one_reading: true,
            reference: false,
            bolt: None,
        }
    }

    pub fn num(&self) -> Num {
        let own = || Num::size(self.size, self.value);
        self.shared.clone().unwrap_or_else(own)
    }

    /// Its own number in the file, that of its depth, and that of the point of its drill.
    fn own_sizes(&self) -> [Option<usize>; 3] {
        let point = self.drilled.as_ref().and_then(|d| d.point.as_ref());
        let of = |d: Option<&Depth>| d.map(|d| d.size);
        [Some(self.size), of(self.depth.as_ref()), of(point)]
    }

    fn name(&self) -> String {
        format!("{{{}}}", self.size)
    }
}

/// What a builder makes of the views.
pub struct Draft {
    pub kind: &'static str,
    /// What will be built, one line for each.
    pub will: Vec<String>,
    /// What follows from the sheet though no number says it.
    pub assumed: Vec<String>,
    /// The same about a hole that the note ALL HOLES THROUGH answers for: nobody is asked, and what speaks against it is looked for.
    noted: Vec<String>,
    /// What the sheet says and the builder does not use or cannot check.
    pub not: Vec<String>,
    /// Plain names for the sizes, from what they are on the part.
    pub roles: BTreeMap<usize, String>,
    pub steps: Vec<steps::Step>,
    /// The sizes whose tolerance goes onto a dimension of a sketch.
    pub tolerated: Vec<usize>,
    /// The edges of a turned part that go by a diameter: which size, half of how wide they are drawn, and
    /// whether they run along the part.
    pub drawn: Vec<(usize, f64, bool)>,
    /// The edges that are seen from both ends of a turned part.
    ends: which_end::Ends,
    /// The side view of a turned part from piece to piece: from where to where on the paper, and how far in mm each edge that runs
    /// along it is from the axis. From the outside to the axis, material and hollow take turns.
    along: Vec<([f64; 2], Vec<f64>)>,
    holes: usize,
    bosses: usize,
    /// The round holes of a plate or a block, as they were cut.
    bored: Vec<hollows::Bored>,
    /// The sizes that the holes of a plate or a block are drilled by.
    drilled: BTreeSet<usize>,
    /// The floors that a question names (sheet.rs).
    asked: Vec<(usize, f64)>,
    /// Those whose depth a note says.
    deep: Vec<(usize, f64)>,
    /// Which other parts these views fit too (levels/).
    levels: Option<levels::Fits>,
    /// The sizes by which a place goes that only a middle line gives (middle_line.rs).
    even: BTreeSet<usize>,
}

impl Draft {
    fn new(kind: &'static str) -> Self {
        Draft {
            kind,
            will: Vec::new(),
            assumed: Vec::new(),
            noted: Vec::new(),
            not: Vec::new(),
            roles: BTreeMap::new(),
            steps: Vec::new(),
            tolerated: Vec::new(),
            drawn: Vec::new(),
            ends: Default::default(),
            along: Vec::new(),
            holes: 0,
            bosses: 0,
            bored: Vec::new(),
            drilled: BTreeSet::new(),
            asked: Vec::new(),
            deep: Vec::new(),
            levels: None,
            even: BTreeSet::new(),
        }
    }

    /// A hole goes through, though nothing beside its size says so. `noted`: the note ALL HOLES THROUGH answers for it.
    fn takes(&mut self, noted: bool, told: String) {
        let all = if noted {
            &mut self.noted
        } else {
            &mut self.assumed
        };
        if !all.contains(&told) {
            all.push(told);
        }
    }

    /// Keeps the last floor when it is that of a hole whose note says how deep it is: the axis, and how far along it on the page.
    fn noted(&mut self, views: &[page::View], given: &Given, floors: &[explain::Floor]) {
        let floor = floors.last().filter(|_| given.depth.is_some());
        self.deep.extend(floor.and_then(|f| f.on_page(views)));
    }

    /// What was taken for the holes, asked about or not: unseen.rs looks for what speaks against each of them.
    fn taken(&self) -> Vec<String> {
        [self.assumed.as_slice(), &self.noted].concat()
    }

    /// The sizes that stand in a formula of the steps.
    fn sizes_in_steps(&self) -> BTreeSet<usize> {
        let texts = self.steps.iter().map(|s| s.1.to_string());
        texts
            .flat_map(|t| num::sizes_in(&t).collect::<Vec<_>>())
            .collect()
    }

    fn next_hole(&mut self) -> usize {
        self.holes += 1;
        self.holes
    }

    fn next_boss(&mut self) -> usize {
        self.bosses += 1;
        self.bosses
    }
}
