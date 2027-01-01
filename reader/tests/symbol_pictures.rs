//! Projection symbol on exact PDFs and on rendered PNG pictures across layouts, sizes, line weights, middle lines,
//! DPIs, blur and a 1 degree tilt, plus shapes that must never be taken for a symbol (#360). Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/pictures.rs"]
mod pictures;

use common::Sheet;
use common::symbol::{LAYOUTS, Layout, PENS, SIZES, negatives, symbol_sheet};
use pictures::{QUALITIES, read_as};

struct Case {
    layout: Option<usize>,
    middle: bool,
    pen: usize,
    size: usize,
    name: String,
    pdf: Vec<u8>,
    truth: Option<&'static str>,
}

struct Outcome {
    layout: Option<usize>,
    middle: bool,
    pen: usize,
    size: usize,
    quality: usize,
    name: String,
    truth: Option<&'static str>,
    got: Option<&'static str>,
}

impl Outcome {
    fn is_right(&self) -> bool {
        self.got == self.truth
    }

    /// Wrong projection (first for third, third for first, or a non-symbol read as one).
    fn is_wrong(&self) -> bool {
        self.got.is_some() && self.got != self.truth
    }
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for (li, layout) in LAYOUTS.iter().enumerate() {
        for middle in [false, true] {
            for (pi, (pname, pen)) in PENS.iter().enumerate() {
                for (si, (sname, radius)) in SIZES.iter().enumerate() {
                    let sheet: Sheet = symbol_sheet(*layout, *radius, *pen, middle);
                    out.push(Case {
                        layout: Some(li),
                        middle,
                        pen: pi,
                        size: si,
                        name: format!(
                            "{}/{}/{}/{}",
                            layout.name,
                            if middle { "dashdot" } else { "plain" },
                            pname,
                            sname
                        ),
                        pdf: sheet.bytes(),
                        truth: Some(layout.truth),
                    });
                }
            }
        }
    }
    for (name, sheet) in negatives() {
        out.push(Case {
            layout: None,
            middle: false,
            pen: 0,
            size: 0,
            name: format!("neg/{name}"),
            pdf: sheet.bytes(),
            truth: None,
        });
    }
    out
}

fn run_all() -> Vec<Outcome> {
    let all = cases();
    let jobs: Vec<(usize, usize)> = (0..all.len())
        .flat_map(|c| (0..QUALITIES.len()).map(move |q| (c, q)))
        .collect();
    let workers = 3;
    let chunk = jobs.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .chunks(chunk)
            .map(|slice| {
                scope.spawn(|| {
                    slice
                        .iter()
                        .map(|&(ci, qi)| {
                            let c = &all[ci];
                            let page = read_as(&c.pdf, QUALITIES[qi]);
                            Outcome {
                                layout: c.layout,
                                middle: c.middle,
                                pen: c.pen,
                                size: c.size,
                                quality: qi,
                                name: c.name.clone(),
                                truth: c.truth,
                                got: page.projection(),
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    })
}

fn cell(items: &[&Outcome]) -> String {
    let right = items.iter().filter(|o| o.is_right()).count();
    let wrong = items.iter().filter(|o| o.is_wrong()).count();
    if wrong > 0 {
        format!("{right}/{} ({wrong}!)", items.len())
    } else {
        format!("{right}/{}", items.len())
    }
}

fn print_table(results: &[Outcome]) {
    print!("| {:<14} |", "layout");
    for q in QUALITIES {
        print!(" {:>8} |", q.name());
    }
    println!(" {:>8} |", "total");
    print!("|----------------|");
    for _ in QUALITIES {
        print!("----------|");
    }
    println!("----------|");
    for (li, Layout { name, .. }) in LAYOUTS.iter().enumerate() {
        print!("| {:<14} |", name);
        for qi in 0..QUALITIES.len() {
            let sub: Vec<_> = results
                .iter()
                .filter(|o| o.layout == Some(li) && o.quality == qi)
                .collect();
            print!(" {:>8} |", cell(&sub));
        }
        let all: Vec<_> = results.iter().filter(|o| o.layout == Some(li)).collect();
        println!(" {:>8} |", cell(&all));
    }
    for (label, pred) in [
        (
            "negatives",
            Box::new(|o: &Outcome| o.layout.is_none()) as Box<dyn Fn(&Outcome) -> bool>,
        ),
        (
            "plain",
            Box::new(|o: &Outcome| o.layout.is_some() && !o.middle),
        ),
        (
            "dashdot",
            Box::new(|o: &Outcome| o.layout.is_some() && o.middle),
        ),
        (
            "thin",
            Box::new(|o: &Outcome| o.layout.is_some() && o.pen == 0),
        ),
        (
            "thick",
            Box::new(|o: &Outcome| o.layout.is_some() && o.pen == 1),
        ),
        (
            "small",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 0),
        ),
        (
            "medium",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 1),
        ),
        (
            "large",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 2),
        ),
        ("ALL", Box::new(|_: &Outcome| true)),
    ] {
        print!("| {:<14} |", label);
        for qi in 0..QUALITIES.len() {
            let sub: Vec<_> = results
                .iter()
                .filter(|o| pred(o) && o.quality == qi)
                .collect();
            print!(" {:>8} |", cell(&sub));
        }
        let all: Vec<_> = results.iter().filter(|o| pred(o)).collect();
        println!(" {:>8} |", cell(&all));
    }
}

#[test]
fn projection_symbol_on_pdf_and_pictures() {
    let results = run_all();
    print_table(&results);
    let wrong: Vec<_> = results.iter().filter(|o| o.is_wrong()).collect();
    for o in &wrong {
        println!(
            "WRONG: {} [{}] expected {:?}, got {:?}",
            o.name,
            QUALITIES[o.quality].name(),
            o.truth,
            o.got
        );
    }
    let pdf_miss: Vec<_> = results
        .iter()
        .filter(|o| o.quality == 0 && !o.is_right())
        .collect();
    assert!(pdf_miss.is_empty(), "exact PDF misses: {}", pdf_miss.len());
    assert!(wrong.is_empty(), "wrong answers: {}", wrong.len());
    let right = results.iter().filter(|o| o.is_right()).count();
    println!(
        "SUMMARY: right={right}/{} wrong={}",
        results.len(),
        wrong.len()
    );
    // Repaired floors (baseline was 397/618 total: 83 at 200dpi, 73 at 150dpi, 60 at 100dpi, 49 blur, 29 at 1deg).
    let by_q = |qi: usize| {
        results
            .iter()
            .filter(|o| o.quality == qi && o.is_right())
            .count()
    };
    assert!(by_q(1) >= 96, "200dpi: {}/103", by_q(1));
    assert!(by_q(2) >= 91, "150dpi: {}/103", by_q(2));
    assert!(by_q(3) >= 85, "100dpi: {}/103", by_q(3));
    assert!(by_q(4) >= 80, "blur: {}/103", by_q(4));
    assert!(by_q(5) >= 94, "1deg: {}/103", by_q(5));
    assert!(right >= 558, "total: {right}/{}", results.len());
}

#[test]
fn leader_on_end_view_and_open_cone_are_no_symbol_on_pictures() {
    use common::drawn::{leader, round};
    use common::text;
    let wrap = |body: String| {
        let mut out = String::from("0.8 w 14 14 332 232 re S\n0.6 w 236 14 110 120 re S\n");
        for (row, y) in [
            ("TITLE: PIN", 118.0),
            ("DWG: A204", 94.0),
            ("SCALE: 1:1", 70.0),
            ("MATL: STEEL", 46.0),
        ] {
            out += &text(row, 242.0, y);
        }
        Sheet {
            content: out + &body,
            box_: "0 0 360 260",
            ..Sheet::default()
        }
    };
    let pin_leader = {
        let (cx, cy, r, big) = (130.0, 130.0, 5.0, 10.0);
        let (near, far) = (cx - 20.0, cx - 45.0);
        let mut s = format!("0.9 w [] 0 d\n{}", round(cx, cy, r));
        s += &format!(
            "{near} {} m {far} {} l {far} {} l {near} {} l h S\n",
            cy - r,
            cy - big,
            cy + big,
            cy + r
        );
        s += "0.5 w\n";
        s += &leader("\\33020", cx, cy, big);
        wrap(s).bytes()
    };
    let open_cone = {
        let (cx, cy, r, big) = (102.0, 130.0, 5.0, 10.0);
        let (near, far) = (cx + 20.0, cx + 45.0);
        let mut s = format!("0.9 w [] 0 d\n{}{}", round(cx, cy, r), round(cx, cy, big));
        s += &format!(
            "{near} {} m {far} {} l {far} {} l {near} {} l S\n",
            cy - r,
            cy - big,
            cy + big,
            cy + r
        );
        wrap(s).bytes()
    };
    for (name, pdf) in [("pin-leader", &pin_leader), ("open-cone", &open_cone)] {
        for q in QUALITIES {
            let page = read_as(pdf, q);
            assert_eq!(page.projection(), None, "{name} [{}]", q.name());
        }
    }
}
