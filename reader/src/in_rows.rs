//! The dashes of a middle line that nobody put together (#361): short whole lines in one row with gaps between them, also beside pieces
//! that are known as dashes. They are no edges for sure, and an old edge that broke can look the same, so they are in doubt.
//! Provenance: original code; plane geometry.

use crate::one_pen::{AT, Line, SAME_WAY, cross, dot, minus, way_of};
use crate::shapes::distance;
use crate::size_lines::{Is, Lines};

/// Points: a longer line is no dash.
const DASH: f64 = 24.0;
/// So many pieces make a row.
const ROW: usize = 3;
/// More short lines than this are letters or dust, and nobody looks through them.
const MOST: usize = 1000;

impl Lines {
    /// `dashed`: the lines that are known as dashed or as chains.
    pub fn in_rows(&mut self, dashed: &[Line]) {
        let is_short = |i: &usize| {
            let [a, b] = self.all[*i];
            let long = distance(a, b);
            self.is[*i] == Is::Edge
                && (AT..=DASH).contains(&long)
                && [a, b].iter().any(|end| self.is_loose(*i, *end))
        };
        let short: Vec<usize> = (0..self.all.len()).filter(is_short).collect();
        if short.len() > MOST || dashed.len() > MOST {
            return;
        }
        let mut found = vec![false; self.all.len()];
        for &i in &short {
            if found[i] {
                continue;
            }
            let (from, way) = (self.all[i][0], way_of(self.all[i]));
            let place = |line: Line| {
                let is_beside = |p| cross(minus(p, from), way).abs() > AT;
                if cross(way_of(line), way).abs() > SAME_WAY || line.into_iter().any(is_beside) {
                    return None;
                }
                let [s, t] = line.map(|p| dot(minus(p, from), way));
                Some((s.min(t), s.max(t)))
            };
            let own = short.iter().map(|j| (Some(*j), self.all[*j]));
            let all = own.chain(dashed.iter().map(|l| (None, *l)));
            let mut row: Vec<_> = all.filter_map(|(j, l)| Some((place(l)?, j))).collect();
            row.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
            // A gap is no longer than the longer one of the two pieces beside it.
            let goes_on = |a: &((f64, f64), Option<usize>), b: &((f64, f64), Option<usize>)| {
                let ((a0, a1), (b0, b1)) = (a.0, b.0);
                b0 - a1 > -AT && b0 - a1 <= (a1 - a0).max(b1 - b0)
            };
            for run in row.chunk_by(goes_on).filter(|run| run.len() >= ROW) {
                run.iter().filter_map(|r| r.1).for_each(|j| found[j] = true);
            }
        }
        for i in (0..found.len()).filter(|i| found[*i]) {
            self.take(i, Is::Doubtful);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doubtful(all: &[Line], dashed: &[Line]) -> Vec<usize> {
        let mut lines = Lines {
            all: all.to_vec(),
            is: vec![Is::Edge; all.len()],
            rounds: Vec::new(),
            round_is: Vec::new(),
        };
        lines.in_rows(dashed);
        let is = |i: &usize| lines.is[*i] == Is::Doubtful;
        (0..all.len()).filter(is).collect()
    }

    fn dash(from: f64, to: f64) -> Line {
        [[from, 50.0], [to, 50.0]]
    }

    #[test]
    fn short_lines_in_a_row_are_in_doubt() {
        let row = [dash(0.0, 9.0), dash(14.0, 23.0), dash(28.0, 37.0)];
        assert_eq!(doubtful(&row, &[]), [0, 1, 2]);
        assert!(doubtful(&row[..2], &[]).is_empty(), "two are no row");
        assert_eq!(doubtful(&row[..2], &row[2..]), [0, 1], "a known dash");
    }

    #[test]
    fn short_edges_that_are_far_apart_or_close_a_shape_stay() {
        let far = [dash(0.0, 9.0), dash(40.0, 49.0), dash(80.0, 89.0)];
        assert!(doubtful(&far, &[]).is_empty());
        // Three small teeth: each piece of the row ends at other lines.
        let up = |x: f64| [[x, 50.0], [x, 60.0]];
        let mut teeth = vec![dash(0.0, 9.0), dash(14.0, 23.0), dash(28.0, 37.0)];
        teeth.extend([0.0, 9.0, 14.0, 23.0, 28.0, 37.0].map(up));
        assert!(doubtful(&teeth, &[]).iter().all(|i| *i > 2));
    }
}
