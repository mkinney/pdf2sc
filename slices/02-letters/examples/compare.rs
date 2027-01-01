//! Reads pictures with both readers of letters, this slice and the one of `reader/src/scan`, and prints one line of JSON for
//! each: what each of them says at which place, how many doubts it has there, and how long it took. The places are pixels of
//! the picture as it was opened, `wide` pixels wide: a very large one is made smaller. Both
//! get the same grey pixels. `tests/compare.py` makes the pictures and judges the answers.
//!
//!     cargo run --release --example compare -- FILE.png [MORE.png ...]
//!
//! With each picture come the sizes that the rules make of it, and the whole rounds and the lines of the drawing. Of a PDF only these are printed, read from its own lines and
//! texts: the truth for a picture of the same page.
//!
//! It opens these files and nothing else, and has no network.
//! Provenance: original code.

use pdf2sc_letters::doubt::named;
use pdf2sc_letters::ink::{Page, Picture};
use pdf2sc_letters::read::Reader;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::Doubt;
use pdf2sc_reader::{Drawing, Refusal};
use pdf2sc_sheet::Margin;
use std::time::Instant;

/// Points for one pixel, as for a picture that does not say how fine it is.
const STEP: f64 = 72.0 / 200.0;
/// The part of a letter's height that a capital is high, in a page of the reader.
const CAPITAL: f64 = 0.72;
/// Radians: an arc that goes on so far is a round.
const WHOLE: f64 = 5.8;

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 32 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out + "\""
}

fn said(text: &str, [x0, y0, x1, y1]: [f64; 4], doubts: &[String]) -> String {
    let doubts: Vec<String> = doubts.iter().map(|d| quoted(d)).collect();
    format!(
        "{{\"text\": {}, \"box\": [{x0:.1}, {y0:.1}, {x1:.1}, {y1:.1}], \"doubts\": [{}]}}",
        quoted(text),
        doubts.join(", ")
    )
}

fn answer(refused: Option<String>, texts: &[String], start: Instant) -> String {
    let refused = refused.map_or("null".to_string(), |r| quoted(&r));
    let ms = start.elapsed().as_millis();
    format!(
        "{{\"refused\": {refused}, \"ms\": {ms}, \"texts\": [{}]}}",
        texts.join(", ")
    )
}

/// Each size: its kind, its value, and whether it has a doubt beside "read from a picture".
fn sizes(page: Result<pdf2sc_reader::Page, Refusal>) -> String {
    let sizes = page.and_then(|p| p.sizes()).map(|s| s.sizes);
    let all = sizes.unwrap_or_default().into_iter().filter_map(|s| {
        let doubts = s.doubts.iter().filter(|d| !matches!(d, Doubt::Picture));
        let marked = doubts.count() > 0;
        s.value
            .map(|v| format!("[\"{:?}\", {v}, {marked}]", s.kind))
    });
    format!("[{}]", all.collect::<Vec<_>>().join(", "))
}

/// The rounds that go all the way, `[x, y, radius]`, and the lines, `[x, y, x, y]`: the drawing that is left beside the letters.
fn drawn(page: Result<pdf2sc_reader::Page, Refusal>, wide: usize) -> String {
    let Ok(page) = page else {
        return "\"rounds\": [], \"lines\": []".to_string();
    };
    let k = wide as f64 / page.width;
    let row = |all: &[f64]| {
        let all: Vec<String> = all.iter().map(|n| format!("{:.1}", n * k)).collect();
        format!("[{}]", all.join(", "))
    };
    let whole = page.arcs.iter().filter(|(a, _)| a.sweep.abs() > WHOLE);
    let rounds = whole.map(|(a, _)| row(&[a.centre[0], a.centre[1], a.radius]));
    let lines = page.lines.iter().map(|(ends, _)| row(&ends.concat()));
    format!(
        "\"rounds\": [{}], \"lines\": [{}]",
        rounds.collect::<Vec<_>>().join(", "),
        lines.collect::<Vec<_>>().join(", ")
    )
}

fn today(shot: &Shot) -> String {
    let start = Instant::now();
    let page = match shot.read() {
        Ok(page) => page,
        Err(why) => return answer(Some(format!("{why:?}")), &[], start),
    };
    let k = shot.picture().0[0] as f64 / page.width;
    let doubtful = page.texts.iter().flat_map(|t| &t.unclear);
    let doubtful: Vec<[f64; 2]> = doubtful.map(|d| d.at.map(|n| n * k)).collect();
    let texts = page.texts.iter().map(|t| {
        let ([x, y], [a, b]) = (t.at, t.along);
        let ends = [0.0, t.width];
        let highs = [0.0, CAPITAL * t.height];
        let corners = ends
            .iter()
            .flat_map(|u| highs.map(|v| [(x + u * a + v * b) * k, (y + u * b - v * a) * k]));
        let mut own = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for [x, y] in corners {
            own = [own[0].min(x), own[1].min(y), own[2].max(x), own[3].max(y)];
        }
        let inside = |p: &&[f64; 2]| {
            p[0] >= own[0] - 1.0
                && p[0] <= own[2] + 1.0
                && p[1] >= own[1] - 1.0
                && p[1] <= own[3] + 1.0
        };
        let doubts = doubtful.iter().filter(inside).count();
        said(&t.text, own, &vec!["Sign".to_string(); doubts])
    });
    answer(None, &texts.collect::<Vec<_>>(), start)
}

fn slice(reader: &Reader, shot: &Shot) -> String {
    let ([w, h], grey) = shot.picture();
    let page = Page {
        width: w as f64 * STEP,
        height: h as f64 * STEP,
        pictures: vec![Picture {
            w,
            h,
            grey: grey.to_vec(),
            to_page: [STEP, 0.0, 0.0, STEP, STEP / 2.0, STEP / 2.0],
        }],
        ..Page::default()
    };
    let start = Instant::now();
    let read = match reader.read(&page) {
        Ok(read) => read,
        Err(why) => return answer(Some(format!("{why:?}")), &[], start),
    };
    let texts = read.texts.iter().map(|t| {
        let value = t.claim.value();
        let a = value.area;
        let own = [a.left, a.top, a.right, a.bottom].map(|n| n / STEP);
        let mut doubts: Vec<String> = named(&t.claim).map(|d| format!("{d:?}")).collect();
        if t.claim.margin() == Margin::Narrow {
            doubts.push("Narrow".to_string());
        }
        said(&value.letters, own, &doubts)
    });
    answer(None, &texts.collect::<Vec<_>>(), start)
}

fn main() -> Result<(), String> {
    let reader = Reader::new().ok_or("the numbers of this crate are broken")?;
    for file in std::env::args().skip(1) {
        let bytes = std::fs::read(&file).map_err(|e| format!("a file cannot be opened: {e}"))?;
        if bytes.starts_with(b"%PDF") {
            let page = Drawing::open(bytes).and_then(|d| d.read(0));
            println!(
                "{{\"file\": {}, \"sizes\": {}}}",
                quoted(&file),
                sizes(page)
            );
            continue;
        }
        let line = match Shot::open(&bytes) {
            Ok(shot) => format!(
                "{{\"file\": {}, \"wide\": {}, \"sizes\": {}, {}, \"today\": {}, \"slice\": {}}}",
                quoted(&file),
                shot.picture().0[0],
                sizes(shot.read()),
                drawn(shot.read(), shot.picture().0[0]),
                today(&shot),
                slice(&reader, &shot)
            ),
            Err(why) => format!("{{\"file\": {}, \"shut\": \"{why:?}\"}}", quoted(&file)),
        };
        println!("{line}");
    }
    Ok(())
}
