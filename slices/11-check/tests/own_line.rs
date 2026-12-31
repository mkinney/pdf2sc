//! The trial rule of #319: when the own line of a size may speak for its number, and the made-up case in which it speaks for a
//! wrong one.
//! Provenance: original code, on cases that tools/truth.py wrote from the made-up sheets of this repository.

use pdf2sc_check::check::check;
use pdf2sc_check::compare::Fine;
use pdf2sc_check::given::{Given, Kind};
use pdf2sc_check::own_line::Known;
use pdf2sc_check::same::same;
use pdf2sc_check::seam::proved_by_line;
use pdf2sc_check::told::read;
use pdf2sc_check::verdict::State;

fn case(name: &str) -> Given {
    let path = format!("{}/tests/cases/{name}.case", env!("CARGO_MANIFEST_DIR"));
    read(&std::fs::read_to_string(path).unwrap()).unwrap().given
}

/// What the rule says about this size, when these are doubted and those have a line that was picked by the number.
fn says(given: &Given, size: usize, doubted: &[usize], by_fit: &[usize]) -> Option<String> {
    let verdict = check(given, &Fine::default());
    let known = Known {
        is_doubted: &|n| n == size || doubted.contains(&n),
        is_by_fit: &|n| by_fit.contains(&n),
    };
    let reason = proved_by_line(given, &verdict, size, &known, &Fine::default());
    reason.map(|r| format!("{r:?}"))
}

/// A length of this sheet that the rule closes.
fn length(given: &Given) -> usize {
    let mut all = 0..given.sizes.len();
    all.find(|n| given.sizes[*n].kind == Kind::Length && says(given, *n, &[], &[]).is_some())
        .unwrap()
}

#[test]
fn a_right_number_is_proved_by_its_line_and_the_reason_names_the_others() {
    let given = case("plate-tidy-0");
    let size = length(&given);
    let why = says(&given, size, &[], &[]).unwrap();
    assert!(why.contains("its own line is as long as this number"));
    let view = given.sizes[size].view;
    let others = (0..given.sizes.len()).filter(|n| *n != size && given.sizes[*n].view == view);
    assert!(others.clone().count() >= 2);
    // Without two others that nobody doubts, and with a line that the number picked, it says nothing.
    let others: Vec<usize> = others.collect();
    assert_eq!(says(&given, size, &others[1..], &[]), None);
    assert_eq!(says(&given, size, &[], &others[1..]), None);
    assert_eq!(says(&given, size, &[], &[size]), None);
}

#[test]
fn a_number_that_was_read_wrong_is_not_proved() {
    let given = case("plate-tidy-0");
    let size = length(&given);
    let right = given.sizes[size].value.unwrap();
    for wrong in [right + 1.0, right - 1.0, right * 10.0, right / 10.0] {
        let mut given = given.clone();
        given.sizes[size].value = Some(wrong);
        assert_eq!(says(&given, size, &[], &[]), None, "{wrong}");
    }
}

/// **This is why the rule has failed.** Somebody has changed 40 to 48 by hand and left the line as it was, and the 48 is read as 40,
/// with a doubt about its last digit. The number that was read and the line agree, because the line was made from the old number.
/// All that the check gets is that of the right sheet of the old part, so no rule about lines can see it.
#[test]
fn a_changed_number_that_is_read_as_the_old_one_is_proved_and_wrong() {
    let read = case("bracket-tidy-0");
    let size = length(&read);
    let on_the_sheet = read.sizes[size].value.unwrap() + 2.0 * read.sizes[size].step;
    assert!(says(&read, size, &[], &[]).is_some());
    assert_eq!(check(&read, &Fine::default()).state(), State::Fits);
    // The part that the sheet means is another one.
    let mut meant = read.clone();
    meant.sizes[size].value = Some(on_the_sheet);
    let made = |g: &Given| g.part.made(&g.values());
    assert!(!same(&made(&read), &made(&meant), 1e-3));
}
