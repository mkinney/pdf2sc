//! A length for reference that says something else than the middle line (#383): where the hole of the finished part is, measured in the
//! body itself. The drawing's number wins, and two that contradict each other give no part. Beside a note with a number, a place that only
//! the line gives has its mark.
//! Provenance: original code.

use crate::answers_tests::common::middle::{DOWN, PAPERS, Paper, WAYS, Way};
use crate::answers_tests::common::sheet::{Drawing, Said};
use crate::part::{Built, Why};
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, tried};
use pdf2sc_check::verdict::{Finding, Weight};
use pdf2sc_plugin::build::open_notes::BY_THE_LINE;
use serde_json::json;

fn part(paper: &Paper, d: &Drawing, texts: &[&str], doubt: Doubt) -> Result<Built, Why> {
    let mut file = d.file();
    let unit = json!(if paper.inch { "inch" } else { "mm" });
    file["drawing"]["unit"] = unit.clone();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
        size["unit"] = unit.clone();
    }
    let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    file.texts = texts.iter().map(|t| t.to_string()).collect();
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let thickness = Some(8.0);
    let tried = tried(read, Answers { thickness, doubt }, &[]).1;
    tried.map(|t| t.built)
}

/// The middles of the holes from the left end of the part, in the unit of the sheet.
fn holes(paper: &Paper, built: &Built) -> Vec<f64> {
    let [low, high] = built.solid.ends;
    let up = high[2] - DOWN * paper.wide() * paper.factor();
    let level = [0.0, (low[1] + high[1]) / 2.0, up];
    let spans = built.solid.along(level, 0);
    let middle = |a: f64, b: f64| ((a + b) / 2.0 - low[0]) / paper.factor();
    spans.windows(2).map(|w| middle(w[0][1], w[1][0])).collect()
}

fn are(paper: &Paper, d: &Drawing, right: &[f64], what: &str) {
    for doubt in [Doubt::Build, Doubt::Stop] {
        let built = part(paper, d, &[], doubt).unwrap_or_else(|w| panic!("{what}: {}", w.rule));
        let got = holes(paper, &built);
        let mut both = got.iter().zip(right);
        let same = got.len() == right.len() && both.all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(same, "{what}: {got:?}, not {right:?}");
    }
}

fn with(mut d: Drawing, more: &[Said]) -> Drawing {
    d.sizes.extend(more.iter().cloned());
    d
}

#[test]
fn a_hole_beside_the_line_is_where_its_reference_says() {
    for paper in &PAPERS {
        let (middle, off) = (paper.wide() / 2.0, paper.little(true));
        let d = with(paper.one(off), &[paper.one_reference(off)]);
        are(paper, &d, &[middle + off], &format!("{paper:?}"));
    }
}

#[test]
fn a_hole_drawn_almost_even_is_where_its_reference_says() {
    for paper in &PAPERS {
        let (middle, by, off) = (paper.wide() / 2.0, paper.half(), paper.little(false));
        for way in WAYS {
            let d = with(paper.pair(off), &[paper.reference(way, off, 0.0)]);
            let right = [middle - by - off, middle + by];
            are(paper, &d, &right, &format!("{paper:?} {way:?}"));
        }
    }
}

#[test]
fn a_number_wins_over_an_even_drawing() {
    for paper in &PAPERS {
        let (middle, by, off) = (paper.wide() / 2.0, paper.half(), paper.little(false));
        let d = with(paper.pair(0.0), &[paper.reference(Way::Line, 0.0, off)]);
        let right = [middle - by - off, middle + by];
        are(paper, &d, &right, &format!("{paper:?}"));
    }
}

#[test]
fn one_that_agrees_changes_nothing() {
    for paper in &PAPERS {
        let (middle, by) = (paper.wide() / 2.0, paper.half());
        for way in WAYS {
            let d = with(paper.pair(0.0), &[paper.reference(way, 0.0, 0.0)]);
            let what = format!("{paper:?} {way:?}");
            are(paper, &d, &[middle - by, middle + by], &what);
            let built = part(paper, &d, &[], Doubt::Stop).map_err(|w| w.rule);
            let assumed = built.expect("a part").assumed.join("\n");
            assert!(!assumed.contains("for reference only"), "{assumed}");
        }
    }
}

#[test]
fn two_that_contradict_each_other_give_no_part() {
    for paper in &PAPERS {
        let off = paper.little(false);
        let two = [
            paper.reference(Way::Line, off, 0.0),
            paper.reference(Way::Line, off, off),
        ];
        let d = with(paper.pair(off), &two);
        for doubt in [Doubt::Build, Doubt::Stop] {
            let built = part(paper, &d, &[], doubt);
            assert!(built.is_err(), "{paper:?} {doubt:?}");
        }
    }
}

/// From the left end to the hole and from the hole to the line: together they say that the line is not in the middle, where it is drawn.
#[test]
fn two_that_contradict_the_line_together_have_a_mark() {
    for paper in &PAPERS {
        let off = paper.little(false);
        let two = [
            paper.reference(Way::Line, off, 0.0),
            paper.reference(Way::End, off, off),
        ];
        let d = with(paper.pair(off), &two);
        for doubt in [Doubt::Build, Doubt::Stop] {
            let built = part(paper, &d, &[], doubt).map_err(|w| w.rule);
            let built = built.expect("a part");
            let asked = built.params.asked;
            let of = |i: usize| asked.get(&i).map(|all| all.join(" "));
            for i in [5, 6] {
                let why = of(i).unwrap_or_default();
                assert!(why.contains("does not fit a middle line"), "{asked:?}");
            }
        }
    }
}

/// What the sizes that a middle line gives a place with are asked, when there is a note.
fn asked_by_a_note(built: &Built) -> Vec<&String> {
    let all = built.params.asked.values().flatten();
    all.filter(|why| why.starts_with(BY_THE_LINE)).collect()
}

/// The left hole is a little farther from the line than the right one, and only the note says it: no part, the right one, or the sizes
/// that lead there have a mark with the words of the note. Comes back with whether it was the mark.
fn is_never_silent(paper: &Paper, text: &str, doubt: Doubt) -> bool {
    let off = paper.little(false);
    let Ok(built) = part(paper, &paper.pair(off), &[text], doubt) else {
        return false;
    };
    let left = paper.wide() / 2.0 - paper.half() - off;
    if (holes(paper, &built)[0] - left).abs() < 1e-4 {
        return false;
    }
    let asked = asked_by_a_note(&built);
    let is_said = !asked.is_empty() && asked.iter().all(|why| why.contains(text));
    assert!(
        is_said,
        "{paper:?} {doubt:?} {text}: {:?}",
        built.params.asked
    );
    true
}

/// The wordings that were once taken for something else, with the number in the unit of the sheet.
#[test]
fn a_distance_in_a_note_has_its_mark() {
    for paper in &PAPERS {
        let by = paper.half();
        let far = by + paper.little(false);
        let both = format!("{:.3}", by + far);
        for text in [
            "GAGE {}",
            "{} GAGE",
            "GAUGE {}",
            "{} GAUGE",
            "HOLES {} APART",
            "2 HOLES ON {} CENTERS",
            "HOLES {} CENTER TO CENTER",
            "{} CTR TO CTR",
            "HOLES {} O.C.",
            "HOLE PITCH {}",
            "HOLE DISTANCE {}",
            "HOLE CENTRE DISTANCE {}",
            "{} BETWEEN HOLES",
            "3. HOLE PITCH {}",
            "ENTRAXE {}",
            "HOLE PICTH {}",
            "2 HOLES \u{d8}8 THRU \u{d8}{}",
            "DEBURR EDGES, {} EDGE TO EDGE",
            "{}",
        ] {
            for doubt in [Doubt::Build, Doubt::Stop] {
                let text = text.replace("{}", &both);
                assert!(is_never_silent(paper, &text, doubt), "{text}");
            }
        }
        for text in [
            format!("X +{by}, X -{far}"),
            format!("X +{by} / -{far}"),
            format!("X+{by} X-{far}"),
            format!("X: +{by}, -{far}"),
            format!("LEFT HOLE {far} FROM CENTER LINE"),
        ] {
            assert!(is_never_silent(paper, &text, Doubt::Build), "{text}");
        }
    }
}

/// 200 notes of letters by chance with one number: nobody has a list with these words.
#[test]
fn a_note_of_any_words_has_its_mark() {
    let mut seed = 473_u32;
    let mut luck = |most: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % most
    };
    for n in 0..200 {
        let paper = &PAPERS[n % PAPERS.len()];
        let mut words: Vec<String> = Vec::new();
        for _ in 0..=luck(5) {
            let long = 2 + luck(8);
            let letter = |_| char::from(b'A' + luck(26) as u8);
            words.push((0..long).map(letter).collect());
        }
        let number = format!("{:.3}", 2.0 * paper.half() + paper.little(false));
        words.insert(luck(words.len() as u32 + 1) as usize, number);
        let text = words.join(" ");
        assert!(is_never_silent(paper, &text, Doubt::Build), "{text}");
    }
}

/// The size from the line to the first hole, by its number in the file of `pair` and `from_line`.
const FROM_LINE: usize = 4;

/// One hole with a size from the line, two with one each, and two with one size for both. The last: how many sizes run from the line.
fn from_line(paper: &Paper, more: f64) -> [(Drawing, usize); 3] {
    let by = paper.half();
    let mut pair = paper.pair(0.0);
    pair.sizes[FROM_LINE].value += more;
    [
        (paper.beside_line(&[by], more), 1),
        (paper.beside_line(&[by, -0.8 * by], more), 2),
        (pair, 1),
    ]
}

/// The part has nothing at the line. The second check (#319) says nothing against it, and holds each number against its line all the same.
#[test]
fn a_size_from_the_line_is_no_difference_for_the_second_check() {
    for paper in &PAPERS {
        // A fifth of a point on the paper, in hundredths of a mm or thousandths of an inch: the look of the builder lets it pass.
        let slip = paper.little(false);
        for more in [0.0, slip, -slip] {
            for (n, (d, sizes)) in from_line(paper, more).into_iter().enumerate() {
                for doubt in [Doubt::Build, Doubt::Stop] {
                    let what = format!("{paper:?} {n} {more} {doubt:?}");
                    let built = part(paper, &d, &[], doubt);
                    let built = built.unwrap_or_else(|w| panic!("{what}: {} {}", w.rule, w.about));
                    let again = built.again.as_ref().expect("a second check");
                    let all: Vec<_> = again.verdict.findings.iter().collect();
                    let is_against = |f: &&&Finding| f.weight() > Weight::Note;
                    let against: Vec<_> = all.iter().filter(is_against).collect();
                    let is_off = |f: &&&&Finding| matches!(f, Finding::Off { .. });
                    let off = against.iter().filter(is_off).count();
                    assert_eq!(off, if more == 0.0 { 0 } else { sizes }, "{what}: {all:?}");
                    // That a last digit is too fine for the lines is no question, and no line shows the typed thickness.
                    let known = |f: &&&Finding| {
                        matches!(f, Finding::Coarse { .. } | Finding::Unproved { .. })
                    };
                    let rest = against.iter().filter(|f| !known(f)).count() - off;
                    assert_eq!(rest, 0, "{what}: {all:?}");
                    for i in 0..d.sizes.len() {
                        let none = Vec::new();
                        let asked = built.params.asked.get(&i).unwrap_or(&none);
                        // Once, though the builder says it too.
                        let says = |w: &&String| w.contains("does not fit its line");
                        let many = asked.iter().filter(says).count();
                        let is_its = (FROM_LINE..FROM_LINE + sizes).contains(&i);
                        assert_eq!(
                            many,
                            usize::from(is_its && more != 0.0),
                            "{what}, {i}: {asked:?}"
                        );
                        assert!(!is_its || asked.len() == many, "{what}, {i}: {asked:?}");
                    }
                }
            }
        }
    }
}

/// A note without a number says no distance, and what the sizes give alone is no guess whatever a note says.
#[test]
fn without_a_guess_there_is_no_mark() {
    for paper in &PAPERS {
        let even = paper.pair(0.0);
        let (middle, by) = (paper.wide() / 2.0, paper.half());
        let from_end = |off: f64| paper.reference(Way::End, off, 0.0).words("");
        let sized = paper.plate(&[middle - by, middle + by]);
        let sized = with(sized, &[from_end(0.0), from_end(-2.0 * by)]);
        for (d, text) in [
            (&even, "REMOVE ALL BURRS"),
            (&even, "1. BREAK SHARP EDGES"),
            (&sized, "GAGE 52.07"),
        ] {
            let built = part(paper, d, &[text], Doubt::Build).map_err(|w| w.rule);
            let built = built.expect("a part");
            assert!(asked_by_a_note(&built).is_empty(), "{paper:?} {text}");
        }
    }
}
