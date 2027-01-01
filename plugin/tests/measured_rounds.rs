//! A diameter or a radius that no text gives (#201): only a yes of the person measures it, in the view that it belongs to, and never a
//! circle that can be only a mark. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{draw, set, size};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::measured::measure;
use pdf2sc_plugin::unusable::Unusable;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, TAU};

const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// Kind and value of each size that a yes adds, and what is said of it.
fn measured(file: &mut File) -> Vec<(Kind, f64, String)> {
    let all = measure(file, true).map_err(|why| (why.rule, why.about));
    let all = all.unwrap();
    // One size for equal rounds is not in this list: it is taken as always.
    assert!(assume(file, true).is_ok() && plan_with(file, Which::None).is_ok());
    let one = |t: &pdf2sc_plugin::assume::Taken| {
        let d = &file.dimensions[t.size];
        assert!(d.doubtful);
        (d.kind, d.value.unwrap(), t.whole.clone())
    };
    all.iter().map(one).collect()
}

fn question(mut file: File) -> Stop {
    let before = file.dimensions.len();
    let why = measure(&mut file, true).err().expect("a question");
    assert_eq!(file.dimensions.len(), before);
    why
}

fn says(file: File, words: &str) {
    let about = question(file).about;
    let not = "it was not taken from the lines, because";
    assert!(about.contains(not) && about.contains(words), "{about}");
}

/// A plate of 100 x 60 x 8 mm in one view, 4 points for a mm, with a hole of 10 mm at 15 from the left and from above.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.arcs.push([160.0, 160.0, 20.0, 0.0, TAU]);
    // The line of the first size, so that this is a sheet and not the file of a flat part.
    d.thin.push([100.0, 380.0, 500.0, 380.0]);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(15.0, 100.0, 160.0, 400.0),
        down(15.0, 100.0, 160.0, 30.0),
        round("diameter", 10.0, [160.0, 160.0], 20.0, ALL),
    ]);
    d
}

fn thick(d: &Drawing) -> Value {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

fn marks([x, y]: [f64; 2], r: f64) -> [[f64; 2]; 3] {
    ALL.map(|a| [x + r * a.cos(), y + r * a.sin()])
}

/// The same with these circles of 6 mm. The places of the first one are given.
fn with(circles: &[[f64; 2]]) -> Drawing {
    let mut d = plate();
    d.arcs
        .extend(circles.iter().map(|[x, y]| [*x, *y, 12.0, 0.0, TAU]));
    let [x, y] = circles[0];
    d.sizes.extend([
        across((x - 100.0) / 4.0, 100.0, x, 420.0),
        down((y - 100.0) / 4.0, 100.0, y, 10.0),
    ]);
    d
}

#[test]
fn no_round_is_measured_without_a_yes() {
    let mut file = seen(&thick(&with(&[[300.0, 260.0]])));
    let given = file.dimensions.len();
    let why = assume(&mut file, true).err().expect("a question");
    assert_eq!(why.rule, "a circle without a size");
    assert_eq!(file.dimensions.len(), given);
    let all = measured(&mut file);
    let [(Kind::Diameter, value, whole)] = all.as_slice() else {
        panic!("{} sizes", all.len());
    };
    assert_eq!(*value, 6.0);
    assert!(
        whole.starts_with("No size was read for this diameter, in the front view."),
        "{whole}"
    );
}

#[test]
fn one_measured_size_is_for_all_equal_rounds() {
    let mut file = seen(&thick(&with(&[[300.0, 260.0], [420.0, 200.0]])));
    let all = measured(&mut file);
    let rounds = all.iter().filter(|m| m.0 == Kind::Diameter);
    assert_eq!(rounds.count(), 1);
    // How far the second one is from two edges is the rest.
    assert_eq!(all.len(), 3, "{all:?}");
}

#[test]
fn a_circle_in_another_width_of_line_is_not_measured() {
    let circle = [300.0, 260.0, 12.0, 0.0, TAU];
    let mut d = with(&[[300.0, 260.0]]);
    d.arcs.pop();
    for width in [1.0, 2.0] {
        let mut file = thick(&d);
        draw(&mut file, width, "none", &[], &[circle]);
        assert_eq!(question(seen(&file)).rule, "a circle without a size");
        says(seen(&file), "it can be only a mark");
    }
    // In the width of the edges it is a hole without a size.
    let mut file = thick(&d);
    draw(&mut file, 1.4, "none", &[], &[circle]);
    assert_eq!(measured(&mut seen(&file)).len(), 1);
}

#[test]
fn a_size_for_reference_at_the_round_is_heard() {
    // Two holes of 6 mm that are counted, and one of 6.25 mm that has its size only for reference. It is so near to the others that
    // nobody uses it (reference.rs), and too far from them to be one of them.
    let mut d = with(&[[300.0, 260.0], [420.0, 180.0]]);
    d.sizes.extend([
        round("diameter", 6.0, [300.0, 260.0], 12.0, ALL).times(2),
        across(20.0, 100.0, 180.0, 440.0),
        down(40.0, 100.0, 260.0, 20.0),
    ]);
    d.arcs.push([180.0, 260.0, 12.5, 0.0, TAU]);
    let all = measured(&mut seen(&thick(&d)));
    assert!(all.iter().any(|m| m.0 == Kind::Diameter && m.1 != 6.0));
    let mut json = thick(&d);
    let n = size(
        &mut json,
        "diameter",
        6.25,
        &marks([180.0, 260.0], 12.5),
        None,
    );
    set(
        &mut json["dimensions"][n],
        json!({"role": "reference", "tolerance": null}),
    );
    says(seen(&json), "which is only for reference");
}

/// A block of 80 x 40 x 20 mm from the front, from above and from the right, 3 points for a mm. A hollow with a radius of 35 mm is in
/// its upper edge, 20 points deep: the middle of this arc lies inside the view from above.
fn hollow() -> Drawing {
    let half = (105.0_f64.powi(2) - 85.0_f64.powi(2)).sqrt();
    let (x, y) = (220.0, 65.0);
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, 150.0, x - half, 150.0],
        [x + half, 150.0, 340.0, 150.0],
        [340.0, 150.0, 340.0, 270.0],
        [340.0, 270.0, 100.0, 270.0],
        [100.0, 270.0, 100.0, 150.0],
    ]);
    let from = 85.0_f64.atan2(half);
    d.arcs.push([x, y, 105.0, from, 2.0 * (FRAC_PI_2 - from)]);
    d.solid.extend(box_of(100.0, 40.0, 340.0, 100.0));
    d.solid
        .extend([x - half, x + half].map(|x| [x, 40.0, x, 100.0]));
    d.solid.extend(box_of(440.0, 150.0, 500.0, 270.0));
    d.dashed.push([440.0, 170.0, 500.0, 170.0]);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 400.0),
        // These two say the scale of the view from above.
        down(20.0, 40.0, 100.0, 60.0),
        across((120.0 - half) / 3.0, 100.0, x - half, 20.0),
        across(40.0, 100.0, x, 320.0),
    ]);
    d
}

#[test]
fn an_arc_is_measured_in_its_own_view_wherever_its_middle_lies() {
    let radius = |all: &[(Kind, f64, String)]| {
        let mut its = all.iter().filter(|m| m.0 == Kind::Radius).cloned();
        its.next().expect("a radius")
    };
    let (_, value, whole) = radius(&measured(&mut seen(&hollow().file())));
    assert_eq!(value, 35.0);
    assert!(
        whole.starts_with("No size was read for this radius, in the front view."),
        "{whole}"
    );
    // The view from above is in scale, and the front view is not.
    let mut d = hollow();
    d.sizes[1].value = 47.0;
    says(
        seen(&d.file()),
        "are not drawn in one scale in the front view",
    );
    // What stands at the arc is heard: a dimension line without its number, and a size that could not be used.
    let mut unread = seen(&hollow().file());
    unread.unread = Some(vec![[[115.0, 65.0], [325.0, 65.0]]]);
    says(unread, "the number of a dimension line there");
    let mut unusable = seen(&hollow().file());
    let at = [1.2_f64, 1.5, 1.8].map(|a| [220.0 + 105.0 * a.cos(), 65.0 + 105.0 * a.sin()]);
    unusable.unusable.push(Unusable {
        kind: Kind::Radius,
        text: "R3S".into(),
        value: None,
        points: at.to_vec(),
        corners: None,
    });
    says(unusable, "the size \"R3S\" can be about this");
}

#[test]
fn a_short_arc_says_how_little_it_shows() {
    let all = measured(&mut seen(&hollow().file()));
    let whole = &all.iter().find(|m| m.0 == Kind::Radius).unwrap().2;
    // A length of 35 mm can be off by 0.096 mm there. The arc shows 72 degrees of its circle: 1.7 times as much.
    assert!(whole.contains("35 \u{b1} 0.16 mm"), "{whole}");
}
