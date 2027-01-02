//! One axis of the part: its places on the page, and how far the sizes say that they are apart.
//! Provenance: original code; moved out of places.rs.

use super::{AGREE, ONE_PLACE};
use crate::build::Res;
use crate::build::apart::apart;
use crate::build::num::Num;
use crate::build::page::near;
use std::collections::BTreeSet;

#[derive(Clone)]
pub(super) struct Step {
    pub from: usize,
    pub to: usize,
    pub by: Num,
    /// The length that says it, when its ends stand at these two places.
    pub size: Option<usize>,
}

#[derive(Clone, Default)]
pub(super) struct Axis {
    /// Places on the page, counted from the lowest end of the part.
    pub marks: Vec<f64>,
    pub steps: Vec<Step>,
    pub at: Vec<Option<Num>>,
}

impl Axis {
    pub fn mark(&mut self, value: f64) -> usize {
        let known = self.marks.iter().position(|m| near(*m, value, ONE_PLACE));
        known.unwrap_or_else(|| {
            self.marks.push(value);
            self.marks.len() - 1
        })
    }

    /// The place of a mark. None also for a mark that came after the last `solve`, which `at` does not have yet.
    pub fn place(&self, mark: usize) -> Option<&Num> {
        self.at.get(mark)?.as_ref()
    }

    /// All marks that the steps join to this one.
    pub fn joined(&self, start: usize) -> BTreeSet<usize> {
        let mut all = BTreeSet::from([start]);
        loop {
            let before = all.len();
            for s in &self.steps {
                if all.contains(&s.from) || all.contains(&s.to) {
                    all.extend([s.from, s.to]);
                }
            }
            if all.len() == before {
                return all;
            }
        }
    }

    /// Places are counted from the lowest one of those that belong together: those with the lowest end of the part, which
    /// always needs a place, or else the most.
    pub fn solve(&mut self) -> Res<()> {
        self.at = vec![None; self.marks.len()];
        let heaps = (0..self.marks.len()).map(|i| self.joined(i));
        let ends = |heap: &BTreeSet<usize>| {
            heap.len() > 1 && heap.iter().any(|m| near(self.marks[*m], 0.0, 0.5))
        };
        let Some(mine) = heaps.max_by_key(|heap| (ends(heap), heap.len())) else {
            return Ok(());
        };
        let low = mine
            .into_iter()
            .min_by(|a, b| self.marks[*a].total_cmp(&self.marks[*b]));
        self.at[low.unwrap_or(0)] = Some(Num::zero());
        loop {
            let mut grown = false;
            for s in &self.steps {
                match (&self.at[s.from], &self.at[s.to]) {
                    (Some(a), None) => (self.at[s.to], grown) = (Some(a.add(&s.by)), true),
                    (None, Some(b)) => (self.at[s.from], grown) = (Some(b.sub(&s.by)), true),
                    (Some(a), Some(b)) => {
                        let off = a.add(&s.by).sub(b);
                        if off.value.abs() > AGREE {
                            return Err(apart(&off));
                        }
                    }
                    (None, None) => {}
                }
            }
            if !grown {
                return Ok(());
            }
        }
    }
}
