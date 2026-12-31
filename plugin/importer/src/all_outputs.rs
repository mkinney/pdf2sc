//! Writes all that the importer makes of each drawing of a folder, so that two states of the code can be compared, and how much
//! processor time it takes, step by step (#288). It is no test and runs only when it is asked for:
//!
//! cargo test --release -p pdf2sc-importer write_all_outputs -- --ignored --nocapture
//!
//! It reads each PDF in target/to-compare and writes into target/outputs. Do it with both states, then compare the two folders with
//! `diff -r`. The times are printed and stand in none of the files. `time_the_steps` does the same for the usual form only, alone.
//! Provenance: original code.

use crate::sizes::{Source, read};
use crate::tests::{MODEL, REVIEW, StandIn};
use crate::tried::{Answers, Doubt, tried};
use crate::{Want, open, sha256};
use pdf2sc_reader::sizes::Unit;
use pdf2sc_reader::{Drawing, Page};
use serde_json::Value;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Milliseconds that this thread had a processor, however busy the computer is.
fn spent() -> f64 {
    let all = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let nanoseconds = all.split(' ').next().and_then(|n| n.parse::<f64>().ok());
    nanoseconds.unwrap_or(0.0) / 1e6
}

fn timed<T>(name: &str, times: &mut String, work: impl FnOnce() -> T) -> T {
    let before = spent();
    let out = work();
    *times += &format!(" {name} {:.1}", spent() - before);
    out
}

/// Every form that a person can hand in, as far as it changes the way through the code.
fn wants() -> Vec<(&'static str, Want)> {
    let with = |thickness, doubt| Want {
        answers: Answers { thickness, doubt },
        ..MODEL
    };
    let mut out = vec![
        ("build", with(None, Doubt::Build)),
        ("stop", with(None, Doubt::Stop)),
        ("build-10", with(Some(10.0), Doubt::Build)),
        ("stop-10", with(Some(10.0), Doubt::Stop)),
        ("review", REVIEW),
    ];
    for (name, unit) in [("mm", Unit::Mm), ("inch", Unit::Inch)] {
        let unit = Some(unit);
        out.push((name, Want { unit, ..MODEL }));
    }
    out
}

/// What was read, before anything is made of it.
fn texts(page: &Page) -> String {
    let size = [page.width, page.height];
    let mut out = format!("{size:?}\n{:#?}\n{:?}\n", page.texts, page.comments);
    for l in &page.lines {
        writeln!(out, "{:?} {}", l.0, l.1.is_some()).expect("a text");
    }
    let rounds = page.arcs.iter().map(|(a, _)| (a.centre, a.radius, a.sweep));
    writeln!(out, "{:?}", rounds.collect::<Vec<_>>()).expect("a text");
    for unit in [None, Some(Unit::Mm), Some(Unit::Inch)] {
        writeln!(out, "{unit:?}: {:#?}", page.sizes_in(unit)).expect("a text");
    }
    if let Ok(sizes) = page.sizes() {
        let (asides, signs) = (page.asides(&sizes), page.unit_signs(&sizes));
        writeln!(out, "{asides:#?}\n{signs:#?}\n{:?}", page.projection()).expect("a text");
    }
    out
}

/// SolidCraft, which makes the very part that the sizes say, when there is one.
fn host(page: &Page, want: Want, source: &Source) -> StandIn {
    let made = page.sizes_in(want.unit).ok().and_then(|sizes| {
        let choice = want.unit.map(|u| crate::choice::Choice::new(page, u));
        let choice = choice.transpose().ok()?;
        let read = read(page, &sizes, source, choice.as_ref(), want.answers.doubt).ok()?;
        tried(read, want.answers, &page.asides(&sizes)).1.ok()
    });
    made.map_or_else(StandIn::default, |t| StandIn::new(&t.built.solid))
}

/// What a picture shows, however it is packed: its size, its kind and a sum of all its pixels.
fn pixels(base64: &str) -> String {
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let value = |c: &u8| SIGNS.iter().position(|s| s == c).unwrap_or(0) as u32;
    let base64 = base64.rsplit(',').next().unwrap_or_default().as_bytes();
    let mut png = Vec::with_capacity(base64.len());
    for four in base64.chunks(4) {
        let bits = four.iter().fold(0, |all, c| all << 6 | value(c));
        png.extend(&bits.to_be_bytes()[1..]);
    }
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder.read_info().expect("a PNG");
    let mut all = vec![0; reader.output_buffer_size().expect("not too large")];
    let info = reader.next_frame(&mut all).expect("its pixels");
    let kind = (info.width, info.height, info.color_type, info.bit_depth);
    format!("{kind:?} {}", sha256::sha256(&all))
}

fn said(opened: &crate::Opened) -> String {
    let mut design: Value = serde_json::from_str(&opened.design).expect("JSON");
    for canvas in design["canvases"].as_array_mut().into_iter().flatten() {
        canvas["data"] = pixels(canvas["data"].as_str().unwrap_or_default()).into();
    }
    format!("{:#}\n{design:#}\n", opened.report)
}

fn steps(page: &Page, source: &Source, times: &mut String) {
    let Ok(sizes) = timed("sizes", times, || page.sizes()) else {
        return;
    };
    let asides = timed("asides", times, || page.asides(&sizes));
    let Ok(read) = timed("file", times, || {
        read(page, &sizes, source, None, Doubt::Build)
    }) else {
        return;
    };
    for (doubt, name) in [(Doubt::Stop, "way-stop"), (Doubt::Build, "ways-build")] {
        let answers = Answers {
            thickness: None,
            doubt,
        };
        let read = read.clone();
        let made = timed(name, times, || tried(read, answers, &asides).1);
        // What the look at SolidCraft's part needs of it.
        if let Ok(made) = made {
            let solid = &made.built.solid;
            timed("volume", times, || solid.volume());
            let skin = crate::edges::Skin::new(solid);
            timed("edges", times, || skin.curves().is_some());
        }
    }
}

/// `out`: where the outputs go. None: only the times.
fn one(path: &Path, name: &str, out: Option<&Path>) -> String {
    let bytes = std::fs::read(path).expect("the drawing");
    let mut times = format!("{name}:");
    let sha256 = sha256::sha256(&bytes);
    let got = Drawing::open(bytes.clone()).and_then(|d| {
        let (page, turn) = timed("page", &mut times, || d.read_upright(0))?;
        timed("picture", &mut times, || d.paint_turned(0, turn))?;
        Ok((page, d.pages()))
    });
    let page = got.ok().map(|(page, pages)| {
        let sha256 = sha256.as_str();
        let source = Source {
            name,
            sha256,
            pages,
            kind: "pdf",
        };
        (page, source)
    });
    if let Some((page, source)) = &page {
        steps(page, source, &mut times);
        if let Some(out) = out {
            std::fs::write(out.join(format!("{name}.page")), texts(page)).expect("written");
        }
    }
    times += " | all:";
    for (what, want) in wants().into_iter().take(if out.is_some() { 7 } else { 2 }) {
        let host = |(page, source): &(Page, Source)| host(page, want, source);
        let mut host = page.as_ref().map(host).unwrap_or_default();
        let work = || open(bytes.clone(), name, want, &mut host);
        let opened = timed(what, &mut times, work);
        let said = opened.map_or_else(|why| format!("{why:?}"), |opened| said(&opened));
        if let Some(out) = out {
            std::fs::write(out.join(format!("{name}.{what}")), said).expect("written");
        } else {
            let first = said.lines().find(|l| l.contains("\"summary\""));
            times += &format!("\n    {}\n   ", first.unwrap_or(&said).trim());
        }
    }
    times
}

fn sheets(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("a file").path();
        if path.is_dir() {
            sheets(&path, out);
        } else if path.extension().is_some_and(|e| e == "pdf") {
            out.push(path);
        }
    }
}

fn each(from: &str, out: Option<&Path>, workers: usize) {
    let from = target().join(from);
    let mut all = Vec::new();
    sheets(&from, &mut all);
    all.sort();
    let all = Mutex::new(all.into_iter());
    let next = || all.lock().expect("no panic").next();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(path) = next() {
                    let name = path.strip_prefix(&from).expect("in it").to_string_lossy();
                    println!("{}", one(&path, &name.replace('/', "~"), out));
                }
            });
        }
    });
}

fn target() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
}

#[test]
#[ignore = "a tool to compare two states of the code"]
fn write_all_outputs() {
    let out = target().join("outputs");
    std::fs::create_dir_all(&out).expect("a folder");
    each("to-compare", Some(&out), 3);
}

/// The sheets of `make.py --full`, in target/full.
#[test]
#[ignore = "a tool to see where the time goes"]
fn time_the_steps() {
    each("full", None, 1);
}
