//! What the colors of the lines say about the sizes and the edges (#361), once the form has said which lines are sure to belong to
//! a size. They are heard only when they are plain: nearly all of those lines have one color, and nearly all edges have another.
//! Provenance: original code.

use crate::pen::Color;
use std::collections::BTreeMap;

/// So many lines have to say it, and at most a quarter as many another color.
const ENOUGH: f64 = 3.0;
const OTHERS: f64 = 4.0;

/// The colors of the lines and arcs of one pen, in their order.
pub(crate) struct Told {
    lines: Vec<Option<Color>>,
    rounds: Vec<Option<Color>>,
    sizes: Color,
    edges: Color,
    /// Also a third color is no edge: on a picture a stamp can lie over a view.
    is_picture: bool,
}

/// The color that nearly all of these have. Each counts as much as the number beside it.
fn plain(all: impl Iterator<Item = (Option<Color>, f64)>) -> Option<Color> {
    let mut votes: BTreeMap<Color, f64> = BTreeMap::new();
    for (color, much) in all {
        *votes.entry(color?).or_default() += much;
    }
    let (color, most) = votes.iter().max_by(|a, b| a.1.total_cmp(b.1))?;
    let others = votes.values().sum::<f64>() - most;
    (*most >= ENOUGH && others * OTHERS <= *most).then_some(*color)
}

impl Told {
    /// `lines`, `rounds`: the color of each, None when nobody can say it. `of_sizes`: is it sure to belong to a size by its form?
    /// `closed`: does it meet others at both ends, as an edge does?
    pub fn new(
        (lines, rounds): (Vec<Option<Color>>, Vec<Option<Color>>),
        of_sizes: &[bool],
        closed: &[bool],
        is_picture: bool,
    ) -> Option<Self> {
        let known = |which: &[bool]| {
            let all = lines
                .iter()
                .zip(which)
                .filter(|(c, is)| c.is_some() && **is);
            plain(all.map(|(c, _)| (*c, 1.0)).collect::<Vec<_>>().into_iter())
        };
        let (sizes, edges) = (known(of_sizes)?, known(closed)?);
        (sizes != edges).then_some(Self {
            lines,
            rounds,
            sizes,
            edges,
            is_picture,
        })
    }

    fn is_third(&self, color: Option<Color>) -> bool {
        self.is_picture && color.is_some_and(|c| c != self.sizes && c != self.edges)
    }

    pub fn is_of_a_size(&self, line: usize) -> bool {
        self.lines[line] == Some(self.sizes)
    }

    pub fn is_edge(&self, line: usize) -> bool {
        self.lines[line] == Some(self.edges)
    }

    pub fn is_foreign(&self, line: usize) -> bool {
        self.is_third(self.lines[line])
    }

    pub fn is_round_of_a_size(&self, round: usize) -> bool {
        self.rounds[round] == Some(self.sizes)
    }

    pub fn is_round_foreign(&self, round: usize) -> bool {
        self.is_third(self.rounds[round])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Option<Color> = Some([0, 0, 0]);
    const GREEN: Option<Color> = Some([0, 170, 0]);
    const RED: Option<Color> = Some([200, 0, 0]);

    fn told(sizes: [Option<Color>; 4], edges: [Option<Color>; 4], picture: bool) -> Option<Told> {
        let lines = [&sizes[..], &edges[..]].concat();
        let of_sizes: Vec<bool> = (0..8).map(|i| i < 4).collect();
        let closed: Vec<bool> = of_sizes.iter().map(|is| !is).collect();
        Told::new((lines, vec![RED]), &of_sizes, &closed, picture)
    }

    #[test]
    fn two_plain_colors_are_heard_and_a_line_without_one_says_nothing() {
        let t = told([GREEN; 4], [BLACK, BLACK, BLACK, None], true).expect("plain");
        assert!(t.is_of_a_size(0) && t.is_edge(4));
        assert!(!t.is_edge(7) && !t.is_foreign(7) && !t.is_of_a_size(7));
        assert!(t.is_round_foreign(0), "a third color on a picture");
        let t = told([GREEN; 4], [BLACK; 4], false).expect("plain");
        assert!(!t.is_round_foreign(0), "a PDF has layers of all colors");
    }

    #[test]
    fn colors_that_are_not_plain_are_not_heard() {
        assert!(told([BLACK; 4], [BLACK; 4], true).is_none(), "one color");
        assert!(told([GREEN, GREEN, BLACK, BLACK], [BLACK; 4], true).is_none());
        assert!(told([GREEN, GREEN, None, None], [BLACK; 4], true).is_none());
    }
}
