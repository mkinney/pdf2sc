//! A threaded hole seen only from the side (#105) built to a 3D solid, snapshotted, and verified by `agree` (`look::unlike`).
//! Original code.

use crate::edges::Skin;
use crate::model::features;
use crate::shot::shots;
use crate::solid::Solid;
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::look_odd::agree;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::Part;
use pdf2sc_plugin::table;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// Kind, text, value and marks.
type Size<'a> = (&'a str, &'a str, Option<f64>, Vec<[f64; 2]>);

/// `middles`: the upper and the lower end of the middle lines.
fn slanted_file(radii: &[f64], note: &str, placed: bool, middles: Option<[f64; 2]>) -> File {
    slanted_at(radii, note, placed, middles, |at| at)
}

fn slanted_at(
    radii: &[f64],
    note: &str,
    placed: bool,
    middles: Option<[f64; 2]>,
    to: impl Fn(f64) -> f64,
) -> File {
    let solid = [
        [130.0, 150.0, 220.0, 150.0],
        [220.0, 150.0, 220.0, 210.0],
        [220.0, 210.0, 100.0, 210.0],
        [100.0, 210.0, 130.0, 150.0],
        [440.0, 150.0, 470.0, 150.0],
        [470.0, 150.0, 470.0, 210.0],
        [470.0, 210.0, 440.0, 210.0],
        [440.0, 210.0, 440.0, 150.0],
    ];
    let mut dashed = Vec::new();
    for &r in radii {
        dashed.extend([-r, r].map(|o| [175.0 + o, 150.0, 175.0 + o, 210.0]));
        dashed.extend([-r, r].map(|o| [455.0 + o, 150.0, 455.0 + o, 210.0]));
    }
    let mut groups = vec![
        json!({"width": 1.4, "dash": "none", "lines": solid, "arcs": []}),
        json!({"width": 0.7, "dash": "dash", "lines": dashed, "arcs": []}),
    ];
    if let Some([y0, y1]) = middles {
        groups.push(json!({"width": 0.5, "dash": "chain", "lines": [[175.0, y0, 175.0, y1], [455.0, y0, 455.0, y1]], "arcs": []}));
    }
    let mut raw_dims = vec![
        (
            "length",
            "40",
            Some(40.0),
            vec![[100.0, 300.0], [220.0, 300.0]],
        ),
        (
            "length",
            "30",
            Some(30.0),
            vec![[130.0, 280.0], [220.0, 280.0]],
        ),
        (
            "length",
            "20",
            Some(20.0),
            vec![[80.0, 150.0], [80.0, 210.0]],
        ),
        (
            "length",
            "10",
            Some(10.0),
            vec![[440.0, 300.0], [470.0, 300.0]],
        ),
    ];
    if placed {
        raw_dims.push((
            "length",
            "25",
            Some(25.0),
            vec![[100.0, 130.0], [175.0, 130.0]],
        ));
        raw_dims.push((
            "length",
            "5",
            Some(5.0),
            vec![[440.0, 130.0], [455.0, 130.0]],
        ));
    }
    raw_dims.push(("note", note, None, vec![[175.0, 150.0]]));
    file_of(groups, raw_dims, to)
}

/// A sheet with these lines and sizes; the first size gives the scale. `to`: where a place along x or y comes to stand.
fn file_of(mut groups: Vec<Value>, sizes: Vec<Size>, to: impl Fn(f64) -> f64) -> File {
    let mut base: Value = serde_json::from_str(include_str!(
        "../../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap();
    let model = base["dimensions"][0].clone();
    let ends = sizes[0].3.iter().map(|p| p.map(&to)).collect::<Vec<_>>();
    let (long, said) = (sizes[0].2, sizes[0].1);
    base["drawing"]["scale"] =
        json!({"from": ends[0], "to": ends[1], "distance": long, "text": said});
    for line in groups
        .iter_mut()
        .flat_map(|g| g["lines"].as_array_mut().unwrap())
    {
        for at in line.as_array_mut().unwrap() {
            *at = json!(to(at.as_f64().unwrap()));
        }
    }
    let dims: Vec<Value> = sizes
        .into_iter()
        .enumerate()
        .map(|(i, (k, t, v, pts))| {
            let mut d = model.clone();
            let unit = if k == "note" {
                Value::Null
            } else {
                json!("mm")
            };
            let about = if k == "note" {
                json!("thread")
            } else {
                Value::Null
            };
            for (key, val) in [
                ("id", json!(format!("d{}", i + 1))),
                ("key", json!(format!("{:016x}", i + 1))),
                ("kind", json!(k)),
                ("text", json!(t)),
                ("value", json!(v)),
                ("unit", unit),
                (
                    "points",
                    json!(pts.iter().map(|p| p.map(&to)).collect::<Vec<_>>()),
                ),
                ("about", about),
            ] {
                d[key] = val;
            }
            d
        })
        .collect();
    base["drawing"]["lines"] = json!(groups);
    base["drawing"]["title_block"]["scale"] = json!(null);
    base["dimensions"] = json!(dims);
    read(base.to_string().as_bytes()).ok().unwrap()
}

fn build_and_verify(file: File) -> Solid {
    let (solid, odd) = looked_at(file);
    odd.expect("looks like drawing");
    solid
}

/// The built part, and what is not as on its drawing.
fn looked_at(file: File) -> (Solid, Result<(), String>) {
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let plan = match &kept.part {
        Part::Can(plan) => plan,
        Part::Cannot(why) => panic!("expected buildable part, got: {why:?}"),
    };
    let mut needed: BTreeSet<usize> = plan
        .steps
        .iter()
        .flat_map(|s| sizes_in(&s.1.to_string()).collect::<Vec<_>>())
        .collect();
    needed.extend(&plan.sizes);
    let mut values = vec![f64::NAN; rows.len()];
    for i in needed {
        values[i] = rows[i].call.as_ref().and_then(|c| c.value).unwrap();
    }
    let feats = features(&plan.steps, &values).expect("features");
    let solid = Solid::new(&feats).expect("solid");
    let shots = shots(&solid, &plan.sheet).expect("shots");
    let odd = agree(&plan.sheet, &shots, (1.0, "mm"), None);
    (
        solid,
        odd.map(|(odd, _)| assert!(odd.is_none())).map_err(|e| e.0),
    )
}

#[test]
fn side_threaded_hole_builds_right_volume_and_matches_snapshots() {
    let expected = 7000.0 - PI * 2.5 * 2.5 * 20.0;
    for (radii, middles) in [
        (&[7.5][..], None),
        (&[9.0][..], None),
        (&[7.5, 9.0][..], Some([145.0, 215.0])),
        // Within the view, so that they are compared with the part.
        (&[7.5][..], Some([152.0, 208.0])),
    ] {
        let solid = build_and_verify(slanted_file(radii, "M6 THRU", true, middles));
        assert!((solid.volume() / expected - 1.0).abs() < 1e-3, "{radii:?}");
        let ends = Skin::new(&solid).ends().expect("bbox");
        let dims = [0, 1, 2].map(|k| ends[1][k] - ends[0][k]);
        assert!(
            (dims[0] - 40.0).abs() < 1e-6
                && (dims[1] - 10.0).abs() < 1e-6
                && (dims[2] - 20.0).abs() < 1e-6,
            "{dims:?}"
        );
    }
}

#[test]
fn side_threaded_hole_without_places_assumes_and_verifies_solid() {
    let mut file = slanted_file(&[7.5], "M6 THRU", false, None);
    file.unread = Some(Vec::new());
    assert_eq!(assume(&mut file, true).expect("assumed").len(), 2);
    let solid = build_and_verify(file);
    assert!((solid.volume() / (7000.0 - PI * 2.5 * 2.5 * 20.0) - 1.0).abs() < 1e-3);
}

/// A pin of 20 x 40 mm with a hole of 5 mm across it, and the 20 without its Ø. Its walls answer how deep the front view goes, so a
/// square bar is planned; the middle line of the pin says that this is wrong.
#[test]
fn the_middle_line_of_a_round_that_was_not_built_is_not_the_one_of_a_side_hole() {
    let box_of = |x: f64| {
        let (r, low) = (x + 60.0, 270.0);
        [
            [x, 150.0, r, 150.0],
            [r, 150.0, r, low],
            [r, low, x, low],
            [x, low, x, 150.0],
        ]
    };
    let solid = [box_of(100.0), box_of(300.0)].concat();
    let whole = [130.0, 210.0, 7.5, 0.0, 360.0];
    let walls = [[300.0, 202.5, 360.0, 202.5], [300.0, 217.5, 360.0, 217.5]];
    let middles = [[130.0, 152.0, 130.0, 268.0], [330.0, 152.0, 330.0, 268.0]];
    let groups = |middles: &[[f64; 4]]| {
        vec![
            json!({"width": 1.4, "dash": "none", "lines": solid, "arcs": [whole]}),
            json!({"width": 0.7, "dash": "dash", "lines": walls, "arcs": []}),
            json!({"width": 0.5, "dash": "chain", "lines": middles, "arcs": []}),
        ]
    };
    let sizes = || -> Vec<Size> {
        let round = vec![[137.5, 210.0], [130.0, 217.5], [122.5, 210.0]];
        vec![
            (
                "length",
                "40",
                Some(40.0),
                vec![[80.0, 150.0], [80.0, 270.0]],
            ),
            (
                "length",
                "20",
                Some(20.0),
                vec![[100.0, 300.0], [160.0, 300.0]],
            ),
            (
                "length",
                "20",
                Some(20.0),
                vec![[300.0, 300.0], [360.0, 300.0]],
            ),
            (
                "length",
                "10",
                Some(10.0),
                vec![[100.0, 130.0], [130.0, 130.0]],
            ),
            (
                "length",
                "20",
                Some(20.0),
                vec![[180.0, 150.0], [180.0, 210.0]],
            ),
            ("diameter", "Ø5", Some(5.0), round),
        ]
    };
    // Without that line it is the square bar.
    let (solid, odd) = looked_at(file_of(groups(&[]), sizes(), |at| at));
    assert_eq!(odd, Ok(()));
    assert!(solid.volume() > 15000.0);
    let (_, odd) = looked_at(file_of(groups(&middles), sizes(), |at| at));
    let why = odd.expect_err("a round that was not built");
    assert!(
        why.contains("a middle line where the part has no round"),
        "{why}"
    );
}

/// The same part at 1:2, its places rounded as a file does: a size to the middle of the hole is compared with the built one.
#[test]
fn a_small_sheet_with_rounded_places_is_no_other_part() {
    let half = 72.0 / 25.4 / 2.0 / 3.0;
    for shift in [0.0, 0.003, 0.007, 0.011] {
        let to = |at: f64| ((at * half + shift) / 0.02).round() * 0.02;
        let solid = build_and_verify(slanted_at(&[7.5], "M6 THRU", true, None, to));
        assert!((solid.volume() / (7000.0 - PI * 2.5 * 2.5 * 20.0) - 1.0).abs() < 1e-3);
    }
}
