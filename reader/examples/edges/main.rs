//! Counts the pictures in which edges of a part that lie in a row come out as a dashed line, or as one line across a gap (#565). Two
//! versions of the reader are compared picture by picture, so that none that was right is wrong afterwards.
//! Usage: cargo run --release --features picture --example edges -- [--full] [--dpi 150] [--write FILE] [--against FILE]
//! `--write`: the names of the wrong pictures, one in a row. `--against`: such a file of another version, and it fails when a picture is
//! wrong now that is not in it. tests/sheets/README.md says how to get the one of `main`.
//! Without `--full`: 3 looks at 150 dpi. With it: 7 looks, 100 to 300 dpi.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;
#[path = "../../tests/common/faulty.rs"]
mod faulty;
#[path = "../../tests/common/lower.rs"]
mod lower;
#[path = "../../tests/common/parts.rs"]
mod parts;
#[path = "../../tests/common/worn.rs"]
mod worn;

use parts::{Case, Comb, Side};
use std::collections::BTreeSet;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const THREADS: usize = 5;
const CHANCE: usize = 300;

fn groups() -> Vec<(&'static str, Vec<Case>)> {
    let round = [&[10.0, 20.0][..], &[10.0, 12.0, 20.0], &[10.0, 18.0, 20.0]];
    let round = round.iter().flat_map(|r| parts::parting(r, [0.0; 2]));
    let slots = [
        Comb::of(25.0, &[[10.0, 4.0, 8.0]; 3], Side::Upright),
        Comb::of(25.0, &[[6.0, 4.0, 5.0]; 6], Side::Upright),
        Comb::of(25.0, &[[22.0, 2.0, 5.0]; 3], Side::Upright),
        Comb::of(30.0, &[[3.0, 3.0, 22.0]; 9], Side::Upright),
        Comb::of(30.0, &[[2.5, 5.0, 20.0]; 7], Side::Upright),
        Comb::of(20.0, &[[8.0, 3.0, 2.0]; 5], Side::Upright),
    ];
    vec![
        ("collars, bore in the middle", round.collect()),
        ("collars, bore off the middle", parts::eccentric()),
        (
            "slots and fins",
            slots.iter().flat_map(Comb::cases).collect(),
        ),
        ("V grooves", parts::vees()),
        ("shallow grooves", parts::shallow()),
        ("lands with round corners", parts::soft()),
        ("by chance", (0..CHANCE).map(parts::by_chance).collect()),
    ]
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let of = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        Some(args.get(at + 1).expect("a value").clone())
    };
    let (looks, dpis) = if args.iter().any(|a| a == "--full") {
        (&worn::LOOKS[..], &[100.0, 150.0, 200.0, 300.0][..])
    } else {
        (&lower::LOOKS[..], &[150.0][..])
    };
    let one = of("--dpi").map(|d| [d.parse().expect("--dpi needs a number")]);
    let dpis = one.as_ref().map_or(dpis, |one| &one[..]);
    let groups = groups();
    let mut work = Vec::new();
    for (g, (_, cases)) in groups.iter().enumerate() {
        for (k, case) in cases.iter().enumerate() {
            let all = dpis
                .iter()
                .flat_map(|d| looks.iter().map(move |l| (*d, *l)));
            // Of those by chance each has one look.
            let is_one = groups[g].0 == "by chance";
            let all = all
                .enumerate()
                .filter(|(n, _)| !is_one || n % looks.len() == k % looks.len());
            work.extend(all.map(|(_, (dpi, look))| (g, case, dpi, look)));
        }
    }
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let some = || {
        while let Some((g, case, dpi, look)) = work.get(next.fetch_add(1, Ordering::Relaxed)) {
            let got = lower::lines_at(&case.content, look, *dpi);
            let is_wrong = got.map(|got| !(case.faults)(&got).is_empty());
            let name = format!("{}, {dpi} dpi, {look}", case.name);
            done.lock().unwrap().push((*g, name, is_wrong));
        }
    };
    std::thread::scope(|all| (0..THREADS).for_each(|_| drop(all.spawn(some))));
    let done = done.into_inner().unwrap();
    let wrong = || done.iter().filter(|d| d.2 == Some(true));
    let names: BTreeSet<&str> = wrong().map(|d| d.1.as_str()).collect();
    let other = of("--against").map(|f| std::fs::read_to_string(f).expect("a text file"));
    let other: Option<BTreeSet<&str>> = other.as_ref().map(|o| o.lines().collect());
    println!(
        "{:30}{:>9}{:>8}{:>7}{:>7}{:>7}",
        "", "pictures", "refused", "wrong", "worse", "better"
    );
    for (g, (title, _)) in groups.iter().enumerate() {
        let mine = || done.iter().filter(|d| d.0 == g);
        let refused = mine().filter(|d| d.2.is_none()).count();
        let now = mine().filter(|d| d.2 == Some(true)).count();
        let against = |is_worse: bool| {
            let is = |d: &&(usize, String, Option<bool>)| {
                let was = other.as_ref().is_some_and(|o| o.contains(d.1.as_str()));
                d.2 == Some(is_worse) && was != is_worse
            };
            other
                .as_ref()
                .map_or("-".into(), |_| mine().filter(is).count().to_string())
        };
        let (worse, better) = (against(true), against(false));
        println!(
            "{title:30}{:9}{refused:8}{now:7}{worse:>7}{better:>7}",
            mine().count()
        );
    }
    if let Some(file) = of("--write") {
        let all: Vec<&str> = names.iter().copied().collect();
        std::fs::write(file, all.join("\n") + "\n").expect("written");
    }
    let worse: Vec<&&str> = names
        .iter()
        .filter(|n| other.as_ref().is_some_and(|o| !o.contains(**n)))
        .collect();
    if worse.is_empty() {
        return ExitCode::SUCCESS;
    }
    println!("\nRED: right there and wrong here:");
    worse.iter().for_each(|n| println!("{n}"));
    ExitCode::FAILURE
}
