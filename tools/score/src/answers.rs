//! What the answers are worth that a person can give today (#301): a drawing whose truth is only the part itself, and not what stands where
//! on the sheet, is opened with each answer of a list. The judge knows the part and says which answer gave it: who reads the drawing
//! knows that answer too. Nothing here knows what is right.
//! Provenance: original code on the public interface of plugin/importer.

use crate::add;
use pdf2sc_importer::Want;
use pdf2sc_importer::score::{Truth, from_pdf};
use pdf2sc_plugin::file::{File, Projection};
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::sizes::Unit;
use serde_json::{Value, json};

/// A sheet with more shapes than this has no list of its views to choose from: the largest of them count.
const SHAPES: usize = 7;
/// So many views has a part at most here.
const VIEWS: u32 = 4;

/// One answer: which projection; which shapes of the sheet are the views, by their place in the list of the largest ones; how long the part
/// is in its three ways, in mm, for a shape that can have two of these sides; and how deep holes of a diameter are.
struct Said {
    projection: Option<Projection>,
    views: u32,
    long: Vec<f64>,
    deep: Vec<[f64; 2]>,
}

/// Two sides of a shape have the lengths of two sides of the part when they are as long to each other, within this share.
const ALIKE: f64 = 0.01;

impl Said {
    fn lengths(&self, file: &mut File, shapes: &[[f64; 4]]) {
        let unit = unit_of(file);
        let pairs: Vec<[f64; 2]> = (0..self.long.len())
            .flat_map(|i| (0..self.long.len()).map(move |j| (i, j)))
            .filter(|(i, j)| i != j)
            .map(|(i, j)| [self.long[i], self.long[j]])
            .collect();
        for &[x0, y0, x1, y1] in shapes {
            let is = |[a, b]: &[f64; 2]| ((x1 - x0) / (y1 - y0) * b / a - 1.0).abs() < ALIKE;
            if let Some([a, b]) = pairs.iter().copied().find(is) {
                add::ends(file, [x0, y0, x1, y1], [Some(a), Some(b)], unit);
            }
        }
    }
}

fn unit_of(file: &File) -> &'static str {
    match file.drawing.unit {
        Some(pdf2sc_plugin::file::Unit::Inch) => "inch",
        _ => "mm",
    }
}

impl Truth for Said {
    fn file(&self, file: &mut File) {
        if self.projection.is_some() {
            *file.drawing.projection = self.projection;
        }
        let unit = unit_of(file);
        for [wide, deep] in &self.deep {
            if let Some(i) = add::of_width(file, *wide, unit) {
                add::depth(file, i, *deep, unit);
            }
        }
        if self.views == 0 && self.long.is_empty() {
            return;
        }
        let Some(found) = Sketches::new(file, false) else {
            return;
        };
        let size = |b: [f64; 4]| (b[2] - b[0]) * (b[3] - b[1]);
        let mut all = found.outlines();
        all.sort_by(|a, b| size(b.bounds).total_cmp(&size(a.bounds)));
        let largest: Vec<[f64; 4]> = all.iter().take(SHAPES).map(|o| o.bounds).collect();
        self.lengths(file, &largest);
        let is_in = |i: usize| i < SHAPES && self.views >> i & 1 == 1;
        let some = all.iter().enumerate().filter(|(i, _)| is_in(*i));
        file.picked = some.map(|(_, o)| o.number).collect();
    }
}

/// Each set of one to four of the shapes.
fn sets() -> impl Iterator<Item = u32> {
    (1..1u32 << SHAPES).filter(|set| set.count_ones() <= VIEWS)
}

/// `{"name", "pdf", "answers": [{"projection", "unit", "thickness", "long": [], "deep": [[]], "views": true}]}`: how each of them ended. With `views`, each set of
/// shapes is an answer of its own.
pub fn sheet(job: &Value) -> Value {
    let Some(bytes) = job["pdf"].as_str().and_then(|p| std::fs::read(p).ok()) else {
        return json!({"name": job["name"], "fault": "no file"});
    };
    let each = job["answers"].as_array().into_iter().flatten().map(|one| {
        let unit = match one["unit"].as_str() {
            Some("inch") => Some(Unit::Inch),
            Some("mm") => Some(Unit::Mm),
            _ => None,
        };
        let mut want = Want {
            unit,
            ..Want::default()
        };
        want.answers.thickness = one["thickness"].as_f64();
        let projection = match one["projection"].as_str() {
            Some("first") => Some(Projection::First),
            Some("third") => Some(Projection::Third),
            _ => None,
        };
        let numbers = |v: &Value| -> Vec<f64> {
            let all = v.as_array().into_iter().flatten();
            all.filter_map(Value::as_f64).collect()
        };
        let long = numbers(&one["long"]);
        let deep = one["deep"].as_array().into_iter().flatten().map(numbers);
        let deep: Vec<[f64; 2]> = deep.filter_map(|d| d.try_into().ok()).collect();
        let sets: Vec<u32> = match one["views"] == true {
            true => sets().collect(),
            false => vec![0],
        };
        let mut out: Vec<Value> = Vec::new();
        for views in sets {
            let (long, deep) = (long.clone(), deep.clone());
            let said = Said {
                projection,
                views,
                long,
                deep,
            };
            let end = crate::truth::ended(from_pdf(bytes.clone(), want, &said));
            if !out.contains(&end) {
                out.push(end);
            }
        }
        json!(out)
    });
    json!({"name": job["name"], "ends": each.collect::<Vec<_>>()})
}
