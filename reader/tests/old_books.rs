//! Counts what the reader makes of single parts out of textbooks that were printed before 1931 (#417), against
//! tests/old-books/truth.json, which two readings by eye agreed on. It prints a row for each picture. The rules of the count are
//! those of web/tests/public.mjs. Original code. The table: cargo test --release --test old_books -- --nocapture

use pdf2sc_reader::Refusal;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Size, Sizes, Unit};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Pixels at 300 dpi, 18 points: so far a number may stand from its place in the list.
const NEAR: f64 = 75.0;
/// The one wrong number without a mark of its own that the first count found, on 2026-12-31: the drawing, and how it is read.
/// No other is allowed. The repair takes this line out.
const KNOWN: [(&str, &str); 1] = [("leeds09-pulley", r#"angle "6°" for "diameter" "6\"""#)];
/// Pictures that are read side by side.
const SIDE_BY_SIDE: usize = 3;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tests/old-books")
}

fn lists() -> Map<String, Value> {
    serde_json::from_slice(&std::fs::read(folder().join("truth.json")).unwrap()).unwrap()
}

/// One thing that was read, a size or a note.
struct Got {
    at: [f64; 2],
    kind: &'static str,
    value: Option<f64>,
    tolerance: [f64; 2],
    count: usize,
    text: String,
    /// It says more than that it is from a picture.
    marked: bool,
}

/// Every number from a picture says so. That mark tells nothing about one number, so it is not counted as one here.
fn marked(name: &str, text: &str, doubts: &[Doubt]) -> bool {
    assert!(doubts.contains(&Doubt::Picture), "{name}: {text} passes");
    doubts.iter().any(|d| *d != Doubt::Picture)
}

fn size(name: &str, s: &Size, scale: [f64; 2]) -> Got {
    let middle = |k: usize| s.corners.iter().map(|c| c[k]).sum::<f64>() / 4.0 * scale[k];
    Got {
        at: [middle(0), middle(1)],
        kind: match s.kind {
            Kind::Length => "length",
            Kind::Diameter => "diameter",
            Kind::Radius => "radius",
            Kind::Angle => "angle",
        },
        value: s.value,
        tolerance: s.tolerance.map_or([0.0, 0.0], |t| [t.upper, t.lower]),
        count: s.count as usize,
        text: s.text.clone(),
        marked: marked(name, &s.text, &s.doubts) || s.fits == Some(false),
    }
}

fn note(name: &str, n: &Note, scale: [f64; 2]) -> Got {
    Got {
        at: [n.at[0] * scale[0], n.at[1] * scale[1]],
        kind: match n.about {
            About::Thread => "thread",
            About::Depth => "depth",
            About::Other => "other",
        },
        value: None,
        tolerance: [0.0, 0.0],
        count: n.count as usize,
        text: n.text.clone(),
        marked: marked(name, &n.text, &n.doubts),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn bare(text: &str) -> String {
    text.split_whitespace().collect::<String>().to_uppercase()
}

/// Does this reading say what stands there?
fn is_it(got: &Got, truth: &Value) -> bool {
    let word = |key: &str| truth[key].as_str().unwrap_or_default();
    let count = truth["count"].as_u64().unwrap_or(1) as usize;
    if word("kind") == "note" {
        return got.kind == word("about")
            && bare(&got.text) == bare(word("says"))
            && got.count == count;
    }
    let also = truth["also"].as_array().into_iter().flatten();
    let kind = got.kind == word("kind") || also.clone().any(|k| k == got.kind);
    let value = got.value.zip(truth["value"].as_f64());
    let limits = [0, 1].map(|k| truth["tolerance"][k].as_f64().unwrap_or(0.0));
    kind && value.is_some_and(|(a, b)| near(a, b))
        && near(got.tolerance[0], limits[0])
        && near(got.tolerance[1], limits[1])
        && got.count == count
}

#[derive(Clone, Copy, Default)]
struct Sums {
    all: usize,
    right: usize,
    doubt: usize,
    wrong: usize,
    silent: usize,
    missed: usize,
    extra: usize,
}

impl Sums {
    fn row(&self, name: &str) -> String {
        let Sums {
            all,
            right,
            doubt,
            wrong,
            silent,
            missed,
            extra,
        } = self;
        format!("| {name} | {all} | {right} | {doubt} | {wrong} | {silent} | {missed} | {extra} |")
    }

    fn and(self, b: &Sums) -> Sums {
        Sums {
            all: self.all + b.all,
            right: self.right + b.right,
            doubt: self.doubt + b.doubt,
            wrong: self.wrong + b.wrong,
            silent: self.silent + b.silent,
            missed: self.missed + b.missed,
            extra: self.extra + b.extra,
        }
    }
}

/// Of all pairs of a reading and an entry near it, those that agree come first, and then the nearest.
fn judged(truth: &[Value], got: &[Got]) -> (Sums, String) {
    let mut pairs = Vec::new();
    for (i, t) in truth.iter().enumerate() {
        let at = [0, 1].map(|k| t["at"][k].as_f64().unwrap());
        for (k, g) in got.iter().enumerate() {
            let apart = (g.at[0] - at[0]).hypot(g.at[1] - at[1]);
            if apart < NEAR {
                pairs.push((!is_it(g, t), apart, i, k));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut seen, mut used) = (vec![false; truth.len()], vec![false; got.len()]);
    let mut sums = Sums {
        all: truth.len(),
        ..Sums::default()
    };
    let mut said = String::new();
    for (bad, _, i, k) in pairs {
        if seen[i] || used[k] {
            continue;
        }
        (seen[i], used[k]) = (true, true);
        let (t, g) = (&truth[i], &got[k]);
        // A number that the drawing itself has wrong is right only together with a doubt.
        let wrong = bad || (t["fits"] == false && !g.marked);
        match (wrong, g.marked) {
            (false, false) => sums.right += 1,
            (false, true) => sums.doubt += 1,
            (true, true) => sums.wrong += 1,
            (true, false) => sums.silent += 1,
        }
        if wrong {
            let mark = if g.marked { "marked" } else { "NO MARK" };
            said += &format!(
                "\n    {mark}: {} {:?} for {} {}",
                g.kind, g.text, t["kind"], t["says"]
            );
        }
    }
    for g in got.iter().zip(&used).filter(|(_, used)| !**used) {
        let g = g.0;
        if g.marked {
            sums.extra += 1;
        } else {
            sums.silent += 1;
            said += &format!("\n    NO MARK: {} {:?} is not there", g.kind, g.text);
        }
    }
    sums.missed = seen.iter().filter(|s| !**s).count();
    (sums, said)
}

/// The wrong numbers without a mark, out of what the count says of one drawing.
fn silent<'a>(name: &'a str, said: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let lines = said.lines().map(str::trim_start);
    lines.filter_map(move |l| Some((name, l.strip_prefix("NO MARK: ")?)))
}

fn read(name: &str, file: &str) -> Result<Vec<Got>, Refusal> {
    let shot = Shot::open(&std::fs::read(folder().join(file)).unwrap())?;
    let ([w, h], _) = shot.picture();
    let page = shot.read()?;
    let scale = [w as f64 / page.width, h as f64 / page.height];
    let Sizes { sizes, notes, .. } = page.sizes_in(Some(Unit::Inch))?;
    let sizes = sizes.iter().map(|s| size(name, s, scale));
    let notes = notes.iter().map(|n| note(name, n, scale));
    Ok(sizes.chain(notes).collect())
}

#[test]
fn each_picture_has_its_list_and_its_row() {
    let lists = lists();
    let files: BTreeSet<String> = std::fs::read_dir(folder())
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|f| f.ends_with(".png"))
        .collect();
    let named = lists.values().map(|t| t["file"].as_str().unwrap().into());
    assert_eq!(files, named.collect());
    let rows = std::fs::read_to_string(folder().join("../README.md")).unwrap();
    for f in &files {
        let row = format!("| [old-books/{f}](old-books/{f}) |");
        assert!(rows.contains(&row), "{f} has no row");
    }
}

#[test]
fn old_books_are_counted() {
    let lists: Vec<(String, Value)> = lists().into_iter().collect();
    let one = |(name, truth): &(String, Value)| {
        let sizes = truth["sizes"].as_array().unwrap();
        match read(name, truth["file"].as_str().unwrap()) {
            Ok(got) => {
                let (sums, said) = judged(sizes, &got);
                (sums.row(name) + &said, sums)
            }
            // A picture that is refused is no wrong size: the person is told why.
            Err(why) => {
                let sums = Sums {
                    all: sizes.len(),
                    missed: sizes.len(),
                    ..Sums::default()
                };
                (format!("{}\n    refused: {why}", sums.row(name)), sums)
            }
        }
    };
    let part = lists.len().div_ceil(SIDE_BY_SIDE);
    let rows: Vec<(String, Sums)> = std::thread::scope(|scope| {
        let some = lists
            .chunks(part)
            .map(|some| scope.spawn(move || some.iter().map(one).collect::<Vec<_>>()));
        let some: Vec<_> = some.collect();
        some.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    println!(
        "| | Sizes and notes | Right | Right, in doubt | Wrong, marked | Wrong, no mark of its own | Missed | Not there, marked |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    let mut all = Sums::default();
    for (row, sums) in &rows {
        println!("{row}");
        all = all.and(sums);
    }
    println!("{}", all.row("**all**"));
    let found = lists.iter().zip(&rows);
    let found: Vec<_> = found
        .flat_map(|((name, _), (row, _))| silent(name, row))
        .collect();
    assert_eq!(all.silent, found.len());
    assert_eq!(
        found, KNOWN,
        "wrong numbers without a mark of their own, and the known one. When that one is repaired, take it out of KNOWN"
    );
}

/// The count itself, on a list that is read well, read wrong, and not read. The drawing contradicts one of its numbers.
#[test]
fn the_count_finds_what_is_wrong() {
    let list = &lists()["fox-calendar-back"]["sizes"];
    let list = list.as_array().unwrap();
    let as_read = |marked: bool, more: f64| {
        let one = |t: &Value| Got {
            at: [0, 1].map(|k| t["at"][k].as_f64().unwrap()),
            kind: "length",
            value: t["value"].as_f64().map(|v| v + more),
            tolerance: [0.0, 0.0],
            count: 1,
            text: String::new(),
            marked,
        };
        judged(list, &list.iter().map(one).collect::<Vec<_>>()).0
    };
    let n = list.len();
    let well = as_read(false, 0.0);
    assert_eq!((well.right, well.silent), (n - 1, 1));
    assert_eq!(as_read(true, 0.0).doubt, n);
    assert_eq!(
        (as_read(false, 0.1).silent, as_read(true, 0.1).wrong),
        (n, n)
    );
    assert_eq!(judged(list, &[]).0.missed, n);
    // A clean picture of a drawing comes through the same way, each number inside of the picture.
    let clean = read("plate", "../pictures/plate.png").unwrap();
    assert!(clean.len() >= 7, "{}", clean.len());
    assert!(clean.iter().all(|g| g.at.iter().all(|v| *v > 0.0)));
}
