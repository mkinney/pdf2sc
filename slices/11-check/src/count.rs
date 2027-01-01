//! Counts what the sizes fix (#323). Each number of the part is an unknown, each size an equation, and what stands at the
//! same place along an axis is meant to be the same: one middle line, a hole through a plate, rounds that are alike. Then
//! school algebra says which unknown no equation reaches (not fixed), and which equation follows from the others (fixed
//! twice): a contradiction when it does not agree, and a witness for each number that it can tell from the next one. And
//! each size is moved a little, with the part made again from its formulas: its own measure must move as far, and no other,
//! but for those that say the same thing in another way.
//! Provenance: original code, after the idea of issue #323 of this repository; solving equations step by step is Gauss.

use crate::model::{Form, Model, minus, value};
use crate::ties::Row;

const SMALL: f64 = 1e-9;
/// Two sums of numbers of a sheet are one number when they differ by less, in its unit: what is left of adding them up.
const SAME: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Counted {
    /// Unknowns that no size fixes.
    pub loose: Vec<usize>,
    /// (a size, the others that say the same thing in another way): they are its second witness. A size that only follows
    /// from itself has none, and none has one whose last digit could be another as well. Last: whether they say just its number.
    pub twice: Vec<(usize, Vec<usize>, bool)>,
    /// (sizes that do not agree, by how much).
    pub contradict: Vec<(Vec<usize>, f64)>,
    /// Groups of two sizes or more that say one thing in two ways, agreeing or not.
    pub rings: Vec<Vec<usize>>,
}

struct Line {
    row: Vec<f64>,
    rhs: f64,
    /// How many times each size went into this line.
    sizes: Vec<f64>,
}

/// What is meant to be the same though no size says so, and where the part lies in the room: lines that hold as the part is.
fn meant(model: &Model, x: &[f64], span: f64) -> Vec<(Form, f64)> {
    let same = span * 1e-7;
    let mut out = Vec::new();
    for axis in 0..3 {
        let of = |side: bool| {
            let mut here: Vec<(f64, &Form)> = model
                .stations
                .iter()
                .filter(|s| s.axis == axis && (side || !s.side))
                .map(|s| (value(&s.form, x), &s.form))
                .collect();
            here.sort_by(|a, b| a.0.total_cmp(&b.0));
            here
        };
        if let Some(first) = of(true).first() {
            out.push((first.1.clone(), first.0)); // the lowest place of the part is where it is
        }
        // Faces and middles at one place are meant to be at one place; the side of a round is there by chance.
        let here = of(false);
        for pair in here.windows(2) {
            if pair[1].0 - pair[0].0 < same {
                out.push((minus(pair[1].1, pair[0].1), 0.0));
            }
        }
    }
    // Rounds that are as wide are meant to be alike, and so are round corners.
    for wide in [true, false] {
        let role = |u: &crate::model::Unknown| {
            if wide {
                u.role == crate::model::Role::Wide
            } else {
                u.role == crate::model::Role::Round
            }
        };
        let mut alike: Vec<usize> = (0..model.unknowns.len())
            .filter(|&i| role(&model.unknowns[i]))
            .collect();
        alike.sort_by(|&a, &b| x[a].total_cmp(&x[b]));
        for pair in alike.windows(2) {
            if x[pair[1]] - x[pair[0]] < same {
                out.push((vec![(pair[1], 1.0), (pair[0], -1.0)], 0.0));
            }
        }
    }
    out.retain(|(form, _)| !form.is_empty());
    out
}

/// `steps`: one of the last digit of each size: two sizes agree when they differ by no more than their writing allows.
pub fn count(model: &Model, x: &[f64], rows: &[Row], steps: &[f64], span: f64) -> Counted {
    let n = model.unknowns.len();
    let mut pivots: Vec<(usize, Line)> = Vec::new();
    let mut out = Counted::default();
    let all = meant(model, x, span)
        .into_iter()
        .map(|(form, rhs)| (form, rhs, None))
        .chain(rows.iter().map(|r| (r.form.clone(), r.rhs, Some(r.size))));
    for (form, rhs, size) in all {
        let mut line = Line {
            row: vec![0.0; n],
            rhs,
            sizes: vec![0.0; steps.len()],
        };
        form.iter()
            .filter(|f| f.0 < n)
            .for_each(|&(i, k)| line.row[i] += k);
        if let Some(s) = size.filter(|s| *s < steps.len()) {
            line.sizes[s] = 1.0;
        }
        for (col, pivot) in &pivots {
            let k = line.row[*col] / pivot.row[*col];
            if k.abs() > 0.0 {
                line.row
                    .iter_mut()
                    .zip(&pivot.row)
                    .for_each(|(a, b)| *a -= k * b);
                line.sizes
                    .iter_mut()
                    .zip(&pivot.sizes)
                    .for_each(|(a, b)| *a -= k * b);
                line.rhs -= k * pivot.rhs;
                line.row[*col] = 0.0;
            }
        }
        // A place before a diameter: so what stays open at the end is named as a person would name it.
        let best = |placed: bool| {
            (0..n)
                .filter(|&i| {
                    model.unknowns[i].axis.is_some() == placed && line.row[i].abs() > SMALL
                })
                .max_by(|&a, &b| line.row[a].abs().total_cmp(&line.row[b].abs()))
        };
        match best(true).or_else(|| best(false)) {
            Some(col) => pivots.push((col, line)),
            None => {
                if size.is_none() {
                    continue;
                }
                let with: Vec<usize> = (0..steps.len())
                    .filter(|&s| line.sizes[s].abs() > SMALL)
                    .collect();
                let allowed: f64 = with
                    .iter()
                    .map(|&s| line.sizes[s].abs() * steps[s] / 2.0)
                    .sum::<f64>()
                    + SMALL;
                let off = line.rhs.abs();
                if off > allowed {
                    out.contradict.push((with.clone(), off));
                }
                // An equation that a size follows from alone (two rounds with one middle on its circle) is no ring.
                if with.len() < 2 {
                    continue;
                }
                if off <= allowed {
                    // Sizes may be rounded, so this is no contradiction. But the ring speaks for a number only where it
                    // fits that number better than the next one: closer than half of one last digit.
                    for &s in &with {
                        if off + SMALL < line.sizes[s].abs() * steps[s] / 2.0 {
                            let others = with.iter().copied().filter(|&o| o != s).collect();
                            out.twice.push((s, others, off < SAME));
                        }
                    }
                }
                out.rings.push(with);
            }
        }
    }
    out.loose = (0..n)
        .filter(|i| !pivots.iter().any(|p| p.0 == *i))
        .collect();
    out
}

/// What moving one size did that it should not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing of the part moved.
    Nothing { size: usize },
    /// The part moved, and not what this size measures.
    NotItsOwn { size: usize },
    /// What another size measures moved with it.
    Another { size: usize, other: usize },
}

/// Moves each size by one unit and makes the unknowns again from the formulas of the part.
pub fn moves(model: &Model, sizes: &[f64], rows: &[Row], counted: &Counted) -> Vec<Moved> {
    let x = model.values(sizes);
    let together = |a: usize, b: usize| {
        counted
            .rings
            .iter()
            .any(|r| r.contains(&a) && r.contains(&b))
    };
    let mut out = Vec::new();
    for size in 0..sizes.len() {
        if !rows.iter().any(|r| r.size == size) {
            continue;
        }
        let mut moved = sizes.to_vec();
        moved[size] += 1.0;
        let y = model.values(&moved);
        let in_a_ring = counted.rings.iter().any(|r| r.contains(&size));
        if x.iter().zip(&y).all(|(a, b)| (a - b).abs() < SMALL) {
            if !in_a_ring {
                out.push(Moved::Nothing { size });
            }
            continue;
        }
        for row in rows {
            let by = value(&row.form, &y) - value(&row.form, &x);
            let own = by.abs() / row.per;
            if row.size == size && (own - 1.0).abs() > 1e-6 && !(in_a_ring && own < 1e-6) {
                out.push(Moved::NotItsOwn { size });
                break;
            }
            if row.size != size && by.abs() > 1e-6 && !together(size, row.size) {
                out.push(Moved::Another {
                    size,
                    other: row.size,
                });
                break;
            }
        }
    }
    out
}
