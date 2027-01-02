//! Thousands of made-up scenes: a number, a bent line that ends near it, and one to three others without a number, drawn by chance. A
//! number that stands at the bent line has a mark whenever another one is as near or nearer (#419). The distances are worked out here,
//! from what was drawn and from the box of the letters, and share no code with the reader.
//! Provenance: original code; plane geometry.

mod common;

use common::page::{arc, blank, head, line, scaled, text};
use common::plane::{Letters, Piece, add, apart, between, to_box, to_piece, turn};
use common::ways::{in_mirror, mirrored, quarter, turned};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::Point;
use pdf2sc_reader::sizes::{Doubt, Size};
use std::f64::consts::TAU;

const SCENES: usize = 4000;
/// The place of the bent line, and how long the others are, or how large the circle is. On a sheet with a scale an 8 fits the first one of
/// these, and not the second one.
const LONG: f64 = 16.0;
const OTHERS: [f64; 2] = [17.0, 24.0];
/// How high the text is. A line that is more than half of it farther away than the bent end is clearly farther away.
const EM: f64 = 10.0;

struct Chance(u64);

impl Chance {
    fn of(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }

    fn from(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.of(100_001) as f64 / 100_000.0
    }

    fn side(&mut self) -> f64 {
        if self.of(2) == 0 { 1.0 } else { -1.0 }
    }
}

/// One thing that is drawn, and what of it a number could belong to.
#[derive(Default)]
struct Thing {
    /// A word of the sentence that names it.
    name: &'static str,
    lines: Vec<Piece>,
    heads: Vec<(Point, Point)>,
    round: Option<(Point, f64)>,
    owns: Vec<Piece>,
    place: Piece,
}

/// Arrows from outside at p and at `long` further along `way`; the line goes on from `from` to p, and 15 points past the other one.
fn narrow(thing: &mut Thing, from: Point, p: Point, way: Point, long: f64) {
    let (q, out) = (add(p, way, long), [-way[1], way[0]]);
    let end = add(q, way, 15.0);
    for at in [p, q] {
        thing.lines.push([add(at, out, -8.0), add(at, out, 8.0)]);
    }
    thing.lines.extend([[from, p], [q, end]]);
    thing.heads.extend([(p, way), (q, [-way[0], -way[1]])]);
    thing.owns.push([from, end]);
    thing.place = [p, q];
}

/// Ends at `at`; `out` leads away from the number.
fn bent(by: &mut Chance, at: Point, out: Point, long: f64) -> Thing {
    let mut thing = Thing {
        name: "bends",
        owns: vec![[at, at]],
        ..Thing::default()
    };
    let mut from = at;
    if by.of(3) == 0 {
        from = add(at, out, 8.0);
        thing.lines.push([at, from]);
    }
    let way = turn(out, by.side() * by.from(15.0, 50.0));
    let corner = add(from, way, by.from(22.0, 34.0));
    thing.lines.push([from, corner]);
    narrow(&mut thing, corner, add(corner, out, 15.0), out, long);
    thing
}

/// A straight line that ends at `at`, or that passes there with what goes on past its arrow.
fn outside(by: &mut Chance, at: Point, out: Point, long: f64, passes: bool) -> Thing {
    let mut thing = Thing {
        name: "straight",
        ..Thing::default()
    };
    let (way, before) = if passes {
        (turn(out, 90.0 * by.side()), by.from(0.0, 30.0))
    } else {
        (turn(out, by.side() * by.from(0.0, 40.0)), 0.0)
    };
    let first = add(at, way, by.from(24.0, 34.0));
    narrow(&mut thing, add(at, way, -before), first, way, long);
    thing
}

/// A line between its arrows that passes at `at`, whole or with a gap in which nothing stands.
fn inside(by: &mut Chance, at: Point, out: Point, long: f64, gap: bool) -> Thing {
    let way = turn(out, 90.0);
    let long = if gap { 60.0 } else { long };
    let p = add(at, way, -by.from(0.0, long));
    let q = add(p, way, long);
    let mut thing = Thing {
        name: if gap { "gap" } else { "straight" },
        owns: vec![[p, q]],
        ..Thing::default()
    };
    thing.lines = if gap {
        vec![[p, add(p, way, 20.0)], [add(p, way, 40.0), q]]
    } else {
        vec![[p, q]]
    };
    for at in [p, q] {
        thing.lines.push([add(at, out, -0.5), add(at, out, 14.0)]);
    }
    thing.heads = vec![(p, [-way[0], -way[1]]), (q, way)];
    thing
}

fn leader(by: &mut Chance, at: Point, out: Point, across: f64) -> Thing {
    let mut thing = Thing {
        name: "circle",
        ..Thing::default()
    };
    let mut from = at;
    if by.of(2) == 0 {
        from = add(at, out, 9.0);
        thing.lines.push([at, from]);
    }
    let way = turn(out, by.side() * by.from(10.0, 45.0));
    let tip = add(from, way, by.from(26.0, 40.0));
    thing.lines.push([from, tip]);
    thing.owns = thing.lines.clone();
    thing.heads.push((tip, way));
    thing.round = Some((add(tip, way, across / 2.0), across / 2.0));
    thing
}

/// A point so far beside one of the four sides of the letters, or off a corner, and the way from them.
fn beside(by: &mut Chance, b: Letters, far: f64) -> (Point, Point) {
    let (x, y) = (
        by.from(b[0] - 9.0, b[2] + 9.0),
        by.from(b[1] - 9.0, b[3] + 9.0),
    );
    match by.of(4) {
        0 => ([b[0] - far, y], [-1.0, 0.0]),
        1 => ([b[2] + far, y], [1.0, 0.0]),
        2 => ([x, b[1] - far], [0.0, -1.0]),
        _ => ([x, b[3] + far], [0.0, 1.0]),
    }
}

/// Things that touch each other, or the number, are another drawing than the one that is meant.
fn is_clear(things: &[Thing], letters: Letters) -> bool {
    let on_sheet = |p: &Point| p[0] > 20.0 && p[0] < 580.0 && p[1] > 105.0 && p[1] < 325.0;
    let clear = |t: &Thing, o: &Thing| {
        let off_round = t.round.is_none_or(|(c, r)| {
            let far = o
                .round
                .is_none_or(|(d, s)| (c[0] - d[0]).hypot(c[1] - d[1]) > r + s + 4.0);
            far && o.lines.iter().all(|l| to_piece(c, *l) > r + 4.0)
        });
        off_round
            && t.lines
                .iter()
                .all(|l| o.lines.iter().all(|m| between(*l, *m) > 4.0))
    };
    things.iter().enumerate().all(|(i, t)| {
        let others = things.iter().enumerate().filter(|(k, _)| *k != i);
        t.lines.iter().flatten().all(on_sheet)
            && t.lines.iter().all(|l| apart(*l, letters) > 0.7)
            && t.round.is_none_or(|(c, r)| to_box(c, letters) > r + 4.0)
            && others.into_iter().all(|(_, o)| clear(t, o))
    })
}

/// Do arrows of two things point against each other on one line? They look like one more dimension line, and nobody can tell which are
/// meant. A mark may name that line then, but it may not be missing.
fn is_mixed(things: &[Thing]) -> bool {
    let all = things.iter().enumerate();
    let all = all.flat_map(|(i, t)| t.heads.iter().map(move |h| (i, *h)));
    let heads: Vec<(usize, (Point, Point))> = all.collect();
    heads.iter().any(|(i, (p, way))| {
        heads.iter().any(|(k, (q, other))| {
            let to = [q[0] - p[0], q[1] - p[1]];
            let against = way[0] * other[0] + way[1] * other[1] < -0.98;
            i != k && against && (way[0] * to[1] - way[1] * to[0]).abs() < 3.0
        })
    })
}

fn draw(page: &mut Page, thing: &Thing) {
    for [a, b] in &thing.lines {
        line(page, *a, *b);
    }
    for (tip, way) in &thing.heads {
        head(page, *tip, *way);
    }
    if let Some((centre, radius)) = thing.round {
        arc(page, centre, radius, 0.0, TAU);
    }
}

/// The first thing is the bent line of the number.
fn things(by: &mut Chance, letters: Letters) -> Vec<Thing> {
    loop {
        let far = by.from(0.8, 12.9);
        let (at, out) = beside(by, letters, far);
        let mut all = vec![bent(by, at, out, LONG)];
        for _ in 0..1 + by.of(3) {
            let far = by.from(0.8, 17.0);
            let (at, out) = beside(by, letters, far);
            let long = OTHERS[by.of(2) as usize];
            all.push(match by.of(6) {
                0 => bent(by, at, out, long),
                1 => outside(by, at, out, long, false),
                2 => outside(by, at, out, long, true),
                3 => inside(by, at, out, long, false),
                4 => inside(by, at, out, long, true),
                _ => leader(by, at, out, long),
            });
        }
        if is_clear(&all, letters) {
            return all;
        }
    }
}

/// Does the size stand at this place? A length has its two ends, a diameter three points around its middle.
fn is_at(size: &Size, [p, q]: Piece) -> bool {
    let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    let off = |a: &Point| ((a[0] - middle[0]).hypot(a[1] - middle[1]) - LONG / 2.0).abs();
    !size.points.is_empty() && size.points.iter().all(|a| off(a) < 0.1)
}

#[derive(Default, Debug)]
struct Count {
    at_bent: usize,
    as_near: usize,
    clear: usize,
    /// By the name of the nearest one.
    of: [usize; 4],
}

const NAMES: [&str; 4] = ["straight", "gap", "bends", "circle"];

/// What is wrong in this scene, if anything is.
fn look(seed: u64, count: &mut Count) -> Option<String> {
    let mut by = Chance(0x9E37_79B9_7F4A_7C15 ^ (seed + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
    (0..8).for_each(|_| _ = by.of(2));
    let words = ["8", "8.0", "8.000", "\u{d8}8"][by.of(4) as usize];
    let wide = 0.56 * EM * words.chars().count() as f64;
    let at = [300.0 - wide / 2.0, 217.0];
    let things = things(
        &mut by,
        [at[0], at[1] - 0.8 * EM, at[0] + wide, at[1] + 0.1 * EM],
    );
    let mut page = if by.of(2) == 0 { blank() } else { scaled() };
    things.iter().for_each(|t| draw(&mut page, t));
    text(&mut page, words, at, EM);
    let (is_mirrored, is_upright) = (by.of(2) == 0, by.of(2) == 0);
    if is_mirrored {
        page = mirrored(page);
    }
    if is_upright {
        page = turned(page);
    }
    let to = |p: Point| {
        let p = if is_mirrored { in_mirror(p) } else { p };
        if is_upright { quarter(p) } else { p }
    };
    let number = to([300.0, 213.5]);
    let sizes = page.sizes().unwrap();
    let near = |s: &&Size| (s.at[0] - number[0]).hypot(s.at[1] - number[1]) < 3.0;
    let size = sizes.sizes.iter().find(near)?;
    if !is_at(size, things[0].place.map(to)) {
        return None;
    }
    count.at_bent += 1;
    let [xs, ys] = [0, 1].map(|k| size.corners.map(|c| c[k]));
    let least = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
    let most = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
    let letters = [least(xs), least(ys), most(xs), most(ys)];
    let far = |pieces: &[Piece]| {
        let all = pieces.iter().map(|p| apart(p.map(to), letters));
        all.fold(f64::INFINITY, f64::min)
    };
    let own = far(&things[0].owns[..1]);
    let others: Vec<(f64, &str)> = things[1..].iter().map(|t| (far(&t.owns), t.name)).collect();
    let nearest = others.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0))?;
    let named = size.doubts.iter().find_map(|d| match d {
        Doubt::AsNear(Some(name)) => Some(name.as_str()),
        _ => None,
    });
    let tell = |what: &str| {
        let said = &size.doubts;
        Some(format!(
            "{seed}: {what}: {words} at {own:.2}, others {others:.2?}: {said:?}"
        ))
    };
    if nearest.0 <= own {
        count.as_near += 1;
        count.of[NAMES.iter().position(|n| *n == nearest.1).unwrap()] += 1;
        if named.is_none() {
            return tell("no mark");
        }
    }
    if is_mixed(&things) {
        return None;
    }
    if nearest.0 > own + EM / 2.0 + 0.1 {
        count.clear += 1;
        if named.is_some() {
            return tell("a mark without a reason");
        }
    }
    let is_told = |(far, name): &(f64, &str)| {
        *far < own + EM / 2.0 + 0.1 && named.is_some_and(|n| n.contains(name))
    };
    if named.is_some() && !others.iter().any(is_told) {
        return tell("the wrong name");
    }
    None
}

#[test]
fn no_number_at_a_bent_line_is_sure_while_another_one_is_as_near() {
    let mut count = Count::default();
    let all = (0..SCENES as u64).filter_map(|seed| look(seed, &mut count));
    let bad: Vec<String> = all.collect();
    println!("{SCENES} scenes, {} wrong: {count:?}", bad.len());
    assert!(
        bad.is_empty(),
        "{} wrong, {count:?}: {:#?}",
        bad.len(),
        &bad[..bad.len().min(12)]
    );
    // The scenes show each kind often enough, and not only what has a mark.
    assert!(
        count.of.iter().all(|n| *n > 50) && count.clear > 200,
        "{count:?}"
    );
}
