//! Counts how many lines, circles and arcs of made-up sheets the reader of pictures finds as one piece, by their kind (#565). What is
//! true comes from the PDF that the picture is painted from.
//! Usage: cargo run --release --features picture --example lines -- [--full] [--only name] [--look clean] [--dpi 150] [--each] [--least 65]
//! Without `--full`: 20 sheets by their numbers, 150 dpi, 4 looks. With it: all 110 sheets, 4 resolutions, 8 looks.
//! `--each`: a row for each true line, so that two runs can be compared line by line. `--least`: it fails when fewer of 100 dashed
//! lines are whole.
//! Provenance: original code.

#[path = "../../tests/common/worn.rs"]
mod worn;

mod judge;
mod sheets;

use judge::{KINDS, STATES, Shape};
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::{Drawing, Page};
use std::collections::BTreeMap;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use worn::{Lot, Pixels};

const DPI: [f64; 4] = [100.0, 150.0, 200.0, 300.0];
const SHORT_LOOKS: [&str; 4] = ["clean", "noise", "thin", "holes"];
const THREADS: usize = 5;
/// Degrees: so far the look "tilt" of worn.rs turns the sheet.
const TILT: f64 = 0.6;

/// How many true lines there are, in each state, and how many of the whole ones came out with dashes.
#[derive(Clone, Copy, Default)]
struct Sums {
    states: [usize; STATES.len()],
    dashed: usize,
}

impl Sums {
    fn row(&self) -> String {
        let all: usize = self.states.iter().sum();
        let share = |n: &usize| format!("{:9.1}", 100.0 * *n as f64 / all.max(1) as f64);
        let shares: String = self.states.iter().map(share).collect();
        format!("{all:8}{shares}{:13}", self.dashed)
    }

    fn whole(&self) -> f64 {
        let all: usize = self.states.iter().sum();
        100.0 * self.states[0] as f64 / all.max(1) as f64
    }
}

/// Small round holes in the lines, as in a copy that is worn: one on each `every` pixels of ink, hardly wider than a line.
fn holed(mut sheet: Pixels, dpi: f64, seed: u64) -> Pixels {
    let mut lot = Lot::new(seed);
    let radius = dpi / 150.0;
    let every = 0.004 * 150.0 / dpi;
    let ink: Vec<usize> = (0..sheet.g.len()).filter(|i| sheet.g[*i] < 128).collect();
    for i in ink {
        if lot.next() > every {
            continue;
        }
        let (x, y) = ((i % sheet.w) as isize, (i / sheet.w) as isize);
        let far = radius.ceil() as isize;
        for (dx, dy) in (-far..=far).flat_map(|dy| (-far..=far).map(move |dx| (dx, dy))) {
            let (u, v) = (x + dx, y + dy);
            let inside = u >= 0 && v >= 0 && u < sheet.w as isize && v < sheet.h as isize;
            if inside && (dx as f64).hypot(dy as f64) <= radius {
                sheet.g[v as usize * sheet.w + u as usize] = 255;
            }
        }
    }
    sheet
}

fn looked(clean: &Pixels, look: &str, dpi: f64, seed: u64) -> Pixels {
    match look {
        "holes" => holed(clean.clone(), dpi, seed),
        _ => worn::worn(clean, look, dpi, seed),
    }
}

/// What is true on the sheet, in points of the page that the picture gives.
fn truth(page: &Page, look: &str) -> Vec<Shape> {
    let turn = if look == "tilt" { TILT } else { 0.0 };
    judge::true_shapes(page, turn.to_radians())
}

/// One picture: the sheet, its resolution and look, and the state of each true line, or none when it was refused.
struct Seen {
    sheet: usize,
    dpi: f64,
    look: &'static str,
    lines: Option<Vec<(Shape, judge::Judged)>>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    let of = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1).cloned()
    };
    let (full, each) = (has("--full"), has("--each"));
    let (only, look, dpi) = (of("--only"), of("--look"), of("--dpi"));
    let least: Option<f64> = of("--least").map(|n| n.parse().expect("--least needs a number"));
    let all_looks: Vec<&'static str> = worn::LOOKS.into_iter().chain(["holes"]).collect();
    let mut looks = if full {
        all_looks
    } else {
        SHORT_LOOKS.to_vec()
    };
    looks.retain(|l| look.as_ref().is_none_or(|w| w == l));
    let mut dpis = if full { DPI.to_vec() } else { vec![150.0] };
    if let Some(one) = dpi {
        dpis = vec![one.parse().expect("--dpi needs a number")];
    }
    let mut sheets = sheets::all(full);
    sheets.retain(|s| only.as_ref().is_none_or(|o| s.name.contains(o.as_str())));
    let work: Vec<(usize, f64)> = dpis
        .iter()
        .flat_map(|d| (0..sheets.len()).map(move |s| (s, *d)))
        .collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::<Seen>::new()));
    let some = || {
        while let Some((s, dpi)) = work.get(next.fetch_add(1, Ordering::Relaxed)).copied() {
            let sheet = &sheets[s];
            let drawing = Drawing::open(sheet.pdf.clone()).unwrap();
            let page = drawing.read_upright(0).unwrap().0;
            let clean = worn::painted(sheet.pdf.clone(), dpi);
            for look in looks.iter().copied() {
                let png = looked(&clean, look, dpi, sheet.number as u64).png();
                let got = Shot::open(&png).and_then(|s| s.read());
                let lines = got.ok().map(|got| {
                    let found = judge::found_shapes(&got, page.width / got.width);
                    let pixel = 72.0 / dpi;
                    let judged = |t: Shape| (t, judge::judged(&t, &found, pixel));
                    truth(&page, look).into_iter().map(judged).collect()
                });
                done.lock().unwrap().push(Seen {
                    sheet: s,
                    dpi,
                    look,
                    lines,
                });
            }
        }
    };
    std::thread::scope(|all| (0..THREADS).for_each(|_| drop(all.spawn(some))));
    let mut done = done.into_inner().unwrap();
    done.sort_by(|a, b| {
        (a.sheet, a.look)
            .cmp(&(b.sheet, b.look))
            .then(a.dpi.total_cmp(&b.dpi))
    });
    let mut by: [BTreeMap<String, Sums>; 3] = Default::default();
    let mut refused = 0;
    for seen in &done {
        let Some(lines) = &seen.lines else {
            refused += 1;
            continue;
        };
        for (k, (shape, judged)) in lines.iter().enumerate() {
            if each {
                let sheet = &sheets[seen.sheet].name;
                let [a, b] = shape.ends().map(|p| p.map(|v| format!("{v:.0}")).join(","));
                let (kind, state) = (KINDS[shape.kind], STATES[judged.state]);
                let dashes = if judged.dashed { "with dashes" } else { "" };
                println!(
                    "{sheet}|{}|{}|{k}|{kind}|{a} {b}|{state}|{dashes}",
                    seen.dpi, seen.look
                );
            }
            let kind = format!("{} {}", shape.kind, KINDS[shape.kind]);
            let keys = [
                kind.clone(),
                format!("{kind}, {}", seen.look),
                format!("{kind}, {:3} dpi", seen.dpi),
            ];
            for (by, key) in by.iter_mut().zip(keys) {
                let sums = by.entry(key).or_default();
                sums.states[judged.state] += 1;
                sums.dashed += usize::from(judged.dashed);
            }
        }
    }
    println!("{} pictures, {refused} of them refused", done.len());
    let heads: String = STATES.iter().map(|s| format!("{s:>9}")).collect();
    for (title, by) in ["by kind", "by look", "by resolution"].iter().zip(&by) {
        println!("\n{title:24}{:>8}{heads}{:>13}", "lines", "with dashes");
        for (name, sums) in by {
            println!("{name:24}{}", sums.row());
        }
    }
    let dashed = format!("{} {}", judge::DASHED, KINDS[judge::DASHED]);
    let whole = by[0].get(&dashed).map_or(0.0, Sums::whole);
    if least.is_some_and(|n| whole < n) {
        println!("\nRED: {whole:.1} of 100 dashed lines are whole");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
