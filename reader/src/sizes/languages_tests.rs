//! The table of words and what it makes of a text; the dangerous cases first.
//! Provenance: original code; the texts are made up, or stand in #495.

use super::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn what_is_not_known_for_sure_stays_as_it_is() {
    for text in [
        // An unknown word behind a depth, or beside a word that is known.
        "Ø6.6 深12 底孔",
        "Ø6.6 贯穿至腔",
        "Ø6.6 贯穿 底孔",
        "Platte mit Fase",
        // A hole at a thread can be the one that its screw goes through.
        "M6 通孔",
        "M6 Durchgangsloch",
        // A Senkung without an angle can be a counterbore, a 沉孔 with one a countersink.
        "SENKUNG Ø10.5",
        "沉孔 Ø10.5 X 90°",
        // Two meanings, or no source: the end of the table.
        "沉头孔 Ø10.5",
        "Ø5 BOHRUNG",
        "Ø5 DURCHGEHEND",
        // No count and no chamfer.
        "4-5",
        "14-5",
        "4-40",
        "1-1/4",
        "A-Ø5",
        "Ø4-Ø5",
        "4-R3",
        "C2",
        "2-C2",
        "VIEW C2",
        "6,60, 7,20",
        "6,60 7,20",
        // The fit of a shaft or a hole is written in the same way as a count.
        "12-m6",
        "12 - m6",
        "12-h7",
        "12-H7",
        "20-k6",
        "12-n6 THRU",
        "12-M7",
        "12 - M7",
        "52-M7",
        "4-M7",
        "12-M7 THRU",
        "12-M7/h6",
        "12-M7 X 20 DEEP",
        // English. The leg of a chamfer is as open here as it was before the table.
        "CHAMFER C1",
        "CHAMFER C1/16",
        "2-C1 CHAMFER",
        "2. ALL CHAMFERS C1",
    ] {
        assert_eq!(english(text), text);
    }
}

#[test]
fn a_hole_that_does_not_go_through_never_does() {
    for (text, read) in [
        ("Ø6.6 不贯穿", "Ø6.6 NOT THRU"),
        ("Ø6.6 未贯穿", "Ø6.6 NOT THRU"),
        ("Ø6.6 不通孔", "Ø6.6 BLIND"),
        ("Ø6.6 盲孔", "Ø6.6 BLIND"),
        ("Ø6,6 nicht durch", "Ø6,6 NOT THRU"),
        ("Ø6,6 NICHT GANZ DURCH", "Ø6,6 NOT GANZ THRU"),
        ("Ø6,6 SACKLOCH", "Ø6,6 BLIND"),
        ("Ø6,6 DURCH BIS TASCHE", "Ø6,6 THRU BIS TASCHE"),
    ] {
        assert_eq!(english(text), read, "{text}");
    }
}

#[test]
fn a_word_of_the_table_is_the_english_one() {
    for (text, read) in [
        ("3 x Ø 6.60 完全贯穿", "3 x Ø 6.60 THRU ALL"),
        ("Ø6.6贯穿", "Ø6.6 THRU"),
        ("Ø6.6 通孔", "Ø6.6 THRU"),
        ("Ø6.6深12", "Ø6.6 DEEP 12"),
        ("Ø6.6，深度 12", "Ø6.6, DEPTH 12"),
        ("M6 螺纹深12", "M6 THREAD DEEP 12"),
        ("沉孔 Ø10.5 深5", "CBORE Ø10.5 DEEP 5"),
        ("材料：45", "MATERIAL:45"),
        ("比例 1:2", "SCALE 1:2"),
        ("Ø6,6 DURCHGANGSBOHRUNG", "Ø6,6 THRU"),
        ("ZYLINDERSENKUNG Ø10,5 5 TIEF", "CBORE Ø10,5 5 DEEP"),
        ("Senkung Ø10.5 X 90°", "CSK Ø10.5 X 90°"),
        ("Maßstab 1:2", "SCALE 1:2"),
        ("4 BOHRUNGEN Ø5", "4 HOLES Ø5"),
        ("4 trous Ø5", "4 HOLES Ø5"),
    ] {
        assert_eq!(english(text), read, "{text}");
    }
}

#[test]
fn counts_chamfers_and_circles_in_short_forms() {
    for (text, read) in [
        ("4-Ø5", "4X Ø5"),
        ("4 - Ø5 THRU", "4X Ø5 THRU"),
        ("4-M6 深12", "4X M6 DEEP 12"),
        // With its pitch M7 is a thread, and M6 and M8 are one more often than a fit.
        ("4-M7X1", "4X M7X1"),
        ("4-M7 X 0.75", "4X M7 X 0.75"),
        ("12-M6", "12X M6"),
        ("6-M8", "6X M8"),
        ("4-M70", "4X M70"),
        ("6-Ø5 EQS", "6X Ø5 EQ SP"),
        ("4-⌴Ø10.5", "4X ⌴Ø10.5"),
        ("倒角 C2", "CHAMFER 2 X 45°"),
        ("倒角: C2", "CHAMFER: 2 X 45°"),
        ("C2 倒角 典型", "2 X 45° CHAMFER TYP"),
        ("2-C2 倒角", "2X 2 X 45° CHAMFER"),
        ("FASE C0,5", "CHAMFER 0,5 X 45°"),
        ("PCD 35", "Ø35 B.C."),
        ("Ø35 PCD", "Ø35 B.C."),
        ("6-Ø5 EQS PCD 35", "6X Ø5 EQ SP ON Ø35 B.C."),
        ("6X Ø5 EQS PCD 35", "6X Ø5 EQ SP ON Ø35 B.C."),
        ("6X Ø5 ON PCD 35", "6X Ø5 ON Ø35 B.C."),
        ("TEILKREIS Ø35", "Ø35 B.C."),
    ] {
        assert_eq!(english(text), read, "{text}");
    }
}

#[test]
fn a_leg_that_is_not_understood_leaves_the_whole_text() {
    for leg in [
        "C1/16", "C1⁄16", "C1 1/16", "C0.5-1", "C0.5 - 1", "C1-", "C2±0.1", "C2+0.1", "C2~3",
        "C2 X 30", "C2X3", "C1.2.3", "C.5", "C2A", "C2, C3", "C2\"", "3 C2", "R1 C2",
    ] {
        for text in [
            format!("倒角 {leg}"),
            format!("FASE {leg}"),
            format!("{leg} 倒角"),
        ] {
            assert_eq!(english(&text), text);
            let mut runs = vec![Run::plain(&text)];
            translate(&mut runs);
            assert_eq!(runs[0].text, text);
        }
    }
}

/// The files with this ending below a folder.
fn files(folder: &Path, end: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, end, out);
        } else if path.extension().is_some_and(|e| e == end) {
            out.push(path);
        }
    }
}

/// What the table and the short forms change in these texts, each once.
fn changed(texts: impl Iterator<Item = String>) -> BTreeSet<String> {
    let texts: BTreeSet<String> = texts.map(|t| tidy(&t)).collect();
    assert!(texts.len() > 500, "{} texts are too few", texts.len());
    let is_new = |t: &String| {
        let mut runs = vec![Run::plain(t)];
        translate(&mut runs);
        english(t) != t.as_str() || runs[0].text != *t
    };
    texts.into_iter().filter(is_new).collect()
}

#[test]
fn no_text_of_an_english_sheet_changes() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    let (mut sheets, mut rows) = (Vec::new(), Vec::new());
    files(&tests, "pdf", &mut sheets);
    files(&tests.join("meaning/rows"), "txt", &mut rows);
    let sheets = sheets
        .iter()
        .filter(|p| !p.parent().unwrap().ends_with("tongues"));
    let on_sheets = sheets.flat_map(|path| {
        let page = crate::Drawing::open(std::fs::read(path).unwrap()).and_then(|d| d.read(0));
        page.map_or(Vec::new(), |p| p.texts)
            .into_iter()
            .map(|t| t.text)
    });
    let rows = rows.iter().filter(|p| !p.ends_with("languages.txt"));
    let in_rows: Vec<String> = rows.map(|p| std::fs::read_to_string(p).unwrap()).collect();
    let in_rows = in_rows.iter().flat_map(|all| all.lines());
    let in_rows = in_rows
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split(" | ").next());
    let places = ["below ", "above ", "behind ", "over ", "under "];
    let in_rows = in_rows.flat_map(|t| t.split(" // ")).map(|t| {
        let place = places.iter().find_map(|p| t.strip_prefix(p));
        place.unwrap_or(t).to_string()
    });
    assert_eq!(changed(on_sheets), BTreeSet::new());
    // The German, French and Swedish words that the rules knew before the table or that it has now, and the two forms of #495 that are
    // used with English words too: a dash behind the count, and PCD.
    let wanted = [
        "2-Ø6",
        "4 BOHRUNGEN Ø6",
        "4 HÅL Ø6",
        "4 TROUS Ø6",
        "5 x Ø8 PCD 62",
        "ANSICHT Y",
        "FASE 1X45°",
        "GEWINDE M6",
        "M6 TIEF 12",
        "MASSSTAB 1:2",
        "PCD 62",
        "SCHNITT A-A",
        "SENKUNG 90° Ø12",
        "WERKSTOFF 1.4301",
        "Ø6 12 TIEF",
        "Ø6 DURCH",
        "Ø6 TIEF 12",
        "Ø80 PCD",
    ];
    assert_eq!(changed(in_rows), wanted.map(String::from).into());
}

#[test]
fn a_chamfer_without_its_word_needs_an_eastern_sheet_and_a_point() {
    let read = |texts: &[&str]| {
        let mut runs: Vec<Run> = texts.iter().map(|t| Run::plain(t)).collect();
        translate(&mut runs);
        runs.into_iter().map(|r| r.text).collect::<Vec<_>>()
    };
    assert_eq!(read(&["C0.5", "C2"]), ["C0.5", "C2"]);
    assert_eq!(read(&["材料", "C0.5"]), ["MATERIAL", "0.5 X 45°"]);
    // C2 is the name of a view, a datum or a zone there too.
    let names = ["材料", "C2", "VIEW C2", "DETAIL C2"];
    assert_eq!(read(&names)[1..], names[1..]);
    assert_eq!(read(&["Platte durch Bohrung"]), ["Platte durch Bohrung"]);
}

#[test]
fn each_row_of_the_table_is_whole() {
    let mut seen = Vec::new();
    for line in rows() {
        let word = word_of(line).unwrap_or_else(|| panic!("{line}"));
        assert_eq!(line.split('|').count(), 4, "{line}");
        let source = line.rsplit('|').next().unwrap().trim();
        assert!(!source.is_empty(), "no source: {line}");
        assert_eq!(word.word, word.word.to_uppercase(), "{line}");
        assert!(!seen.contains(&word.word), "twice: {line}");
        seen.push(word.word);
    }
    let out = TABLE.split("[left out]").nth(1).unwrap();
    for line in out.lines().filter(|l| !l.is_empty()) {
        let (word, why) = line.split_once(" | ").unwrap_or_else(|| panic!("{line}"));
        assert!(!why.is_empty() && !seen.contains(&word), "{line}");
    }
}
