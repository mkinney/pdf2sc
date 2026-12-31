//! Measures the trial rule of #319 (src/own_line.rs) alone: may the own line of a size close a doubt about its number?
//!
//! cargo run --release --example own_line -- target/cases [--scan]
//!
//! Each size of each made-up sheet is taken as the one that somebody doubts, first as it is and then read wrong in several ways,
//! with the part made from the wrong number. Before the rule each of them is marked, because of that doubt. A wrong one that the rule
//! closes has lost its mark, and when nothing else on the sheet is marked the part is WRONG WITHOUT A MARK. Ends with 1 then.
//! Provenance: original code. The faults are not those that the rule itself looks at (src/near.rs).

use pdf2sc_check::check::check;
use pdf2sc_check::compare::Fine;
use pdf2sc_check::damage::wrong_sizes;
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Given, Place};
use pdf2sc_check::own_line::Known;
use pdf2sc_check::same::same;
use pdf2sc_check::seam::proved_by_line;
use pdf2sc_check::told::{Case, read};
use pdf2sc_check::verdict::State;
use std::collections::BTreeMap;

const RIGHT: &str = "right";
const READ_WRONG: &str = "read wrong: a last digit, the point, another size";
const NEIGHBOUR: &str = "read as another size, at the line of that one";
const NOT_REDRAWN: &str = "number changed by hand, line not, and read as the old one";
const ALL_POINTS: &str = "the point lost in each number of the sheet";
const JOBS: usize = 8;

#[derive(Default)]
struct Row {
    sizes: usize,
    closed: usize,
    silent: usize,
    first: Vec<String>,
}

type Rows = BTreeMap<&'static str, Row>;

/// The rule for this size, which alone is doubted. Whether it closes, and whether then nothing is marked any more.
fn asked(given: &Given, fine: &Fine, size: usize) -> (bool, bool) {
    let verdict = check(given, fine);
    let known = Known {
        is_doubted: &|n| n == size,
        is_by_fit: &|_| false,
    };
    let closed = proved_by_line(given, &verdict, size, &known, fine).is_some();
    (closed, closed && verdict.state() == State::Fits)
}

/// As after a scan: each place up to `by` points beside where it was. The same on each computer.
fn shaken(given: &mut Given, by: f64, luck: &mut u64) {
    let mut next = || {
        *luck = luck
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        by * (((*luck >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0)
    };
    let mut shake = |p: &mut [f64; 2]| p.iter_mut().for_each(|n| *n += next());
    for stroke in &mut given.strokes {
        match &mut stroke.path {
            Path::Line { a, b } => [a, b].into_iter().for_each(&mut shake),
            Path::Arc { c, .. } => shake(c),
        }
    }
    for size in &mut given.sizes {
        match &mut size.place {
            Place::Between { from, to, .. } => [from, to].into_iter().for_each(&mut shake),
            Place::Round { middle, .. } => shake(middle),
            Place::Thick | Place::NoWord => {}
        }
    }
}

/// Is the last digit a decimal one, and no part of a fraction?
fn is_decimal(step: f64) -> bool {
    let places = -step.log10();
    (places - places.round()).abs() < 1e-6
}

/// A number that looks like this one but for its last digit, to which somebody can have changed it by hand, when that makes another
/// part.
fn changed(given: &Given, size: usize, near: f64) -> Option<f64> {
    let its = &given.sizes[size];
    let count = (its.value? / its.step).round();
    // What each digit is most easily taken for, 0 to 9.
    let like = [8.0, 7.0, 7.0, 8.0, 1.0, 6.0, 8.0, 1.0, 3.0, 8.0];
    let last = count % 10.0;
    let value = (count - last + like.get(last as usize)?) * its.step;
    let mut new = given.clone();
    new.sizes[size].value = Some(value);
    let made = |g: &Given| g.part.made(&g.values());
    let is_another = is_decimal(its.step) && !same(&made(given), &made(&new), near);
    is_another.then_some(value)
}

/// The sheet with .375 read as 375 and 2.500 as 2500, where all its numbers have as many digits behind the point. The scale is the
/// one that they agree on then.
fn without_points(given: &Given) -> Option<Given> {
    let step = given.sizes.first()?.step;
    let is_like = |s: &f64| (s / step - 1.0).abs() < 1e-6;
    if step > 0.5 || !is_decimal(step) || !given.sizes.iter().map(|s| s.step).all(|s| is_like(&s)) {
        return None;
    }
    let mut lost = given.clone();
    for size in &mut lost.sizes {
        (size.value, size.step) = (size.value.map(|v| (v / step).round()), 1.0);
    }
    lost.views.iter_mut().for_each(|v| v.scale *= step);
    Some(lost)
}

fn each(case: &Case, fine: &Fine, rows: &mut Rows) {
    let given = &case.given;
    // A thousandth of a mm, as the judge of the made-up sheets has it.
    let near = 1e-3 / if case.unit == "inch" { 25.4 } else { 1.0 };
    let mut add = |row: &'static str, about: String, (closed, silent): (bool, bool)| {
        let row = rows.entry(row).or_default();
        row.sizes += 1;
        row.closed += usize::from(closed);
        row.silent += usize::from(silent);
        if closed {
            row.first.push(format!("{}: {about}", case.name));
        }
    };
    let lost = without_points(given);
    for (n, size) in given.sizes.iter().enumerate() {
        let (words, Some(value)) = (&size.words, size.value) else {
            continue;
        };
        let now = asked(given, fine, n);
        add(RIGHT, words.clone(), now);
        // The input is that of the right sheet: the old number, and the line that nobody has drawn anew.
        if let Some(new) = changed(given, n, near) {
            add(NOT_REDRAWN, format!("{new:.4} read as {words}"), now);
        }
        if let Some(lost) = &lost {
            add(ALL_POINTS, words.clone(), asked(lost, fine, n));
        }
        let other = given.sizes.iter().find(|o| {
            let differs = o.value.is_some_and(|v| (v - value).abs() > 1e-9);
            o.kind == size.kind && o.view == size.view && differs
        });
        if let Some(other) = other {
            let mut g = given.clone();
            (g.sizes[n].value, g.sizes[n].place) = (other.value, other.place);
            let about = format!("{words} read as {}", other.words);
            add(NEIGHBOUR, about, asked(&g, fine, n));
        }
    }
    for broken in wrong_sizes(given) {
        if let Some(n) = broken.size {
            add(READ_WRONG, broken.about, asked(&broken.given, fine, n));
        }
    }
}

fn cases_of(folder: &str) -> Vec<Case> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|e| e.path()).collect();
    paths.sort();
    let all = paths.iter().filter_map(|path| {
        let text = std::fs::read_to_string(path).ok()?;
        read(&text).ok()
    });
    all.filter(|case| case.must_ask.is_none()).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let folder = args.first().map_or("target/check-cases", String::as_str);
    let mut cases = cases_of(folder);
    let mut fine = Fine::default();
    if args.iter().any(|a| a == "--scan") {
        fine.near = 1.5;
        let mut luck = 319;
        for case in &mut cases {
            shaken(&mut case.given, 0.4, &mut luck);
        }
    }
    let work = |k: usize| {
        let mut rows = Rows::new();
        for case in cases.iter().skip(k).step_by(JOBS) {
            each(case, &fine, &mut rows);
        }
        rows
    };
    let parts: Vec<Rows> = std::thread::scope(|scope| {
        let work = &work;
        let hands: Vec<_> = (0..JOBS).map(|k| scope.spawn(move || work(k))).collect();
        hands.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    println!("{} sheets\n", cases.len());
    println!("| the doubted size is | sizes | closed by its own line | and nothing else marked |");
    println!("|---|---|---|---|");
    let mut failed = 0;
    for name in [RIGHT, READ_WRONG, NEIGHBOUR, NOT_REDRAWN, ALL_POINTS] {
        let all = || parts.iter().filter_map(|p| p.get(name));
        let sum = |of: fn(&Row) -> usize| all().map(of).sum::<usize>();
        let (sizes, closed, silent) = (sum(|r| r.sizes), sum(|r| r.closed), sum(|r| r.silent));
        println!("| {name} | {sizes} | {closed} | {silent} |");
        if name != RIGHT {
            failed += closed;
            let first = all().flat_map(|r| &r.first).take(4);
            first.for_each(|f| eprintln!("    {name}: {f}"));
        }
    }
    println!("\nWrong sizes that lost their mark: {failed}");
    if failed > 0 || parts.len() < JOBS || cases.is_empty() {
        std::process::exit(1);
    }
}
