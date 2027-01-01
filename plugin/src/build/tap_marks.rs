//! Takes what is only of a thread out of the lines of a tapped hole (tap_lines.rs): its end and where it runs out. What is left is a
//! drilled hole (#371).
//! Provenance: original code; plane geometry. The rule is docs/decisions/62-tap-drill.md.

use super::page::{Group, Line, View, near};
use super::tap_lines::{APART, SAME, Shown, pitch};
use super::threads::Tap;

/// How many pitches a thread runs out at most. It is seldom more than two or three.
const RUN_OUT: f64 = 5.0;

/// The lines without what is only of the thread. The views lose the point of the drill too, and the outside of the thread. In the
/// groups both stay, so that the look at the built part compares them.
pub fn without_marks(
    views: &mut [View],
    groups: &mut [Group],
    holes: &[Shown],
    tap: &Tap,
    by: f64,
) {
    let longest = RUN_OUT * pitch(tap) / by;
    for one in holes {
        let is_mark = |l: &Line| one.is_across(l) || one.is_run_out(l, longest);
        let v = &mut views[one.view];
        let mut dashes = None;
        for g in groups.iter_mut().filter(|g| g.dash && !g.chain) {
            let inside = |l: &Line| v.holds(&l.0) && v.holds(&l.1);
            g.lines.retain(|l| !(inside(l) && is_mark(l)));
            let floor = shorter(&mut g.lines, one, |l| v.holds(&l.0) && v.holds(&l.1));
            let has_wall = g.lines.iter().any(|l| inside(l) && one.is_outside(l));
            if has_wall || floor {
                dashes = Some(&mut g.lines);
            }
        }
        // The part has an edge where the point begins, and some drawings leave it out.
        if one.tip.is_some()
            && let Some(lines) = dashes
            && !lines.iter().any(|l| is_floor(l, one, one.half[0]))
        {
            let mut ends = [[one.end; 2]; 2];
            ends[0][1 - one.along] = one.middle - one.half[0];
            ends[1][1 - one.along] = one.middle + one.half[0];
            lines.push((ends[0], ends[1]));
        }
        v.dashed
            .retain(|l| !is_mark(l) && !one.is_outside(l) && !one.is_point(l));
        shorter(&mut v.dashed, one, |_| true);
    }
}

/// The line across the end of the drill, so wide.
pub(super) fn is_floor((a, b): &Line, one: &Shown, half: f64) -> bool {
    let [p, q] = [one.from(*a), one.from(*b)];
    let level = [p, q].iter().all(|e| near(e[0], one.deep()[1], APART));
    level && near((p[1] - q[1]).abs(), 2.0 * half, SAME) && near(p[1] + q[1], 0.0, SAME)
}

/// Where thread and drill end together, one line can go across both: then the floor is as wide as the drill. Whether there was one.
fn shorter(lines: &mut [Line], one: &Shown, mine: impl Fn(&Line) -> bool) -> bool {
    let k = 1 - one.along;
    let mut found = false;
    let wide = |l: &Line| one.is_even() && is_floor(l, one, one.half[1]) && mine(l);
    for l in lines.iter_mut().filter(|l| wide(l)) {
        // One that is as wide as the drill already differs by less than what can be told apart.
        let sign = if l.0[k] < l.1[k] { 1.0 } else { -1.0 };
        l.0[k] = one.middle - sign * one.half[0];
        l.1[k] = one.middle + sign * one.half[0];
        found = true;
    }
    found
}
