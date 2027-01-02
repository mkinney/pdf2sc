//! Short lines of the drawing in a picture (`short` has the rule): taken out of the digit that hangs on them, and out of the
//! row in which they stand.
//! Provenance: original code (#530). The ink of the line is found by `lines`, what it hid is put back by `mend`.

use crate::blobs::{Blob, Run, hung};
use crate::lines::{ACROSS, BACK, DOWN, INK, Plane, take_out};
use crate::mend::{put_back, without_crumbs};
use crate::short::{Bars, SHORT, Seen, aslant, is_bar, is_line};

/// A line is thinner than this part of a capital.
const THICK: f64 = 0.3;
/// Pixels: a line that is shorter is not told from a ragged stroke.
const LEAST: f64 = 16.0;

/// What is left of a blob when a short line is out of it.
struct Rest {
    /// Each blob that is left, and whether the line was taken out of its ink. None: the blob was a bar.
    list: Vec<(Blob, bool)>,
    /// The line has the form of the bar of a fraction.
    bar: bool,
    /// The pixels of the line that were not put back, with the way in which it runs, as a flag of `lines`.
    gone: Vec<([usize; 2], u8)>,
}

/// Takes a short line out of a blob of a picture. None: there is none in it. `boxes`: of all blobs of the picture, this one
/// too. `cap`: pixels.
fn out_of(blob: &Blob, boxes: &[[u32; 4]], cap: f64) -> Option<Rest> {
    let least = (SHORT * cap).max(LEAST);
    let [x0, y0, x1, y1] = blob.sides();
    let (w, h) = ((x1 - x0) as usize + 1, (y1 - y0) as usize + 1);
    if (w.max(h) as f64) < least {
        return None;
    }
    let of_run = |r: &Run| {
        let y = r.y - y0;
        (r.x0 - x0..=r.x1 - x0).map(move |x| [x, y])
    };
    let pixels: Vec<[u32; 2]> = blob.runs.iter().flat_map(of_run).collect();
    let mut plane = Plane::new(w, h);
    take_out(&mut plane, &pixels, least as usize);
    let taken = |i: usize| plane.v[i] & (ACROSS | DOWN) != 0;
    let extent = |b: &Blob| {
        let [a0, b0, a1, b1] = b.sides();
        f64::from((a1 - a0).max(b1 - b0)) + 1.0
    };
    // One line, and a thin one: both stems of a large H are as long.
    let mut lines = hung(w, h, &taken);
    lines.sort_by(|a, b| extent(b).total_cmp(&extent(a)));
    let line = lines.first()?;
    let second = lines.get(1).map_or(0.0, extent);
    let [a0, b0, a1, b1] = line.sides();
    // How thick it is at each place along it: the strokes of a large + are thin, and not where they cross.
    let mut thick = vec![0_u32; w.max(h)];
    for r in &line.runs {
        match a1 - a0 > b1 - b0 {
            true => (r.x0..=r.x1).for_each(|x| thick[x as usize] += 1),
            false => thick[r.y as usize] += r.x1 - r.x0 + 1,
        }
    }
    let thickest = thick.into_iter().max().unwrap_or(0);
    if f64::from(thickest) > THICK * cap || second > extent(line) / 2.0 {
        return None;
    }
    let flag = if a1 - a0 > b1 - b0 { ACROSS } else { DOWN };
    let seen = |[x0, y0, x1, y1]: [u32; 4]| {
        let reach = |a: u32, b: u32| [f64::from(a), f64::from(b) + 1.0];
        let (along, across) = match flag == ACROSS {
            true => (reach(x0, x1), reach(y0, y1)),
            false => (reach(y0, y1), reach(x0, x1)),
        };
        Seen { along, across }
    };
    let on_page = |[a0, b0, a1, b1]: [u32; 4]| seen([a0 + x0, b0 + y0, a1 + x0, b1 + y0]);
    let line = on_page(line.sides());
    put_back(&mut plane, &pixels, least as usize / 4);
    let list = without_crumbs(hung(w, h, &|i| plane.is_ink(i)), &plane);
    let crossed: Vec<Seen> = list.iter().map(|(b, _)| on_page(b.sides())).collect();
    let others = boxes.iter().filter(|s| **s != blob.sides());
    let others: Vec<Seen> = others.map(|s| seen(*s)).collect();
    let aslant = aslant(f64::from(a1 - a0), f64::from(b1 - b0));
    if !is_line(&line, &crossed, &others, aslant, cap) {
        return None;
    }
    let moved = |(mut blob, torn): (Blob, bool)| {
        for r in &mut blob.runs {
            (r.y, r.x0, r.x1) = (r.y + y0, r.x0 + x0, r.x1 + x0);
        }
        (blob, torn)
    };
    let gone = (0..w * h).filter(|i| {
        let v = plane.v[*i];
        v & (ACROSS | DOWN) != 0 && v & BACK == 0
    });
    let gone = gone.map(|i| ([i % w + x0 as usize, i / w + y0 as usize], flag));
    Some(Rest {
        bar: is_bar(&line, &crossed, &others, cap),
        gone: gone.collect(),
        list: list.into_iter().map(moved).collect(),
    })
}

/// The blobs of a picture of `w` by `h` pixels without the short lines in them, for each whether a line was taken out of its
/// ink, and whether one of these lines has the form of the bar of a fraction. `bars`: what becomes of such a one.
pub fn out_of_all(
    list: Vec<Blob>,
    torn: Vec<bool>,
    plane: &mut Plane,
    (w, h): (usize, usize),
    (cap, bars): (f64, Bars),
) -> (Vec<Blob>, Vec<bool>, bool) {
    let (mut blobs, mut cut, mut bar) = (Vec::new(), Vec::new(), false);
    let boxes: Vec<[u32; 4]> = list.iter().map(Blob::sides).collect();
    for (blob, torn) in list.into_iter().zip(torn) {
        let rest = out_of(&blob, &boxes, cap);
        bar |= rest.as_ref().is_some_and(|r| r.bar);
        let Some(rest) = rest.filter(|r| !(r.bar && bars == Bars::Kept)) else {
            blobs.push(blob);
            cut.push(torn);
            continue;
        };
        if plane.v.is_empty() {
            *plane = Plane::new(w, h);
        }
        for ([x, y], flag) in rest.gone {
            plane.v[y * w + x] |= INK | flag;
        }
        for (blob, by_line) in rest.list {
            blobs.push(blob);
            cut.push(torn || by_line);
        }
    }
    (blobs, cut, bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The blobs of a picture of 160 by 120 pixels, with an 8 of 26 by 40 pixels at the right. A capital is 40 high.
    fn rest(ink: impl Fn(i32, i32) -> bool) -> (Vec<Blob>, Vec<bool>, Plane) {
        let eight = |x: i32, y: i32| {
            let bars =
                (100..126).contains(&x) && [40, 58, 76].iter().any(|b| (*b..b + 4).contains(&y));
            let sides =
                (40..80).contains(&y) && [100, 122].iter().any(|a| (*a..a + 4).contains(&x));
            bars || sides
        };
        let is_ink = |i: usize| {
            let (x, y) = ((i % 160) as i32, (i / 160) as i32);
            ink(x, y) || eight(x, y)
        };
        let all = hung(160, 120, &is_ink);
        let (torn, mut plane) = (vec![false; all.len()], Plane::default());
        let by = (40.0, Bars::Out);
        let (list, torn, _) = out_of_all(all, torn, &mut plane, (160, 120), by);
        (list, torn, plane)
    }

    fn ring(x: i32, y: i32) -> bool {
        let far = (f64::from(x - 76) / 0.65).hypot(f64::from(y - 60));
        (15.0..20.0).contains(&far)
    }

    #[test]
    fn a_short_line_is_taken_out_of_a_zero_and_the_zero_is_whole() {
        let line = |x: i32, y: i32| (72..74).contains(&x) && (25..95).contains(&y);
        let (list, torn, plane) = rest(|x, y| ring(x, y) || line(x, y));
        assert_eq!(list.len(), 2, "what the line hid is put back");
        assert_eq!(torn, [true, false], "and it says that a line was there");
        let [_, y0, _, y1] = list[0].sides();
        assert!(y0 >= 38 && y1 <= 82, "{y0} to {y1}");
        assert!(plane.gone(72, 30) && !plane.gone(72, 42));
    }

    #[test]
    fn a_line_beside_a_digit_goes_and_a_one_stays() {
        let bar = |from: i32, to: i32| {
            rest(move |x, y| (88..90).contains(&x) && (from..to).contains(&y))
                .0
                .len()
        };
        assert_eq!(bar(25, 95), 1);
        assert_eq!(bar(40, 80), 2, "a 1");
        assert_eq!(bar(34, 86), 2, "the | of a fit");
    }

    #[test]
    fn no_stroke_of_a_large_letter_is_a_short_line() {
        let whole = |ink: &dyn Fn(i32, i32) -> bool| rest(ink).0.len() == 2;
        let stem = |x: i32, y: i32| (48..52).contains(&x) && (20..100).contains(&y);
        let bar = |x: i32, y: i32| (58..62).contains(&y) && (10..90).contains(&x);
        assert!(whole(&|x, y| stem(x, y) || bar(x, y)), "a +");
        let second = |x: i32, y: i32| (12..16).contains(&x) && (20..100).contains(&y);
        let between = |x: i32, y: i32| (58..62).contains(&y) && (12..52).contains(&x);
        assert!(
            whole(&|x, y| stem(x, y) || second(x, y) || between(x, y)),
            "an H"
        );
        let head = |x: i32, y: i32| (20..24).contains(&y) && (30..70).contains(&x);
        assert!(whole(&|x, y| stem(x, y) || head(x, y)), "a T");
    }
}
