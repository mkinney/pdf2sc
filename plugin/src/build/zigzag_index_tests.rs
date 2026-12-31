//! Border-case tests for `zigzag.rs` (#328): checks that replacing `hypot` with axis reject and squares in `close` never
//! turns a border case, including 1-ULP neighborhoods of `SAME`, Pythagorean triples, subnormals, huge values, infinities,
//! and NaN.
//! Provenance: original code.

use super::*;

fn step(mut v: f64, ulps: i32) -> f64 {
    for _ in 0..ulps.unsigned_abs() {
        v = if ulps > 0 { v.next_up() } else { v.next_down() };
    }
    v
}

#[test]
fn close_matches_dist_at_every_border() {
    let check = |p: P, q: P| {
        assert_eq!(
            close(p, q),
            dist(p, q) < SAME,
            "border turned: p={p:?} q={q:?} dist={:.20}",
            dist(p, q)
        );
    };

    // Exact decimal Pythagorean triple (0.09, 0.12) and axis points, swept over a 17x17 ULP grid.
    for (cx, cy) in [
        (0.09_f64, 0.12_f64),
        (0.12, 0.09),
        (0.15, 0.0),
        (0.0, 0.15),
        (-0.09, 0.12),
    ] {
        for ux in -8..=8 {
            for uy in -8..=8 {
                let (dx, dy) = (step(cx, ux), step(cy, uy));
                for &base in &[0.0, 1.0, 100.0, -1e6, 1e12] {
                    let p = [base, -base * 0.5];
                    check(p, [p[0] + dx, p[1] + dy]);
                }
            }
        }
    }

    // 512 angles around radius SAME, probing both ULP steps and the 1e-9 band transition.
    let offsets = [
        -1e-6, -2e-9, -1e-9, -9e-10, -1e-12, 0.0, 1e-12, 9e-10, 1e-9, 2e-9, 1e-6,
    ];
    for i in 0..512 {
        let a = std::f64::consts::TAU * (i as f64) / 512.0;
        let (ca, sa) = (a.cos(), a.sin());
        for &off in &offsets {
            let r = SAME + off;
            let (dx, dy) = (r * ca, r * sa);
            for ulp in -3..=3 {
                check([10.0, 20.0], [10.0 + step(dx, ulp), 20.0 + dy]);
                check([10.0, 20.0], [10.0 + dx, 20.0 + step(dy, ulp)]);
            }
        }
    }

    // Special floating-point values: zeros, subnormals, overflow-inducing finite values, infinities, NaN.
    let special = [
        0.0,
        -0.0,
        f64::MIN_POSITIVE,
        1e-320,
        SAME.next_down(),
        SAME,
        SAME.next_up(),
        -SAME,
        1e154,
        1e308,
        -1e308,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for &a in &special {
        for &b in &special {
            check([a, b], [0.0, 0.0]);
            check([a, 0.0], [b, 0.0]);
            check([0.0, a], [0.0, b]);
            check([a, b], [b, a]);
        }
    }
}

#[test]
fn is_one_matches_hypot_at_border_lines() {
    let old_is_one = |a: &Flat, b: &Flat| {
        let ([p, q], [u, v]) = (ends(a), ends(b));
        (dist(p, u) < SAME && dist(q, v) < SAME) || (dist(p, v) < SAME && dist(q, u) < SAME)
    };
    let base = [100.0, 200.0, 105.0, 207.0];
    for ux in -4..=4 {
        for uy in -4..=4 {
            let dx = step(0.09, ux);
            let dy = step(0.12, uy);
            let fwd = [base[0] + dx, base[1] + dy, base[2] + dx, base[3] + dy];
            let rev = [base[2] + dx, base[3] + dy, base[0] + dx, base[1] + dy];
            assert_eq!(is_one(&base, &fwd), old_is_one(&base, &fwd));
            assert_eq!(is_one(&base, &rev), old_is_one(&base, &rev));
        }
    }
}

#[test]
fn six_thousand_short_lines_with_zigzags_finds_break() {
    let mut lines = Vec::with_capacity(6100);
    for r in 0..60 {
        let y = 100.0 + r as f64 * 4.5;
        for c in 0..50 {
            let x = 50.0 + c as f64 * 9.0;
            lines.push([x, y, x + 4.0, y]);
            lines.push([x + 4.0, y, x + 4.0, y + 2.0]);
        }
    }
    // Real zigzag break at x = 600 and x = 615 with top/bottom edges.
    for y in [100.0, 220.0] {
        lines.push([540.0, y, 600.0, y]);
        lines.push([615.0, y, 700.0, y]);
    }
    for x in [600.0, 615.0] {
        let pts = [
            [x, 94.0],
            [x, 150.0],
            [x - 4.0, 155.0],
            [x + 4.0, 165.0],
            [x, 170.0],
            [x, 226.0],
        ];
        lines.extend(pts.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]));
    }
    // Extra repeated zigzags (48 slanted segments, 72 shifted pairs) without sides.
    for row in 0..3 {
        let zy = 110.0 + row as f64 * 95.0;
        for rep in 0..4 {
            let zx = 720.0 + rep as f64 * 20.0;
            let pts = [
                [zx, zy],
                [zx + 3.0, zy + 4.0],
                [zx - 3.0, zy + 10.0],
                [zx + 3.0, zy + 16.0],
                [zx, zy + 20.0],
            ];
            lines.extend(pts.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]));
        }
    }
    let found = breaks(&lines);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.k, 0);
    assert_eq!(found[0].0.first.len(), 5);
    assert_eq!(found[0].1.len(), 2);
}

#[test]
fn many_sides_and_grid_boundary_match_old() {
    // 45 edges hitting a 40-tooth break exercises SeenFirst (>32), NearLines in sides (>32), and by_perp (>32).
    let mut lines = Vec::new();
    let by = 12.0;
    let mut pts = vec![[100.0, 0.0], [100.0, 210.0]];
    let mut y = 210.0;
    for i in 0..40 {
        y += 5.0;
        pts.push([100.0 + if i % 2 == 0 { 3.0 } else { -3.0 }, y]);
    }
    y += 5.0;
    pts.push([100.0, y]);
    pts.push([100.0, y + 10.0]);
    for w in pts.windows(2) {
        lines.push([w[0][0], w[0][1], w[1][0], w[1][1]]);
        lines.push([w[0][0] + by, w[0][1], w[1][0] + by, w[1][1]]);
    }
    for i in 0..45 {
        let sy = 5.0 + i as f64 * 4.5;
        lines.push([60.0, sy, 100.0, sy]);
        // Duplicate behind edge at slight y-offset within SAME to test minimum-index order in by_perp.
        lines.push([100.0 + by, sy + 0.04, 150.0 + by, sy + 0.04]);
        lines.push([100.0 + by, sy - 0.02, 155.0 + by, sy - 0.02]);
    }
    // Second break straddling NearLines' grid limit (1e9 * 0.3 = 3e8).
    let bx = 3e8 - 0.05;
    for dx in [0.0, 10.0] {
        let x = bx + dx;
        let bpts = [[x, 0.0], [x, 10.0], [x + 3.0, 15.0], [x, 20.0], [x, 30.0]];
        lines.extend(
            bpts.windows(2)
                .map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]),
        );
    }
    for sy in [5.0, 25.0] {
        lines.push([bx - 20.0, sy, bx, sy]);
        lines.push([bx + 10.0, sy, bx + 30.0, sy]);
    }
    let old = super::tests::old_breaks(&lines);
    let new = breaks(&lines);
    assert_eq!(super::tests::snap(&new), super::tests::snap(&old));
    assert_eq!(new.len(), 2);
    assert!(new[0].0.first.len() > 32 && new[0].1.len() >= 45);
}

#[test]
fn half_non_finite_level_lines_match_old() {
    // Level lines with one finite end hitting the break and the other end infinite or NaN.
    let mut lines = Vec::new();
    for x in [100.0, 115.0] {
        let pts = [
            [x, 0.0],
            [x, 20.0],
            [x - 4.0, 25.0],
            [x + 4.0, 35.0],
            [x, 40.0],
            [x, 60.0],
        ];
        lines.extend(pts.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]]));
    }
    lines.extend([
        [f64::NEG_INFINITY, 10.0, 100.0, 10.0],
        [115.0, 10.0, f64::INFINITY, 10.0],
        [f64::NAN, 50.0, 100.0, 50.0],
        [115.0, 50.0, f64::NAN, 50.0],
        [100.0, 50.0, f64::NAN, 50.0],
        [f64::INFINITY, 50.0, 115.0, 50.0],
    ]);
    let old = super::tests::old_breaks(&lines);
    let new = breaks(&lines);
    assert_eq!(super::tests::snap(&new), super::tests::snap(&old));
}
