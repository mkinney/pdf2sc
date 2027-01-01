//! What stands beside the views and is known for something else than a view or an edge (#358): the signs of the sheet and of its texts,
//! which the reader has found, and the lines that begin at an arrow. It is taken away only after each closed shape was compared with
//! the views, and what is not known stays a question.
//! Provenance: original code; plane geometry.

use super::Given;
use super::frame::from_line;
use super::given::Turn;
use super::left_lines::Left;
use super::page::{Bounds, Line, P, TOUCH, View, bounds, dist, near};
use crate::file::File;

/// Points: so far beyond its sign a line may end.
const SLIP: f64 = 0.6;
/// Points: a stroke of the head of an arrow is not longer.
const HEAD: f64 = 12.0;
/// A stroke of a head goes so far aside at most, as a share of how far it goes back.
const ASIDE: f64 = 0.7;
/// Points: how far from its tip the line of an arrow can begin, since the head is a shape of its own.
const BACK: f64 = 10.0;
/// Points: two places that are one, in the lines of an arrow.
const AT: f64 = 1.0;
/// How many lines a leader has: the one at its arrow, and what goes on from there to the text.
const PIECES: usize = 3;
/// So many steps are made to follow the leaders, and with more of them no line is known.
const MOST: usize = 2_000_000;

/// Whether a closed shape stands where the frame does, or a line around it: it goes around every view and every mark of a size, along all four edges
/// of the page. Or it is a title block, which stands in a corner of the frame: a view that hangs on the frame touches one side of it.
pub fn is_of_frame(b: &[f64; 4], frame: &[f64; 4], views: &[View]) -> bool {
    let around = |v: &View| b[0] < v.x0 && b[1] < v.y0 && v.x1 < b[2] && v.y1 < b[3];
    let touches = |k: &usize| near(b[*k], frame[*k], TOUCH);
    let beyond = |k: usize| b[k] < frame[k] + TOUCH && frame[k + 2] - TOUCH < b[k + 2];
    if views.iter().all(around) {
        return (0..2).all(beyond);
    }
    // The strip between the frame and the edge of the page, along a whole side.
    let strip = |k: usize| {
        let along = near(b[1 - k], frame[1 - k], TOUCH) && near(b[3 - k], frame[3 - k], TOUCH);
        along && (near(b[k], frame[k + 2], TOUCH) || near(b[k + 2], frame[k], TOUCH))
    };
    if (0..2).any(strip) {
        return true;
    }
    !views.iter().any(around) && [0, 2].iter().any(touches) && [1, 3].iter().any(touches)
}

/// Whether a place is inside of this sign or at its edge.
fn holds(sign: &[P; 4], p: P) -> bool {
    let sides = || (0..4).map(|i| (sign[i], sign[(i + 1) % 4]));
    let turn = |(a, b): Line| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let long = |(a, b): &Line| dist(*a, *b) > SLIP;
    let turns: Vec<f64> = sides().filter(long).map(turn).collect();
    // A sign that is only a line has two sides, one on the other.
    let inside =
        turns.len() > 2 && (turns.iter().all(|t| *t > 0.0) || turns.iter().all(|t| *t < 0.0));
    inside || sides().any(|l| from_line(p, l) < SLIP)
}

/// Whether a closed shape is this sign or lies in it.
fn is_shape_of(sign: &[P; 4], b: &Bounds) -> bool {
    let whole = bounds(sign);
    let same = (0..4).all(|k| near(whole[k], b[k], 1.0));
    let corners = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]];
    same || corners.iter().all(|p| holds(sign, *p))
}

/// Whether this line is one of the two strokes of the head of an open arrow. `before`: a place out of the arrow.
fn is_stroke([tip, before]: &[P; 2], (a, b): Line) -> bool {
    let way = [before[0] - tip[0], before[1] - tip[1]];
    let end = if dist(a, *tip) < dist(b, *tip) { b } else { a };
    let [x, y] = [end[0] - tip[0], end[1] - tip[1]];
    let back = -(x * way[0] + y * way[1]);
    let aside = (x * way[1] - y * way[0]).abs();
    dist(a, *tip).min(dist(b, *tip)) < 1.0
        && dist(a, b) < HEAD
        && back > 1.0
        && aside < ASIDE * back
}

/// The end of a line that is not this one.
fn other_end((a, b): Line, end: P) -> P {
    if dist(a, end) < dist(b, end) { b } else { a }
}

/// Whether this line runs into the back of an arrow, or through it to its tip. One that begins at the tip and goes on before it is
/// an edge to which the arrow points.
fn runs_into([tip, before]: [P; 2], (a, b): Line) -> bool {
    let way = [before[0] - tip[0], before[1] - tip[1]];
    let place = |p: P| {
        let [x, y] = [p[0] - tip[0], p[1] - tip[1]];
        (x * way[0] + y * way[1], (x * way[1] - y * way[0]).abs())
    };
    let [(s, off), (t, away)] = [place(a), place(b)];
    let first = s.max(t);
    // The head itself is known for about its length only: a long line may turn away from it a little.
    let long = dist(a, b).max(1.0);
    (-BACK..AT).contains(&first) && s.min(t) < first - AT && off.max(away) < AT + 0.03 * long
}

/// The lines from the arrows to their texts. None when it takes too many steps.
pub(super) fn leaders(arrows: &[[P; 2]], lines: &[Line]) -> Option<Vec<Line>> {
    let mut all = Vec::new();
    // How often all lines can be gone through. Each line that is found costs one time at least, so the list stays short too.
    let mut left = (MOST / lines.len().max(1)).checked_sub(arrows.len())?;
    for arrow in arrows {
        let runs = |l: &&Line| runs_into(*arrow, **l);
        for first in lines.iter().filter(runs) {
            let (mut line, mut end) = (*first, other_end(*first, arrow[0]));
            all.push(line);
            for _ in 1..PIECES {
                left = left.checked_sub(1)?;
                let on = |l: &&Line| **l != line && dist(l.0, end).min(dist(l.1, end)) < TOUCH;
                let mut next = lines.iter().filter(on);
                // Where several lines meet, nothing says which one is its own.
                let (Some(one), None) = (next.next(), next.next()) else {
                    break;
                };
                (line, end) = (*one, other_end(*one, end));
                all.push(line);
            }
        }
    }
    Some(all)
}

impl Left {
    /// Takes away what is known, and counts the signs. A sheet that is looked at larger has its lines measured as they are on the paper.
    /// `sizes`: those that the builder goes by, and the others.
    pub fn without_known(
        &mut self,
        file: &File,
        turn: &Turn,
        (views, sizes): (&[View], [&[Given]; 2]),
    ) {
        // Without the sheet nobody knows what is a title block, and the person is told that it was taken for one (`with_frame`).
        let words = file.in_cells.as_ref();
        let words = words.map(|all| all.iter().map(|p| turn.at(*p)).collect::<Vec<P>>());
        for block in std::mem::take(&mut self.blocks) {
            if words
                .as_ref()
                .is_none_or(|w| block.is_sure(w, views, sizes))
            {
                self.has_frame |= !block.counted;
            } else {
                self.shapes.push(block.shape);
            }
        }
        let by = file.drawing.larger.unwrap_or(1.0);
        let at = |p: P| turn.at(p).map(|n| n / by);
        let paper = |(a, b): &Line| (a.map(|n| n / by), b.map(|n| n / by));
        let signs: Vec<[P; 4]> = file.signs.iter().map(|s| s.map(at)).collect();
        let many = |left: &Left| left.shapes.len() + left.loose.lines.len() + left.loose.arcs.len();
        let before = many(self);
        self.shapes.retain(|s| {
            let bounds = s.bounds.map(|n| n / by);
            !signs.iter().any(|sign| is_shape_of(sign, &bounds))
        });
        self.loose.lines.retain(|l| {
            let (a, b) = paper(l);
            !(signs.iter()).any(|sign| holds(sign, a) && holds(sign, b))
        });
        self.loose.arcs.retain(|c| {
            let ends = c.extremes();
            let on = |sign: &[P; 4]| ends.iter().all(|p| holds(sign, p.map(|n| n / by)));
            !signs.iter().any(on)
        });
        self.signs += before - many(self);
        // The second place of an arrow is one point away on each sheet (small_sides.rs).
        let arrow = |[tip, before]: &[P; 2]| {
            let [tip, before] = [turn.at(*tip), turn.at(*before)];
            let on = tip.map(|n| n / by);
            [on, [0, 1].map(|k| on[k] + before[k] - tip[k])]
        };
        let arrows: Vec<[P; 2]> = file.arrows.iter().map(arrow).collect();
        let lines: Vec<Line> = self.loose.lines.iter().map(paper).collect();
        // With too many lines each of them stays a question.
        let Some(led) = leaders(&arrows, &lines) else {
            return;
        };
        self.loose.lines.retain(|l| {
            let l = paper(l);
            !led.contains(&l) && !arrows.iter().any(|a| is_stroke(a, l))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: [P; 4] = [[10.0, 0.0], [20.0, 10.0], [10.0, 20.0], [0.0, 10.0]];

    #[test]
    fn a_turned_sign_holds_what_is_in_it_and_not_what_is_in_its_corner() {
        assert!(holds(&BOX, [10.0, 10.0]) && holds(&BOX, [15.0, 5.0]));
        assert!(!holds(&BOX, [2.0, 2.0]), "beside it, in its bounds");
        assert!(is_shape_of(&BOX, &[0.0, 0.0, 20.0, 20.0]));
        assert!(is_shape_of(&BOX, &[8.0, 8.0, 12.0, 12.0]));
        assert!(!is_shape_of(&BOX, &[1.0, 1.0, 4.0, 4.0]));
        assert!(!is_shape_of(&BOX, &[0.0, 0.0, 20.0, 26.0]), "larger");
    }

    #[test]
    fn a_sign_that_is_a_line_holds_only_that_line() {
        let line = [[0.0, 0.0], [10.0, 0.0], [10.0, 0.0], [0.0, 0.0]];
        assert!(holds(&line, [5.0, 0.2]));
        assert!(!holds(&line, [5.0, 3.0]) && !holds(&line, [14.0, 0.0]));
    }

    #[test]
    fn the_strokes_of_an_open_arrow_go_back_from_its_tip() {
        let arrow = [[0.0, 0.0], [0.0, 1.0]];
        assert!(is_stroke(&arrow, ([1.5, -8.0], [0.0, 0.0])));
        assert!(!is_stroke(&arrow, ([1.5, 8.0], [0.0, 0.0])), "before it");
        assert!(!is_stroke(&arrow, ([8.0, 0.0], [0.0, 0.0])), "an edge");
        assert!(!is_stroke(&arrow, ([2.0, -30.0], [0.0, 0.0])), "longer");
    }

    #[test]
    fn a_view_that_hangs_on_one_side_of_the_frame_is_no_title_block() {
        let frame = [20.0, 20.0, 780.0, 520.0];
        let view = View::new(vec![([100.0, 100.0], [300.0, 200.0])], &[]);
        let is = |b: [f64; 4]| is_of_frame(&b, &frame, std::slice::from_ref(&view));
        assert!(
            is(frame) && is([15.0, 15.0, 785.0, 580.0]),
            "the frame, and one around it"
        );
        assert!(is([500.0, 400.0, 780.0, 520.0]), "in its corner");
        assert!(is([20.0, 520.0, 780.0, 580.0]), "the strip below it");
        assert!(!is([500.0, 300.0, 780.0, 400.0]), "at one side");
        assert!(!is([500.0, 300.0, 700.0, 400.0]), "free");
        assert!(!is([90.0, 90.0, 310.0, 210.0]), "close around the view");
        assert!(!is([300.0, 520.0, 500.0, 580.0]), "below it, not as long");
    }
}
