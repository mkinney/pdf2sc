//! Which notes of a sheet are open: they have a number that nobody has read and used, so a place that only a middle line gives has its
//! mark (#383). Where the mark is, plugin/importer/src/heard_tests.rs looks.
//! Provenance: original code.

mod common;

use common::middle::PAPERS;
use pdf2sc_plugin::build::open_notes::open_notes;
use pdf2sc_plugin::file::{File, read};
use std::collections::BTreeSet;

fn file(thread: Option<&'static str>) -> File {
    let mut d = PAPERS[1].pair(0.0);
    let note = thread.map(|text| (text, "thread", [300.0, 300.0]));
    d.notes.extend(note);
    read(d.file().to_string().as_bytes()).ok().unwrap()
}

fn loose(texts: &[&str]) -> Vec<String> {
    let mut file = file(None);
    file.texts = texts.iter().map(|t| t.to_string()).collect();
    open_notes(&file)
}

#[test]
fn a_note_with_a_number_is_open_whatever_it_says() {
    for text in ["GAGE 52.07", "X +26, X -26.07", "1018 STEEL", "REV 3", "52"] {
        assert_eq!(loose(&[text]), [text]);
    }
    assert!(loose(&["REMOVE ALL BURRS", "STEEL"]).is_empty());
}

#[test]
fn what_the_reader_knows_is_not_open() {
    let mut file = file(None);
    file.texts = vec!["1:2".into(), "GAGE 52".into()];
    file.of_the_sheet = BTreeSet::from([0]);
    assert_eq!(open_notes(&file), ["GAGE 52"]);
}

/// Only a list that counts from 1 on, each number once, says that its numbers are no lengths.
#[test]
fn the_number_in_a_list_is_none_of_the_note() {
    assert!(loose(&["2. REMOVE BURRS", "1. CLEAN", "3) PACK"]).is_empty());
    assert_eq!(loose(&["1. CLEAN", "2. GAGE 52"]), ["2. GAGE 52"]);
    assert_eq!(loose(&["2. CENTER TO CENTER"]).len(), 1);
    assert_eq!(loose(&["1. CLEAN", "2. PACK", "2. APART"]).len(), 3);
    assert_eq!(loose(&["1. CLEAN", "2.5 APART"]), ["2.5 APART"]);
}

/// A thread that is read in full is a size; one with a number that is no part of it is open.
#[test]
fn a_thread_is_read_in_full_or_open() {
    for text in ["M6", "4X M6 THRU", "1/4-20 UNC-2B THRU"] {
        assert!(open_notes(&file(Some(text))).is_empty(), "{text}");
    }
    for text in [
        "M6 62.14",
        "M6 \u{d8}62.14 B.C.",
        "4X M6 ON 52 B.C.",
        "M6 THRU, 52 APART",
        "2X M6 PITCH 52",
    ] {
        assert_eq!(open_notes(&file(Some(text))), [text]);
    }
}
