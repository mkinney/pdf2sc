//! A hole goes through once (#534): the second row of a note that does so takes no count and asks. Some notes by name, and many by chance.
//! What may take the count is judged here by rules of its own, not by those of the reader. Original code.

use pdf2sc_reader::Text;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit, meaning};

/// Only the texts, one below the other: 3000 sheets with lines would take a quarter of a minute.
fn sheet(rows: &[String]) -> Sizes {
    let text = |(i, row): (usize, &String)| Text {
        width: 6.0 * row.chars().count() as f64,
        text: row.clone(),
        at: [400.0, 450.0 + 13.0 * i as f64],
        along: [1.0, 0.0],
        height: 10.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    };
    let texts = rows.iter().enumerate().map(text).collect();
    meaning(texts, Some(Unit::Mm)).expect("a sheet").sizes
}

fn one<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let size = all.sizes.iter().find(|s| s.text == text);
    size.unwrap_or_else(|| panic!("no {text}: {all:#?}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    /// It has the count 2 of the first row, and nothing asks.
    Taken,
    Asks,
    /// Counted once, and the drawing does not say so.
    Alone,
}

use Is::{Alone, Asks, Taken};

/// `name`: M10X1.5 or Ø9.
fn is(all: &Sizes, name: &str) -> Is {
    let note = all.notes.iter().find(|n| n.text.contains(name));
    let (count, doubts) = note.map_or_else(
        || (one(all, name).count, &one(all, name).doubts),
        |n| (n.count, &n.doubts),
    );
    let asks = doubts.iter().any(|d| matches!(d, Doubt::TimesToo(..)));
    match (count, asks) {
        (2, false) => Taken,
        (1, true) => Asks,
        (1, false) => Alone,
        _ => panic!("{name}: {count}, asks: {asks}"),
    }
}

/// The name of the size of a row, as the reader writes it.
fn name(row: &str) -> String {
    let digit = |w: &&str| w.contains(|c: char| c.is_ascii_digit());
    let found = row.split(' ').filter(|w| *w != "2X").find(digit);
    found.expect("a size").to_string()
}

/// The first row has the count; of the others it is said what they are.
fn compare(notes: &[(&str, &[(&str, Is)])]) {
    let mut wrong = Vec::new();
    for (head, low) in notes {
        let mut rows = vec![format!("2X {head}")];
        rows.extend(low.iter().map(|r| r.0.to_string()));
        let all = sheet(&rows);
        for (row, right) in *low {
            let found = is(&all, &name(row));
            if found != *right {
                wrong.push(format!("{head} / {row}: {found:?}, not {right:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_second_row_that_goes_through_asks_whatever_stands_first() {
    let bore = "C'BORE Ø14 X 6 DEEP";
    compare(&[
        ("Ø14 X 6 DEEP", &[("Ø9 THRU", Taken), ("Ø7 THRU", Asks)]),
        (bore, &[("Ø9 THRU", Taken), ("Ø7 THRU", Asks)]),
        ("M10X1.5", &[("Ø8.5 THRU", Taken), ("Ø8.6 THRU", Asks)]),
        ("M10X1.5", &[("Ø8.5 DRILL", Taken), ("Ø8.6 THRU", Asks)]),
        ("Ø10 REAM", &[("Ø9.8 DRILL", Taken), ("Ø9.7 THRU", Asks)]),
        // Neither needs the word THRU where the hole has a thread.
        (
            "M10X1.5",
            &[("Ø8.5 X 20 DEEP", Taken), ("Ø8.6 X 20 DEEP", Asks)],
        ),
        // The first one of two is the head itself, or stands further up.
        ("Ø9 THRU", &[("Ø7 THRU", Asks)]),
        ("Ø9 THRU", &[(bore, Taken), ("Ø7 THRU", Asks)]),
        // A drill that is none of this thread.
        (bore, &[("M10X1.5 THRU", Taken), ("Ø7 THRU", Asks)]),
    ]);
}

#[test]
fn where_nobody_can_tell_whether_it_is_the_second_one_it_asks() {
    let bore = "C'BORE Ø14 X 6 DEEP";
    compare(&[
        // Nothing says where the hole of 14 mm ends.
        ("Ø14", &[("Ø9 THRU", Asks)]),
        ("Ø9 THRU", &[("Ø7", Asks)]),
        // Its drill, or another hole: both say THRU and none says DRILL.
        ("M10X1.5 THRU", &[("Ø8.5 THRU", Asks)]),
        // For the rows below such a one nobody can tell either.
        ("Ø9 THRU", &[("Ø7 THRU", Asks), (bore, Asks)]),
        // Narrower than the hole that goes through.
        (bore, &[("Ø9 THRU", Taken), ("C'BORE Ø8 X 5 DEEP", Asks)]),
    ]);
}

#[test]
fn the_steps_of_one_hole_keep_the_count() {
    compare(&[
        (
            "C'BORE Ø16 X 6 DEEP",
            &[("M10X1.5 THRU", Taken), ("Ø8.5 DRILL THRU", Taken)],
        ),
        (
            "M10X1.5 THRU",
            &[
                ("Ø8.5 DRILL THRU", Taken),
                ("C'BORE Ø16 X 6 DEEP", Taken),
                ("CSK Ø18", Taken),
            ],
        ),
        (
            "Ø10 REAM THRU",
            &[("Ø9.8 DRILL THRU", Taken), ("CSK Ø14", Taken)],
        ),
    ]);
}

/// A row by chance, with what its words say, in mm.
#[derive(Clone, Debug)]
struct Row {
    text: String,
    size: f64,
    /// Of a thread: 1.082532 pitches less than its outside.
    core: Option<f64>,
    reamed: bool,
    drilled: bool,
    wider: bool,
    thru: bool,
    deep: bool,
}

/// Numbers by chance, the same ones in each run.
struct Chance(u32);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 16) as usize % n
    }

    fn row(&mut self) -> Row {
        // Close to each other, so that many could be a drill, a thread and a reamer of one hole.
        let sizes = [
            "5", "6.8", "7", "8.5", "8.6", "9", "9.7", "9.8", "10", "12", "14", "16",
        ];
        let threads = [
            ("M6X1", 6.0, 1.0),
            ("M8X1.25", 8.0, 1.25),
            ("M10X1.5", 10.0, 1.5),
        ];
        let end = ["", " THRU", " THRU", " X 6 DEEP"][self.below(4)];
        let kind = self.below(8);
        let wider = kind == 3 || kind == 4;
        let size = sizes[self.below(sizes.len())];
        let thread = threads[self.below(threads.len())];
        let (text, size, core) = match kind {
            0 => {
                let core = thread.1 - 1.082532 * thread.2;
                (format!("{}{end}", thread.0), thread.1, Some(core))
            }
            _ => {
                let row = match kind {
                    1 => format!("Ø{size} REAM{end}"),
                    2 => format!("Ø{size} DRILL{end}"),
                    3 => format!("C'BORE Ø{size} X 6 DEEP"),
                    4 => format!("CSK Ø{size}"),
                    _ => format!("Ø{size}{end}"),
                };
                (row, size.parse().expect("a number"), None)
            }
        };
        Row {
            text,
            size,
            core,
            reamed: kind == 1,
            drilled: kind == 2,
            wider,
            thru: end == " THRU" && !wider,
            deep: end == " X 6 DEEP" && !wider,
        }
    }

    /// Two to four rows, no size twice. Two bare sizes, one over the other, are the limits of one: these are left out.
    fn note(&mut self) -> Vec<Row> {
        let n = 2 + self.below(3);
        let mut rows: Vec<Row> = Vec::new();
        while rows.len() < n {
            let row = self.row();
            let is_bare = |r: &Row| !r.text.contains(' ');
            let limits = is_bare(&row) && rows.last().is_some_and(is_bare);
            if !limits && rows.iter().all(|r| name(&r.text) != name(&row.text)) {
                rows.push(row);
            }
        }
        rows
    }
}

/// Why these rows cannot be one hole.
fn two_holes(rows: &[Row]) -> Option<&'static str> {
    let is_finish = |r: &Row| r.core.is_some() || r.reamed;
    let finishes: Vec<&Row> = rows.iter().filter(|r| is_finish(r)).collect();
    let fits = |r: &Row| {
        finishes.iter().any(|f| match f.core {
            Some(core) => core <= r.size && r.size < f.size,
            None => r.size < f.size && f.size - r.size <= 25.4 / 64.0,
        })
    };
    let goes_through = |r: &Row| !r.deep || (r.drilled && !finishes.is_empty()) || fits(r);
    let plain = rows.iter().filter(|r| !is_finish(r) && !r.wider);
    let (through, steps): (Vec<&Row>, Vec<&Row>) = plain.partition(|r| goes_through(r));
    let inner = finishes.iter().chain(&through).map(|r| r.size);
    let widest = inner.fold(0.0, f64::max);
    let mut around = steps.into_iter().chain(rows.iter().filter(|r| r.wider));
    if finishes.len() > 1 {
        Some("two threads or reamers")
    } else if through.len() > 1 {
        Some("two that go through")
    } else if !finishes.is_empty() && through.iter().any(|r| !fits(r)) {
        Some("a drill of another thread or reamer")
    } else if around.any(|r| r.size <= widest) {
        Some("a counterbore that is not wider")
    } else {
        None
    }
}

/// What is wrong with 600 notes, and how many rows took the count and asked.
fn try_notes(seed: u32) -> (Vec<String>, usize, usize) {
    let mut chance = Chance(seed);
    let (mut wrong, mut taken, mut asked) = (Vec::new(), 0, 0);
    for _ in 0..600 {
        let rows = chance.note();
        let mut texts: Vec<String> = rows.iter().map(|r| r.text.clone()).collect();
        texts[0] = format!("2X {}", texts[0]);
        let all = sheet(&texts);
        let found: Vec<Is> = rows.iter().map(|r| is(&all, &name(&r.text))).collect();
        let first = found.iter().take_while(|f| **f == Taken).count();
        taken += first.saturating_sub(1);
        asked += found.iter().filter(|f| **f == Asks).count();
        // The next row: when it goes through as one above it does, it asks.
        let is_through = |r: &Row| r.thru && r.core.is_none() && !r.reamed;
        let is_second = rows.get(first).is_some_and(is_through)
            && rows[..first].iter().any(is_through)
            && found[first] != Asks;
        let why = if first == 0 {
            Some("the first row lost its count")
        } else if found[first..].contains(&Taken) {
            Some("taken below a row that did not take it")
        } else if is_second {
            Some("the second one that goes through does not ask")
        } else {
            two_holes(&rows[..first])
        };
        wrong.extend(why.map(|why| format!("{why}: {texts:?} {found:?}")));
    }
    (wrong, taken, asked)
}

#[test]
fn by_chance_no_row_of_another_hole_takes_the_count_in_silence() {
    let runs = [534, 535, 536, 537, 538].map(|seed| std::thread::spawn(move || try_notes(seed)));
    for run in runs {
        let (mut wrong, taken, asked) = run.join().expect("a run");
        let n = wrong.len();
        wrong.truncate(10);
        assert!(wrong.is_empty(), "{n} notes: {wrong:#?}");
        // Else nothing was tried.
        assert!(taken > 50 && asked > 50, "{taken} taken, {asked} asked");
    }
}
