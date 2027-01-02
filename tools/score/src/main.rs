//! What each slice (#301) says today, for the scoreboard. It judges nothing: that is done in Python, which shares no code with this.
//!
//! pdf2sc-score cases             reads lines `{"slice": "5", "name": ..., "text": ...}`, writes `{"name": ..., "said": [...]}` for each
//! pdf2sc-score sheets [THREADS]  reads lines `{"name": ..., "pdf": path, "truth": {...}, "with": [["5"], ["5", "8"]]}`: the part of
//!                                each sheet as it is today, and with the true answer of these slices put in (truth.rs)
//! pdf2sc-score answers [THREADS]  reads lines `{"name": ..., "pdf": path, "answers": [...]}`: what each answer of a person makes of a sheet
//! Provenance: original code.

mod add;
mod answers;
mod case;
mod drawn;
mod kinds;
mod look;
mod truth;

use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

fn small(job: &Value) -> Value {
    let word = |key: &str| job[key].as_str().unwrap_or_default();
    let said = case::Case::read(word("text")).and_then(|case| look::look(word("slice"), &case));
    match said {
        Ok(said) => json!({"name": word("name"), "said": said}),
        Err(why) => json!({"name": word("name"), "fault": why}),
    }
}

/// Each job on one of the threads. A job that breaks is a fault of that job alone.
fn each(jobs: &[Value], threads: usize, work: &(dyn Fn(&Value) -> Value + Sync)) {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(std::io::stdout()));
    let run = || {
        while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let done = catch_unwind(AssertUnwindSafe(|| work(job)));
            let done = done.unwrap_or_else(|_| json!({"name": job["name"], "fault": "it broke"}));
            if let Ok(mut out) = out.lock() {
                let _ = writeln!(out, "{done}");
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..threads {
            // As much room as a program has: the reader goes deep on a large page.
            let thread = std::thread::Builder::new().stack_size(64 << 20);
            if let Err(why) = thread.spawn_scoped(scope, run) {
                eprintln!("no thread: {why}");
            }
        }
    });
}

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
    let threads = args.next().and_then(|n| n.parse().ok()).unwrap_or(16);
    let lines = std::io::stdin().lock().lines();
    let jobs: Vec<Value> = lines
        .map_while(Result::ok)
        .filter_map(|line| serde_json::from_str(&line).ok())
        .collect();
    match what.as_str() {
        "cases" => each(&jobs, threads, &small),
        "sheets" => each(&jobs, threads, &truth::sheet),
        "answers" => each(&jobs, threads, &answers::sheet),
        _ => {
            eprintln!("pdf2sc-score cases|sheets|answers [threads], and the jobs as lines of JSON");
            std::process::exit(2);
        }
    }
}
