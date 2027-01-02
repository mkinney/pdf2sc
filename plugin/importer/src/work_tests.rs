//! How much work a full sheet may take (#288), in counted steps and not in seconds: the numbers are the same on each computer. When a
//! change needs more, look first whether something is done twice, or whether each line is compared with each other one.
//! Original code.

use crate::not_to_scale::part;
use crate::open;
use crate::tests::{MODEL, StandIn, read_from};
use pdf2sc_plugin::build::work::{Work, done};

fn work(sheet: &str) -> Work {
    let path = format!("{}/../../tests/full/{sheet}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(path).expect("the drawing");
    // SolidCraft makes the part of the sizes, when there is one.
    let built = part(read_from(bytes.clone())).ok();
    let mut host = built.map_or_else(StandIn::default, |b| StandIn::new(&b.solid));
    let before = done();
    open(bytes, sheet, MODEL, &mut host).expect("opened");
    let after = done();
    Work {
        compared: after.compared - before.compared,
        grouped: after.grouped - before.grouped,
        planned: after.planned - before.planned,
        mouths: after.mouths - before.mouths,
        mouth_lines: after.mouth_lines - before.mouth_lines,
    }
}

/// `most`: a little more than it took when the limit was written.
fn holds(sheet: &str, most: Work) {
    let work = work(sheet);
    let all = work.compared <= most.compared
        && work.grouped <= most.grouped
        && work.planned <= most.planned
        && work.mouths <= most.mouths
        && work.mouth_lines <= most.mouth_lines;
    assert!(all, "{sheet} takes {work:?}, and may take {most:?}");
}

#[test]
fn a_full_sheet_is_looked_through_once() {
    let most = Work {
        compared: 160_000,
        grouped: 1,
        planned: 1,
        mouths: 3,
        mouth_lines: 370_000,
    };
    holds("full-14-0-0.pdf", most);
}

/// Both ways of "Build it" look for what is missing, with many tries.
#[test]
fn what_is_missing_is_looked_for_once() {
    let most = Work {
        compared: 70_000,
        grouped: 1,
        planned: 28,
        mouths: 3,
        mouth_lines: 45_000,
    };
    holds("full-6-2-0.pdf", most);
}
