//! Whether `(x3)` behind the note of a thread says how many, the reader and the builder answer alike, each by its own table of pitches
//! (#372): reader/src/sizes/pitches.rs and plugin/src/build/thread_table.rs. The same for which drill a thread can have (#534).
//! Original code.

use pdf2sc_plugin::build::counts::counts;
use pdf2sc_plugin::build::thread_table::{INCH, METRIC, between, core};
use pdf2sc_reader::Text;
use pdf2sc_reader::sizes::{Unit, meaning};

fn text(words: &str, y: f64) -> Text {
    Text {
        width: 6.0 * words.chars().count() as f64,
        text: words.into(),
        at: [400.0, y],
        along: [1.0, 0.0],
        height: 10.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    }
}

/// Whether the reader and the builder take the 3 behind this note for a count.
fn counted(thread: &str) -> [bool; 2] {
    let note = format!("{thread} (x3)");
    let all = meaning(vec![text(&note, 450.0)], Some(Unit::Mm)).expect("a sheet");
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

/// Whether the reader takes this drill below `2X` of the thread for the same hole: then it is there twice.
fn is_its_drill(thread: &str, drill: f64, unit: Unit) -> bool {
    let rows = [
        text(&format!("2X {thread} THRU"), 450.0),
        text(&format!("\u{d8}{drill:.4} DRILL THRU"), 463.0),
    ];
    let all = meaning(rows.to_vec(), Some(unit)).expect("a sheet").sizes;
    let size = all.sizes.first().expect("the drill");
    size.count == 2
}

#[test]
fn both_have_the_same_drills_for_each_thread() {
    let inch = INCH.iter().map(|(size, threads, major, drill)| {
        let pitch = 1.0 / threads.parse::<f64>().expect("a number");
        let name = format!("{size}-{threads} UNC");
        (name, *major, pitch, *drill, Unit::Inch)
    });
    let metric = METRIC
        .iter()
        .map(|(d, p, _, drill)| (format!("M{d}X{p}"), *d, *p, *drill, Unit::Mm));
    for (name, major, pitch, drill, unit) in inch.chain(metric) {
        let (core, drill) = (core(major, pitch), drill.parse().expect("a number"));
        for wide in [drill, core - 0.002, core + 0.002, major - 0.002, major] {
            let is = between(core, major, wide);
            assert_eq!(is_its_drill(&name, wide, unit), is, "{name}, {wide}");
        }
    }
}
