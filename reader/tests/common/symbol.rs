//! Made-up sheets with the projection symbol in all eight layouts, three sizes, thin and thick lines, with and without
//! dash-dot middle lines, and shapes that must not be read as a symbol (#360). Original code.

use super::drawn::{length, round};
use super::{Sheet, text};

/// One of the eight layouts of a projection symbol: cone right, left, above or below the circles, narrow or wide end near them.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub name: &'static str,
    /// 0: cone along x, 1: along y (in PDF coordinates, y up).
    pub k: usize,
    /// +1.0: right (k=0) or above (k=1); -1.0: left or below.
    pub dir: f64,
    /// True when the narrow end stands nearer the circles.
    pub narrow_near: bool,
    /// Right answer worked out by hand from the rule at the top of `symbol.rs`:
    /// both circles are solid, so the eye stands at the narrow end; circles on the narrow side mean "third", on the wide side "first".
    pub truth: &'static str,
}

pub const LAYOUTS: [Layout; 8] = [
    Layout {
        name: "right-narrow",
        k: 0,
        dir: 1.0,
        narrow_near: true,
        truth: "third",
    },
    Layout {
        name: "right-wide",
        k: 0,
        dir: 1.0,
        narrow_near: false,
        truth: "first",
    },
    Layout {
        name: "left-narrow",
        k: 0,
        dir: -1.0,
        narrow_near: true,
        truth: "third",
    },
    Layout {
        name: "left-wide",
        k: 0,
        dir: -1.0,
        narrow_near: false,
        truth: "first",
    },
    Layout {
        name: "above-narrow",
        k: 1,
        dir: 1.0,
        narrow_near: true,
        truth: "third",
    },
    Layout {
        name: "above-wide",
        k: 1,
        dir: 1.0,
        narrow_near: false,
        truth: "first",
    },
    Layout {
        name: "below-narrow",
        k: 1,
        dir: -1.0,
        narrow_near: true,
        truth: "third",
    },
    Layout {
        name: "below-wide",
        k: 1,
        dir: -1.0,
        narrow_near: false,
        truth: "first",
    },
];

/// Large circle radii in points: small, medium and large title-block symbols.
pub const SIZES: [(&str, f64); 3] = [("small", 5.5), ("medium", 8.5), ("large", 14.0)];

/// Outline width and centre-line width in points.
pub const PENS: [(&str, [f64; 2]); 2] = [("thin", [0.5, 0.3]), ("thick", [1.1, 0.45])];

/// Frame and title block with no word that names first or third angle, so a picture has letters to measure its scale by.
fn sheet_frame() -> String {
    let mut out = String::from("0.8 w 14 14 332 232 re S\n0.6 w 236 14 110 120 re S\n");
    for y in [38, 62, 86, 110] {
        out += &format!("236 {y} m 346 {y} l S\n");
    }
    for (row, y) in [
        ("TITLE: BRACKET", 118.0),
        ("DWG: A204", 94.0),
        ("SCALE: 1:1", 70.0),
        ("MATL: STEEL", 46.0),
        ("SHEET: 1 OF 1", 22.0),
    ] {
        out += &text(row, 242.0, y);
    }
    out
}

fn wrapped(body: String) -> Sheet {
    Sheet {
        content: sheet_frame() + &body,
        box_: "0 0 360 260",
        ..Sheet::default()
    }
}

fn line(a: [f64; 2], b: [f64; 2]) -> String {
    format!("{:.3} {:.3} m {:.3} {:.3} l S\n", a[0], a[1], b[0], b[1])
}

fn polygon(points: &[[f64; 2]]) -> String {
    let mut out = format!("{:.3} {:.3} m", points[0][0], points[0][1]);
    for p in &points[1..] {
        out += &format!(" {:.3} {:.3} l", p[0], p[1]);
    }
    out + " h S\n"
}

fn dash_dot(scale: f64) -> String {
    let s = scale.clamp(0.75, 1.5);
    format!(
        "[{:.2} {:.2} {:.2} {:.2}] 0 d ",
        6.0 * s,
        1.8 * s,
        1.5 * s,
        1.8 * s
    )
}

/// One sheet with a projection symbol centered in the open field of the frame.
pub fn symbol_sheet(layout: Layout, radius: f64, pen: [f64; 2], middle: bool) -> Sheet {
    cone_sheet(layout, radius, pen, middle, None)
}

/// The same shape with its small circle in dashes `[dash, gap]`, in points: a tapered pin seen from its wide end. The small
/// circle is hidden there, so what the rule for a symbol says is the opposite of the truth, and the only right answer is none.
pub fn hidden_sheet(
    layout: Layout,
    radius: f64,
    pen: [f64; 2],
    middle: bool,
    dash: [f64; 2],
) -> Sheet {
    cone_sheet(layout, radius, pen, middle, Some(dash))
}

fn cone_sheet(
    layout: Layout,
    radius: f64,
    pen: [f64; 2],
    middle: bool,
    hidden: Option<[f64; 2]>,
) -> Sheet {
    let r = 0.5 * radius;
    let mid = [124.0, 130.0];
    let mut c = mid;
    c[layout.k] -= 1.75 * radius * layout.dir;
    let pt = |along: f64, across: f64| {
        let mut p = [0.0; 2];
        p[layout.k] = c[layout.k] + along * layout.dir;
        p[1 - layout.k] = c[1 - layout.k] + across;
        p
    };
    let (at_narrow, at_wide) = if layout.narrow_near {
        (2.0 * radius, 4.5 * radius)
    } else {
        (4.5 * radius, 2.0 * radius)
    };
    let mut out = format!("{:.2} w [] 0 d\n", pen[0]);
    if let Some([dash, gap]) = hidden {
        out += &format!("[{dash} {gap}] 0 d\n");
    }
    out += &round(c[0], c[1], r);
    out += "[] 0 d\n";
    out += &round(c[0], c[1], radius);
    out += &polygon(&[
        pt(at_narrow, -r),
        pt(at_wide, -radius),
        pt(at_wide, radius),
        pt(at_narrow, r),
    ]);
    if middle {
        out += &format!("{:.2} w {}", pen[1], dash_dot(radius / 8.5));
        out += &line(pt(-1.3 * radius, 0.0), pt(4.85 * radius, 0.0));
        out += &line(pt(0.0, -1.3 * radius), pt(0.0, 1.3 * radius));
        out += "[] 0 d\n";
    }
    wrapped(out)
}

/// A block with a chamfered, countersunk or slender tapered hole beside its section.
fn hole_section(r: f64, big: f64, depth: f64) -> Sheet {
    let (cx, top_y, sec_top, sec_bot) = (120.0, 185.0, 118.0, 66.0);
    let (left, right) = (cx - 48.0, cx + 48.0);
    let mut out = String::from("0.9 w [] 0 d\n");
    out += &polygon(&[
        [left, top_y - 28.0],
        [right, top_y - 28.0],
        [right, top_y + 28.0],
        [left, top_y + 28.0],
    ]);
    out += &round(cx, top_y, r);
    out += &round(cx, top_y, big);
    out += &polygon(&[
        [left, sec_bot],
        [right, sec_bot],
        [right, sec_top],
        [left, sec_top],
    ]);
    let end = sec_top - depth;
    out += &line([cx - r, end], [cx + r, end]);
    for side in [-1.0, 1.0] {
        out += &line([cx + side * big, sec_top], [cx + side * r, end]);
        out += &line([cx + side * r, end], [cx + side * r, sec_bot]);
    }
    out += &format!("0.35 w {}", dash_dot(1.0));
    out += &line([cx, sec_bot - 8.0], [cx, top_y + 34.0]);
    out += &line([cx - big - 6.0, top_y], [cx + big + 6.0, top_y]);
    out += "[] 0 d\n";
    wrapped(out)
}

/// A tapered pin whose side view has the exact proportions of a symbol, with sizes on its end view.
fn tapered_pin() -> Sheet {
    let (cx, cy, r, big) = (106.0, 130.0, 4.5, 9.0);
    let (near, far) = (cx + 18.0, cx + 42.0);
    let mut out = String::from("0.9 w [] 0 d\n");
    out += &round(cx, cy, r);
    out += &round(cx, cy, big);
    out += &polygon(&[
        [near, cy - r],
        [far, cy - big],
        [far, cy + big],
        [near, cy + r],
    ]);
    out += &format!("0.35 w {}", dash_dot(1.0));
    out += &line([cx - 12.0, cy], [far + 6.0, cy]);
    out += &line([cx, cy - 12.0], [cx, cy + 12.0]);
    out += "0.4 w [] 0 d\n";
    // Outer diameter on the end view (extension lines go down to the circle).
    out += &length("\\33018", cx - big, cy + 28.0, 2.0 * big);
    // Inner diameter below the end view.
    let (x0, x1, y) = (cx - r, cx + r, cy - 28.0);
    out += &line([x0, cy - r - 2.0], [x0, y - 4.0]);
    out += &line([x1, cy - r - 2.0], [x1, y - 4.0]);
    out += &line([x0 - 10.0, y], [x1 + 10.0, y]);
    out += &text("\\3309", cx - 8.0, y - 13.0);
    wrapped(out)
}

/// A cylindrical bush (sleeve): two concentric circles beside a rectangle with hidden bore lines.
fn cylindrical_bush() -> Sheet {
    let (cx, cy, r, big) = (102.0, 130.0, 5.0, 9.0);
    let (near, far) = (cx + 20.0, cx + 46.0);
    let mut out = String::from("0.9 w [] 0 d\n");
    out += &round(cx, cy, r);
    out += &round(cx, cy, big);
    out += &polygon(&[
        [near, cy - big],
        [far, cy - big],
        [far, cy + big],
        [near, cy + big],
    ]);
    out += "0.45 w [4 2] 0 d\n";
    out += &line([near, cy - r], [far, cy - r]);
    out += &line([near, cy + r], [far, cy + r]);
    out += &format!("0.35 w {}", dash_dot(1.0));
    out += &line([cx - 12.0, cy], [far + 6.0, cy]);
    out += &line([cx, cy - 12.0], [cx, cy + 12.0]);
    out += "[] 0 d\n";
    wrapped(out)
}

/// A flanged bush: two concentric circles beside a stepped body with a chamfered collar and hidden bore.
fn flanged_bush() -> Sheet {
    let (cx, cy, r, big) = (102.0, 130.0, 4.5, 9.0);
    let (x0, x1, x2, bore) = (cx + 20.0, cx + 28.0, cx + 48.0, 2.5);
    let mut out = String::from("0.9 w [] 0 d\n");
    out += &round(cx, cy, r);
    out += &round(cx, cy, big);
    out += &polygon(&[
        [x0, cy - big],
        [x1, cy - big],
        [x1, cy - r],
        [x2, cy - r],
        [x2, cy + r],
        [x1, cy + r],
        [x1, cy + big],
        [x0, cy + big],
    ]);
    out += &line([x1, cy - r], [x1, cy + r]);
    out += "0.45 w [4 2] 0 d\n";
    out += &line([x0, cy - bore], [x2, cy - bore]);
    out += &line([x0, cy + bore], [x2, cy + bore]);
    out += &format!("0.35 w {}", dash_dot(1.0));
    out += &line([cx - 12.0, cy], [x2 + 6.0, cy]);
    out += &line([cx, cy - 12.0], [cx, cy + 12.0]);
    out += "[] 0 d\n";
    wrapped(out)
}

/// A tapered bush: tapered outer profile like a symbol, with a cylindrical bore (third circle and hidden walls).
fn tapered_bush() -> Sheet {
    let (cx, cy, bore, r, big) = (102.0, 130.0, 2.5, 4.5, 9.0);
    let (near, far) = (cx + 18.0, cx + 42.0);
    let mut out = String::from("0.9 w [] 0 d\n");
    out += &round(cx, cy, bore);
    out += &round(cx, cy, r);
    out += &round(cx, cy, big);
    out += &polygon(&[
        [near, cy - r],
        [far, cy - big],
        [far, cy + big],
        [near, cy + r],
    ]);
    out += "0.45 w [4 2] 0 d\n";
    out += &line([near, cy - bore], [far, cy - bore]);
    out += &line([near, cy + bore], [far, cy + bore]);
    out += &format!("0.35 w {}", dash_dot(1.0));
    out += &line([cx - 12.0, cy], [far + 6.0, cy]);
    out += &line([cx, cy - 12.0], [cx, cy + 12.0]);
    out += "[] 0 d\n";
    wrapped(out)
}

/// Shapes that have two concentric circles beside a second view and must never be taken for a projection symbol.
pub fn negatives() -> Vec<(&'static str, Sheet)> {
    vec![
        ("chamfer-hole", hole_section(5.5, 8.5, 3.0)),
        ("countersink-hole", hole_section(4.5, 9.0, 7.8)),
        ("taper-hole", hole_section(4.5, 9.0, 18.0)),
        ("tapered-pin", tapered_pin()),
        ("bush", cylindrical_bush()),
        ("flanged-bush", flanged_bush()),
        ("tapered-bush", tapered_bush()),
    ]
}
