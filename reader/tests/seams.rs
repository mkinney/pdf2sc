//! The five steps of reading (#301) on the drawings of the repository: one after the other they give what `Page::sizes` gives,
//! and what each step shows in the seam types of the crate `sheet` fits together: a reading names a text that is there, a tie
//! names a reading and a place that are there. Original code.

mod common;

use common::{text, with};
use pdf2sc_reader::sizes::{Sizes, Unit, places_of, sizes_of, statements_of, texts_of, ties_of};
use pdf2sc_reader::{Drawing, Page};
use pdf2sc_sheet::{Kind, Shows, Sort, open};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn pages() -> Vec<(PathBuf, Page)> {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    let mut all = Vec::new();
    for folder in ["drawings", "made", "public", "unit"] {
        let files = std::fs::read_dir(tests.join(folder)).expect(folder);
        let mut files: Vec<PathBuf> = files.map(|f| f.unwrap().path()).collect();
        files.sort();
        for file in files
            .into_iter()
            .filter(|f| f.extension().is_some_and(|e| e == "pdf"))
        {
            let drawing = Drawing::open(std::fs::read(&file).unwrap());
            if let Ok(page) = drawing.and_then(|d| d.read(0)) {
                all.push((file, page));
            }
        }
    }
    assert!(all.len() > 30, "only {} drawings", all.len());
    all
}

#[test]
fn the_five_steps_give_what_read_gives() {
    let (mut same, mut tables, mut again) = (0, 0, 0);
    for (file, page) in pages() {
        for unit in [None, Some(Unit::Mm), Some(Unit::Inch)] {
            let texts = texts_of(&page, &HashSet::new());
            let steps = sizes_of(ties_of(places_of(statements_of(texts, unit))));
            let whole = page.sizes_in(unit);
            // A table of holes is read around the five steps: its texts are taken out before them, and its rows are put in after.
            if whole.as_ref().is_ok_and(|w| w.holes.is_some()) {
                tables += 1;
                continue;
            }
            // A sheet whose words name no unit is read again in the one that its lines say (tries.rs): the five steps once more. So is
            // one on which a single word names it, without that word, and one whose stated unit the scale of the sheet does not fit.
            let is_open =
                |all: &Sizes| (all.unit.is_none() || all.word.is_some()) && all.foreign.is_none();
            let is_stated = |all: &Sizes| all.word.as_ref().is_some_and(|w| w.is_stated);
            let is_again = steps.as_ref().is_ok_and(is_open) || whole.as_ref().is_ok_and(is_stated);
            if unit.is_none() && steps != whole && is_again {
                again += 1;
                continue;
            }
            assert_eq!(steps, whole, "{}", file.display());
            same += 1;
        }
    }
    assert!(
        same > 90 && tables < same / 10 && again < same / 10,
        "{same} {tables} {again}"
    );
}

#[test]
fn what_the_steps_show_in_the_seam_types_fits_together() {
    let (mut sizes, mut joined, mut rounds, mut of_sheet, mut doubts) = (0, 0, 0, 0, 0);
    for (file, page) in pages() {
        let name = file.display();
        let texts = texts_of(&page, &HashSet::new());
        let before = texts.runs();
        assert!(
            before
                .iter()
                .all(|r| r.area.left <= r.area.right && r.area.top <= r.area.bottom),
            "{name}"
        );
        of_sheet += before.iter().filter(|r| r.kind != Kind::Free).count();

        let said = statements_of(texts, None);
        let (runs, readings) = (said.runs(), said.readings());
        // The pieces of a callout are put together, so there are no more texts than before.
        assert!(runs.len() <= before.len(), "{name}");
        for claim in &readings {
            let read = claim.value();
            assert!(read.run < runs.len(), "{name}: {read:?}");
            assert!(
                claim
                    .others()
                    .iter()
                    .all(|o| o.value.is_none() && o.run == read.run),
                "{name}"
            );
        }
        doubts += open(&readings).len();

        let places = places_of(said);
        let spans = places.spans();
        rounds += spans
            .iter()
            .filter(|s| matches!(s.shows, Shows::Round { .. }))
            .count();

        let ties = ties_of(places);
        let (readings, tied) = (ties.readings(), ties.tied());
        assert_eq!(ties.spans(), spans, "{name}");
        for tie in &tied {
            let read = readings[tie.reading].value();
            assert!(
                matches!(
                    read.sort,
                    Sort::Length | Sort::Diameter | Sort::Radius | Sort::Angle
                ),
                "{name}: {read:?}"
            );
            assert!(tie.span.is_none_or(|s| s < spans.len()), "{name}: {tie:?}");
            assert_eq!(tie.fits, None);
        }
        joined += tied.iter().filter(|t| t.stands).count();
        // Each size of the result is a tie of this step: the last step neither makes a size nor leaves one out.
        if let Ok(all) = sizes_of(ties) {
            assert_eq!(all.sizes.len(), tied.len(), "{name}");
            sizes += all.sizes.len();
        }
    }
    // The drawings do show all of it: else the test would prove little.
    assert!(
        sizes > 300 && joined > 200 && rounds > 50 && of_sheet > 300 && doubts > 20,
        "{sizes} {joined} {rounds} {of_sheet} {doubts}"
    );
}

/// The numbers of the texts in a run are those of the page, whatever the reader sorts and leaves out: here the lower
/// text comes first, one text stands there twice, one far outside of the sheet, and one was read by something else.
#[test]
fn a_run_names_its_texts_by_their_numbers_on_the_page() {
    let content = [
        text("LOWEST", 50.0, 50.0),
        text("KNOWN", 50.0, 350.0),
        text("TWICE", 50.0, 200.0),
        text("TOP", 50.0, 300.0),
    ];
    let mut page = with(&content.concat()).read().unwrap();
    let mut twin = page.texts[2].clone();
    twin.at[0] += 0.3;
    let mut outside = page.texts[2].clone();
    (outside.text, outside.at) = ("OUTSIDE".into(), [50.0, 5000.0]);
    page.texts.splice(0..0, [outside, twin]);
    let number = |words: &str| {
        let all = page.texts.iter().enumerate();
        let its: Vec<usize> = all.filter(|(_, t)| t.text == words).map(|t| t.0).collect();
        its
    };
    assert_eq!(number("TWICE").len(), 2, "{:?}", common::texts(&page));
    assert_eq!(number("OUTSIDE").len(), 1);
    let known: HashSet<usize> = number("KNOWN").into_iter().collect();
    assert_eq!(known.len(), 1);
    let texts = texts_of(&page, &known);
    let before = texts.runs();
    for runs in [before, statements_of(texts, None).runs()] {
        let mut seen: Vec<&str> = runs.iter().map(|r| r.words.as_str()).collect();
        seen.sort_unstable();
        assert_eq!(seen, ["LOWEST", "TOP", "TWICE"]);
        for run in &runs {
            let mut from = run.from.clone();
            from.sort_unstable();
            assert_eq!(from, number(&run.words), "{}", run.words);
        }
    }
}
