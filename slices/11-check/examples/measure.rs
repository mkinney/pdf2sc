//! Measures the check as a detector, on a folder of cases that tools/truth.py wrote:
//!
//! cargo run --release --example measure -- target/cases [--scan] [--jobs <how many>] [--say <a kind of fault>]
//!
//! First each sheet as it is, with the true answer of all slices before the check. Then each sheet broken on purpose
//! (src/trial.rs). For each it counts: right, right and marked, right and asked, wrong and asked, wrong and marked, and
//! WRONG WITHOUT A MARK. Of each size that was made wrong it also asks whether other sizes speak for the wrong number, so
//! that a doubt about it could be closed, and whether the mark is at that size and not only somewhere on the sheet.
//!
//! Ends with 1 when one of these counts is not 0, when a case cannot be read, and when there is none. With `--scan` the
//! last count is only printed: there a line can come to lie where the wrong number says.
//! `--scan`: each stroke and each place lies up to 0.4 points beside where it should, as after a scan, and lines are
//! compared to 1.5 points. The sheets are shared out over as many threads as the computer has, or `--jobs`.
//! Provenance: original code.

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::damage::{damaged, latent, wrong_sizes};
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Given, Place};
use pdf2sc_check::ring::ringed;
use pdf2sc_check::same::same;
use pdf2sc_check::tally::{Row, table};
use pdf2sc_check::told::{Case, read};
use pdf2sc_check::trial::{Broken, wrong_parts};
use pdf2sc_check::verdict::State;
use std::sync::atomic::{AtomicUsize, Ordering};

const AS_IT_IS: &str = "the sheet as it is";
const MUST_ASK: &str = "a sheet that must not give a part in silence";

/// A number between -1 and 1 that is the same on each computer for the same count.
struct Luck(u64);

impl Luck {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0
    }
}

/// The sheet as after a scan: each end of a stroke and each place of a size up to `by` points beside where it was.
fn shaken(given: &Given, by: f64, luck: &mut Luck) -> Given {
    let mut g = given.clone();
    let mut shake = |p: &mut [f64; 2]| {
        p[0] += by * luck.next();
        p[1] += by * luck.next();
    };
    for stroke in &mut g.strokes {
        match &mut stroke.path {
            Path::Line { a, b } => {
                shake(a);
                shake(b);
            }
            Path::Arc { c, r, .. } => {
                shake(c);
                *r = (*r + by * 0.5).max(0.1);
            }
        }
    }
    for size in &mut g.sizes {
        match &mut size.place {
            Place::Between { from, to, .. } => {
                shake(from);
                shake(to);
            }
            Place::Round { middle, .. } => shake(middle),
            Place::Thick | Place::NoWord => {}
        }
    }
    g
}

/// One answer of the check: in which row of the table it goes, whether the part is right, and about what it is.
struct Answer {
    row: &'static str,
    right: bool,
    state: State,
    about: String,
}

/// What came of one sheet and of all that was broken in it.
#[derive(Default)]
struct Outcome {
    answers: Vec<Answer>,
    /// Right sizes that others say too (src/ring.rs), and those of them that the check finds a second witness for.
    in_rings: usize,
    witnessed: usize,
    /// How many sizes were made wrong, and those for whose wrong number other sizes speak.
    made_wrong: usize,
    wrongly: Vec<String>,
    /// Those that got a part without a mark at their own place, though the sheet may have one somewhere else.
    unmarked: Vec<String>,
    said: String,
}

/// `drawn`: the sheet of the case before it was shaken.
fn measure(case: &Case, drawn: &Given, fine: &Fine, say: Option<&str>) -> Outcome {
    let mut out = Outcome::default();
    let verdict = check(&case.given, fine);
    let state = verdict.state();
    if case.must_ask.is_some() {
        // No part is right for such a sheet: a part without a mark is the fault.
        let silent = state == State::Fits;
        out.answers.push(Answer {
            row: MUST_ASK,
            right: !silent,
            state: if silent { State::Fits } else { State::Asked },
            about: case.name.clone(),
        });
        return out;
    }
    let said = words(&case.given, &verdict);
    if say == Some("as it is") && state != State::Fits {
        out.said += &format!("{} | {state:?}\n    {}\n", case.name, said.join("\n    "));
    }
    out.answers.push(Answer {
        row: AS_IT_IS,
        right: true,
        state,
        about: format!("{}: {}", case.name, said.join(" ")),
    });
    let truth = case.given.part.made(&case.given.values());
    // A thousandth of a mm, as the judge of the made-up sheets has it.
    let near = 1e-3 / if case.unit == "inch" { 25.4 } else { 1.0 };
    let all = [
        wrong_parts(&case.given),
        wrong_sizes(&case.given),
        damaged(&case.given),
        latent(&case.given),
        ringed(&case.given, drawn),
    ];
    for broken in all.into_iter().flatten() {
        let Broken { kind, given, .. } = &broken;
        let verdict = check(given, fine);
        let about = format!("{} | {}", case.name, broken.about);
        if let Some(size) = broken.size {
            out.made_wrong += 1;
            if verdict.others_say(size).is_some() {
                out.wrongly.push(about.clone());
            }
            if verdict.state() != State::Asked && !verdict.marked_at(size) {
                out.unmarked.push(about.clone());
            }
        }
        let ring = broken.ring.iter();
        out.in_rings += broken.ring.len();
        out.witnessed += ring.filter(|&&s| verdict.others_say(s).is_some()).count();
        let state = verdict.state();
        if say == Some(*kind) {
            let said = words(given, &verdict).join("\n    ");
            out.said += &format!("{about} | {kind} | {state:?}\n    {said}\n");
        }
        out.answers.push(Answer {
            row: kind,
            right: same(&truth, &given.part.made(&given.values()), near),
            state,
            about,
        });
    }
    out
}

/// All cases, shared out over the threads. What came of them is in the order of the cases, whichever was done first.
fn measure_all(
    cases: &[(Case, Given)],
    fine: &Fine,
    say: Option<&str>,
    jobs: usize,
) -> Vec<Outcome> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut mine = Vec::new();
        loop {
            let n = next.fetch_add(1, Ordering::Relaxed);
            let Some((case, drawn)) = cases.get(n) else {
                return mine;
            };
            mine.push((n, measure(case, drawn, fine, say)));
        }
    };
    let mut all: Vec<(usize, Outcome)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..jobs.max(1)).map(|_| scope.spawn(work)).collect();
        hands
            .into_iter()
            .flat_map(|hand| {
                hand.join()
                    .unwrap_or_else(|why| std::panic::resume_unwind(why))
            })
            .collect()
    });
    all.sort_by_key(|(n, _)| *n);
    all.into_iter().map(|(_, outcome)| outcome).collect()
}

/// The cases of a folder, in the order of their names, each with its sheet as it was drawn, and how many could not be read.
fn cases_of(folder: &str) -> Result<(Vec<(Case, Given)>, usize), String> {
    let entries =
        std::fs::read_dir(folder).map_err(|_| format!("{folder}: no folder that can be read"))?;
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "case"))
        .collect();
    paths.sort();
    let (mut cases, mut unread) = (Vec::new(), 0);
    for path in &paths {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
        match text.and_then(|text| read(&text)) {
            Ok(case) => {
                let drawn = case.given.clone();
                cases.push((case, drawn));
            }
            Err(why) => {
                unread += 1;
                eprintln!("{}: {why}", path.display());
            }
        }
    }
    Ok((cases, unread))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(folder) = args.first() else {
        eprintln!("measure <folder of cases> [--scan] [--jobs <how many>] [--say <a kind>]");
        std::process::exit(2);
    };
    let after = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1).cloned()
    };
    let scan = args.iter().any(|a| a == "--scan");
    let say = after("--say");
    let jobs = after("--jobs")
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    let (mut cases, unread) = cases_of(folder).unwrap_or_else(|why| {
        eprintln!("{why}");
        std::process::exit(2);
    });
    let mut fine = Fine::default();
    if scan {
        fine = Fine {
            near: 1.5,
            meet: 1.2,
            ..Fine::default()
        };
        let mut luck = Luck(319);
        for (case, _) in &mut cases {
            case.given = shaken(&case.given, 0.4, &mut luck);
        }
    }
    let outcomes = measure_all(&cases, &fine, say.as_deref(), jobs);
    let named = |name: &str| Row {
        name: name.to_string(),
        ..Row::default()
    };
    let mut rows = vec![named(AS_IT_IS), named(MUST_ASK)];
    for outcome in &outcomes {
        print!("{}", outcome.said);
        for a in &outcome.answers {
            let found = rows.iter().position(|r| r.name == a.row);
            let r = found.unwrap_or_else(|| {
                rows.push(named(a.row));
                rows.len() - 1
            });
            rows[r].add(a.right, a.state, || a.about.clone());
        }
    }
    println!(
        "{} sheets{}\n",
        cases.len(),
        if scan { ", each as after a scan" } else { "" }
    );
    let (table, silent) = table(&rows);
    println!("{table}");
    let sum = |of: fn(&Outcome) -> usize| outcomes.iter().map(of).sum::<usize>();
    println!(
        "Right sizes that others say too: {}; with a second witness: {}",
        sum(|o| o.in_rings),
        sum(|o| o.witnessed)
    );
    let wrongly: Vec<&String> = outcomes.iter().flat_map(|o| &o.wrongly).collect();
    println!(
        "Sizes made wrong: {}; OTHER SIZES SPEAK FOR THE WRONG NUMBER: {}",
        sum(|o| o.made_wrong),
        wrongly.len()
    );
    wrongly.iter().take(12).for_each(|w| println!("    {w}"));
    let unmarked: Vec<&String> = outcomes.iter().flat_map(|o| &o.unmarked).collect();
    println!(
        "Sizes made wrong, NO QUESTION AND NO MARK AT THE SIZE: {}",
        unmarked.len()
    );
    unmarked.iter().take(12).for_each(|w| println!("    {w}"));
    if unread > 0 || cases.is_empty() {
        eprintln!(
            "{unread} cases could not be read, {} were measured",
            cases.len()
        );
    }
    if silent > 0
        || !wrongly.is_empty()
        || (!scan && !unmarked.is_empty())
        || unread > 0
        || cases.is_empty()
    {
        std::process::exit(1);
    }
}
