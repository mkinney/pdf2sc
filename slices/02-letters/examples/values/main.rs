//! Cuts drawings into their values, and asks the reader of this slice about each value alone (#525). One value is one case: a
//! size with its limits, a note, a sign with its number, a frame with all its boxes.
//!
//!     cargo run --release -p pdf2sc-letters --example values -- cut OUT FILE.pdf ...      writes OUT/cases.tsv
//!     cargo run --release -p pdf2sc-letters --example values -- ask CASES.tsv             says what is read, a line for each case
//!
//!     cargo run --release -p pdf2sc-letters --example values -- lines OUT FILE.pdf ...    writes OUT/lines.tsv
//!
//! `lines` writes all that is drawn on a page, for the question what a value measures (`slices/07-ties/sheets/values.py`).
//! `cut` takes the rows and the shapes of the catalogue (`examples/catalogue`, #493), with the same keys, so a list of labels holds
//! for both. A line of `cases.tsv`: the sheet by its number and never its name, where the value stands, how it is turned, and the
//! case as `case.rs` describes it. What is cut out of a private drawing is private: then OUT lies outside of this repository.
//!
//! With `--labels LIST` behind OUT, shapes that are no writing (`none`) are left out, and two numbers below each other stay two
//! sizes. LIST: `key<TAB>label`, as `tests/values.py agreed` writes it.
//!
//! What is left out is printed as counts and listed in `left.tsv`: rows whose digits lie over each other, and arrow tips and other
//! shapes at a value that are no writing. The counts are lower bounds: each filled shape of four corners or fewer that is not in
//! units of a font, and each bare upright stroke, is dropped without a row there, also when it is a minus or a point (#618).
//!
//! `ask` takes any table with the columns `cap`, `wide`, `high` and `ink`, so made-up cases go the same way.
//!
//! It opens the files that are named and nothing else, and has no network. Provenance: original code.

mod boxes;
mod case;
mod cells;
mod group;
mod left;
#[allow(dead_code)]
#[path = "../catalogue/rows.rs"]
mod rows;
#[allow(dead_code)]
#[path = "../catalogue/shapes.rs"]
mod shapes;
#[allow(dead_code)]
#[path = "../catalogue/take.rs"]
mod take;

use boxes::Lines;
use group::Says;
use hayro::hayro_interpret::kurbo::{Affine, Point, Rect, Shape};
use left::{Left, Why};
use rows::Row;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

const THREADS: usize = 6;
/// As in the catalogue: a sign that stands alone at a text is one when its shape is on so many sheets.
const ALONE: usize = 3;

/// Does the work for each item on a few threads, and keeps the order.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Result<Vec<R>, String> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut out = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(i) else {
                return out;
            };
            out.push((i, work(item)));
        }
    };
    let mut all: Vec<(usize, R)> = Vec::new();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(some)).collect();
        for thread in threads {
            all.extend(thread.join().map_err(|_| "a part of the work stopped")?);
        }
        Ok::<(), String>(())
    })?;
    all.sort_by_key(|(i, _)| *i);
    Ok(all.into_iter().map(|(_, r)| r).collect())
}

/// The rows of a page, what can stand around them, and the boxes of its filled arrow tips.
type Taken = Result<(Vec<Row>, Lines, Vec<Rect>), String>;

/// What a list of labels (`key<TAB>label`) says about each shape.
fn says(labels: Option<&str>, keys: &[u64]) -> Result<Vec<Says>, String> {
    let text = labels.map(std::fs::read_to_string).transpose();
    let text = text.map_err(|e| format!("the labels: {e}"))?;
    let text = text.unwrap_or_default();
    let of = |label: &str| match label {
        "none" => Says::Nothing,
        "box" => Says::Square,
        "." | "," | "°" => Says::Digit,
        l if l.len() == 1 && l.as_bytes()[0].is_ascii_digit() => Says::Digit,
        _ => Says::Sign,
    };
    let pairs = text.lines().filter_map(|l| l.split_once('\t'));
    let all: HashMap<&str, Says> = pairs.map(|(key, label)| (key, of(label))).collect();
    let one = |key: &u64| all.get(format!("{key:016x}").as_str()).copied();
    Ok(keys.iter().map(|k| one(k).unwrap_or_default()).collect())
}

/// The filled arrow tips that stand nearer to a value than a blank is wide.
fn heads_at(values: &[group::Value], heads: &[Rect]) -> Vec<Left> {
    let parts: Vec<&group::Part> = values.iter().flat_map(|v| &v.parts).collect();
    let near = |head: &&Rect| {
        parts.iter().any(|p| {
            let area = group::level(p.turned).transform_rect_bbox(**head);
            group::gap(area, p.area) < rows::BLANK * p.cap
        })
    };
    let one = |area: &Rect| Left {
        why: Why::Head,
        signs: Vec::new(),
        area: *area,
        turned: 0.0,
    };
    heads.iter().filter(near).map(one).collect()
}

/// The box on the page of an area that is turned to be read level.
fn corners(area: Rect, turned: f64) -> String {
    let b = group::level(-turned).transform_rect_bbox(area);
    format!("{:.1},{:.1},{:.1},{:.1}", b.x0, b.y0, b.x1, b.y1)
}

fn cut(out: &Path, labels: Option<&str>, files: &[String]) -> Result<String, String> {
    let taken: Vec<Taken> = each(files, |file| {
        let taken = take::take(file)?;
        let lines = Lines::of(&taken.marks, &taken.lines);
        let mut rows = rows::rows(&taken.marks);
        rows.extend(cells::cells(&taken.marks, &rows, &lines));
        let heads = taken.lines.iter().filter(|m| m.filled);
        let heads = heads.map(|m| m.on_page().bounding_box()).collect();
        Ok((rows, lines, heads))
    })?;
    let mut shapes = shapes::Shapes::default();
    let mut sheets = Vec::new();
    let mut refused = 0;
    for (sheet, one) in taken.into_iter().enumerate() {
        match one {
            Ok((rows, lines, heads)) => {
                let rows = rows.into_iter().map(|r| {
                    let which = shapes.add(&r);
                    (r, which)
                });
                sheets.push((sheet, rows.collect::<Vec<_>>(), lines, heads));
            }
            Err(why) => {
                refused += 1;
                eprintln!("sheet {sheet} is left out: {why}");
            }
        }
    }
    let mut on: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); shapes.kinds.len()];
    for (sheet, rows, ..) in &sheets {
        for which in rows.iter().flat_map(|(_, which)| which) {
            on[*which].insert(*sheet);
        }
    }
    let keys: Vec<u64> = shapes.kinds.iter().map(|k| k.key).collect();
    let says = says(labels, &keys)?;
    let mut table = String::from("sheet\tplace\tturned\tcap\twide\thigh\tparts\tink\n");
    let mut count = 0;
    let mut out_of = String::from("sheet\tplace\twhat\tkey\tink\n");
    let mut by: HashMap<&str, usize> = HashMap::new();
    for (sheet, mut rows, lines, heads) in sheets {
        rows.retain(|(row, which)| !row.alone || on[which[0]].len() >= ALONE);
        let (values, mut left) = group::values(rows, &lines, &says);
        left.extend(heads_at(&values, &heads));
        for one in left {
            *by.entry(one.why.name()).or_insert(0) += 1;
            let key = match (one.why, one.signs.first()) {
                (Why::Tip | Why::Other, Some(s)) => format!("{:016x}", keys[s.shape]),
                _ => String::new(),
            };
            let what = format!("{:?}", one.why).to_lowercase();
            let place = corners(one.area, one.turned);
            let mut ink = String::new();
            for placed in &one.signs {
                let sign = &placed.sign;
                let from = one.area.origin();
                case::ink(
                    &mut ink,
                    &take::corners(&sign.path, 0.05),
                    sign.filled,
                    sign.pen,
                    from,
                );
            }
            let ink = ink.trim_end();
            let _ = writeln!(out_of, "{sheet}\t{place}\t{what}\t{key}\t{ink}");
        }
        for value in values {
            let first = &value.parts[0];
            let whole = value.parts.iter().map(|p| p.area);
            let whole = whole.reduce(|a, b| a.union(b)).unwrap_or(first.area);
            let _ = writeln!(
                table,
                "{sheet}\t{}\t{:.1}\t{}",
                corners(whole, first.turned),
                first.turned,
                case::line(&value, &keys)
            );
            count += 1;
        }
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::write(out.join("cases.tsv"), table).map_err(|e| format!("cases.tsv: {e}"))?;
    let of = |why: Why| format!("{} {}", by.get(why.name()).unwrap_or(&0), why.name());
    let said = Why::ALL.map(of);
    std::fs::write(out.join("left.tsv"), out_of).map_err(|e| format!("left.tsv: {e}"))?;
    Ok(format!(
        "{} sheets ({refused} refused), {count} values, {} shapes\nleft out: {}",
        files.len(),
        keys.len(),
        said.join(", ")
    ))
}

/// Everything that is drawn on each page as ink, in hundredths of a point of the page: what a value measures (kind B) is in it.
fn lines(out: &Path, files: &[String]) -> Result<String, String> {
    let all: Vec<Result<String, String>> = each(files, |file| {
        let taken = take::take(file)?;
        let small = taken.marks.iter().filter(|m| m.filled);
        let mut text = String::new();
        for mark in small.chain(&taken.strokes).chain(&taken.lines) {
            // What is too large for a letter when it is joined has come as its strokes already.
            let size = mark.on_page().bounding_box().size().max_side();
            let again = !mark.filled && mark.to_page == Affine::IDENTITY && size > 0.0;
            if !again {
                let drawn = take::corners(&mark.on_page(), 0.05);
                case::ink(&mut text, &drawn, mark.filled, mark.pen, Point::ZERO);
            }
        }
        Ok(text)
    })?;
    let mut table = String::from("sheet\tink\n");
    for (sheet, text) in all.iter().enumerate() {
        match text {
            Ok(text) => {
                let _ = writeln!(table, "{sheet}\t{}", text.trim_end());
            }
            Err(why) => eprintln!("sheet {sheet} is left out: {why}"),
        }
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::write(out.join("lines.tsv"), table).map_err(|e| format!("lines.tsv: {e}"))?;
    Ok(format!("{} sheets", files.len()))
}

fn ask(file: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let column = |name: &str| {
        let at = head.iter().position(|h| *h == name);
        at.ok_or(format!("{}: no column {name}", file.display()))
    };
    let (cap, wide, high, ink) = (
        column("cap")?,
        column("wide")?,
        column("high")?,
        column("ink")?,
    );
    let lines: Vec<&str> = lines.collect();
    let parts: Vec<&[&str]> = lines.chunks(64).collect();
    let said = each(&parts, |some| -> Result<Vec<String>, String> {
        let reader = pdf2sc_letters::Reader::new().ok_or("the numbers of the reader are broken")?;
        let one = |line: &&str| {
            let cells: Vec<&str> = line.split('\t').collect();
            let cell = |at: usize| cells.get(at).copied().unwrap_or_default();
            let page = case::page(cell(cap), cell(wide), cell(high), cell(ink))?;
            Ok(case::said(&reader, &page))
        };
        some.iter().map(one).collect()
    })?;
    let mut out = String::new();
    for some in said {
        for line in some? {
            let _ = writeln!(out, "{line}");
        }
    }
    Ok(out.trim_end().to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["cut", out, "--labels", labels, _, ..] => cut(Path::new(out), Some(labels), &args[4..]),
        ["cut", out, _, ..] => cut(Path::new(out), None, &args[2..]),
        ["lines", out, _, ..] => lines(Path::new(out), &args[2..]),
        ["ask", cases] => ask(Path::new(cases)),
        _ => Err("values cut OUT FILE.pdf ...   or   values ask CASES.tsv".into()),
    };
    match done {
        Ok(said) => println!("{said}"),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}
