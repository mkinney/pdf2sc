//! What the check could not ask is handed on as a mark and never passed over in silence: a size in a detail that could not
//! be laid, and dashes that a section draws and the part has not ("Left for later" 1 and 2 of issue #319).
//! Provenance: original code, on cases that tools/truth.py wrote from the made-up sheets of this repository.

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::draw::{cut_open, draw};
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Cut, Given, Stroke};
use pdf2sc_check::ink::{ink, thick_width};
use pdf2sc_check::laid::lay;
use pdf2sc_check::told::read;
use pdf2sc_check::verdict::State;

fn case(name: &str) -> Given {
    let path = format!("{}/tests/cases/{name}.case", env!("CARGO_MANIFEST_DIR"));
    read(&std::fs::read_to_string(path).unwrap()).unwrap().given
}

fn view(given: &Given, is: fn(&Cut) -> bool) -> usize {
    given.views.iter().position(|v| is(&v.cut)).unwrap()
}

fn dashed(path: Path) -> Stroke {
    Stroke {
        path,
        width: 0.5,
        dash: vec![4.0, 2.0],
    }
}

#[test]
fn a_size_in_a_detail_that_could_not_be_laid_is_marked() {
    let mut given = case("bracket-detail-0");
    assert_eq!(check(&given, &Fine::default()).state(), State::Fits);
    let detail = view(&given, |c| *c == Cut::Detail);
    let area = given.views[detail].area;
    given.strokes.retain(|s| {
        let p = s.path.at(0.5);
        p[0] < area.left || p[0] > area.right || p[1] < area.top || p[1] > area.bottom
    });
    let verdict = check(&given, &Fine::default());
    let its: Vec<usize> = (0..given.sizes.len())
        .filter(|&n| given.sizes[n].view == detail)
        .collect();
    assert!(!its.is_empty());
    for size in its {
        assert!(verdict.marked_at(size), "{:?}", verdict.findings);
    }
    assert_eq!(verdict.state(), State::Marked);
    let said = words(&given, &verdict).join(" ");
    assert!(
        said.contains("stands in a view that could not be compared"),
        "{said}"
    );
}

#[test]
fn dashes_of_a_section_that_the_part_has_not_are_marked() {
    let mut given = case("block-section-0");
    assert_eq!(check(&given, &Fine::default()).state(), State::Fits);
    let section = view(&given, |c| matches!(c, Cut::Section { .. }));
    let area = given.views[section].area;
    let y = area.top + 0.37 * (area.bottom - area.top);
    given.strokes.push(dashed(Path::Line {
        a: [area.left + 5.0, y],
        b: [area.right - 5.0, y],
    }));
    let verdict = check(&given, &Fine::default());
    assert_eq!(verdict.state(), State::Marked, "{:?}", verdict.findings);
    let said = words(&given, &verdict).join(" ");
    assert!(
        said.contains("dashed line that the part does not have"),
        "{said}"
    );
}

/// A section whose dashes lie where the part has a line gets no mark for them.
#[test]
fn dashes_of_a_section_that_the_part_has_are_right() {
    let mut given = case("block-section-0");
    let section = view(&given, |c| matches!(c, Cut::Section { .. }));
    let look = given.views[section];
    let Cut::Section { at } = look.cut else {
        unreachable!()
    };
    let solid = given.part.made(&given.values());
    let drawn = draw(&cut_open(&solid, &look.frame, at), &look.frame);
    let (thick, _) = thick_width(&given.strokes, &given.views);
    let ink = ink(&given.strokes, &given.sizes, &look, thick);
    let laid = lay(&drawn.pieces, &ink, &look, &Fine::default()).unwrap();
    for piece in &drawn.pieces {
        let paths = look.paths(laid.at, &piece.path);
        given.strokes.extend(paths.into_iter().map(dashed));
    }
    assert_eq!(check(&given, &Fine::default()).state(), State::Fits);
}
