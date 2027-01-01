//! The sketch of a view carries the sizes of the drawing as dimensions (#359). The sheets are made up, 4 points for a mm.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, Said, across, box_of, down, round};
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::sketches::{Called, Sketches, Told};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const X: f64 = 100.0;
const Y: f64 = 400.0;

/// A place of the part, in mm with y up, on the page.
fn at([x, y]: P) -> P {
    [X + 4.0 * x, Y - 4.0 * y]
}

fn outline(corners: &[P]) -> Vec<L> {
    let next = corners.iter().cycle().skip(1);
    let line = |(a, b): (&P, &P)| {
        let (a, b) = (at(*a), at(*b));
        [a[0], a[1], b[0], b[1]]
    };
    corners.iter().zip(next).map(line).collect()
}

fn wide(value: f64, x0: f64, x1: f64) -> Said {
    across(value, at([x0, 0.0])[0], at([x1, 0.0])[0], Y + 40.0)
}

fn high(value: f64, y0: f64, y1: f64) -> Said {
    down(value, at([0.0, y1])[1], at([0.0, y0])[1], X - 40.0)
}

/// A size with these marks, in mm of the part.
fn marked(kind: &'static str, value: f64, marks: &[P]) -> Said {
    let mut out = across(value, 0.0, 1.0, 0.0);
    out.kind = kind;
    out.points = marks.iter().map(|p| at(*p)).collect();
    out
}

struct Seen {
    told: Told,
    /// Of each view.
    names: Vec<String>,
    sketch: Value,
    params: Vec<Value>,
}

/// The first view with its sizes, which are called size_0, size_1 and so on. `doubtful`: those that are not sure.
fn seen(sheet: &Drawing, doubtful: &[usize]) -> Seen {
    let file = read(sheet.file().to_string().as_bytes()).ok().unwrap();
    let names = (0..sheet.sizes.len()).map(|i| Some(format!("size_{i}")));
    let asked = doubtful.iter().map(|i| (*i, vec!["Is it so?".into()]));
    let called = Called {
        names: names.collect(),
        asked: asked.collect(),
    };
    with(&file, called)
}

fn with(file: &File, called: Called) -> Seen {
    let all = Sketches::new(file, false).unwrap().with_sizes(file, called);
    let (features, params) = all.features(5);
    let name = |f: &Value| f["name"].as_str().unwrap().to_string();
    Seen {
        told: all.told(),
        names: features.iter().map(name).collect(),
        sketch: features[0]["sketch"].clone(),
        params,
    }
}

impl Seen {
    /// The dimensions: type, number, and whether it only measures.
    fn dims(&self) -> Vec<(&str, f64, bool)> {
        let all = self.sketch["constraints"].as_array().unwrap().iter();
        let dims = all.filter(|c| c["id"].as_str().unwrap().starts_with('k'));
        dims.map(|c| {
            let value = (c["value"].as_f64().unwrap() * 1e4).round() / 1e4;
            (c["type"].as_str().unwrap(), value, c["driven"] == true)
        })
        .collect()
    }

    /// How many places are fixed beside the origin. One has to be, or the sketch could slide.
    fn fixed(&self) -> usize {
        let all = self.sketch["points"].as_array().unwrap().iter();
        all.filter(|p| p["fixed"] == true).count() - 1
    }

    fn is_whole(&self) {
        assert_eq!(self.fixed(), 1, "{:?}", self.told.loose);
        assert!(self.told.loose.is_empty(), "{:?}", self.told.loose);
        assert!(self.told.off.is_empty() && self.told.without.is_empty());
        assert_eq!(self.names, ["View 1 (no part)"]);
    }
}

const STEPS: [P; 8] = [
    [0.0, 0.0],
    [84.0, 0.0],
    [84.0, 15.0],
    [52.0, 15.0],
    [52.0, 28.0],
    [22.0, 28.0],
    [22.0, 40.0],
    [0.0, 40.0],
];

/// Three steps with the sizes of all of them, and the whole length, which has this number.
fn steps(whole: f64) -> Drawing {
    Drawing {
        solid: outline(&STEPS),
        sizes: vec![
            wide(22.0, 0.0, 22.0),
            wide(30.0, 22.0, 52.0),
            wide(32.0, 52.0, 84.0),
            high(40.0, 0.0, 40.0),
            high(15.0, 0.0, 15.0),
            high(28.0, 0.0, 28.0),
            wide(whole, 0.0, 84.0),
        ],
        ..Drawing::new()
    }
}

#[test]
fn right_angles_are_held_by_their_sizes() {
    let corners = [
        [0.0, 0.0],
        [80.0, 0.0],
        [80.0, 20.0],
        [35.0, 20.0],
        [35.0, 50.0],
        [0.0, 50.0],
    ];
    let sizes = vec![
        wide(80.0, 0.0, 80.0),
        wide(35.0, 0.0, 35.0),
        high(20.0, 0.0, 20.0),
        high(50.0, 0.0, 50.0),
    ];
    let sheet = Drawing {
        solid: outline(&corners),
        sizes,
        ..Drawing::new()
    };
    let seen = seen(&sheet, &[]);
    seen.is_whole();
    let all = [
        ("distance_x", 80.0, false),
        ("distance_x", 35.0, false),
        ("distance_y", 20.0, false),
        ("distance_y", 50.0, false),
    ];
    assert_eq!(seen.dims(), all);
    // Each number is the size of the same name in Parameters, as in a finished part.
    let says: Vec<_> = seen.params.iter().map(|p| p["expr"].clone()).collect();
    assert_eq!(says, ["size_0", "size_1", "size_2", "size_3"]);
    assert!(seen.params.iter().all(|p| p["model"] == true));
}

#[test]
fn a_slope_has_its_length() {
    let corners = [
        [0.0, 0.0],
        [70.0, 0.0],
        [70.0, 24.0],
        [38.0, 48.0],
        [0.0, 48.0],
    ];
    let sizes = vec![
        wide(70.0, 0.0, 70.0),
        wide(38.0, 0.0, 38.0),
        high(48.0, 0.0, 48.0),
        // Beside the slope, not on it.
        marked("length", 40.0, &[[41.0, 52.0], [73.0, 28.0]]),
    ];
    let sheet = Drawing {
        solid: outline(&corners),
        sizes,
        ..Drawing::new()
    };
    let seen = seen(&sheet, &[]);
    seen.is_whole();
    assert_eq!(seen.dims()[3], ("distance", 40.0, false));
}

#[test]
fn a_size_between_two_slanted_lines_is_square_to_them() {
    // A band of 20 between two edges that go 4 up for 3 to the right.
    let corners = [[0.0, 0.0], [25.0, 0.0], [55.0, 40.0], [30.0, 40.0]];
    let sizes = vec![
        wide(25.0, 0.0, 25.0),
        high(40.0, 0.0, 40.0),
        marked("length", 20.0, &[[15.0, 20.0], [31.0, 8.0]]),
        wide(55.0, 0.0, 55.0),
    ];
    let sheet = Drawing {
        solid: outline(&corners),
        sizes,
        ..Drawing::new()
    };
    let seen = seen(&sheet, &[]);
    assert_eq!(seen.dims()[2], ("point_line_distance", 20.0, false));
    assert!(seen.told.off.is_empty() && seen.told.without.is_empty());
}

#[test]
fn an_angle_is_a_dimension_in_degrees() {
    let top = 36.0 / 60f64.to_radians().tan();
    let corners = [[0.0, 0.0], [80.0, 0.0], [80.0, 36.0], [top, 36.0]];
    let arm = [30.0 * 0.5, 30.0 * 60f64.to_radians().sin()];
    let sizes = vec![
        wide(80.0, 0.0, 80.0),
        high(36.0, 0.0, 36.0),
        marked("angle", 60.0, &[[0.0, 0.0], [30.0, 0.0], arm]),
    ];
    let sheet = Drawing {
        solid: outline(&corners),
        sizes,
        ..Drawing::new()
    };
    let seen = seen(&sheet, &[]);
    seen.is_whole();
    assert_eq!(
        seen.dims()[2],
        ("angle", (60f64.to_radians() * 1e4).round() / 1e4, false)
    );
    assert_eq!(seen.params[2]["unit"], "deg");
}

#[test]
fn a_circle_has_its_diameter_and_its_place() {
    let (c, r) = (at([24.0, 18.0]), 24.0);
    let mut sheet = Drawing {
        solid: box_of(X, Y - 176.0, X + 280.0, Y).to_vec(),
        arcs: vec![[c[0], c[1], r, 0.0, std::f64::consts::TAU]],
        sizes: vec![
            wide(70.0, 0.0, 70.0),
            high(44.0, 0.0, 44.0),
            wide(24.0, 0.0, 24.0),
            high(18.0, 0.0, 18.0),
            round("diameter", 12.0, c, r, [0.3, 2.4, 4.5]),
        ],
        ..Drawing::new()
    };
    let all = seen(&sheet, &[]);
    all.is_whole();
    assert_eq!(all.dims()[4], ("diameter", 12.0, false));
    sheet.sizes[4] = round("radius", 6.0, c, r, [0.3, 2.4, 4.5]);
    assert_eq!(seen(&sheet, &[]).dims()[4], ("radius", 6.0, false));
    // Without its two places the middle stays where it is drawn, and that is said.
    sheet.sizes.drain(2..4);
    let left = seen(&sheet, &[]);
    assert_eq!((left.fixed(), left.told.loose), (2, vec![(1, 1)]));
}

#[test]
fn in_an_open_chain_only_the_place_without_a_size_stays() {
    let mut sheet = steps(84.0);
    sheet.sizes.truncate(6);
    sheet.sizes.remove(2);
    let seen = seen(&sheet, &[]);
    assert_eq!((seen.fixed(), &seen.told.loose), (2, &vec![(1, 1)]));
    assert!(seen.dims().iter().all(|d| !d.2));
}

#[test]
fn a_size_that_follows_only_measures() {
    let all = seen(&steps(84.0), &[]);
    all.is_whole();
    assert_eq!(all.told.follow, [6]);
    assert_eq!(all.dims()[6], ("distance_x", 84.0, true));
    assert_eq!(all.params.len(), 6);
    // Of too many sizes the doubtful one is the one that only measures, wherever it stands.
    let all = seen(&steps(84.0), &[1]);
    assert_eq!(all.told.follow, [1]);
}

#[test]
fn a_size_that_contradicts_the_lines_is_named_and_the_shape_stays() {
    let seen = seen(&steps(88.0), &[]);
    let off: Vec<_> = seen.told.off.iter().map(|o| (o.size, o.now)).collect();
    assert_eq!(off.len(), 1);
    assert!(off[0].0 == 6 && (off[0].1 - 84.0).abs() < 1e-6, "{off:?}");
    // It shows what the sketch has, never 88 as if that were so.
    assert_eq!(seen.dims()[6], ("distance_x", 84.0, true));
    let its = seen.sketch["constraints"].as_array().unwrap().last();
    assert_eq!(its.unwrap()["driven_param"], "check_this_d7");
}

#[test]
fn a_doubtful_size_says_so_at_the_dimension_too() {
    let mut sheet = steps(84.0);
    sheet.sizes.pop();
    let seen = seen(&sheet, &[0]);
    let marked = |p: &&Value| p["name"].as_str().unwrap().starts_with("check_this_");
    let marked: Vec<&Value> = seen.params.iter().filter(marked).collect();
    assert_eq!(marked.len(), 1);
    assert_eq!(marked[0]["expr"], "size_0");
    assert_eq!(marked[0]["comment"], "?? check this: Is it so?");
}

/// The report says why a size is not in Parameters. Then it moves nothing here either, and its places stay.
#[test]
fn a_size_that_is_not_in_parameters_drives_nothing() {
    let mut sheet = steps(84.0);
    sheet.sizes.pop();
    let file = read(sheet.file().to_string().as_bytes()).ok().unwrap();
    let mut called = Called {
        names: (0..6).map(|i| Some(format!("size_{i}"))).collect(),
        ..Called::default()
    };
    called.names[2] = None;
    let seen = with(&file, called);
    assert_eq!((seen.dims().len(), seen.params.len()), (5, 5));
    assert_eq!(seen.told.loose, [(1, 1)]);
}

/// A shape out of line that is drawn twice as large, with all sizes of its own: it seems to be another part (#360).
#[test]
fn a_view_in_another_scale_gets_no_dimensions_and_its_sizes_are_named() {
    let mut sheet = steps(84.0);
    sheet.solid.extend(box_of(560.0, 100.0, 720.0, 180.0));
    sheet.sizes.push(across(20.0, 560.0, 720.0, 200.0));
    sheet.sizes.push(down(10.0, 100.0, 180.0, 740.0));
    let seen = seen(&sheet, &[]);
    let names = [
        "Part 1, view 1 (no part)",
        "?? check this: size of part 2, view 2 (no part)",
    ];
    assert_eq!(seen.names, names);
    let mut without = seen.told.without.clone();
    without.sort();
    assert_eq!(without, [7, 8]);
    assert_eq!(seen.told.there, 7);
}

#[test]
fn each_dimension_has_its_own_number_and_a_place_for_its_text() {
    let seen = seen(&steps(84.0), &[]);
    let all = seen.sketch["constraints"].as_array().unwrap();
    let ids: BTreeSet<&str> = all.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), all.len());
    let dims = all.iter().filter(|c| c["value"].is_number());
    for one in dims {
        let text = &one["text"];
        assert!(text[0].is_number() && text[1].is_number(), "{one}");
        // Beside the outline, 10 mm away from it, as on the sheet.
        assert!(text[1].as_f64().unwrap().abs() > 5.0, "{one}");
    }
    assert_ne!(seen.params[0], json!(null));
}
