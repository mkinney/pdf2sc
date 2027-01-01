//! Whether `(x3)` behind the note of a thread says how many, the reader and the builder answer alike, each by its own table of pitches
//! (#372): reader/src/sizes/pitches.rs and plugin/src/build/thread_table.rs. Original code.

use pdf2sc_plugin::build::counts::counts;
use pdf2sc_plugin::build::thread_table::{INCH, METRIC};
use pdf2sc_reader::Text;
use pdf2sc_reader::sizes::{Unit, meaning};

/// Whether the reader and the builder take the 3 behind this note for a count.
fn counted(thread: &str) -> [bool; 2] {
    let note = format!("{thread} (x3)");
    let text = Text {
        width: 6.0 * note.chars().count() as f64,
        text: note.clone(),
        at: [400.0, 450.0],
        along: [1.0, 0.0],
        height: 10.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    };
    let all = meaning(vec![text], Some(Unit::Mm)).expect("a sheet");
    [
        all.sizes.notes.iter().any(|n| n.count == 3),
        counts(&note) == [3],
    ]
}

#[test]
fn both_count_behind_the_same_threads() {
    for (d, ..) in METRIC {
        for (_, p, ..) in METRIC {
            let is = METRIC.iter().any(|row| (row.0, row.1) == (d, p));
            for thread in [format!("M{d}X{p}"), format!("M{d} x {p}-6H")] {
                assert_eq!(counted(&thread), [is; 2], "{thread}");
            }
        }
        for more in ["", "-6H", "-6g", "-4H5H", " LH", "X20", "-8.8"] {
            let thread = format!("M{d}{more}");
            assert_eq!(counted(&thread), [false; 2], "{thread}");
        }
    }
    for (size, ..) in INCH {
        for (_, threads, ..) in INCH {
            let is = INCH.iter().any(|row| (row.0, row.1) == (size, threads));
            let thread = format!("{size}-{threads} UNC-2B");
            assert_eq!(counted(&thread), [is; 2], "{thread}");
        }
    }
}
