//! The plan of a flat part (#31), by the same rules as every other one: what stands on the drawing is used, named or a
//! question (#78), and a word that the drawing contradicts is a question (#92). Such a file has the lines of its outline
//! and holes only, so there are no lines beside a view or beyond it to look at.
//! Provenance: original code.

use super::aside::{for_reference, said_of};
use super::flat::{Flat, flat};
use super::flat_holes::is_round;
use super::follows::MIDDLE;
use super::given::Sizes;
use super::look_hidden::{ASSUMED, bare};
use super::net::{Known, Net, ONE, Tie};
use super::page::P;
use super::places::AGREE;
use super::plan::Plan;
use super::unseen::no_word_against;
use super::unused::{Left, left_out};
use super::views::Chosen;
use super::{Given, Res, left_lines, stop};
use crate::file::File;

/// CENTERED beside a length has to be true in the part, as far as the rounding of the sizes lets anybody say: its two ends
/// lie evenly about the middle of the outline, or it goes from an edge to a hole, and that hole is in the middle. `truth`:
/// the corners and the holes, by the sizes.
pub fn in_the_middle(s: &Given, net: &Net, truth: &[P], (tie, known): &(Tie, Known)) -> Res<()> {
    let (Some(word), &Tie::Level(k, from, to)) = (&s.centered, tie) else {
        return Ok(());
    };
    let on = [from, to].map(|level| net.corner_on(k, level));
    let ends = on.map(|i| truth[i][k]);
    let along = || truth[..net.sides].iter().map(|p| p[k]);
    let whole = along().fold(f64::INFINITY, f64::min) + along().fold(f64::NEG_INFINITY, f64::max);
    let off = |a: f64, b: f64| (a + b - whole).abs() / 2.0;
    let length = off(ends[0], ends[1]);
    // From one hole to another, or where an edge and a hole lie at one end, nobody can say that the word is about the hole.
    let (corners, holes) = net.corners.split_at(net.sides);
    let lie_there = |i: usize| {
        let is = |p: &P| (p[k] - net.corners[i][k]).abs() < ONE;
        [corners.iter().any(is), holes.iter().any(is)]
    };
    let hole = match on.map(lie_there) {
        [[false, true], [true, false]] => Some(off(ends[0], ends[0])),
        [[true, false], [false, true]] => Some(off(ends[1], ends[1])),
        _ => None,
    };
    if hole.map_or(length, |h| h.min(length)) <= known.slack + net.slack(tie) + AGREE {
        return Ok(());
    }
    let mm = |off: f64| crate::measure::tidy(off, 3);
    let mut about = format!(
        "\"{word}\" beside {}, which is {} mm off the middle",
        s.name(),
        mm(length)
    );
    if let Some(hole) = hole {
        about += &format!(", and its hole {} mm", mm(hole));
    }
    Err(stop(MIDDLE, &about))
}

/// `per_mm`: points of the page for a mm, by the scale of the file. `strange`: no note names a thread whose turns were taken out.
pub fn flat_plan(
    file: &File,
    chosen: &Chosen,
    all: &Sizes,
    (per_mm, strange): (Option<f64>, bool),
) -> Res<Plan> {
    let Flat {
        draft,
        sheet,
        mut assumed,
        over,
    } = flat(file, &chosen.groups, all, per_mm)?;
    let bored = draft.taken();
    no_word_against(file, &chosen.skip, &bored, &draft.drilled)?;
    let used = draft.sizes_in_steps();
    let (taken, aside): (Vec<_>, Vec<_>) = all.aside.iter().partition(|s| used.contains(&s.0.size));
    let taken = taken.into_iter().map(|s| s.0.clone());
    let mut sizes: Vec<Given> = all.used.iter().cloned().chain(taken).collect();
    for s in &mut sizes {
        // The word is true, and no place goes by it: it is named. THRU at a round is what its hole goes by.
        s.other = s.other.take().or(s.centered.take());
        s.through = s.through && !is_round(s);
    }
    let aside: Vec<&Given> = aside.into_iter().map(|s| &s.0).collect();
    let mut said: Vec<String> = for_reference(&aside).into_iter().collect();
    said.extend(aside.iter().flat_map(|s| said_of(s, false)));
    let aside = (aside.as_slice(), said);
    let Left {
        rows: mut not,
        texts,
    } = left_out(file, chosen, &sizes, aside, &draft.steps, &bored);
    not.extend(draft.not);
    // A thread that is drawn on the outline: its turns are taken out before anything is built (drawn_turns.rs).
    let turned = left_lines::Left {
        turns: chosen.groups.iter().map(|g| g.turns).sum(),
        strange,
        ..Default::default()
    };
    not.extend(turned.told(chosen.page));
    assumed.extend(draft.assumed);
    if bare(&sheet) && file.plate.is_none() {
        assumed.push(ASSUMED.into());
    }
    Ok(Plan {
        stands: false,
        framed: false,
        not,
        texts,
        over,
        can_be_edge: strange,
        otherwise: Vec::new(),
        rounded: Vec::new(),
        even: Default::default(),
        levels: None,
        assumed,
        taps: Vec::new(),
        chamfers: Vec::new(),
        ends: Default::default(),
        sheet,
        kind: draft.kind.into(),
        will: draft.will,
        roles: draft.roles,
        tolerated: draft.tolerated,
        left_off: Vec::new(),
        steps: draft.steps,
        sizes: sizes.iter().map(|s| s.size).collect(),
    })
}
