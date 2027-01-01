//! Is a part that was broken on purpose still the right part? Body for body, or by the room that it fills.
//! Provenance: original code.

use crate::solid::{Made, Solid};

fn numbers(made: &Made) -> (usize, Vec<f64>, Vec<[f64; 2]>) {
    let (from, to) = made.ends();
    match made {
        Made::Round { axis, at, r, .. } => {
            (*axis, vec![at[0], at[1], r[0], r[1], from, to], Vec::new())
        }
        Made::Pushed { axis, outline, .. } => {
            let mut joints = outline.joints.clone();
            joints.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
            (*axis + 10, vec![from, to], joints)
        }
    }
}

/// Points just inside and just outside of the skin of each body: where two parts differ if they differ.
fn probes(solid: &Solid, off: f64) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for lump in &solid.lumps {
        let axis = lump.made.axis();
        let (from, to) = lump.made.ends();
        let along = [
            from - off,
            from + off,
            (from + to) / 2.0,
            to - off,
            to + off,
        ];
        let mut across: Vec<[f64; 2]> = Vec::new();
        match &lump.made {
            Made::Round { at, r, .. } => {
                for r in [r[0] - off, r[0] + off, r[1] - off, r[1] + off] {
                    let turns = (0..8).map(|i| 0.3 + f64::from(i) * crate::geo::FULL / 8.0);
                    across.extend(turns.map(|a| [at[0] + r * a.cos(), at[1] + r * a.sin()]));
                }
            }
            Made::Pushed { outline, .. } => {
                for p in &outline.joints {
                    let ways = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]];
                    across.extend(ways.map(|d| [p[0] + d[0] * off, p[1] + d[1] * off]));
                }
            }
        }
        out.extend(
            across
                .iter()
                .flat_map(|p| along.iter().map(|&h| crate::geo::lift(axis, *p, h))),
        );
    }
    out
}

/// Are two parts the same, to `near` (in the unit of the sheet)? Body for body, in any order; or, where the bodies
/// differ, the same room filled: a hole that is made longer inside of a wider hole changes nothing.
pub fn same(a: &Solid, b: &Solid, near: f64) -> bool {
    let fill = |p: [f64; 3]| a.inside(p) == b.inside(p);
    bodies_same(a, b, near)
        || probes(a, 3.0 * near)
            .into_iter()
            .chain(probes(b, 3.0 * near))
            .all(fill)
}

fn bodies_same(a: &Solid, b: &Solid, near: f64) -> bool {
    if a.lumps.len() != b.lumps.len() {
        return false;
    }
    let mut left: Vec<_> = b.lumps.iter().map(|l| (l.does, numbers(&l.made))).collect();
    for lump in &a.lumps {
        let (kind, ns, joints) = numbers(&lump.made);
        let found = left.iter().position(|(does, (k, m, j))| {
            *does == lump.does
                && *k == kind
                && m.len() == ns.len()
                && j.len() == joints.len()
                && m.iter().zip(&ns).all(|(x, y)| (x - y).abs() <= near)
                && j.iter()
                    .zip(&joints)
                    .all(|(p, q)| (p[0] - q[0]).abs() <= near && (p[1] - q[1]).abs() <= near)
        });
        match found {
            Some(i) => {
                left.swap_remove(i);
            }
            None => return false,
        }
    }
    true
}
