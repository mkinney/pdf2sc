//! The table of words and what it makes of a text; the dangerous cases first.
//! Provenance: original code; the texts are made up, or stand in #495.

use super::*;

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
        "SENKUNG Ø11",
        "沉孔 Ø11 X 90°",
        // Two meanings, or no source: the end of the table.
        "沉头孔 Ø11",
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
        ("5 x Ø 6.60 完全贯穿", "5 x Ø 6.60 THRU ALL"),
        ("Ø6.6贯穿", "Ø6.6 THRU"),
        ("Ø6.6 通孔", "Ø6.6 THRU"),
        ("Ø6.6深12", "Ø6.6 DEEP 12"),
        ("Ø6.6，深度 12", "Ø6.6, DEPTH 12"),
        ("M6 螺纹深12", "M6 THREAD DEEP 12"),
        ("沉孔 Ø11 深6", "CBORE Ø11 DEEP 6"),
        ("材料：45", "MATERIAL:45"),
        ("比例 1:2", "SCALE 1:2"),
        ("Ø6,6 DURCHGANGSBOHRUNG", "Ø6,6 THRU"),
        ("ZYLINDERSENKUNG Ø11 6 TIEF", "CBORE Ø11 6 DEEP"),
        ("Senkung Ø11 X 90°", "CSK Ø11 X 90°"),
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
        ("6-Ø5 EQS", "6X Ø5 EQ SP"),
        ("4-⌴Ø11", "4X ⌴Ø11"),
        ("倒角 C2", "2 X 45° CHAMFER"),
        ("2-C2 倒角", "2X 2 X 45° CHAMFER"),
        ("FASE C0,5", "0,5 X 45° CHAMFER"),
        ("PCD 35", "Ø35 B.C."),
        ("Ø35 PCD", "Ø35 B.C."),
        ("6-Ø5 EQS PCD 35", "6X Ø5 EQ SP ON Ø35 B.C."),
        ("6X Ø5 EQS PCD 35", "6X Ø5 EQ SP ON Ø35 B.C."),
        ("TEILKREIS Ø35", "Ø35 B.C."),
    ] {
        assert_eq!(english(text), read, "{text}");
    }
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
