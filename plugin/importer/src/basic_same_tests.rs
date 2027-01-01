//! UNTOLERANCED DIMENSIONS ARE BASIC says nothing about the shape (#430): a sheet that makes a part, or a question, makes the same with
//! this note on it. Original code.

use crate::part::Why;
use crate::plain_tests::made_from;
use crate::tried::{Answers, Doubt};
use pdf2sc_reader::{Page, Text};
use std::path::{Path, PathBuf};

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
/// Without the lines the middle of a view is asked, and not taken. ALL HOLES THROUGH counts only beside texts that are all known.
const MORE: [&[&str]; 3] = [&[], &["DO NOT SCALE"], &["ALL HOLES THROUGH"]];
const LONG: f64 = 150.0;
const HIGH: f64 = 7.0;

fn of([a, b]: &[[f64; 2]; 2]) -> [f64; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[0].max(b[0]),
        a[1].max(b[1]),
    ]
}

/// The left end of an empty place that is so large, with this much room around it.
fn empty(page: &Page, room: f64) -> Option<[f64; 2]> {
    let mut all: Vec<[f64; 4]> = page.lines.iter().map(|(l, _)| of(l)).collect();
    all.extend(page.texts.iter().map(|t| {
        let end = [0, 1].map(|k| t.at[k] + t.along[k] * t.width);
        let [a, b, c, d] = of(&[t.at, end]);
        [a - t.height, b - t.height, c + t.height, d + t.height]
    }));
    all.extend(page.arcs.iter().map(|(arc, _)| {
        let ([x, y], r) = (arc.centre, arc.radius);
        [x - r, y - r, x + r, y + r]
    }));
    let free = |[x, y]: &[f64; 2]| {
        let (low, high) = (y - HIGH - room, y + HIGH + room);
        let away =
            |a: &[f64; 4]| a[2] < x - room || a[0] > x + LONG + room || a[3] < low || a[1] > high;
        all.iter().all(away)
    };
    let [wide, high] = [page.width - LONG, page.height].map(|n| n as u32);
    let rows = (30..high.saturating_sub(30)).step_by(10);
    let row = |y| {
        (30..wide.saturating_sub(30))
            .step_by(15)
            .map(move |x| [x, y])
    };
    let mut all = rows.flat_map(row).map(|at| at.map(f64::from));
    all.find(free)
}

/// Puts this text where nothing else stands. False: there is no such place.
fn put(page: &mut Page, text: &str) -> bool {
    let rooms = [30.0, 15.0, 6.0];
    let Some(at) = rooms.iter().find_map(|room| empty(page, *room)) else {
        return false;
    };
    page.texts.push(Text {
        text: text.into(),
        at,
        along: [1.0, 0.0],
        width: LONG,
        height: HIGH,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    });
    true
}

/// The part in numbers with what is asked about it, or why there is none. None: no room for these texts.
fn outcome(bytes: &[u8], answers: Answers, texts: &[&str]) -> Option<String> {
    let mut is_there = true;
    let made = made_from(bytes.to_vec(), answers, |page| {
        is_there = texts.iter().all(|text| put(page, text));
    });
    is_there.then(|| match made {
        Ok(tried) => {
            let checks = tried.built.params.checks.iter();
            let asks: Vec<String> = checks.map(|c| c.row()).collect();
            let volume = tried.built.solid.volume();
            format!("{volume:.4} mm3, {}, {asks:?}", tried.measures)
        }
        Err(Why { rule, about, .. }) => format!("no part: {rule}: {about}"),
    })
}

fn sheets(folder: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(folder).expect("a folder");
    let all = all.map(|f| f.expect("a file").path());
    let is_pdf = |p: &PathBuf| p.extension().is_some_and(|e| e == "pdf");
    let mut all: Vec<PathBuf> = all.filter(is_pdf).collect();
    all.sort();
    all
}

/// How many times these were compared, and what came out otherwise with the note.
fn compared(sheets: &[PathBuf], ways: &[Answers]) -> (usize, Vec<String>) {
    let (mut n, mut other) = (0, Vec::new());
    for path in sheets {
        let bytes = std::fs::read(path).expect("the drawing");
        for (answers, more) in ways.iter().flat_map(|a| MORE.map(|more| (*a, more))) {
            let with = [more, &[NOTE]].concat();
            let Some(after) = outcome(&bytes, answers, &with) else {
                continue;
            };
            let before = outcome(&bytes, answers, more).expect("room for less");
            n += 1;
            if before != after {
                let name = path.file_name().unwrap_or_default().display();
                other.push(format!(
                    "{name} {answers:?} {more:?}\n  {before}\n  {after}"
                ));
            }
        }
    }
    (n, other)
}

fn is_the_same(sheets: &[PathBuf], ways: &[Answers]) {
    let (n, other) = compared(sheets, ways);
    let many = other.len();
    println!("{n} compared, {many} otherwise");
    let other = other.join("\n");
    assert!(n > 0 && many == 0, "{many} of {n} otherwise:\n{other}");
}

fn tests() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests")
}

/// Three sheets that lost their part, or got another question, before the note was told apart from a role that a size has itself.
#[test]
fn a_sheet_makes_the_same_with_the_note() {
    let few = [
        "drawings/01-plate.pdf",
        "drawings/19-parts-list.pdf",
        "plain/seven/a-inch-marks-and-6mm.pdf",
    ];
    let way = Answers {
        thickness: Some(10.0),
        doubt: Doubt::Build,
    };
    is_the_same(&few.map(|f| tests().join(f)), &[way]);
}

/// The sheets of the repository. PDF2SC_SHEETS names a folder with others, such as those that tests/sheets/make.py makes.
#[test]
#[ignore = "it takes minutes: all sheets, with each answer"]
fn each_sheet_makes_the_same_with_the_note() {
    let own = ["drawings", "made", "plain/seven", "bars/sheets"];
    let own = || own.iter().map(|f| tests().join(f)).collect();
    let all = std::env::var_os("PDF2SC_SHEETS").map(|f| vec![PathBuf::from(f)]);
    let all: Vec<PathBuf> = all.unwrap_or_else(own);
    let all: Vec<PathBuf> = all.iter().flat_map(|f| sheets(f)).collect();
    let ways = [Doubt::Build, Doubt::Stop];
    let ways = ways.map(|doubt| [None, Some(10.0)].map(|thickness| Answers { thickness, doubt }));
    is_the_same(&all, &ways.concat());
}
