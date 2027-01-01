//! A number of the plan as the check takes it (slices/11-check): a sum of sizes, in the unit of the sheet.
//! Provenance: original code; school algebra.

use crate::formula::Formula;
use pdf2sc_check::part::Num;
use pdf2sc_plugin::build::num::sizes_in;
use std::collections::BTreeSet;

/// mm: two places that are one.
pub const SAME: f64 = 1e-6;

pub type Two = [Num; 2];

/// The sizes of the plan: how large each is in mm by its number in the file, and which of them the check gets, in its order.
pub struct Sizes<'a> {
    pub mm: &'a [f64],
    pub taken: &'a [usize],
    /// How many mm the unit of the sheet is.
    pub unit: f64,
}

pub fn sum(a: &Num, k: f64, b: &Num) -> Num {
    let mut by = a.by.clone();
    for &(size, times) in &b.by {
        match by.iter_mut().find(|own| own.0 == size) {
            Some(own) => own.1 += k * times,
            None => by.push((size, k * times)),
        }
    }
    by.retain(|own| own.1.abs() > 1e-9);
    Num {
        rest: a.rest + k * b.rest,
        by,
    }
}

pub fn times(a: &Num, k: f64) -> Num {
    sum(&Num::fixed(0.0), k, a)
}

impl Sizes<'_> {
    /// The formula as a sum of sizes, in the unit of the sheet. None when it is another one.
    pub fn num(&self, formula: &Formula) -> Option<Num> {
        let at = |mm: &[f64]| Some(Formula::new(&formula.text, mm)?.value);
        let its: BTreeSet<usize> = sizes_in(&formula.text).collect();
        let (mut by, mut moved, mut told) = (Vec::new(), self.mm.to_vec(), formula.value);
        let mut rest = formula.value;
        for (n, size) in its.into_iter().enumerate() {
            let mut one = self.mm.to_vec();
            *one.get_mut(size)? += 1.0;
            let k = ((at(&one)? - formula.value) * 1e6).round() / 1e6;
            let step = 2.5 + n as f64;
            moved[size] += step;
            told += k * step;
            rest -= k * self.mm[size];
            by.push((self.taken.iter().position(|t| *t == size)?, k));
        }
        // All of them moved at once, each by another length: only a sum comes out as told.
        by.retain(|b| b.1 != 0.0);
        ((at(&moved)? - told).abs() < SAME).then_some(Num {
            rest: if rest.abs() < 1e-9 {
                0.0
            } else {
                rest / self.unit
            },
            by,
        })
    }

    pub fn values(&self) -> Vec<f64> {
        let all = self.taken.iter();
        all.map(|i| self.mm[*i] / self.unit).collect()
    }
}
