//! The barrage of rounds: 21,600 made-up shapes whose truth is known, each as a small PDF, and which circles and arcs the reader and the
//! builder see in it. What fails is counted in known.tsv, which may only get shorter. README.md says more.
//! Provenance: original code.

mod draw;
mod kinds;
mod none;

use draw::{Rand, SHEET, pdf};
use kinds::{KINDS, Round};
use pdf2sc_plugin::build::by_kind::by_kind;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::{Arc, joined};
use pdf2sc_plugin::file::{Dash, LineKind};
use pdf2sc_reader::{Drawing, Page};
use std::f64::consts::{PI, TAU};
use std::fmt::Write;
use std::path::Path;

/// So many shapes of each kind.
const EACH: usize = 600;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Seen {
    Right,
    /// A round that is none of the true ones.
    Wrong,
    Missed,
    /// A whole circle, where there is none.
    Circle,
    /// The same, but the reader says that it is drawn flat.
    Marked,
}

/// One shape as it was seen: by the reader alone, and by the builder in the end.
#[derive(Clone, Copy)]
struct Look {
    digits: usize,
    reader: Seen,
    builder: Seen,
}

fn of_reader(page: &Page) -> Vec<Arc> {
    let arc = |(a, _): &(pdf2sc_reader::shapes::Arc, _)| Arc {
        centre: a.centre,
        radius: a.radius,
        from: a.from,
        sweep: a.sweep,
        id: 0,
        other: None,
    };
    joined(&page.arcs.iter().map(arc).collect::<Vec<_>>())
}

/// What the builder starts from: the lines by their kind, and the rounds that it puts together.
fn of_builder(page: &Page) -> Vec<Arc> {
    let kinds = page.line_kinds(None).into_iter().map(|k| LineKind {
        width: k.width,
        dash: match k.dash {
            "none" => Dash::None,
            "dash" => Dash::Dash,
            _ => Dash::Chain,
        },
        lines: k.lines,
        arcs: k.arcs,
    });
    let kinds: Vec<LineKind> = kinds.collect();
    let turn = Turn::new(0.0).unwrap_or_else(|_| panic!("a sheet that lies straight"));
    let groups = by_kind(&kinds, &turn);
    groups.iter().flat_map(|g| joined(&g.arcs)).collect()
}

/// Half a percent or 0.05 point, and as far as the numbers of the file are rounded. Of less than half of a round the same slip moves
/// the middle farther.
fn is_it(t: &Round, a: &Arc, grid: f64) -> bool {
    let less = 1.0 / (1.0 - (t.sweep.min(PI) / 2.0).cos());
    let may = 0.05_f64.max(0.005 * t.radius) + 0.7 * grid * less;
    let y = SHEET - t.centre[1];
    (a.centre[0] - t.centre[0]).hypot(a.centre[1] - y) <= may && (a.radius - t.radius).abs() <= may
}

fn judge(truth: &[Round], found: &[Arc], grid: f64, flat: bool) -> Seen {
    if truth.is_empty() {
        return match found.iter().any(|a| a.whole()) {
            true if flat => Seen::Marked,
            true => Seen::Circle,
            false => Seen::Right,
        };
    }
    let goes = |t: &Round, a: &Arc| match t.sweep > TAU - 1e-6 {
        true => a.whole(),
        false => !a.whole() && (a.sweep - t.sweep).abs() < 0.09 + (0.5 + grid) / t.radius,
    };
    let fits = |t: &Round| found.iter().any(|a| is_it(t, a, grid) && goes(t, a));
    // A short arc of a few strokes says little; what goes on for more, or says that it is whole, is taken for a round.
    let is_part = |t: &Round, a: &Arc| is_it(t, a, grid) && (goes(t, a) || !a.whole());
    let stray = |a: &Arc| a.sweep > 0.5 && !truth.iter().any(|t| is_part(t, a));
    match (found.iter().any(stray), truth.iter().all(fits)) {
        (true, _) => Seen::Wrong,
        (false, true) => Seen::Right,
        (false, false) => Seen::Missed,
    }
}

fn look(kind: usize, n: usize) -> Look {
    let mut r = Rand::new((kind * 100_000 + n + 1) as u64);
    let (paths, truth) = KINDS[kind].1(&mut r);
    let page = Drawing::open(pdf(&paths, r.digits)).and_then(|d| d.read(0));
    let page = page.unwrap_or_else(|why| panic!("{} {n}: {why}", KINDS[kind].0));
    let flat = page.arcs.iter().any(|(a, _)| a.flat.is_some());
    let found = of_builder(&page);
    let builder = judge(&truth, &found, r.grid(), flat);
    let asked = std::env::var("BARRAGE").is_ok_and(|k| KINDS[kind].0.contains(&k));
    if asked && builder != Seen::Right {
        let short = |a: &Arc| {
            let ([x, y], sweep) = (a.centre, a.sweep.to_degrees());
            format!("({x:.2} {:.2}) r{:.3} {sweep:.0}°", SHEET - y, a.radius)
        };
        let found: Vec<String> = found.iter().take(4).map(short).collect();
        let steps: usize = paths.iter().map(|p| p.steps.len()).sum();
        println!(
            "{n} {builder:?}, {} digits, {} paths, {steps} steps, {truth:.2?}: {} lines, {found:?}",
            r.digits,
            paths.len(),
            page.lines.len()
        );
    }
    Look {
        digits: r.digits,
        reader: judge(&truth, &of_reader(&page), r.grid(), flat),
        builder,
    }
}

/// On all cores up to eight.
fn all() -> Vec<Vec<Look>> {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let some = |core: usize| {
        let its = (0..KINDS.len() * EACH).filter(move |i| i % cores == core);
        its.map(|i| (i, look(i / EACH, i % EACH)))
            .collect::<Vec<_>>()
    };
    let mut out = std::thread::scope(|scope| {
        let all: Vec<_> = (0..cores).map(|c| scope.spawn(move || some(c))).collect();
        let all = all.into_iter().flat_map(|t| t.join().unwrap());
        all.collect::<Vec<_>>()
    });
    out.sort_by_key(|(i, _)| *i);
    let seen: Vec<Look> = out.into_iter().map(|(_, s)| s).collect();
    seen.chunks(EACH).map(<[_]>::to_vec).collect()
}

/// How many shapes of a kind were seen in which way.
struct Count {
    right: usize,
    wrong: usize,
    missed: usize,
    circle: usize,
    marked: usize,
    reader: usize,
    /// How many failed, by the digits behind the point of their numbers.
    by_digits: [usize; 4],
}

impl Count {
    fn of(all: &[Look]) -> Self {
        let of = |s: Seen| all.iter().filter(|o| o.builder == s).count();
        let fails = |o: &&Look| !matches!(o.builder, Seen::Right | Seen::Marked);
        let by = |d: usize| all.iter().filter(fails).filter(|o| o.digits == d).count();
        Self {
            right: of(Seen::Right),
            wrong: of(Seen::Wrong),
            missed: of(Seen::Missed),
            circle: of(Seen::Circle),
            marked: of(Seen::Marked),
            reader: all.iter().filter(|o| o.reader == Seen::Right).count(),
            by_digits: [0, 1, 2, 3].map(by),
        }
    }
}

/// The table, worst kinds first.
fn table(counts: &[Count]) -> String {
    let mut out = String::from(
        "| kind | right | wrong | not found | a circle where there is none | marked as flat | fail with 0, 1, 2, 3 decimals | right in the reader alone |\n|---|---|---|---|---|---|---|---|\n",
    );
    let mut order: Vec<usize> = (0..counts.len()).collect();
    order.sort_by_key(|i| counts[*i].right + counts[*i].marked);
    for i in order {
        let (c, [a, b, d, e]) = (&counts[i], counts[i].by_digits);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {a}, {b}, {d}, {e} | {} |",
            KINDS[i].0, c.right, c.wrong, c.missed, c.circle, c.marked, c.reader
        );
    }
    out
}

#[test]
fn no_more_rounds_fail_than_are_known() {
    let start = std::time::Instant::now();
    let seen = all();
    let counts: Vec<Count> = seen.iter().map(|k| Count::of(k)).collect();
    let sum: usize = counts.iter().map(|c| c.right).sum();
    println!("{EACH} shapes of each kind\n{}", table(&counts));
    let (whole, took) = (KINDS.len() * EACH, start.elapsed().as_secs_f64());
    println!("{sum} of {whole} right, {took:.1} s");
    let mut now = String::from("kind\twrong\tnot found\ta circle where there is none\n");
    for ((name, _), c) in KINDS.iter().zip(&counts) {
        if c.wrong + c.missed + c.circle > 0 {
            let _ = writeln!(now, "{name}\t{}\t{}\t{}", c.wrong, c.missed, c.circle);
        }
    }
    if let Ok(to) = std::env::var("BARRAGE_EACH") {
        let each = seen.iter().flatten().enumerate().map(|(i, s)| {
            let (kind, n) = (KINDS[i / EACH].0, i % EACH);
            format!("{kind}\t{n}\t{}\t{:?}\n", s.digits, s.builder)
        });
        std::fs::write(to, each.collect::<String>()).unwrap();
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/rounds/known.tsv");
    if std::env::var("BARRAGE_WRITE").is_ok() {
        std::fs::write(&file, &now).unwrap();
    }
    let known = std::fs::read_to_string(&file).unwrap_or_default();
    let known = known.replace('\r', "");
    let only = |a: &str, b: &str| -> String {
        let new = a.lines().filter(|l| !b.lines().any(|m| m == *l));
        new.map(|l| format!("  {l}\n")).collect()
    };
    assert!(
        known == now,
        "Not the same as tests/rounds/known.tsv (kind, wrong, not found, a circle where there is none). A number may only get \
         smaller: when one did, write the list again with BARRAGE_WRITE=1.\nNow:\n{}Known:\n{}",
        only(&now, &known),
        only(&known, &now)
    );
}
