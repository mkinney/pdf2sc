//! One wrong size on purpose (#301): is it found before there is a part, and is it the one that is named? The way is that of the
//! importer from the sizes and the lines on, without a PDF: what the reader itself doubts is not counted here.
//! Provenance: original code. What is checked where: docs/decisions/301-sanity.md.

mod as_rounded;
mod blame;
mod declared;
mod faults;
mod marks_off;
mod right;
mod sheets;
mod whole;

use crate::ask::Question;
use crate::compare::are_alike;
use crate::part::{Built, Why};
use crate::sizes::Read;
use crate::tried::{Answers, tried};
use faults::{Case, cases};
use right::rights;
use serde_json::Value;
use sheets::Sheet;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

type Doubts = BTreeMap<usize, Vec<Question>>;

const THREADS: usize = 4;
const MISSING: &str = "one missing";

fn built(file: &Value, thick: Option<f64>) -> Result<Built, Why> {
    doubted(file, thick, Doubts::new())
}

/// `doubts`: what the reader asks about its sizes.
fn doubted(file: &Value, thick: Option<f64>, doubts: Doubts) -> Result<Built, Why> {
    let file = pdf2sc_plugin::file::read(file.to_string().as_bytes());
    let read = Read {
        file: file.map_err(|_| Why::new("the file is refused"))?,
        doubts,
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let answers = Answers {
        thickness: thick,
        ..Answers::default()
    };
    tried(read, answers, &[]).1.map(|t| t.built)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum End {
    /// No part, or one with a mark, and the size that is wrong is named.
    Named,
    /// The same, and another size is named, or none.
    Found,
    /// The right part, and nothing is said: the number changes nothing.
    Harmless,
    /// Another part, and no word about it.
    Unmarked,
}

/// Whether this text names the number of a size.
fn names(text: &str, file: &Value, i: usize) -> bool {
    let size = file["dimensions"][i]["text"].as_str().unwrap_or_default();
    let size = size.trim_start_matches(['\u{d8}', 'R']);
    let between = |c: char| !(c.is_ascii_digit() || c == '.');
    text.split(between)
        .any(|w| w.trim_end_matches('.') == size || w == size)
}

fn asked(b: &Built, i: usize) -> usize {
    b.params.asked.get(&i).map_or(0, Vec::len)
}

fn end(right: &Built, case: &Case, thick: Option<f64>) -> (End, String) {
    let made = match built(&case.file, thick) {
        Err(why) => {
            let named = case.wrong.iter().any(|i| names(&why.about, &case.file, *i));
            let end = if named { End::Named } else { End::Found };
            return (end, format!("no part: {}: {}", why.rule, why.about));
        }
        Ok(made) => made,
    };
    let is_new = |i: usize| asked(&made, i) > asked(right, i);
    let end = if case.wrong.iter().any(|i| is_new(*i)) {
        End::Named
    } else if (0..200).any(is_new) || made.odd.is_some() {
        End::Found
    } else if are_alike(&right.solid, &made.solid) {
        End::Harmless
    } else {
        End::Unmarked
    };
    (end, format!("{:?} {:?}", made.params.asked, made.assumed))
}

/// The right part. A sheet may be too small for the builder: then nothing can be tried with it.
fn right(sheet: &Sheet) -> Option<Built> {
    match built(&sheet.file, sheet.thick) {
        Err(why) if !sheet.small => panic!("{}: {} {}", sheet.name, why.rule, why.about),
        Err(why) => {
            println!("no small sheet: {}: {} {}", sheet.name, why.rule, why.about);
            None
        }
        Ok(made) => Some(made),
    }
}

/// How it ended, whether the sheet is a small one, the kind of the fault, and what was said.
type Row = (End, bool, &'static str, String);

fn rows(sheet: &Sheet) -> Vec<Row> {
    let Some(good) = right(sheet) else {
        return Vec::new();
    };
    let row = |case: Case| {
        let (end, said) = end(&good, &case, sheet.thick);
        let what = format!("{}\t{}\t{said}", sheet.name, case.what);
        (end, sheet.small, case.kind, what)
    };
    cases(sheet).into_iter().map(row).collect()
}

/// Several sheets at a time: these tests look at many parts.
fn on_all<T: Send>(one: impl Fn(&Sheet) -> Vec<T> + Sync) -> Vec<T> {
    let (all, next) = (sheets::all(), AtomicUsize::new(0));
    let work = || {
        let next = || all.get(next.fetch_add(1, Ordering::Relaxed));
        std::iter::from_fn(next).flat_map(&one).collect::<Vec<_>>()
    };
    std::thread::scope(|s| {
        let at_work: Vec<_> = (0..THREADS).map(|_| s.spawn(work)).collect();
        let done = at_work.into_iter().map(|w| w.join().expect("its rows"));
        done.flatten().collect()
    })
}

#[test]
fn a_wrong_size_is_found() {
    let mut count: BTreeMap<(&str, bool), BTreeMap<End, usize>> = BTreeMap::new();
    for (end, small, kind, what) in on_all(rows) {
        let ends = count.entry((kind, small)).or_default();
        *ends.entry(end).or_default() += 1;
        println!("{end:?}\t{small}\t{kind}\t{what}");
    }
    let mut all: BTreeMap<End, usize> = BTreeMap::new();
    for ((kind, small), ends) in count {
        println!("{:?} {ends:?}", (kind, small));
        // Nothing is wrong at the sizes that are left, so none can be named.
        for (end, many) in ends.into_iter().filter(|_| kind != MISSING) {
            *all.entry(end).or_default() += many;
        }
    }
    let of = |end| all.get(&end).copied().unwrap_or_default();
    println!("{all:?}");
    // Two thousandths of an inch at a hole of the shop sheet: no line shows them, and no other size speaks of them.
    assert!(of(End::Unmarked) <= 1);
    assert!(of(End::Named) > 100 * of(End::Found));
}

/// What a sheet without a fault comes to: stopped, with a new question, or quiet.
fn right_rows(sheet: &Sheet) -> Vec<(&'static str, bool, &'static str, String)> {
    let Some(good) = right(sheet) else {
        return Vec::new();
    };
    let row = |case: right::Right| {
        let (end, said) = match built(&case.file, sheet.thick) {
            Err(why) => ("Stopped", format!("{}: {}", why.rule, why.about)),
            Ok(made) if made.odd.is_some() => ("Asked", "one odd line".to_string()),
            Ok(made) => {
                let is_new = (0..200).any(|i| asked(&made, i) > asked(&good, i));
                let end = if is_new { "Asked" } else { "Quiet" };
                (end, format!("{:?}", made.params.asked))
            }
        };
        let what = format!("{}\t{}\t{said}", sheet.name, case.what);
        (end, sheet.small, case.kind, what)
    };
    rights(sheet).into_iter().map(row).collect()
}

#[test]
fn a_right_sheet_is_not_stopped() {
    let mut count: BTreeMap<(&str, bool, &str), usize> = BTreeMap::new();
    for (end, small, kind, what) in on_all(right_rows) {
        *count.entry((kind, small, end)).or_default() += 1;
        println!("{end}\t{small}\t{kind}\t{what}");
    }
    for (kind, many) in count {
        println!("{kind:?} {many}");
        let most = match kind {
            // 0.05 mm at 9 points for a mm: the lines are more exact than the sizes.
            ("rounded", _, "Stopped") => 2,
            // A chain that adds up only nearly.
            ("rounded", _, "Asked") => 11,
            (_, _, "Quiet") => usize::MAX,
            _ => 0,
        };
        assert!(many <= most, "{kind:?} {many}");
    }
}
