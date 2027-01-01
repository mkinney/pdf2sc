//! A round hole through a part with places of different height that has more than one wall there (#378): the boxes right beside the hole
//! are full, empty and full again. Then far_wall.rs says whether a view shows the hole in the far wall too.
//! Provenance: original code. The rule is docs/decisions/378-cross-holes.md.

use super::super::Draft;
use super::super::hollows::Bored;
use super::super::places::Round;
use super::super::steps::Cut;
use super::body::Body;
use super::shape::{Act, Cells};

impl Body<'_> {
    /// From where to where along the hole there is material beside it, from the lowest piece to the highest.
    fn pieces(&self, view: usize, cell: [usize; 2]) -> Vec<[f64; 2]> {
        let look = &self.net.looks[view];
        let places = &self.net.places[look.deep];
        let mut row = self.net.row(view, cell);
        if look.sign > 0.0 {
            row.reverse();
        }
        let mut out: Vec<[f64; 2]> = Vec::new();
        for (n, _) in row.iter().enumerate().filter(|(_, b)| self.full[**b]) {
            let (from, to) = (places[n], places[n + 1]);
            match out.last_mut().filter(|last| last[1] == from) {
                Some(last) => last[1] = to,
                None => out.push([from, to]),
            }
        }
        out
    }

    /// The walls that the hole goes through, when the part is hollow along one whole side of it. What is hollow there only for a piece
    /// is narrower than the hole.
    fn walls(&self, act: &Act) -> Option<Vec<[f64; 2]>> {
        let cells = Cells(self.net.cells(act.view));
        let own: Vec<[usize; 2]> = cells.all().filter(|c| act.cells[cells.at(*c)]).collect();
        let mut sides: [Vec<[usize; 2]>; 4] = Default::default();
        for cell in own {
            for (side, next) in sides.iter_mut().zip(cells.beside(cells.at(cell))) {
                let next = next.filter(|n| !act.cells[*n]);
                side.extend(next.map(|n| [n % cells.0[0], n / cells.0[0]]));
            }
        }
        sides.iter().find_map(|side| {
            let all: Vec<_> = side.iter().map(|c| self.pieces(act.view, *c)).collect();
            let hollow = !all.is_empty() && all.iter().all(|p| p.len() > 1);
            hollow.then(|| all.into_iter().next()).flatten()
        })
    }

    /// Says at a hole that goes through more than one wall when no view shows it in the far one.
    pub fn says_walls(&self, act: &Act, round: &Round, cut: &Cut, draft: &mut Draft) {
        let Some(walls) = self.walls(act) else {
            return;
        };
        let hole = Bored {
            view: act.view,
            round: round.clone(),
            cut: cut.clone(),
        };
        let pieces = |_: usize, _: f64| walls.clone();
        self.part.says(&hole, (&pieces, &|_, _| Vec::new()), draft);
    }
}
