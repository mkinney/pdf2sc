//! The lines of the sizes in the pen of the edges (#361): the sure ones are not in the sketch of a view, the doubtful ones are there for
//! construction, and both are counted. The sheet is made up. Original code.

mod common;

use common::{draw, rectangle, sheet, size};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::size_lines::{Counted, SizeLines};
use pdf2sc_plugin::sketches::Sketches;
use serde_json::Value;

/// How many real lines and how many for construction the sketch of a rectangle has, and what was counted. `of_sizes`: which of its
/// four sides are taken for lines of sizes, and is each one sure?
fn drawn(of_sizes: &[(usize, bool)]) -> Option<(usize, usize, Counted)> {
    let sides = rectangle(100.0, 100.0, 500.0, 340.0);
    let mut file = sheet();
    draw(&mut file, 1.4, "none", &sides, &[]);
    let wide = [[100.0, 380.0], [500.0, 380.0]];
    size(&mut file, "length", 100.0, &wide, None);
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.size_lines = SizeLines {
        lines: of_sizes
            .iter()
            .map(|(i, sure)| (sides[*i], *sure))
            .collect(),
        ..SizeLines::default()
    };
    let all = Sketches::new(&file, false)?;
    let (features, _) = all.features(1);
    let curves = features[0]["sketch"]["curves"].as_array().unwrap();
    let helps = |c: &&Value| c["construction"] == true;
    let helping = curves.iter().filter(helps).count();
    Some((curves.len() - helping, helping, all.of_sizes))
}

fn counted(left_out: usize, doubtful: usize) -> Counted {
    Counted { left_out, doubtful }
}

#[test]
fn a_doubtful_side_is_for_construction_and_is_counted() {
    assert_eq!(drawn(&[]), Some((4, 0, counted(0, 0))));
    // The view stays, although only this line closes it: a stamp over an edge does not hide a view.
    assert_eq!(drawn(&[(0, false)]), Some((3, 1, counted(0, 1))));
}

#[test]
fn lines_of_sizes_are_no_view() {
    assert_eq!(drawn(&[(0, true), (1, true), (2, true), (3, true)]), None);
    // Two sides and two that are in doubt are too little.
    assert_eq!(drawn(&[(0, false), (1, false)]), None);
}

/// The extension line of another view can cross this one along a side of it. The side has its own line, and that is an edge.
#[test]
fn an_edge_under_a_longer_line_of_a_size_stays() {
    let sides = rectangle(100.0, 100.0, 500.0, 340.0);
    let long = [500.0, 60.0, 500.0, 420.0];
    let mut file = sheet();
    draw(&mut file, 1.4, "none", &sides, &[]);
    draw(&mut file, 1.4, "none", &[long], &[]);
    let wide = [[100.0, 380.0], [500.0, 380.0]];
    size(&mut file, "length", 100.0, &wide, None);
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.size_lines.lines = vec![(long, true)];
    let all = Sketches::new(&file, false).expect("a view");
    let (features, _) = all.features(1);
    let curves = features[0]["sketch"]["curves"].as_array().unwrap();
    assert_eq!((curves.len(), all.of_sizes), (4, counted(1, 0)));
}
