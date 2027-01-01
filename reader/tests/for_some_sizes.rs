//! Beside UNTOLERANCED DIMENSIONS ARE BASIC (#430), each text that gives a tolerance or a fit, and that no size owns, is asked: nobody
//! knows which sizes it is for, and none of them may be called one without a tolerance. All texts are made here. Original code.

mod common;

use common::drawn::{leader, one, others_are_sure, read};
use common::text;
use pdf2sc_reader::sizes::Sizes;

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
const BLOCK: &str = "TOLERANCES: \\2610.1";

/// Written with a sign. A new line stands below, and what is behind a bar stands in the next cell.
const SIGNED: &str = "HOLES +0.02/0;HOLES +0.02 / 0;HOLES +0.02/-0;HOLES 0/-0.05;OD \\2610.05;HOLES \\2610.05;\
    HOLES +0.02 0;HOLES 0 -0.05;HOLES +0,02/0;HOLES +.002 -.000;HOLES -0/+0.02;PINS -0.01/-0.03;BORES +0.03/+0.01;HOLES +0.02;\
    SHAFTS -0.05;+0.02/0 ON HOLES;+0.02/0 HOLES;\\2610.05 ON ALL DIAMETERS;\\2610.05 (HOLES);HOLES +/-0.05;HOLES +/- .002;\
    HOLES PLUS .002 MINUS .000;HOLES PLUS OR MINUS .002;ID +0.02/0;ID \\2610.05;I.D. \\2610.05;O.D. \\261.001;ID/OD \\2610.05;\
    DIA \\2610.05;\\330 \\2610.05;\\330 +0.02/0;R \\2610.5;C-C \\2610.1;L \\2610.5;4X +0.02/0;HOLE LOCATIONS \\2610.1;\
    THICKNESS \\2610.1;WIDTH 0/-0.1;BOHRUNGEN +0,02/0;+0.02/0;\\2610.05;HOLES\n+0.02/0;+0.02/0\nHOLES;HOLES|+0.02/0;OD|\\2610.05;\
    HOLES|+0.02|-0;3. HOLES +0.02/0;HOLES IN VIEW A +0.02/0;HOLES (+0.02/0);HOLES [+0.02/0]";

/// A fit by its letter and grade, by its class in inches, or in words.
const FITS: &str = "ALL HOLES H7;SHAFTS h6;HOLES H7;ALL HOLES TO H7;H7 HOLES;H7 ON ALL HOLES;HOLES REAMED H7;HOLES: H7;HOLES H 7;\
    BORES H8/f7;BORES H8-f7;HOLES (H7);ALL DIAMETERS h9;ID H7;OD h6;OD g6;\\330 H7;ALL \\330 H7;KEYWAYS P9;KEYWAYS JS9;SHAFTS k6;\
    BOHRUNGEN H7;WELLEN h6;PASSUNG H7;FIT H7;TOLERANCE H7 FOR HOLES;HOLES IT8;HOLES RC3;SHAFTS LN2;HOLES FN 2 FIT;H7;H7/g6;h6;\
    HOLES\nH7;H7\nHOLES;HOLES|H7;3. ALL HOLES H7;HOLES PRESS FIT;PINS SLIDING FIT;HOLES CLEARANCE FIT";

/// Two limits, or a tolerance in words.
const LIMITS: &str = "HOLES 12.00-12.02;ALL HOLES 12.00/12.02;HOLES 12.02/12.00;HOLES 12.00 TO 12.02;BORES 12.02 MAX;\
    BORES 12.02 MAX 12.00 MIN;ID 12.00-12.02;HOLE TOLERANCE .002;HOLE TOL. 0.05;TOLERANCE OF HOLES 0.05;HOLES WITHIN 0.05;\
    TOLERANCE ON DIAMETERS: 0.05;HOLES|12.00-12.02";

/// Forms that were tried only after the rule was written.
const MORE: &str = r#"TOLERANCE ON HOLES: +0.02/0;HOLE DIA +.001/-.000;DIAMETERS: +0/-0.01;FEATURE OF SIZE \2610.1;MACHINED FACES \261.005;
    LOCATING FEATURES \2610.02;HOLES: UPPER +0.02 LOWER 0;UPPER LIMIT +0.02;ALL HOLES +0,021 / -0;TOL H7;ISO H7;H7 UNLESS NOTED;HOLES - H7;
    HOLES=H7;HOLES,H7;REAM H7;DOWEL HOLES H7 2 PLCS;H7 (4X);HOLES H7 THRU;HOLES \330H7;HOLES \33012 H7;HOLES 12 H7;\33012 HOLES H7;
    H7/p6 AT ASSEMBLY;JOURNALS 25.00/24.98;JOURNAL DIA 24.980 - 25.000;REAMED HOLES .5000-.5005;MAX HOLE DIA 12.02;HOLE SIZE 12.00 MIN;
    HOLES OVERSIZE 0.05 MAX;HOLES 0.02 OVERSIZE;HOLES TOLERANCED H7;HOLE TOLERANCE GRADE 7;HOLES +20/0 MICRONS;HOLES +0.02-0.00;
    HOLES +0.02,-0.01;HOLES (+0.02,-0);\2611/64 ON HOLES;HOLES \2611/64;HOLES \2612;HOLES +1/-0;SLOT WIDTHS H9;GROOVES H11;KEYS h9;
    SQUARES h11;HOLES F7;HOLES E9;SHAFT e8;SHAFT p6;SHAFTS r6;SHAFTS m6;BEARING SEATS k5;BEARING BORES K6;HOLES M7;HOLES S7;
    HOLES FIT CLASS RC4;CLASS LC3 FIT;HOLES IT 9;DOWEL HOLES LIGHT PRESS;2X H7;ALL OTHER HOLES +0.1 / -0.0 MM;ALL BORES +.0005";
    HOLES .001 TOTAL TOLERANCE;A +0.02/0;B=\2610.1;X AND Y \2610.01;HOLES H7 IN STEEL;HOLES IN STEEL H7;HOLES IN PART 2 H7;HOLES H7/STEEL;
    PART 2: HOLES H7;SEE HOLES H7;UNMARKED HOLES 12H7;H7,H8;H7 FOR ALL \330;(H7);[H7];*H7;H7*;H7.;HOLES +0.02/0.;HOLES \2610.05 MM.;
    HOLES \2610.05mm;HOLES \261 .05;HOLES \261,05;HOLES +0.05,-0.05;holes h7;all holes H7;PINS N6 OR P6;HOLES H7 - 4 PLACES;
    HOLES +0.02/0 CONCENTRIC WITHIN 0.05;HOLES BETWEEN 12.00 AND 12.02;HOLES 12.00...12.02;HOLES MAX. 12.02;HOLES MIN 12 MAX 12.1;
    HOLES NOT OVER 12.02;HOLES <= 12.02;TOL OF HOLES=0.02;ALLOWANCE 0.02;DEVIATION 0.05;HOLES 0.02 LARGER"#;

/// None of these is a tolerance of a length. A sheet with the note and one of them asks nothing.
const HARMLESS: &str = "MATERIAL: 6061-T6;6061 T6;ALUMINUM 7075 T6;MATERIAL: H13;MATERIAL|H13;TOOL STEEL H13;TOOL STEEL S7;STEEL D2;\
    SIZE A4;SIZE|A4;A3;SCALE 1:2;SHEET 1 OF 2;SURFACE FINISH Ra 3.2;FINISH N7;HARDNESS 58-62 HRC;52\\2612 HRC;TORQUE 12 \\2612 N.m;\
    DATE 10-12-2026;DATE|2026-12-10;DWG NO|10-12;PART NO. 100-200;PART NO|H7;REV|H7;TEL +1 555 0100;ISO 9001;\
    BREAK SHARP EDGES 0.2 MAX;DEBURR 0.1-0.3;SHARP EDGES 0.1/0.3;REMOVE ALL BURRS;WELD PER AWS D1.1;PAINT RAL 7035;SEE DETAIL A4;\
    SEE SHEET 2;HOLES ARE REAMED;HOLES THROUGH;DO NOT SCALE;NOTES 1-3;TOLERANCES: ANGLES \\2611\\260;\
    INTERPRET PER ASME Y14.5-2009;WEIGHT 1.2 KG;QTY 4;ZONE B4;MADE IN USA;\
    PROFILE OF ALL SURFACES WITHIN 0.5;FLAT WITHIN 0.05;CURE 30 MIN;TAP M6;M8 THREADS;M8;\
    -1 -2;R .003 MAX;PRESSURE TEST 10 BAR 5 MIN;ZINC COATING MINIMUM OF .0002 INCH;PLATED .0002 MIN";

/// A text of the lists above with its left end here.
fn put(words: &str, x: f64, y: f64) -> String {
    let rows = words.split('\n').enumerate().flat_map(|(n, row)| {
        let cells = row.split('|').enumerate();
        cells.map(move |(k, cell)| text(cell, x + 60.0 * k as f64, y - 12.0 * n as f64))
    });
    rows.collect()
}

fn of(list: &str) -> impl Iterator<Item = &str> {
    list.split(';').map(str::trim)
}

fn forms() -> Vec<&'static str> {
    [SIGNED, FITS, LIMITS, MORE]
        .into_iter()
        .flat_map(of)
        .collect()
}

/// A sheet with two lengths, a hole, the note and this text.
fn sheet(words: &str, [x, y]: [f64; 2], block: &str) -> Sizes {
    let hole = leader("\\33012", 220.0, 250.0, 12.0);
    let all = read(&(hole + &text(NOTE, 60.0, 200.0) + &put(words, x, y) + block));
    others_are_sure(&all);
    all
}

fn basic(all: &Sizes) -> bool {
    all.general.basic.is_some() || all.sizes.iter().any(|s| s.basic)
}

#[test]
fn a_tolerance_that_no_size_owns_is_asked() {
    let block = text(BLOCK, 400.0, 40.0);
    let (all, mut silent) = (forms(), Vec::new());
    for words in &all {
        for (n, block) in ["", &block].into_iter().enumerate() {
            let all = sheet(words, [380.0, 120.0], block);
            if basic(&all) || all.general.questions.is_empty() {
                silent.push(format!("{words:?} {n}"));
            }
        }
    }
    assert!(all.len() >= 180, "{}", all.len());
    let n = silent.len();
    assert!(silent.is_empty(), "{n} not asked:\n{}", silent.join("\n"));
}

/// Right below the size of a hole: it is taken as the tolerance of that hole, or asked.
#[test]
fn a_tolerance_beside_a_hole_is_never_dropped() {
    let is_dropped = |words: &&str| {
        let all = sheet(words, [275.0, 234.0], "");
        let mut twelve = all.sizes.iter().filter(|s| s.value == Some(12.0));
        twelve.any(|s| s.basic)
    };
    let all: Vec<&str> = forms().into_iter().filter(is_dropped).collect();
    assert!(all.is_empty(), "{}: {all:#?}", all.len());
}

#[test]
fn a_number_below_the_word_tolerance_in_a_table_is_asked() {
    let all = sheet("FEATURE|TOL\nA|0.05\nB|0.02", [380.0, 120.0], "");
    assert!(!basic(&all), "{:?}", all.general);
}

/// Then it is a tolerance of that size alone, and nothing is asked.
#[test]
fn a_tolerance_that_a_size_owns_asks_nothing() {
    for words in [
        "\\33014 H7",
        "4 HOLES \\33014 H7",
        "\\33014 +0.02/0",
        "\\33014 \\2610.05",
        "2X \\33014 H7 +0.018/0",
    ] {
        let own = leader(words, 120.0, 130.0, 14.0);
        let all = sheet("DEBURR", [380.0, 120.0], &own);
        assert!(all.general.basic.is_some(), "{words}: {:?}", all.general);
        let of = |v: f64| all.sizes.iter().find(|s| s.value == Some(v));
        assert_eq!(of(14.0).map(|s| s.basic), Some(false), "{words}");
        assert_eq!(of(12.0).map(|s| s.basic), Some(true), "{words}");
    }
}

#[test]
fn what_is_no_tolerance_of_a_length_asks_nothing() {
    let mut asked = Vec::new();
    for words in of(HARMLESS) {
        let all = sheet(words, [380.0, 120.0], "");
        let is_plain = one(&all, "100").basic && one(&all, "\u{d8}12").basic;
        if !is_plain || all.general.basic.is_none() {
            asked.push(format!("{words:?}: {:?}", all.general.questions));
        }
    }
    let n = asked.len();
    assert!(asked.is_empty(), "{n} asked:\n{}", asked.join("\n"));
}
