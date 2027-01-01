//! Lengths to the edges of holes on a flat plate in one view (#572): also one that is shorter than the radius and runs into the hole, so
//! that the middle lies beyond its other end. What is right is known from what was drawn, never from the plan.
//! Provenance: original code, on made-up sheets.

mod common;

use common::set;
use common::sheet::{Drawing, Said, across, box_of, down, round};
use pdf2sc_plugin::build::hole_edges::SMALL;
use pdf2sc_plugin::build::plan::{Plan, plan};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// Where the plate has its upper left corner on the page, in points.
const AT: f64 = 100.0;
const CASES: u64 = 3000;

/// A flat plate in mm from its upper left corner.
struct Plate {
    wide: [f64; 2],
    /// The middle and the radius of each hole.
    holes: Vec<([f64; 2], f64)>,
    /// Along x (0) or y (1), from here to there, in mm; and how far beside that each line stands, in points.
    sizes: Vec<(usize, [f64; 2], [f64; 2])>,
    /// Points for a mm.
    by: f64,
}

impl Plate {
    fn file(&self) -> Value {
        let on = |mm: f64| AT + self.by * mm;
        let length = |k: usize, [a, b]: [f64; 2], [da, db]: [f64; 2], row: f64| -> Said {
            let make = if k == 0 { across } else { down };
            make(long([a, b]), on(a) + da, on(b) + db, row)
        };
        let mut d = Drawing::new();
        let [x, y] = self.wide;
        d.solid.extend(box_of(AT, AT, on(x), on(y)));
        d.sizes
            .extend([(0, x), (1, y)].map(|(k, mm)| length(k, [0.0, mm], [0.0; 2], 40.0)));
        for (c, r) in &self.holes {
            let (c, points) = (c.map(on), r * self.by);
            d.arcs.push([c[0], c[1], points, 0.0, TAU]);
            let size = round("diameter", 2.0 * r, c, points, [0.3, 2.4, 4.5]);
            d.sizes.push(size.words("THRU"));
        }
        for (i, (k, ends, off)) in self.sizes.iter().enumerate() {
            d.sizes.push(length(*k, *ends, *off, 50.0 + i as f64));
        }
        // The thickness, which the person has typed.
        d.sizes.push(Said {
            points: Vec::new(),
            ..across(10.0, 0.0, 0.0, 0.0)
        });
        let mut file = d.file();
        let last = d.sizes.len() - 1;
        set(
            &mut file["dimensions"][last],
            json!({"name": "thickness", "words": null}),
        );
        file
    }

    fn planned(&self) -> Result<Plan, String> {
        let file = pdf2sc_plugin::file::read(self.file().to_string().as_bytes());
        // Two lines of one size that fall on each other are no file.
        let file = file.map_err(|_| "a broken file".to_owned())?;
        plan(&file).map_err(|why| format!("{} {}", why.rule, why.about))
    }

    /// The middles of the holes in the order of the sheet, in mm, as the sketch has them: from the left, and below zero from the lower side.
    fn places(&self, plan: &Plan) -> Vec<[f64; 2]> {
        let mut values = self.wide.to_vec();
        values.extend(self.holes.iter().map(|(_, r)| 2.0 * r));
        values.extend(self.sizes.iter().map(|(_, ends, _)| long(*ends)));
        let circles = plan.steps.iter().filter(|s| s.0 == "sketch.circle.center");
        let text = |v: &Value| value(v.as_str().unwrap(), &values);
        circles
            .map(|s| [0, 1].map(|k| text(&s.1["center"][k])))
            .collect()
    }

    fn truth(&self) -> Vec<[f64; 2]> {
        let up = |(c, _): &([f64; 2], f64)| [c[0], c[1] - self.wide[1]];
        self.holes.iter().map(up).collect()
    }

    /// The same plate with x and y of the paper in place of each other, and seen from the other side.
    fn turned(mut self, turn: bool, mirror: bool) -> Self {
        if mirror {
            let wide = self.wide;
            for (c, _) in &mut self.holes {
                *c = [wide[0] - c[0], wide[1] - c[1]];
            }
            for (k, ends, off) in &mut self.sizes {
                *ends = ends.map(|e| wide[*k] - e);
                *off = off.map(|o| -o);
            }
        }
        if turn {
            self.wide.reverse();
            self.holes.iter_mut().for_each(|(c, _)| c.reverse());
            self.sizes.iter_mut().for_each(|s| s.0 = 1 - s.0);
        }
        self
    }
}

/// How long that is, as the sheet says it: without what the computer adds behind the last decimal.
fn long([a, b]: [f64; 2]) -> f64 {
    ((b - a).abs() * 1e4).round() / 1e4
}

/// The number of a formula that only adds and subtracts sizes, or so many times one.
fn value(text: &str, sizes: &[f64]) -> f64 {
    let one = |term: &str| -> f64 {
        let (sign, term) = term.strip_prefix('-').map_or((1.0, term), |t| (-1.0, t));
        let (term, by) = term.strip_suffix(" / 2").map_or((term, 1.0), |t| (t, 0.5));
        let (by, term) = term
            .split_once(" * ")
            .map_or((by, term), |(n, t)| (by * n.parse::<f64>().unwrap(), t));
        let number = match term.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            Some(i) => sizes[i.parse::<usize>().unwrap()],
            None => term.strip_suffix(" mm").unwrap().parse().unwrap(),
        };
        sign * by * number
    };
    text.replace(" - ", " + -").split(" + ").map(one).sum()
}

fn same(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    let near = |(p, q): (&[f64; 2], &[f64; 2])| (0..2).all(|k| (p[k] - q[k]).abs() < 1e-6);
    a.len() == b.len() && a.iter().zip(b).all(near)
}

/// A plate of 80 x 50 mm. A hole of 12 mm has its middle 30 from the left and 20 from the top, so its upper edge is 14 from the top. The
/// middle of one of 4 mm is 60 from the left, and has only a size up and down from that edge.
fn short(middle: f64) -> Plate {
    let none = [0.0; 2];
    Plate {
        wide: [80.0, 50.0],
        holes: vec![([30.0, 20.0], 6.0), ([60.0, middle], 2.0)],
        sizes: vec![
            (0, [0.0, 30.0], none),
            (1, [0.0, 20.0], none),
            (0, [0.0, 60.0], none),
            (1, [14.0, middle], none),
        ],
        by: 3.0,
    }
}

#[test]
fn a_length_from_an_edge_into_the_hole_counts_with_its_direction() {
    for middle in [13.0, 15.0, 16.5, 19.0, 21.0] {
        for (turn, mirror) in [(false, false), (true, false), (false, true), (true, true)] {
            for back in [false, true] {
                let mut plate = short(middle).turned(turn, mirror);
                if back {
                    plate.sizes[3].1.reverse();
                }
                let about = format!("{middle}, turned {turn}, other side {mirror}, back {back}");
                let plan = plate
                    .planned()
                    .unwrap_or_else(|why| panic!("{about}: {why}"));
                let (is, truth) = (plate.places(&plan), plate.truth());
                assert!(same(&is, &truth), "{about}: {is:?} for {truth:?}");
                let mark = plan.assumed.iter().find(|t| t.ends_with(SMALL));
                assert_eq!(mark, None, "{about}");
            }
        }
    }
}

/// Both ends at edges, and the two middles the other way round than the two edges.
#[test]
fn two_edges_whose_middles_are_the_other_way_round() {
    for (turn, mirror) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut plate = short(17.0).turned(turn, mirror);
        // By hand: from the upper edge of the large hole, at 14, to the lower one of the small hole, at 19, and from there on to 15.
        let k = plate.sizes[3].0;
        let on = |mm: f64| if mirror { plate.wide[k] - mm } else { mm };
        plate.sizes[3].1 = [14.0, 19.0].map(on);
        let plan = plate.planned().unwrap();
        assert!(
            same(&plate.places(&plan), &plate.truth()),
            "{turn} {mirror}"
        );
    }
}

/// The two ends are drawn so near that their order says nothing, or the number does not agree with the order of the two middles.
#[test]
fn without_a_clear_direction_it_is_a_question() {
    let asked = |plate: Plate| match plate.planned() {
        Err(why) => why,
        Ok(plan) => panic!("{:?}", plate.places(&plan)),
    };
    // 0.05 mm are 0.15 points.
    let near = asked(short(14.05));
    assert!(near.contains("a size that ends at no edge"), "{near}");
    // The size says 7 mm where 5 are drawn, so the small hole would be below the large one and not above it.
    let mut other = short(19.0).file();
    set(
        &mut other["dimensions"][7],
        json!({"value": 7, "text": "7"}),
    );
    let file = pdf2sc_plugin::file::read(other.to_string().as_bytes());
    let why = plan(&file.ok().unwrap()).err().expect("a question");
    assert_eq!(why.rule, "a size that ends at no edge");
}

/// Numbers by chance, the same ones each time (splitmix64).
struct Luck(u64);

impl Luck {
    /// A whole number below this.
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % most
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len() as u64) as usize]
    }
}

/// A plate by chance, and whether all its sizes go to edges of the plate and to middles.
fn by_chance(seed: u64) -> (Plate, bool) {
    let mut luck = Luck(seed * 7919 + 1);
    let wide = [60.0, 40.0].map(|least| least + luck.below(60) as f64 / 2.0);
    let mut holes: Vec<([f64; 2], f64)> = Vec::new();
    let many = 1 + luck.below(3) as usize;
    while holes.len() < many {
        let r = luck.one_of(&[0.2, 0.5, 1.0, 2.0, 3.0, 4.5, 6.0, 8.0]);
        let c = wide.map(|w| luck.below(2 * w as u64) as f64 / 2.0);
        let inside = (0..2).all(|k| c[k] > r + 0.5 && c[k] < wide[k] - r - 0.5);
        let apart = |(d, s): &([f64; 2], f64)| (c[0] - d[0]).hypot(c[1] - d[1]) > r + s + 0.5;
        if inside && holes.iter().all(apart) {
            holes.push((c, r));
        }
    }
    let by = luck.one_of(&[2.0, 3.0, 5.0]);
    // On every fifth sheet all sizes go to middles.
    let ways: &[f64] = if seed.is_multiple_of(5) {
        &[0.0]
    } else {
        &[-1.0, 0.0, 1.0]
    };
    let (mut sizes, mut plain) = (Vec::new(), true);
    for (i, (c, r)) in holes.iter().enumerate() {
        for k in 0..2 {
            // From a side of the plate, or from an edge or the middle of a hole before.
            let from = luck.below(2 + 2 * i as u64) as usize;
            let (from, far) = match from.checked_sub(2) {
                None => ([0.0, wide[k]][from], 0.0),
                Some(n) => (holes[n / 2].0[k], holes[n / 2].1),
            };
            let [a, b] = [0, 1].map(|_| luck.one_of(ways));
            let ends = [from + a * far, c[k] + b * r];
            // A line to the edge of a hole stands up to 0.2 points beside it on some sheets.
            let mut off = |is: bool| match is && seed.is_multiple_of(4) {
                true => luck.one_of(&[-0.2, -0.1, 0.1, 0.2]),
                false => 0.0,
            };
            let off = [off(a * far != 0.0), off(b != 0.0)];
            plain &= a * far == 0.0 && b == 0.0;
            // A size of nothing stands on no sheet: two places in line have none.
            if (ends[0] - ends[1]).abs() > 1e-9 {
                sizes.push((k, ends, off));
            }
        }
    }
    let plate = Plate {
        wide,
        holes,
        sizes,
        by,
    };
    (plate, plain)
}

/// What comes out: 0 a question, 1 right, 2 right with a mark, 3 wrong with a mark.
fn outcome(seed: u64) -> usize {
    let (plate, plain) = by_chance(seed);
    let what = match plate.planned() {
        Err(_) => 0,
        Ok(plan) => {
            let mark = plan.assumed.iter().any(|t| t.ends_with(SMALL));
            match (same(&plate.places(&plan), &plate.truth()), mark) {
                (true, false) => 1,
                (true, true) => 2,
                (false, true) => 3,
                (false, false) => 4,
            }
        }
    };
    let sheet = || format!("{seed}: {:?} {:?}", plate.holes, plate.sizes);
    assert!(what < 4, "a wrong place without a mark: {}", sheet());
    // What goes to middles only was right before there was a rule for edges.
    assert!(what > 0 || !plain, "no part: {}", sheet());
    what
}

#[test]
fn no_flat_plate_has_a_hole_at_a_wrong_place() {
    let some = |first: u64| -> Vec<usize> { (first..CASES).step_by(4).map(outcome).collect() };
    let all: Vec<usize> = std::thread::scope(|s| {
        let four: Vec<_> = (0..4).map(|i| s.spawn(move || some(i))).collect();
        let all = four.into_iter().flat_map(|t| t.join().expect("no panic"));
        all.collect()
    });
    let count = [0, 1, 2, 3].map(|what| all.iter().filter(|w| **w == what).count());
    println!("question, right, right and marked, wrong and marked: {count:?}");
    // Else the sheets would try nothing.
    assert!(count[1] + count[2] > 2000, "{count:?}");
}
