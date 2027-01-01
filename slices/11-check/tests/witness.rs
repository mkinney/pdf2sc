//! Witnesses of the check as a whole, on cases that tools/truth.py wrote from made-up sheets (tests/cases): a right sheet
//! fits without a word; a fault is said in plain words; and no part that was broken on purpose passes without a mark.
//! Provenance: original code. The cases come from the made-up sheets of this repository (tests/sheets), seed 0.

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::damage::{damaged, latent, wrong_sizes};
use pdf2sc_check::dashes::put_together;
use pdf2sc_check::given::{Place, Stroke};
use pdf2sc_check::ink::{one_pen, thick_width};
use pdf2sc_check::same::same;
use pdf2sc_check::told::{Case, read};
use pdf2sc_check::trial::{Broken, wrong_parts};
use pdf2sc_check::verdict::State;

fn case(name: &str) -> Case {
    let path = format!("{}/tests/cases/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut text = std::fs::read_to_string(format!("{path}.case")).unwrap();
    // A sheet with very many dashes: the strokes of its round view are a file of their own.
    text += &std::fs::read_to_string(format!("{path}-round-view.strokes")).unwrap_or_default();
    read(&text).unwrap()
}

const PARTS: [&str; 12] = [
    "block", "bracket", "bushing", "clamp", "cover", "flange", "pin", "plate", "shaft", "slotted",
    "step", "washer",
];

fn verdict_of(case: &Case) -> (State, String) {
    let verdict = check(&case.given, &Fine::default());
    (verdict.state(), words(&case.given, &verdict).join(" "))
}

#[test]
fn a_right_sheet_fits_without_a_word() {
    for part in PARTS {
        let (state, said) = verdict_of(&case(&format!("{part}-tidy-0")));
        assert_eq!(state, State::Fits, "{part}: {said}");
    }
    for other in ["block-section-0", "bracket-detail-0"] {
        let (state, said) = verdict_of(&case(other));
        assert_eq!(state, State::Fits, "{other}: {said}");
    }
}

/// The ticks of this sheet are 19 points long and as thick as its edges: they stand aslant at the ends of thin lines.
#[test]
fn a_long_tick_of_an_arrow_is_no_edge() {
    let (state, said) = verdict_of(&case("plate-large-arrows-1"));
    assert_eq!(state, State::Fits, "{said}");
}

/// The lines of the sizes are drawn with the pen of the edges, and only the frame is thinner. A right part gets a mark that
/// says so, and no question; a broken one is not passed over for it.
#[test]
fn a_sheet_of_one_pen_is_marked_and_not_asked() {
    let case = case("block-one-pen-0");
    let (state, said) = verdict_of(&case);
    assert_eq!(state, State::Marked, "{said}");
    assert!(said.contains("one width of line"), "{said}");
    for broken in faults(&case, &[wrong_parts, wrong_sizes]) {
        let state = check(&broken.given, &Fine::default()).state();
        assert_ne!(state, State::Fits, "{} | {}", broken.kind, broken.about);
    }
}

/// The same with each dash as a line of its own, and nearly as wide as the edges. The flange has crosses that lie on its middle lines and
/// touch the round through its holes; the washer has no length whose line could tell the pen of the sizes. A right part is no question.
#[test]
fn dashes_of_their_own_in_the_pen_of_the_sizes_are_no_question() {
    for name in ["block", "flange", "washer"] {
        let seed = if name == "flange" { 2 } else { 0 };
        let case = case(&format!("{name}-one-pen-strokes-{seed}"));
        let (state, said) = verdict_of(&case);
        assert_ne!(state, State::Asked, "{name}: {said}");
        for broken in faults(&case, &[wrong_parts, wrong_sizes]) {
            let state = check(&broken.given, &Fine::default()).state();
            let truth = case.given.part.made(&case.given.values());
            let part = broken.given.part.made(&broken.given.values());
            let about = format!("{name}: {} | {}", broken.kind, broken.about);
            assert!(
                state != State::Fits || same(&truth, &part, 1e-3 / 25.4),
                "{about}"
            );
        }
    }
}

/// The importer gives the diameters of a washer as two ends across the round, and the one length has its arrows outside of its
/// dimension line. Each of the three sizes still says that it has the pen of the edges.
#[test]
fn a_size_across_a_round_or_with_its_arrows_outside_tells_the_pen() {
    let mut case = case("washer-one-pen-strokes-0");
    for size in &mut case.given.sizes {
        if let Place::Round {
            middle: [x, y],
            radius,
        } = size.place
        {
            let (from, to) = ([x, y - radius], [x, y + radius]);
            size.place = Place::Between {
                from,
                to,
                line: [from, to],
            };
        }
    }
    let (state, said) = verdict_of(&case);
    assert_ne!(state, State::Asked, "{said}");
    let given = &case.given;
    let thick = thick_width(&given.strokes, &given.views).0;
    for size in &given.sizes {
        let one = std::slice::from_ref(size);
        // Without the dashes of the middle lines, which the check has put together before.
        let near = Fine::default().near;
        let (strokes, _) = put_together(given.strokes.clone(), &given.views, thick, near);
        assert!(one_pen(&strokes, one, thick, near), "{size:?}");
        let thinner: Vec<Stroke> = strokes
            .iter()
            .cloned()
            .map(|mut s| {
                s.width = if s.width < thick { 0.5 * thick } else { thick };
                s
            })
            .collect();
        assert!(!one_pen(&thinner, one, thick, near), "{size:?}");
    }
}

#[test]
fn a_sheet_that_must_ask_does() {
    let (state, said) = verdict_of(&case("block-contradicting-0"));
    assert_eq!(state, State::Asked);
    assert!(
        said.contains("do not agree") || said.contains("does not go by"),
        "{said}"
    );
    let (state, said) = verdict_of(&case("block-missing-0"));
    assert_eq!(state, State::Marked);
    assert!(said.contains("No size on the sheet says"), "{said}");
    assert_ne!(verdict_of(&case("flange-table-0")).0, State::Fits);
}

/// A length of a broken view has no line that is as long: only other sizes can speak for it, and none does here.
#[test]
fn a_size_that_nothing_witnesses_is_marked() {
    let (state, said) = verdict_of(&case("block-broken-0"));
    assert_eq!(state, State::Marked);
    assert!(
        said.contains("Nothing but its number says the size"),
        "{said}"
    );
}

fn faults(case: &Case, kinds: &[fn(&pdf2sc_check::given::Given) -> Vec<Broken>]) -> Vec<Broken> {
    kinds.iter().flat_map(|kind| kind(&case.given)).collect()
}

#[test]
fn a_fault_is_said_in_plain_words() {
    let case = case("block-tidy-0");
    let all = faults(&case, &[wrong_parts]);
    let of = |kind: &str| all.iter().find(|b| b.kind == kind).unwrap();
    let says = |b: &Broken| {
        let verdict = check(&b.given, &Fine::default());
        (verdict.state(), words(&b.given, &verdict).join(" "))
    };
    let (state, said) = says(of("a body missing"));
    assert_eq!(state, State::Asked);
    assert!(
        said.contains("view has a circle or an arc that the part does not have"),
        "{said}"
    );
    let (state, said) = says(of("a hole moved"));
    assert_ne!(state, State::Fits, "{said}");
}

/// The gate of the slice: of all the faults that are made from these sheets, none gives a wrong part without a mark.
#[test]
fn no_broken_part_passes_without_a_mark() {
    let mut count = 0;
    for part in PARTS {
        let case = case(&format!("{part}-tidy-0"));
        let truth = case.given.part.made(&case.given.values());
        let near = 1e-3 / if case.unit == "inch" { 25.4 } else { 1.0 };
        for broken in faults(&case, &[wrong_parts, wrong_sizes, damaged, latent]) {
            let right = same(
                &truth,
                &broken.given.part.made(&broken.given.values()),
                near,
            );
            let verdict = check(&broken.given, &Fine::default());
            let state = verdict.state();
            // And where one size was made wrong, no other size says that it is right.
            assert_eq!(
                broken.size.and_then(|size| verdict.others_say(size)),
                None,
                "{part}: {}",
                broken.about
            );
            assert!(
                right || state != State::Fits,
                "{part}: {} | {}",
                broken.kind,
                broken.about
            );
            count += 1;
        }
    }
    assert!(count > 1000, "{count} faults");
}
