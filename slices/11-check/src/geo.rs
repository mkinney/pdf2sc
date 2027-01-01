//! Points and ways in the room of the part and on the paper: plain arithmetic.
//! Provenance: original code; school geometry.

pub type V3 = [f64; 3];
pub type P2 = [f64; 2];

pub const FULL: f64 = std::f64::consts::TAU;

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn times(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn long(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// The same way, one long. A way without length stays as it is.
pub fn unit(a: V3) -> V3 {
    let l = long(a);
    if l > 0.0 { times(a, 1.0 / l) } else { a }
}

/// The way along an axis, one long.
pub fn way(axis: usize) -> V3 {
    let mut w = [0.0; 3];
    w[axis.min(2)] = 1.0;
    w
}

/// The two axes across this one, the lower first: a place across the axis 1 is (x, z).
pub fn across(axis: usize) -> (usize, usize) {
    match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    }
}

/// A point of the room from a place across an axis and how far along it.
pub fn lift(axis: usize, at: P2, along: f64) -> V3 {
    let (i, j) = across(axis);
    let mut p = [0.0; 3];
    p[i] = at[0];
    p[j] = at[1];
    p[axis.min(2)] = along;
    p
}

/// The place of a point across an axis.
pub fn flat(axis: usize, p: V3) -> P2 {
    let (i, j) = across(axis);
    [p[i], p[j]]
}

pub fn far(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Is `p` nearer to `c` than `r`? Asked for each point of a drawing, so without a root.
pub fn within(p: P2, c: P2, r: f64) -> bool {
    let (u, v) = (p[0] - c[0], p[1] - c[1]);
    r > 0.0 && u * u + v * v < r * r
}

/// An angle as one between 0 and a full turn.
pub fn turn(a: f64) -> f64 {
    let a = a % FULL;
    if a < 0.0 { a + FULL } else { a }
}

/// Is the angle `a` on the arc that begins at `from` and goes `sweep` far, either way round? `slack` in radians.
pub fn on_arc(a: f64, from: f64, sweep: f64, slack: f64) -> bool {
    if sweep.abs() >= FULL - 1e-12 {
        return true;
    }
    let gone = if sweep >= 0.0 {
        turn(a - from)
    } else {
        turn(from - a)
    };
    gone <= sweep.abs() + slack || gone >= FULL - slack
}

/// Where a ray from `o` along `w` meets the circle around `c`: how far along, at most twice.
pub fn ray_circle(o: P2, w: P2, c: P2, r: f64) -> Vec<f64> {
    let (u, v) = (o[0] - c[0], o[1] - c[1]);
    let a = w[0] * w[0] + w[1] * w[1];
    if a < 1e-24 {
        return Vec::new();
    }
    let b = u * w[0] + v * w[1];
    let root = b * b - a * (u * u + v * v - r * r);
    if root < 0.0 {
        return Vec::new();
    }
    let s = root.sqrt();
    vec![(-b - s) / a, (-b + s) / a]
}

/// Where two circles meet: no point, or two (which are one where they only touch).
pub fn circles(c1: P2, r1: f64, c2: P2, r2: f64) -> Vec<P2> {
    let d = far(c1, c2);
    if d < 1e-12 || d > r1 + r2 || d < (r1 - r2).abs() {
        return Vec::new();
    }
    let a = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let (ux, uy) = ((c2[0] - c1[0]) / d, (c2[1] - c1[1]) / d);
    let m = [c1[0] + a * ux, c1[1] + a * uy];
    vec![
        [m[0] - h * uy, m[1] + h * ux],
        [m[0] + h * uy, m[1] - h * ux],
    ]
}
