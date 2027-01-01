//! A sheet that says a length twice: made from a right sheet by one more size between the far ends of two sizes that begin
//! at one place. The made-up sheets have no such size, so without this nothing would measure who may speak for a number:
//! each of the three is a witness for the others while all are right, and none may be one for a number that is wrong.
//! Provenance: original code, after issue #323 of this repository.

use crate::given::{Cut, Given, Place, Size};
use crate::trial::Broken;

/// Along which way of the page a size between two places runs, 0 across and 1 down it, and its two ends there.
fn ends(size: &Size) -> Option<(usize, [f64; 2])> {
    let Place::Between { from, to, line } = size.place else {
        return None;
    };
    let level = |k: usize| (line[1][k] - line[0][k]).abs() < 0.01;
    match (level(0), level(1)) {
        (false, true) => Some((0, [from[0], to[0]])),
        (true, false) => Some((1, [from[1], to[1]])),
        _ => None,
    }
}

/// What a third size between the far ends of these two would say, one of its last digit, and which end of each of the two
/// is the shared one; if they begin or end at one place of one view.
fn third(a: &Size, b: &Size) -> Option<(f64, f64, [usize; 2])> {
    let ((way, ea), (other_way, eb)) = (ends(a)?, ends(b)?);
    let (va, vb) = (a.value?, b.value?);
    if a.view != b.view || way != other_way || a.not_to_scale || b.not_to_scale {
        return None;
    }
    let pairs = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let (i, j) = pairs
        .into_iter()
        .find(|&(i, j)| (ea[i] - eb[j]).abs() < 0.02)?;
    let same_side = (ea[1 - i] > ea[i]) == (eb[1 - j] > eb[j]);
    let value = if same_side { (va - vb).abs() } else { va + vb };
    let step = a.step.min(b.step);
    (value > 3.0 * step).then_some((value, step, [i, j]))
}

/// The third size at its place: between the ends of the two that they do not share.
fn between(a: &Size, b: &Size, (value, step, [i, j]): (f64, f64, [usize; 2])) -> Option<Size> {
    let (way, _) = ends(a)?;
    let far = |size: &Size, shared: usize| match size.place {
        Place::Between { from, to, .. } => Some([to, from][shared]),
        Place::Round { .. } | Place::Thick | Place::NoWord => None,
    };
    let (from, to) = (far(a, i)?, far(b, j)?);
    let mut line = [from, to];
    line[1][1 - way] = line[0][1 - way];
    Some(Size {
        value: Some(value),
        step,
        place: Place::Between { from, to, line },
        words: crate::part::plain(value),
        ..a.clone()
    })
}

/// For each view the first such size: the sheet with it, which is right, and then each of the three sizes one and two last
/// digits off, with the part made from it. `drawn`: the same sheet as it was drawn, where a scan has moved each place a
/// little: there two sizes still meet at one place.
pub fn ringed(given: &Given, drawn: &Given) -> Vec<Broken> {
    let mut out = Vec::new();
    for (v, look) in given.views.iter().enumerate() {
        if !matches!(look.cut, Cut::Plain | Cut::Section { .. }) {
            continue;
        }
        let here: Vec<usize> = (0..given.sizes.len())
            .filter(|&s| given.sizes[s].view == v)
            .collect();
        let found = here.iter().enumerate().find_map(|(n, &a)| {
            here[n + 1..].iter().find_map(|&b| {
                let third = third(drawn.sizes.get(a)?, drawn.sizes.get(b)?)?;
                Some((a, b, between(&given.sizes[a], &given.sizes[b], third)?))
            })
        });
        let Some((a, b, size)) = found else { continue };
        let ring = [a, b, given.sizes.len()];
        let mut with = given.clone();
        with.sizes.push(size);
        let words = ring.map(|s| with.sizes[s].words.clone()).join(", ");
        for s in ring {
            let Some(value) = with.sizes[s].value else {
                continue;
            };
            for by in [-2.0, -1.0, 1.0, 2.0] {
                let mut g = with.clone();
                let new = value + by * g.sizes[s].step;
                if new <= 1e-9 {
                    continue;
                }
                g.sizes[s].value = Some(new);
                out.push(Broken {
                    kind: "one of three sizes that say one thing is wrong",
                    given: g,
                    about: format!("{words}: {}, {by:+} last digits", with.sizes[s].words),
                    size: Some(s),
                    ring: Vec::new(),
                });
            }
        }
        out.push(Broken {
            kind: "three sizes that say one thing",
            given: with,
            about: words,
            size: None,
            ring: ring.to_vec(),
        });
    }
    out
}
