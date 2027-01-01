//! Counts how well the reader of pictures reads made-up sheets that look like scans: the drawings of tests/drawings and those of
//! reader/tests/common/faulty.rs, painted at 100, 150, 200 and 300 dpi, in seven looks.
//! Usage: cargo run --release --features picture --example worn -- [--each] [--dpi 150] [--look noise] [--only name]
//! `--png folder` keeps each picture there.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;
#[path = "../../tests/common/faulty.rs"]
mod faulty;
#[path = "../../tests/common/worn.rs"]
mod worn;

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Topic, Unit};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const DPI: [f64; 4] = [100.0, 150.0, 200.0, 300.0];
const THREADS: usize = 6;

/// One size as it is meant.
#[derive(Clone)]
struct Truth {
    kind: String,
    value: f64,
    limits: Option<[f64; 2]>,
    count: usize,
}

struct Case {
    name: String,
    pdf: Vec<u8>,
    unit: Unit,
    truth: Vec<Truth>,
}

fn truth(v: &Value) -> Truth {
    let limits = v["tolerance"].as_array();
    Truth {
        kind: v["kind"].as_str().unwrap().into(),
        value: v["value"].as_f64().unwrap_or(f64::NAN),
        limits: limits.map(|t| [0, 1].map(|k| t[k].as_f64().unwrap_or(f64::NAN))),
        count: v["count"].as_u64().unwrap_or(0) as usize,
    }
}

fn plain(value: f64) -> Truth {
    Truth {
        kind: "length".into(),
        value,
        limits: None,
        count: 1,
    }
}

fn cases() -> Vec<Case> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/drawings");
    let all = std::fs::read(folder.join("truth.json")).unwrap();
    let all: serde_json::Map<String, Value> = serde_json::from_slice(&all).unwrap();
    let drawings = all.into_iter().map(|(name, v)| {
        let inches = v["scale"][1] == "inch";
        Case {
            pdf: std::fs::read(folder.join(format!("{name}.pdf"))).unwrap(),
            unit: if inches { Unit::Inch } else { Unit::Mm },
            truth: v["sizes"].as_array().unwrap().iter().map(truth).collect(),
            name,
        }
    });
    let made = faulty::ALL.iter().map(|m| Case {
        name: m.name.into(),
        pdf: m.sheet().bytes(),
        unit: Unit::Mm,
        truth: m.values().into_iter().map(plain).collect(),
    });
    drawings.chain(made).collect()
}

fn is_it(size: &Size, t: &Truth) -> bool {
    let kind = match size.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let limits = match (size.tolerance, t.limits) {
        (Some(a), Some(b)) => near(a.upper, b[0]) && near(a.lower, b[1]),
        (a, b) => a.is_none() && b.is_none(),
    };
    kind == t.kind
        && size.value.is_some_and(|v| near(v, t.value))
        && limits
        && size.count as usize == t.count
}

#[derive(Clone, Copy, Default)]
struct Sums {
    all: usize,
    right: usize,
    /// Of these: with a doubt of their own.
    asked: usize,
    marked: usize,
    silent: usize,
    missed: usize,
    refused: usize,
    /// Where the report says that something was not read.
    places: usize,
}

impl Sums {
    fn add(&mut self, o: &Sums) {
        self.all += o.all;
        self.right += o.right;
        self.asked += o.asked;
        self.marked += o.marked;
        self.silent += o.silent;
        self.missed += o.missed;
        self.refused += o.refused;
        self.places += o.places;
    }

    fn row(&self) -> String {
        let n = [self.all, self.right, self.asked, self.marked];
        let m = [self.silent, self.missed, self.refused, self.places];
        let all = n.iter().chain(&m).map(|n| format!("{n:8}"));
        all.collect()
    }
}

/// One picture: which sheet, how many pixels to the inch, in which look, and what came of it.
type Read = (usize, f64, &'static str, Sums, String);

fn is_own(d: &Doubt) -> bool {
    *d != Doubt::Picture
}

fn count(case: &Case, png: &[u8]) -> (Sums, String) {
    let mut sums = Sums {
        all: case.truth.len(),
        ..Sums::default()
    };
    let page = Shot::open(png).and_then(|s| s.read());
    let mut said = String::new();
    let got = page.and_then(|p| {
        let sizes = p.sizes_in(Some(case.unit))?;
        let asides = p.asides(&sizes).into_iter();
        let mut unread = asides.filter(|a| a.topic == Topic::Unread);
        if let Some(a) = unread.next() {
            sums.places = p.unread.len();
            said += &format!("\n    {}", a.text);
        }
        Ok(sizes)
    });
    let mut sizes = match got {
        Ok(got) => got.sizes,
        Err(why) => {
            sums.refused = 1;
            said += &format!("\n    refused: {why}");
            Vec::new()
        }
    };
    // Of two that are read alike, the one with a doubt is taken for the right one: so the other one counts as silent.
    sizes.sort_by_key(|s| !s.doubts.iter().any(is_own));
    let mut left = case.truth.clone();
    for s in &sizes {
        let marked = s.doubts.iter().any(is_own);
        if let Some(at) = left.iter().position(|t| is_it(s, t)) {
            left.remove(at);
            sums.right += 1;
            sums.asked += usize::from(marked);
        } else if s.value.is_some() {
            sums.marked += usize::from(marked);
            sums.silent += usize::from(!marked);
            let how = if marked { "wrong" } else { "SILENT" };
            said += &format!("\n    {how} {:?} {:?}", s.text, s.doubts);
        }
    }
    sums.missed = left.len();
    for t in &left {
        said += &format!("\n    missed {} {} x{}", t.kind, t.value, t.count);
    }
    (sums, said)
}

fn table(title: &str, all: &BTreeMap<String, Sums>) {
    let heads = "     all   right   asked  marked  silent  missed refused  places";
    println!("\n{title:24}{heads}");
    for (name, s) in all {
        println!("{name:24}{}", s.row());
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let of = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1).cloned()
    };
    let each = args.iter().any(|a| a == "--each");
    let (dpi, look, only) = (of("--dpi"), of("--look"), of("--only"));
    let folder = of("--png");
    let is = |want: &Option<String>, own: &str| want.as_ref().is_none_or(|w| own == w);
    let mut cases: Vec<(u64, Case)> = (7..).zip(cases()).collect();
    cases.retain(|(_, c)| only.as_ref().is_none_or(|o| c.name.contains(o.as_str())));
    let dpis = DPI.iter().filter(|d| is(&dpi, &d.to_string()));
    let work = dpis.flat_map(|d| (0..cases.len()).map(|c| (c, *d)));
    let work: Vec<(usize, f64)> = work.collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Read>> = Mutex::default();
    let some = || {
        while let Some((c, dpi)) = work.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (seed, case) = &cases[*c];
            let clean = worn::painted(case.pdf.clone(), *dpi);
            for l in worn::LOOKS.into_iter().filter(|l| is(&look, l)) {
                let png = worn::worn(&clean, l, *dpi, *seed).png();
                if let Some(folder) = &folder {
                    let name = format!("{}-{dpi}-{l}.png", case.name);
                    std::fs::write(Path::new(folder).join(name), &png).unwrap();
                }
                let (sums, said) = count(case, &png);
                done.lock().unwrap().push((*c, *dpi, l, sums, said));
            }
        }
    };
    std::thread::scope(|all| (0..THREADS).for_each(|_| drop(all.spawn(some))));
    let mut done = done.into_inner().unwrap();
    done.sort_by(|a, b| (a.0, a.2).cmp(&(b.0, b.2)).then(a.1.total_cmp(&b.1)));
    let mut by: [BTreeMap<String, Sums>; 4] = Default::default();
    for (c, dpi, look, sums, said) in &done {
        let name = &cases[*c].1.name;
        let keys = ["all".into(), format!("{dpi:3} dpi"), (*look).into()];
        for (by, key) in by.iter_mut().zip(keys.into_iter().chain([name.clone()])) {
            by.entry(key).or_default().add(sums);
        }
        if each || sums.silent > 0 {
            println!("{name} | {dpi} | {look} |{}{said}", sums.row());
        }
    }
    let titles = ["together", "by resolution", "by look", "by sheet"];
    for (title, by) in titles.iter().zip(&by) {
        table(title, by);
    }
}
