//! How sure the traced lines are is measured right: their fit, the tilt of the sheet and the width of their edges.
//! Provenance: original code.

use super::*;
use crate::scan::fit::Sums;
use crate::scan::grey::Grey;

fn stroke(a: Point, b: Point, pts: &[Point]) -> Stroke {
    Stroke {
        a,
        b,
        weight: Some(2.0),
        sums: Sums::of(pts),
    }
}

#[test]
fn line_fit_residual_and_sheet_skew_are_measured() {
    let upright = [
        stroke(
            [20.0, 20.0],
            [320.0, 20.0],
            &[[20.0, 20.0], [170.0, 20.0], [320.0, 20.0]],
        ),
        stroke(
            [20.0, 220.0],
            [320.0, 220.0],
            &[[20.0, 220.0], [170.0, 220.0], [320.0, 220.0]],
        ),
        stroke(
            [20.0, 20.0],
            [20.0, 220.0],
            &[[20.0, 20.0], [20.0, 120.0], [20.0, 220.0]],
        ),
    ];
    let (fit, skew) = measure_strokes(&upright, [400, 300], 24.0);
    assert!(fit < 1e-9 && skew == 0.0, "{fit} {skew}");

    let ang = 1.0_f64.to_radians();
    let (s, c) = ang.sin_cos();
    let rot = |p: Point| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
    let tilted: Vec<Stroke> = upright
        .iter()
        .map(|st| {
            let (a, b) = (rot(st.a), rot(st.b));
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 + 0.5];
            stroke(a, b, &[a, mid, b])
        })
        .collect();
    let (fit, skew) = measure_strokes(&tilted, [400, 300], 24.0);
    assert!(fit > 0.1 && (skew - ang).abs() < 1e-3, "{fit} {skew}");
}

#[test]
fn edge_blur_distinguishes_sharp_and_soft_lines() {
    let (w, h) = (60, 40);
    let mut sharp = vec![255_u8; w * h];
    for y in 10..30 {
        for x in 15..45 {
            if y == 10 || y == 11 || y == 28 || y == 29 {
                sharp[y * w + x] = 0;
            }
        }
    }
    let pic_sharp = Grey {
        w,
        h,
        g: sharp.clone(),
    };
    let b_sharp = pic_sharp.edge_blur(&pic_sharp.ink(255, 3), 255);
    // Apply 3x3 Gaussian blur.
    let mut soft = vec![255_u8; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let at = |u: usize, v: usize| u16::from(sharp[v * w + u]);
            let sum = at(x - 1, y - 1)
                + 2 * at(x, y - 1)
                + at(x + 1, y - 1)
                + 2 * at(x - 1, y)
                + 4 * at(x, y)
                + 2 * at(x + 1, y)
                + at(x - 1, y + 1)
                + 2 * at(x, y + 1)
                + at(x + 1, y + 1);
            soft[y * w + x] = ((sum + 8) / 16) as u8;
        }
    }
    let pic_soft = Grey { w, h, g: soft };
    let b_soft = pic_soft.edge_blur(&pic_soft.ink(255, 3), 255);
    assert!(b_soft > b_sharp + 0.4, "sharp={b_sharp}, soft={b_soft}");
}
