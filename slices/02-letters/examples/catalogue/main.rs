//! A catalogue of the shapes that drawings use, where the PDF draws its letters as lines or outlines (#493): each different
//! letter or sign once, with how often it comes, on how many sheets, filled or by strokes, and how high; and each different row
//! of them, with what this slice reads there.
//!
//!     cargo run --release -p pdf2sc-letters --example catalogue -- OUT FILE.pdf ...
//!
//! It writes into the folder OUT, and only there:
//!
//! - `shapes.tsv`: a line for each shape, the most frequent first. The first column is its number;
//! - `rows.tsv`: a line for each different row: the numbers of its shapes (`_` is a blank, `~` a gap
//!   beside a narrow sign that can be one), and what the reader says;
//! - `places.tsv`: a line for each row on each sheet, with its box. A sheet has a number, never its name;
//! - `grid-01.png` ...: the shapes as pictures, with their numbers, for the person who labels them.
//!
//! It opens the files that are named and nothing else, and has no network. What it writes shows pieces of the drawings: for
//! private drawings OUT lies outside of this repository. `tests/catalogue.py` makes the table from it and the labels.
//! Provenance: original code.

mod ask;
mod grid;
mod rows;
mod shapes;
mod take;

use rows::{Gap, Row};
use shapes::{Kind, Shapes};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// A sign that stands alone at a text is taken for one when its shape is on so many sheets.
const ALONE: usize = 3;

fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// One row of one sheet, with the shape of each of its signs.
type Found = (usize, Row, Vec<usize>);

/// For each shape its places: the sheet, and how high it is there in points.
fn places(all: &[Found], kinds: usize) -> Vec<Vec<(usize, f64)>> {
    let mut out = vec![Vec::new(); kinds];
    for (sheet, row, which) in all {
        for (sign, k) in row.signs.iter().zip(which) {
            out[*k].push((*sheet, sign.area.height()));
        }
    }
    out
}

fn sheets(places: &[(usize, f64)]) -> usize {
    let all: BTreeSet<usize> = places.iter().map(|p| p.0).collect();
    all.len()
}

fn words(row: &Row, which: &[usize]) -> String {
    let mut out = String::new();
    for (sign, n) in row.signs.iter().zip(which) {
        let gap = match sign.gap {
            Gap::No => "",
            Gap::Unclear => "~ ",
            Gap::Blank => "_ ",
        };
        let _ = write!(out, "{gap}{n} ");
    }
    out.trim_end().to_string()
}

fn run(out: &Path, files: &[String]) -> Result<String, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut shapes = Shapes::default();
    let mut all: Vec<Found> = Vec::new();
    let (mut refused, mut named, mut pictures, mut heads) = (0, 0, 0, 0);
    for (sheet, file) in files.iter().enumerate() {
        match take::take(file) {
            Ok(taken) => {
                named += taken.named;
                pictures += taken.pictures;
                heads += taken.heads;
                for row in rows::rows(&taken.marks) {
                    let which = shapes.add(&row);
                    all.push((sheet, row, which));
                }
            }
            Err(why) => {
                refused += 1;
                eprintln!("sheet {sheet} is left out: {why}");
            }
        }
    }
    // The most frequent first; where two are as frequent, the one that came first.
    let on = places(&all, shapes.kinds.len());
    all.retain(|(_, row, which)| !row.alone || sheets(&on[which[0]]) >= ALONE);
    let on = places(&all, shapes.kinds.len());
    let mut order: Vec<usize> = (0..on.len()).filter(|k| !on[*k].is_empty()).collect();
    order.sort_by_key(|k| std::cmp::Reverse(on[*k].len()));
    let mut number = vec![0; on.len()];
    order.iter().enumerate().for_each(|(n, k)| number[*k] = n);
    let kinds: Vec<&Kind> = order.iter().map(|k| &shapes.kinds[*k]).collect();
    let mut table = String::from("shape\tkey\tplaces\tsheets\tink\thigh\tfont\n");
    for (n, (kind, k)) in kinds.iter().zip(&order).enumerate() {
        let high = middle(on[*k].iter().map(|p| p.1).collect());
        let ink = if kind.filled { "filled" } else { "strokes" };
        let font = if kind.em { "font" } else { "page" };
        let (places, on) = (on[*k].len(), sheets(&on[*k]));
        let _ = writeln!(
            table,
            "{n}\t{:016x}\t{places}\t{on}\t{ink}\t{high:.1}\t{font}",
            kind.key
        );
    }
    let mut different: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut lies = String::from("sheet\tturned\tcap\tleft\ttop\tright\tbottom\trow\n");
    for (i, (sheet, row, which)) in all.iter().enumerate() {
        let which: Vec<usize> = which.iter().map(|k| number[*k]).collect();
        let (words, b) = (words(row, &which), row.page);
        let _ = writeln!(
            lies,
            "{sheet}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{words}",
            row.turned, row.cap, b.x0, b.y0, b.x1, b.y1
        );
        different.entry(words).or_default().push(i);
    }
    let firsts: Vec<&Row> = different.values().map(|own| &all[own[0]].1).collect();
    let said = ask::ask(&firsts)?;
    let mut lines = String::from("places\tsheets\tsure\tread\trow\n");
    for ((words, own), said) in different.iter().zip(&said) {
        let on: BTreeSet<usize> = own.iter().map(|i| all[*i].0).collect();
        let _ = writeln!(
            lines,
            "{}\t{}\t{}\t{}\t{words}",
            own.len(),
            on.len(),
            said.sure,
            said.letters
        );
    }
    for (name, text) in [
        ("shapes.tsv", &table),
        ("rows.tsv", &lines),
        ("places.tsv", &lies),
    ] {
        std::fs::write(out.join(name), text).map_err(|e| format!("{name}: {e}"))?;
    }
    let grids = grid::grids(out, &kinds)?;
    let count: usize = on.iter().map(Vec::len).sum();
    Ok(format!(
        "{} sheets ({refused} refused), {count} places, {} different drawings, {} shapes, {} rows, {} different rows, {grids} grids; \
         {named} letters that the files name, {pictures} pictures and {heads} arrow heads are not in it",
        files.len(),
        shapes
            .exact
            .values()
            .filter(|k| !on[**k].is_empty())
            .count(),
        kinds.len(),
        all.len(),
        different.len()
    ))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [out, files @ ..] = args.as_slice() else {
        eprintln!("catalogue OUT FILE.pdf ...");
        std::process::exit(2);
    };
    match run(Path::new(out), files) {
        Ok(said) => println!("{said}"),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}
