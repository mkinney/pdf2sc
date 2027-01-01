//! What was read from the page as a file of dimensions (docs/format.md), which is what the builder starts from. A size that
//! is not sure keeps its likelier value, and why it is not sure; what cannot be used is named.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository. What a size is, and which reading of it is the
//! likelier one, stands in `reader/`.

use crate::as_drawn::{as_drawn, out_of_line};
use crate::ask::Question;
use crate::choice::Choice;
use crate::circles;
use crate::guesses::Guesses;
use crate::holes;
use crate::mixed;
use crate::nothing;
use crate::one_size::{is_doubtful, kind_of, words};
pub use crate::opened::Source;
use crate::pages::not_read;
use crate::part::Why;
use crate::several;
use crate::sheet::{About as Row, assumed, basic, far, general, general_open, known, lines, title};
use crate::unit::{self, Taken};
use pdf2sc_plugin::build::in_line::set_in_line;
use pdf2sc_plugin::build::not_to_scale::{only_it, without_it};
use pdf2sc_plugin::build::true_scale::no_scale_in_two;
use pdf2sc_plugin::file::{self, File, UnitFrom};
use pdf2sc_plugin::unit_named::Named;
use pdf2sc_plugin::unusable::Unusable;
use pdf2sc_plugin::{MAX_ROWS, short};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Size, Sizes, Unit, sheet_facts};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const READER: &str = "pdf2sc reader";

#[derive(Clone)]
pub struct Read {
    pub file: File,
    /// Why a size is not sure, by its number in the file.
    pub doubts: BTreeMap<usize, Vec<Question>>,
    /// The sizes that no part can go by, and why.
    pub unused: Vec<[String; 2]>,
    /// What to say about the unit: the row of the report, and what stands behind it.
    pub unit: Option<[String; 2]>,
    /// What else is said about the whole drawing.
    pub about: Vec<Row>,
    /// What the importer took by itself, because the drawing does not say it.
    pub guesses: Guesses,
}

impl Read {
    /// For the parameter that names the unit.
    pub fn unit_named(&self) -> Named {
        let doubt = self.doubts.values().flatten().find(|q| q.of_unit);
        let doubt = doubt.map(|q| q.whole.as_str());
        // A sheet with both units does not name the one that was taken.
        let by_drawing = self.file.drawing.unit_from == Some(UnitFrom::Drawing);
        let is_open = by_drawing && !self.guesses.unit_is_said;
        let both = self.unit.as_ref().filter(|_| is_open);
        Named::new(&self.file, doubt.or(both.map(|b| b[1].as_str())))
    }
}

struct List {
    all: Vec<Value>,
    doubts: BTreeMap<usize, Vec<Question>>,
    unused: Vec<[String; 2]>,
    /// What stands at these.
    lost: Vec<String>,
    /// What they can be about.
    unusable: Vec<Unusable>,
    /// Those that have a count on the sheet, also of 1.
    counted: BTreeSet<usize>,
    /// Those that the sheet calls not to scale, by a line under them or by a text near them.
    not_to_scale: BTreeSet<usize>,
    unit: &'static str,
    /// Why the unit is not sure. Each number then says so.
    unit_doubt: Option<Question>,
    /// Why the sheet may show several parts. Each size then says so.
    sheet_doubt: Option<Question>,
    page: [f64; 2],
}

impl List {
    fn add(&mut self, kind: &str, more: &Value, mut doubts: Vec<Question>) {
        let n = self.all.len();
        doubts.extend(self.sheet_doubt.clone());
        // A thread has its own unit in its name.
        if kind != "note" || more["about"] == "depth" {
            doubts.extend(self.unit_doubt.clone());
        }
        let mut one = json!({
            "id": format!("d{}", n + 1), "key": format!("{:016x}", n + 1), "kind": kind, "about": null, "name": null,
            "text": null, "words": null, "belongs_to": null, "value": null, "unit": null, "tolerance": null, "count": 1,
            "points": [], "view": null, "read_by": {"who": "reader", "name": READER}, "confidence": null,
            "doubtful": !doubts.is_empty(), "other_readings": [], "corrected_from": null,
            // Nobody has looked yet. The importer builds all the same, and the report says so (docs/decisions/168-pdf-to-part.md).
            "confirmed": true,
        });
        for (key, value) in more.as_object().into_iter().flatten() {
            one[key] = value.clone();
        }
        self.all.push(one);
        if !doubts.is_empty() {
            self.doubts.insert(n, doubts);
        }
    }

    fn on_page(&self, p: &[f64; 2]) -> bool {
        (0..2).all(|k| (0.0..=self.page[k]).contains(&p[k]))
    }

    /// The part is built without a size that cannot be used, when no place of it needs one. It is always said.
    fn unusable(&mut self, size: &Size, why: &str) {
        self.unused.push([short(&size.text, 80), why.into()]);
        self.lost.push(size.text.clone());
        self.lost.extend(size.words.iter().cloned());
        self.against(size);
    }

    /// It can be the size that is missing somewhere, so nothing is measured in its place (docs/decisions/201-assumed.md).
    fn against(&mut self, size: &Size) {
        // That it has no line, or stands at an odd place or by a word, says nothing against its number. Digits, a point or a unit
        // beside it can.
        let is_word = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count() > 3;
        let harmless = |d: &Doubt| match d {
            Doubt::NotJoined | Doubt::Where(_) | Doubt::Picture => true,
            Doubt::Near(t) => is_word(t) && !t.contains(|c: char| c.is_numeric()),
            _ => false,
        };
        let sure = size.others.is_empty() && size.doubts.iter().all(harmless);
        let unit = if self.unit == "inch" {
            file::Unit::Inch
        } else {
            file::Unit::Mm
        };
        self.unusable.push(Unusable {
            value: size.value.filter(|_| sure).map(|v| v * unit.factor()),
            kind: kind_of(size.kind),
            text: size.text.clone(),
            points: size.points.clone(),
        });
    }

    fn size(&mut self, size: &Size, per_point: Option<f64>) {
        let placed = !size.points.is_empty() && size.points.iter().all(|p| self.on_page(p));
        let kind = match size.kind {
            Kind::Length => "length",
            Kind::Diameter => "diameter",
            Kind::Radius => "radius",
            // No part goes by an angle here. Only a sure one can say that the lengths are wrong (plugin/src/build/angles.rs).
            Kind::Angle if !placed || size.value.is_none() || is_doubtful(size) => {
                let is_off = size.fits == Some(false);
                let why = if is_off {
                    "it does not fit its lines"
                } else {
                    "angles are not used"
                };
                return self.unusable(size, why);
            }
            Kind::Angle => "angle",
        };
        let Some((read, value)) = size.likelier(per_point) else {
            return self.unusable(size, "it cannot be read for sure");
        };
        if !placed && size.kind == Kind::Length {
            return self.unusable(size, "its line was not found");
        }
        // Its line or its fraction alone says the unit: the number of the file is right only with that unit behind the text.
        let taken_in = size.doubts.iter().find_map(|d| match d {
            Doubt::TakenIn(unit) => Some(format!("{read} {}", unit.sign())),
            Doubt::Fraction => Some(format!("{read} {}", Unit::Inch.sign())),
            _ => None,
        });
        let read = taken_in.unwrap_or(read);
        let mut doubts: Vec<Question> = size.doubts.iter().map(Question::from).collect();
        if size.value.is_none() {
            let whole = format!("{read} was taken because it fits its line.");
            doubts.insert(0, Question::new(format!("is it {read}?"), whole));
        } else if size.fits == Some(false) && doubts.is_empty() {
            doubts.push(Question::from(&Doubt::DoesNotFit));
        }
        let others: Vec<String> = size.others.iter().map(|o| short(o, 80)).collect();
        let others: Vec<&String> = others.iter().filter(|o| !o.is_empty()).take(5).collect();
        // That question names the diameter already, and nothing else that it can be.
        let is_asked = size.doubts.contains(&Doubt::LengthOrDiameter);
        let sign = is_asked.then(|| short(&format!("\u{d8}{}", size.text), 80));
        let all = others.iter().map(|o| o.as_str());
        let all: Vec<&str> = all.filter(|o| sign.as_deref() != Some(*o)).collect();
        if !all.is_empty() {
            let all = all.join(" or ");
            let whole = format!("It can also be read as {all}.");
            doubts.push(Question::new(format!("or is it {all}?"), whole));
        }
        let tolerance = size
            .tolerance
            .map(|t| json!({"upper": t.upper, "lower": t.lower}));
        let points = if placed { size.points.as_slice() } else { &[] };
        let unit = if kind == "angle" { "degree" } else { self.unit };
        let mut more = json!({
            "text": short(&read, 500), "words": words(size), "value": value, "unit": unit, "tolerance": tolerance,
            "count": size.count, "points": points, "other_readings": others,
        });
        if size.reference || size.basic {
            more["role"] = json!(if size.reference { "reference" } else { "basic" });
        }
        if size.counted {
            self.counted.insert(self.all.len());
        }
        let is_it = |d: &Doubt| match d {
            Doubt::Underlined => true,
            Doubt::Near(t) => only_it(t),
            _ => false,
        };
        if size.doubts.iter().any(is_it) {
            self.not_to_scale.insert(self.all.len());
        }
        self.add(kind, &more, doubts);
    }

    /// `holes`: where the text of each round stands, and its number.
    fn note(&mut self, note: &Note, holes: &[([f64; 2], usize)]) {
        let about = match note.about {
            About::Thread => "thread",
            About::Depth => "depth",
            About::Other => "other",
        };
        // "Ø9 x 12 DEEP" is a hole and a note at one place.
        let mine = |h: &&([f64; 2], usize)| about == "depth" && far([h.0, note.at]) < 0.01;
        let mine: Vec<usize> = holes.iter().filter(mine).map(|h| h.1).collect();
        let whose = match mine.as_slice() {
            [one] => Some(format!("d{}", one + 1)),
            _ => None,
        };
        let points: Vec<[f64; 2]> = [note.at].into_iter().filter(|p| self.on_page(p)).collect();
        let more = json!({
            "about": about, "text": short(&note.text, 500), "belongs_to": whose, "count": note.count, "points": points,
        });
        let doubts = note.doubts.iter().map(Question::from).collect();
        self.add("note", &more, doubts);
    }
}

/// The sizes of the page as a file, or in one line what of the whole drawing is missing. `choice`: the unit that the person
/// chose; `sizes` are read in it.
pub fn read(
    page: &Page,
    sizes: &Sizes,
    source: &Source,
    choice: Option<&Choice>,
    on_doubt: crate::tried::Doubt,
) -> Result<Read, Why> {
    if let Some(why) = page.no_sizes(sizes) {
        return Err(nothing::why(&why));
    }
    let mut taken = unit::taken(page, sizes, choice, on_doubt)?;
    let again = mixed::again(page, sizes, choice, &mut taken);
    let sizes = again.as_ref().unwrap_or(sizes);
    read_in(page, sizes, source, choice, taken)
}

/// The same in this unit, also when there are no sizes.
pub fn read_in(
    page: &Page,
    sizes: &Sizes,
    source: &Source,
    choice: Option<&Choice>,
    taken: Taken,
) -> Result<Read, Why> {
    let mut about = holes::about(sizes)?;
    let scale = &sizes.scale;
    about.extend(assumed(page, sizes, choice));
    about.extend(circles::unread(sizes));
    let mut about: Vec<Row> = about.into_iter().map(Row::assumed).collect();
    about.extend(basic(sizes).map(Row::fact));
    let mut guesses = Guesses {
        // A picture of which pieces were left out can lack a size, whatever its sizes say.
        of_the_sheet: about.iter().any(|a| a.is_assumed)
            || (taken.told.is_some() && !taken.is_said)
            || page.lines_left > 0,
        unit_is_said: taken.is_said,
        several: several::guess(sizes),
        unit: taken.guess,
        not_read: not_read(source.pages, &sheet_facts(page, sizes).sheets),
        ..Guesses::default()
    };
    let per_point = scale.per_point.or(scale.per_words).filter(|p| *p > 0.0);
    let mut list = List {
        all: Vec::new(),
        doubts: BTreeMap::new(),
        unused: Vec::new(),
        lost: Vec::new(),
        unusable: Vec::new(),
        counted: BTreeSet::new(),
        not_to_scale: BTreeSet::new(),
        unit_doubt: taken.doubt.map(Question::of_unit),
        sheet_doubt: guesses.several.as_deref().map(several::question),
        unit: match taken.unit {
            Unit::Mm => "mm",
            Unit::Inch => "inch",
        },
        page: [page.width, page.height],
    };
    let mut holes = Vec::new();
    for size in &sizes.sizes {
        let before = list.all.len();
        list.size(size, per_point);
        let round = matches!(size.kind, Kind::Diameter | Kind::Radius);
        if round && list.all.len() > before {
            holes.push((size.at, before));
        }
    }
    sizes.loose.iter().for_each(|size| list.against(size));
    for note in &sizes.notes {
        list.note(note, &holes);
    }
    let known = per_point.map(|p| known(&list.all, p, page));
    let name = Some(short(source.name, 200)).filter(|n| !n.is_empty());
    let mut drawing = json!({
        "sha256": source.sha256, "file_name": name, "kind": source.kind, "turn": 0, "unit": list.unit, "unit_from": taken.from,
        "page": {"number": 1, "of": source.pages.clamp(1, 10_000), "width": page.width, "height": page.height, "unit": "pt"},
        "scale": known, "projection": page.projection(), "lines": lines(page, sizes.holes.as_ref()),
        "title_block": title(&sizes.title, scale.said.as_ref()), "views": [],
    });
    if let Some(general) = general(sizes) {
        drawing["general_tolerance"] = general;
    }
    let file = json!({
        "format": "pdf2sc-dimensions", "version": 2, "drawing": drawing, "dimensions": list.all,
    });
    // The words of a refusal there are for a person who has such a file.
    let mut file = file::read(file.to_string().as_bytes()).map_err(|_| {
        let many = list.all.len() > MAX_ROWS;
        let why = if many {
            "it has more sizes than a part can be built from"
        } else {
            "its sizes contradict each other"
        };
        Why::new(why)
    })?;
    // All that is in no size of the file, as the page hands it over too (web/page/make.js): a depth can stand in any of it.
    // NTS near a size is about that size, and not about the whole sheet. Another one can still be.
    let is_its =
        |d: &Doubt| matches!(d, Doubt::Near(t) | Doubt::NearBoth(t) if without_it(t).is_some());
    let its = sizes.sizes.iter().filter(|s| s.doubts.iter().any(is_its));
    let nearest = |s: &Size| {
        let all = sizes.left.iter().enumerate();
        let all = all.filter(|(_, l)| only_it(&l.text));
        let apart = all.map(|(i, l)| (i, far([s.at, l.corners[0]]).min(far([s.at, l.corners[2]]))));
        apart.min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
    };
    let its: BTreeSet<usize> = its.filter_map(nearest).collect();
    let left = sizes.left.iter().enumerate();
    let left = left.filter(|(i, _)| !its.contains(i)).map(|(_, l)| &l.text);
    let comments = page.comments.iter().map(|c| &c.text);
    file.texts = left.chain(comments).chain(&list.lost).cloned().collect();
    let places = sizes.left.iter().map(|l| (l.text.as_str(), &l.corners[..]));
    file.texts
        .extend(no_scale_in_two(&places.collect::<Vec<_>>()));
    file.unread = Some(sizes.bare.clone());
    file.arrows.clone_from(&sizes.arrows);
    file.signs.clone_from(&sizes.signs);
    let cells = sizes.left.iter().filter(|l| l.why.is_in_cell());
    let cells = cells.map(|l| l.middle());
    file.in_cells = Some(cells.chain(sizes.projections.iter().copied()).collect());
    file.by_color = page.by_color;
    file.drawing.pixel = page.quality.map(|q| q.pixel);
    file.drawing.general_open = general_open(sizes);
    file.drawing.all_basic = sizes.general.basic.is_some();
    // The depth in the note of a thread is as sure as the note, and as the unit.
    for i in 0..file.dimensions.len() {
        let note = file.dimensions[i].note_of(&file);
        let Some(note) = note else { continue };
        let its = list.doubts.get(&note).cloned().unwrap_or_default();
        let its: Vec<Question> = its.into_iter().chain(list.unit_doubt.clone()).collect();
        if !its.is_empty() {
            file.dimensions[i].doubtful = true;
            list.doubts.insert(i, its);
        }
    }
    (file.unusable, file.counted) = (list.unusable, list.counted);
    file.not_to_scale = list.not_to_scale;
    guesses.circles = circles::in_views(&file, &sizes.numbered);
    // Putting a detail back or a broken view together is read from the lines, and still counts as a guess: the name says CHECK (#312).
    let drawn = as_drawn(&mut file);
    guesses.of_the_sheet |= !drawn.is_empty();
    about.extend(drawn.into_iter().map(Row::assumed));
    let moved = set_in_line(&mut file);
    if !moved.is_empty() {
        about.push(Row::assumed(out_of_line(&moved)));
        guesses.of_the_sheet = true;
    }
    Ok(Read {
        file,
        doubts: list.doubts,
        unused: list.unused,
        unit: taken.told,
        about,
        guesses,
    })
}
