//! What the file of dimensions says about the whole drawing: its lines by their kind, which way its views stand, its general
//! tolerance, its title block and its scale.
//! Provenance: port of `useLines` and `factorScale` in
//! `web/page/filled-in.js`, of this repository.

use crate::choice::Choice;
use pdf2sc_plugin::file::{self, New};
use pdf2sc_plugin::short;
use pdf2sc_plugin::size_lines::SizeLines;
use pdf2sc_reader::sizes::{For, Holes, Question, Rule, Sizes, State, Title};
use pdf2sc_reader::{LineKind, Page};
use serde_json::{Value, json};

pub fn round(n: f64, digits: i32) -> f64 {
    let by = 10_f64.powi(digits);
    // + 0.0: no minus before a zero.
    (n * by).round() / by + 0.0
}

fn place(n: f64) -> f64 {
    round(n, 3)
}

pub fn far([a, b]: [[f64; 2]; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn written(all: &[LineKind]) -> Value {
    all.iter()
        .map(|k| json!({"width": k.width, "dash": k.dash, "lines": k.lines, "arcs": k.arcs}))
        .collect()
}

/// The lines by their kind, the widest first; none when a file cannot hold them all: some alone would be another drawing.
pub fn lines(page: &Page, holes: Option<&Holes>) -> Value {
    let all = page.linework(holes);
    all.map_or(Value::Null, |all| written(&all))
}

/// All of them, also when they are more than a file can hold.
pub fn all_lines(page: &Page) -> New<Vec<file::LineKind>> {
    serde_json::from_value(written(&page.line_kinds(None)))
        .map_or_else(|_| New::default(), New::says)
}

/// What the colors of the sheet and the form of its lines say, for the builder.
pub fn colors_and_forms(file: &mut file::File, page: &Page, sizes: &Sizes) {
    file.by_color = page.by_color;
    file.unexplained = unexplained(page, sizes);
    file.size_lines = size_lines(page);
}

/// Those that belong to a size by their form, as the file has its lines.
fn size_lines(page: &Page) -> SizeLines {
    let its = page.of_sizes();
    let line = |(i, sure): &(usize, bool)| {
        let [a, b] = page.lines[*i].0;
        ([a[0], a[1], b[0], b[1]], *sure)
    };
    let arc = |(i, sure): &(usize, bool)| {
        let c = &page.arcs[*i].0;
        ([c.centre[0], c.centre[1], c.radius, c.from, c.sweep], *sure)
    };
    SizeLines {
        lines: its.lines.iter().map(line).collect(),
        arcs: its.arcs.iter().map(arc).collect(),
        ends: its
            .ends
            .iter()
            .map(|(_, [a, b])| [a[0], a[1], b[0], b[1]])
            .collect(),
    }
}

/// A small square is read as a letter by its form, as is a hole. A word has more signs.
const SIGNS: usize = 3;

/// What stands on a picture and says nothing: the ink that is in nothing that was read, and texts of a few signs that are in no size.
fn unexplained(page: &Page, sizes: &Sizes) -> Vec<[f64; 4]> {
    // Nobody builds from the colors of a picture without them, and a sheet in one color says it of each line (one_width.rs).
    if !(page.by_color || page.without_colors || page.alone_in_color) {
        return Vec::new();
    }
    let mut out = page.unexplained.clone();
    if page.scanned {
        let few = sizes
            .left
            .iter()
            .filter(|l| l.text.chars().count() <= SIGNS);
        out.extend(few.map(|l| {
            let of = |k: usize, pick: fn(f64, f64) -> f64, from: f64| {
                l.corners.iter().map(|p| p[k]).fold(from, pick)
            };
            let (low, high) = (f64::INFINITY, f64::NEG_INFINITY);
            [
                of(0, f64::min, low),
                of(1, f64::min, low),
                of(0, f64::max, high),
                of(1, f64::max, high),
            ]
        }));
    }
    out
}

/// Only when it holds without a question.
pub fn general(sizes: &Sizes) -> Option<Value> {
    let g = Some(&sizes.general).filter(|g| g.sure())?;
    let rule = |r: &Rule| {
        let (of, places) = match r.of {
            For::All => ("all", None),
            For::Decimals(places) => ("decimals", places),
            For::Fractions => ("fraction", None),
            For::Angles => ("angle", None),
        };
        json!({"for": of, "places": places, "upper": r.tolerance.upper, "lower": r.tolerance.lower})
    };
    let rules: Vec<Value> = match g.standard {
        Some(_) => Vec::new(),
        None => g.rules.iter().map(rule).collect(),
    };
    let text = short(&g.text, 500);
    Some(json!({"from": "drawing", "text": text, "standard": g.standard, "rules": rules}))
}

/// Why it is not clear, in the words of the drawing: each size says so, because nobody knows which ones it is for.
pub fn general_open(sizes: &Sizes) -> Option<String> {
    let one = |q: &Question| format!("\"{}\": {}", q.text, q.why);
    let all: Vec<String> = sizes.general.questions.iter().map(one).collect();
    (!all.is_empty()).then(|| all.join("; "))
}

pub fn title(t: &Title, scale: Option<&String>) -> Value {
    let cut = |text: Option<&String>| text.map(|t| short(t, 200)).filter(|t| !t.is_empty());
    json!({
        "part_name": cut(t.part_name.text.as_ref()),
        "drawing_number": cut(t.drawing_number.text.as_ref()),
        "revision": cut(t.revision.text.as_ref()),
        "material": cut(t.material.text.as_ref()),
        "scale": cut(scale),
    })
}

/// The known length of the file: the longest one that fits the scale, or a level line of the page as long as the scale says.
/// `per_point`: how long a point of the page is on the part.
pub fn known(list: &[Value], per_point: f64, page: &Page) -> Value {
    let long = |d: &Value| -> Option<(f64, Value)> {
        let [a, b]: [[f64; 2]; 2] = serde_json::from_value(d.get("points")?.clone()).ok()?;
        let (value, long) = (d.get("value")?.as_f64()?, far([a, b]));
        let fits = d["kind"] == "length" && (long * per_point / value - 1.0).abs() < 0.01;
        let text = short(d["text"].as_str()?, 80);
        fits.then(|| {
            let known = json!({"from": a, "to": b, "distance": value, "text": text});
            (long, known)
        })
    };
    let longest = list.iter().filter_map(long);
    let longest = longest.max_by(|a, b| a.0.total_cmp(&b.0));
    longest.map_or_else(
        || {
            let at = |part: f64| [place(page.width * part), place(page.height / 2.0)];
            let (from, to) = (at(0.1), at(0.9));
            let distance = round(far([from, to]) * per_point, 5);
            json!({"from": from, "to": to, "distance": distance, "text": distance.to_string()})
        },
        |l| l.1,
    )
}

/// A row of the report about the whole sheet.
#[derive(Clone, Debug)]
pub struct About {
    /// The row, and what stands behind it.
    pub row: [String; 2],
    /// It was taken by the importer itself, and can be wrong. Then the name says CHECK, and the first line gives the row as the reason.
    /// Else the row is a fact that the drawing says, and does neither.
    pub is_assumed: bool,
}

impl About {
    pub fn assumed(row: [String; 2]) -> Self {
        let is_assumed = true;
        About { row, is_assumed }
    }

    pub fn fact(row: [String; 2]) -> Self {
        let is_assumed = false;
        About { row, is_assumed }
    }
}

/// What is taken for the whole sheet although not all on it agrees or says so in words: the rows of the report, and what stands behind each.
pub fn assumed(page: &Page, sizes: &Sizes, choice: Option<&Choice>) -> Vec<[String; 2]> {
    let mut about = Vec::new();
    let scale = &sizes.scale;
    // When it fits the lines in the other unit, the unit is what is wrong, and that is said.
    let plain = choice.map_or(scale, |c| &c.plain.scale);
    if [scale, plain].iter().all(|s| s.state == State::Differ) {
        let said = scale.said.as_deref().unwrap_or_default();
        about.push([
            format!("The scale {said} does not fit the lines: the sizes were used"),
            "The scale in the title block is another one than that of the lines.".into(),
        ]);
    }
    if let Some(which) = page.projection().filter(|_| page.projection_is_drawn()) {
        about.push([
            format!("Assumed: {which}-angle projection, from the symbol on the sheet"),
            "No word on the sheet names it. If the symbol is wrong, the part is mirrored.".into(),
        ]);
    }
    about
}

/// One quiet row: why no size has the general tolerance. A note says so, and nothing is assumed.
pub fn basic(sizes: &Sizes) -> Option<[String; 2]> {
    let note = sizes.general.basic.as_ref()?;
    let text = &sizes.general.text;
    let row = match text.is_empty() {
        true => "Sizes without a tolerance are basic: a note says so".into(),
        false => format!(
            "No size has \"{}\": a note calls them basic",
            short(text, 24)
        ),
    };
    let more = format!(
        "The drawing says \"{note}\". So a size without a tolerance of its own is an exact one, and gets none{}.{}",
        match text.is_empty() {
            true => String::new(),
            false => format!(", also not \"{}\"", short(text, 120)),
        },
        match &sizes.general.angles[..] {
            [] => String::new(),
            all => format!(
                " For angles it is not clear, so no angle is called so: \"{}\".",
                short(&all.join("; "), 120)
            ),
        }
    );
    Some([row, more])
}
