//! Judge tests for `zigzag.rs` (#328): keeps the original quadratic `breaks` and `is_one` as the judge and compares them
//! bit-for-bit on thousands of fixed-seed random line pictures and border cases.
//! Provenance: original code.

use super::super::frame::from_line;
use super::*;

fn old_is_one(a: &Flat, b: &Flat) -> bool {
    let ([p, q], [u, v]) = (ends(a), ends(b));
    (dist(p, u) < SAME && dist(q, v) < SAME) || (dist(p, v) < SAME && dist(q, u) < SAME)
}

fn old_break_new(all: &[Flat], start: &Flat, k: usize, by: f64) -> Break {
    let twice: Vec<Flat> = all
        .iter()
        .filter(|l| all.iter().any(|o| old_is_one(&along(l, k, by), o)))
        .copied()
        .collect();
    let touches = |a: &Flat, b: &Flat| {
        let [p, q] = [ends(a), ends(b)];
        p.iter().any(|p| q.iter().any(|q| dist(*p, *q) < SAME))
    };
    let mut first = vec![*start];
    while let Some(next) = twice.iter().find(|l| {
        !near(l[1 - k], l[3 - k], SAME)
            && !first.iter().any(|f| old_is_one(f, l))
            && first.iter().any(|f| touches(f, l))
    }) {
        first.push(*next);
    }
    let second = first.iter().map(|l| along(l, k, by)).collect();
    Break { k, first, second }
}

fn old_holds(b: &Break, l: &Flat) -> bool {
    b.first.iter().chain(&b.second).any(|x| old_is_one(x, l))
}

fn old_sides(one: &Break, all: &[Flat]) -> Vec<Side> {
    let k = one.k;
    let level: Vec<&Flat> = all
        .iter()
        .filter(|l| near(l[1 - k], l[3 - k], SAME) && !near(l[k], l[k + 2], TOUCH))
        .collect();
    let on = |p: P, line: &[Flat]| {
        let near_it = |l: &Flat| from_line(p, (ends(l)[0], ends(l)[1])) < TOUCH;
        line.iter().any(near_it)
    };
    let sorted = |l: &Flat| {
        let [p, q] = ends(l);
        if p[k] < q[k] { [p, q] } else { [q, p] }
    };
    let before = level.iter().filter(|l| on(sorted(l)[1], &one.first));
    before
        .filter_map(|a| {
            let same = |b: &&&Flat| near(a[1 - k], b[1 - k], SAME) && on(sorted(b)[0], &one.second);
            let b = level.iter().find(same)?;
            Some(Side {
                before: **a,
                behind: **b,
            })
        })
        .collect()
}

pub(super) fn old_breaks(all: &[Flat]) -> Vec<(Break, Vec<Side>)> {
    let aslant = |l: &&Flat| {
        let [p, q] = ends(l);
        !near(p[0], q[0], 0.5) && !near(p[1], q[1], 0.5) && dist(p, q) < LONG
    };
    let some: Vec<&Flat> = all.iter().filter(aslant).collect();
    let mut out: Vec<(Break, Vec<Side>)> = Vec::new();
    if some.len() > ASLANT {
        return out;
    }
    for a in &some {
        for (k, b) in (0..2).flat_map(|k| some.iter().map(move |b| (k, b))) {
            let by = b[k].min(b[k + 2]) - a[k].min(a[k + 2]);
            if !(1.0..APART).contains(&by) || !old_is_one(&along(a, k, by), b) {
                continue;
            }
            if out.iter().any(|(known, _)| old_holds(known, a)) {
                continue;
            }
            let one = old_break_new(all, a, k, by);
            let sides = old_sides(&one, all);
            let mut at: Vec<f64> = sides.iter().map(|s| s.before[1 - k]).collect();
            at.sort_by(f64::total_cmp);
            if at.len() >= 2 && at[at.len() - 1] - at[0] > TOUCH {
                out.push((one, sides));
            }
        }
    }
    out
}

type Bits = [u64; 4];
type Snap = Vec<(usize, Vec<Bits>, Vec<Bits>, Vec<(Bits, Bits)>)>;

fn flat_bits(l: &Flat) -> Bits {
    [
        l[0].to_bits(),
        l[1].to_bits(),
        l[2].to_bits(),
        l[3].to_bits(),
    ]
}

pub(super) fn snap(found: &[(Break, Vec<Side>)]) -> Snap {
    found
        .iter()
        .map(|(b, sides)| {
            (
                b.k,
                b.first.iter().map(flat_bits).collect(),
                b.second.iter().map(flat_bits).collect(),
                sides
                    .iter()
                    .map(|s| (flat_bits(&s.before), flat_bits(&s.behind)))
                    .collect(),
            )
        })
        .collect()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self, lo: f64, hi: f64) -> f64 {
        let u = (self.next() >> 11) as f64 / ((1u64 << 53) as f64);
        lo + (hi - lo) * u
    }
    fn n(&mut self, bound: usize) -> usize {
        (self.next() as usize) % bound
    }
    fn seg(&mut self, p: P, q: P) -> Flat {
        if self.n(2) == 0 {
            [p[0], p[1], q[0], q[1]]
        } else {
            [q[0], q[1], p[0], p[1]]
        }
    }
}

fn push_zigzag(
    out: &mut Vec<Flat>,
    k: usize,
    origin: P,
    by: f64,
    teeth: usize,
    with_sides: bool,
    rng: &mut Rng,
) {
    let pt = |a: f64, b: f64| if k == 0 { [a, b] } else { [b, a] };
    let (base, mut y) = (origin[k], origin[1 - k]);
    let (step, amp) = (rng.f(4.0, 9.0), rng.f(2.0, 6.0));
    let mut pts = vec![pt(base, y)];
    y += rng.f(10.0, 20.0);
    pts.push(pt(base, y));
    for i in 0..teeth {
        y += step;
        pts.push(pt(base + if i % 2 == 0 { amp } else { -amp }, y));
    }
    y += step;
    pts.push(pt(base, y));
    y += rng.f(10.0, 20.0);
    pts.push(pt(base, y));
    for w in pts.windows(2) {
        let a = [w[0][0] + rng.f(-0.04, 0.04), w[0][1] + rng.f(-0.04, 0.04)];
        let b = [w[1][0] + rng.f(-0.04, 0.04), w[1][1] + rng.f(-0.04, 0.04)];
        out.push(rng.seg(a, b));
        let mut a2 = [a[0] + rng.f(-0.04, 0.04), a[1] + rng.f(-0.04, 0.04)];
        let mut b2 = [b[0] + rng.f(-0.04, 0.04), b[1] + rng.f(-0.04, 0.04)];
        a2[k] += by;
        b2[k] += by;
        out.push(rng.seg(a2, b2));
    }
    if with_sides {
        for &at in &[origin[1 - k] + 2.0, y - 2.0] {
            let s0 = pt(base - rng.f(15.0, 40.0), at);
            let s1 = pt(base + rng.f(-0.2, 0.2), at + rng.f(-0.05, 0.05));
            let t0 = pt(base + by + rng.f(-0.2, 0.2), at + rng.f(-0.05, 0.05));
            let t1 = pt(base + by + rng.f(15.0, 40.0), at + rng.f(-0.05, 0.05));
            out.push(rng.seg(s0, s1));
            out.push(rng.seg(t0, t1));
        }
    }
}

fn random_picture(rng: &mut Rng, kind: usize) -> Vec<Flat> {
    let mut lines = Vec::new();
    let k = rng.n(2);
    let by = rng.f(3.0, 45.0);
    let origin = [rng.f(-100.0, 200.0), rng.f(-100.0, 200.0)];
    match kind {
        0 => {
            // Real zigzags, sometimes with a second fake zigzag nearby.
            let teeth = 2 + rng.n(4);
            push_zigzag(&mut lines, k, origin, by, teeth, true, rng);
            if rng.n(2) == 0 {
                let other = [
                    origin[0] + rng.f(40.0, 120.0),
                    origin[1] + rng.f(-30.0, 60.0),
                ];
                let by2 = rng.f(4.0, 30.0);
                push_zigzag(&mut lines, 1 - k, other, by2, 2, false, rng);
            }
        }
        1 => {
            // Touching chains and near-duplicate lines within SAME to stress order tie-breaking.
            let with_sides = rng.n(2) == 0;
            push_zigzag(&mut lines, k, origin, by, 3, with_sides, rng);
            let n = lines.len();
            for i in 0..n.min(12) {
                if rng.n(2) == 0 {
                    let l = lines[i];
                    lines.push([
                        l[0] + rng.f(-0.14, 0.14),
                        l[1] + rng.f(-0.14, 0.14),
                        l[2] + rng.f(-0.14, 0.14),
                        l[3] + rng.f(-0.14, 0.14),
                    ]);
                }
            }
            for _ in 0..16 {
                let base = lines[rng.n(lines.len())];
                let end = if rng.n(2) == 0 {
                    [base[0], base[1]]
                } else {
                    [base[2], base[3]]
                };
                let p = [end[0] + rng.f(-0.14, 0.14), end[1] + rng.f(-0.14, 0.14)];
                let q = [p[0] + rng.f(-12.0, 12.0), p[1] + rng.f(-12.0, 12.0)];
                lines.push(rng.seg(p, q));
            }
        }
        2 => {
            // Equal-length slanted and axis lines shifted repeatedly within APART.
            let len = rng.f(3.0, 14.0);
            let ang = rng.f(0.25, 1.3);
            let (dx, dy) = (len * ang.cos(), len * ang.sin());
            let shift = rng.f(3.0, 18.0);
            for r in 0..4 {
                for c in 0..4 {
                    let p = [origin[0] + c as f64 * shift, origin[1] + r as f64 * 12.0];
                    lines.push(rng.seg(p, [p[0] + dx, p[1] + dy]));
                }
            }
            let at = [origin[0] + 120.0, origin[1]];
            push_zigzag(&mut lines, k, at, by, 2, true, rng);
        }
        3 => {
            // Zero-length lines, including at midpoints of tiny slanted segments (length 0.16..0.28).
            let with_sides = rng.n(2) == 0;
            push_zigzag(&mut lines, k, origin, by, 2, with_sides, rng);
            for _ in 0..12 {
                let p = [
                    origin[0] + rng.f(-20.0, 80.0),
                    origin[1] + rng.f(-20.0, 80.0),
                ];
                lines.push([p[0], p[1], p[0], p[1]]);
                let d = rng.f(0.08, 0.13);
                let mut a = [p[0] - d, p[1] - d, p[0] + d, p[1] + d];
                a[k] -= by;
                a[k + 2] -= by;
                lines.push(a);
            }
        }
        4 => {
            // Very long lines and large coordinates crossing NearLines' grid limit.
            let big = if rng.n(2) == 0 {
                origin
            } else {
                [4e8 + rng.f(0.0, 1e6), -4e8 + rng.f(0.0, 1e6)]
            };
            push_zigzag(&mut lines, k, big, by, 2, true, rng);
            for _ in 0..12 {
                let far = 1e5 * rng.f(0.5, 5.0);
                lines.push([
                    rng.f(-far, far),
                    rng.f(-far, far),
                    rng.f(-far, far),
                    rng.f(-far, far),
                ]);
            }
        }
        5 => {
            // Large connected break (> 32 segments) to stress large-first and NearLines in sides.
            let teeth = 36 + rng.n(10);
            push_zigzag(&mut lines, k, origin, by, teeth, true, rng);
        }
        _ => {
            // Multiple breaks plus clustered horizontal/vertical level lines.
            push_zigzag(&mut lines, k, origin, by, 2, true, rng);
            let second = [origin[0] + 150.0, origin[1] + 90.0];
            let by2 = rng.f(5.0, 30.0);
            push_zigzag(&mut lines, 1 - k, second, by2, 2, true, rng);
            for i in 0..24 {
                let x = origin[0] + if i % 2 == 0 { 0.0 } else { rng.f(-50.0, 200.0) };
                let y = origin[1] + if i % 2 == 1 { 0.0 } else { rng.f(-50.0, 200.0) };
                lines.push([x, y, x + rng.f(2.0, 25.0), y + rng.f(-0.08, 0.08)]);
                lines.push([x, y, x + rng.f(-0.08, 0.08), y + rng.f(2.0, 25.0)]);
            }
        }
    }
    // Add background short lines so NearLines grid threshold (> 32) is crossed regularly.
    for _ in 0..25 {
        let a = [
            origin[0] + rng.f(-80.0, 180.0),
            origin[1] + rng.f(-80.0, 180.0),
        ];
        let b = if rng.n(2) == 0 {
            [a[0] + rng.f(1.0, 15.0), a[1] + rng.f(-0.05, 0.05)]
        } else {
            [a[0] + rng.f(-0.05, 0.05), a[1] + rng.f(1.0, 15.0)]
        };
        lines.push(rng.seg(a, b));
    }
    lines
}

#[test]
fn breaks_matches_old_on_random_pictures() {
    let mut rng = Rng(0x2162_a921_62a9_5eed);
    let (mut hits, mut multi, mut large) = (0usize, 0usize, 0usize);
    for case in 0..2500 {
        let lines = random_picture(&mut rng, case % 7);
        let old = old_breaks(&lines);
        let new = breaks(&lines);
        assert_eq!(snap(&new), snap(&old), "case {case} (n={})", lines.len());
        if !new.is_empty() {
            hits += 1;
            if new.iter().any(|(b, _)| b.first.len() >= 4) {
                multi += 1;
            }
            if new.iter().any(|(b, _)| b.first.len() > 32) {
                large += 1;
            }
        }
    }
    assert!(hits > 1000, "too few break hits: {hits}");
    assert!(multi > 1000, "too few multi-piece breaks: {multi}");
    assert!(large > 200, "too few large breaks (>32 pieces): {large}");
}

#[test]
fn non_finite_and_extreme_lines_match_old() {
    let mut rng = Rng(0x0bad_f00d_cafe_babe);
    let mut lines = random_picture(&mut rng, 0);
    lines.extend([
        [f64::NAN, 0.0, 1.0, 1.0],
        [0.0, f64::INFINITY, 5.0, 5.0],
        [f64::NEG_INFINITY, 0.0, f64::INFINITY, 0.0],
        [1e308, 0.0, -1e308, 0.0],
        [1e308, 1e308, 1e308, 1e308],
        [1e160, 0.0, 1e160 + 5.0, 5.0],
        [1e160 + 10.0, 0.0, 1e160 + 15.0, 5.0],
    ]);
    assert_eq!(snap(&breaks(&lines)), snap(&old_breaks(&lines)));
}
