//! The check: the part is drawn again in each view of the sheet and compared with its ink; the sizes are counted; each
//! number is held against its line. All that differs or could not be asked is a finding of the verdict. Nothing is repaired.
//! Provenance: original code. Decision: docs/decisions/319-check-slice.md.

use crate::compare::{Fine, Odd, Which, compare};
use crate::count::{Moved, count, moves};
use crate::dashes::put_together;
use crate::draw::{cut_open, draw};
use crate::exact::exact;
use crate::flat::Piece;
use crate::geo::P2;
use crate::given::{Cut, Given, Kind, Look, Place};
use crate::ink::{Ink, ink, one_pen, thick_width};
use crate::laid::{is_in_doubt, lay};
use crate::model::{Model, value};
use crate::ties::{Row, Tie, round_at, tie};
use crate::undecided::undecided;
use crate::verdict::{Finding, Verdict};

/// No more findings of one view are told: a part that fits nowhere would give one for each of its lines.
const MOST_LINES: usize = 6;

pub fn check(given: &Given, fine: &Fine) -> Verdict {
    let sizes = given.values();
    let solid = given.part.made(&sizes);
    let model = Model::of(&given.part, &sizes);
    let x = model.values(&sizes);
    let mut findings = Vec::new();
    let (thick, thinner) = thick_width(&given.strokes, &given.views);
    // Before anything is laid: a dash that is taken for an edge would move its view away from its place.
    let (strokes, gaps) = put_together(given.strokes.clone(), &given.views, thick, fine.near);
    let gap = |v: usize| {
        let both = [gaps.get(v), given.gaps.get(v)].into_iter().flatten();
        both.copied().fold(0.0, f64::max)
    };
    // Where the sizes have the pen of the edges, a line that the part lacks may be one of theirs: a mark, and no question.
    let one_pen = one_pen(&strokes, &given.sizes, thick, fine.near);
    let mut one_width = !thinner;
    // 1. Each view: drawn again, laid on its ink, compared.
    let mut cannot = false;
    let mut views: Vec<(Look, Option<P2>, Ink)> = Vec::new();
    let mut shown = vec![false; given.part.bodies.len()];
    let mut dark = vec![false; given.part.bodies.len()];
    for (v, look) in given.views.iter().enumerate() {
        let mut ink = ink(&strokes, &given.sizes, look, thick);
        ink.gap = ink.gap.max(gap(v));
        ink.set_aside(undecided(&strokes, look, thick, fine.meet));
        let open = ink.undecided.paths.len();
        if look.cut == Cut::Detail {
            // A detail shows a piece of another view again, larger. It is laid, so that its sizes find their places, and
            // not compared: its lines end where its circle does, and it adds no shape.
            let laid = lay(&draw(&solid, &look.frame).pieces, &ink, look, fine);
            views.push((*look, laid.map(|l| l.at), ink));
            continue;
        }
        let drawn = match look.cut {
            Cut::Section { at } => draw(&cut_open(&solid, &look.frame, at), &look.frame),
            _ => draw(&solid, &look.frame),
        };
        cannot |= drawn.cannot;
        let laid = lay(&drawn.pieces, &ink, look, fine);
        // Where too little is proven, nothing says where the view lies.
        let in_doubt = match &laid {
            Some(laid) => is_in_doubt(&drawn.pieces, &ink, look, fine, laid),
            None => ink.thick.is_empty() && open > 0,
        };
        let Some(laid) = laid.filter(|_| !in_doubt) else {
            findings.push(match in_doubt {
                true => Finding::Undecided {
                    view: v,
                    count: open,
                },
                false => Finding::Nowhere { view: v },
            });
            views.push((*look, None, ink));
            continue;
        };
        let (mut odd, unasked) = compare(
            &drawn.pieces,
            &drawn.slight,
            &ink,
            look,
            laid.at,
            fine,
            !thinner,
        );
        let dashes = odd.split_off(odd.len() - unasked.dashes);
        findings.extend(dashes.iter().take(MOST_LINES).map(|o| Finding::Dashes {
            view: v,
            round: o.round,
        }));
        if one_pen && odd.iter().any(|o| o.which == Which::SheetSeen) {
            odd.retain(|o| o.which != Which::SheetSeen);
            one_width = true;
        }
        odd.sort_by(|a, b| b.long.total_cmp(&a.long));
        let hidden = |o: &Odd| matches!(o.which, Which::SheetHidden | Which::PartHidden);
        let line = |odd: Odd| match gap(v) > 0.0 && hidden(&odd) {
            true => Finding::Unsure { view: v, odd },
            false => Finding::Line { view: v, odd },
        };
        // The words for such rows name no place, so one of them says it for the view.
        let mut told = false;
        odd.retain(|o| {
            let again = gap(v) > 0.0 && o.which == Which::SheetHidden;
            !(again && std::mem::replace(&mut told, true))
        });
        findings.extend(odd.into_iter().take(MOST_LINES).map(line));
        if unasked.hidden {
            findings.push(Finding::HiddenNotCompared { view: v });
        }
        if unasked.in_doubt {
            findings.push(Finding::InDoubt { view: v });
        }
        if unasked.undecided > 0 {
            let count = unasked.undecided;
            findings.push(Finding::Undecided { view: v, count });
        }
        let mark = |some: &mut Vec<bool>, seen: bool| {
            drawn
                .pieces
                .iter()
                .filter(|p: &&Piece| p.seen == seen)
                .for_each(|p| some.iter_mut().skip(p.of).take(1).for_each(|s| *s = true))
        };
        mark(&mut shown, true);
        if unasked.hidden {
            mark(&mut dark, false);
        } else {
            mark(&mut shown, false);
        }
        views.push((*look, Some(laid.at), ink));
    }
    if one_width {
        findings.push(Finding::OneWidth);
    }
    if cannot {
        findings.push(Finding::CannotDraw);
    }
    findings.extend(
        (0..shown.len())
            .filter(|&b| dark[b] && !shown[b])
            .map(|body| Finding::Unseen { body }),
    );
    // 2. What the sizes fix.
    let mut rows: Vec<Row> = Vec::new();
    let mut circles = vec![None; given.sizes.len()];
    for (n, size) in given.sizes.iter().enumerate() {
        if size.place == Place::NoWord {
            findings.push(Finding::NoWord { size: n });
            continue;
        }
        let Some((look, at, _)) = views.get(size.view) else {
            findings.push(Finding::NoPlace { size: n });
            continue;
        };
        if let (Kind::Depth, Place::Round { middle, radius }, Some(at)) =
            (size.kind, size.place, at)
        {
            circles[n] = round_at(&model, &x, look, *at, middle, radius, fine.near);
        }
        match tie(size, n, &model, &x, look, *at, fine.near) {
            Tie::Rows(found) => {
                rows.extend(found);
            }
            Tie::NoPlace if size.from_nothing => findings.push(Finding::NoWord { size: n }),
            Tie::NoPlace => findings.push(Finding::NoPlace { size: n }),
            Tie::NoNumber => findings.push(Finding::NoNumber { size: n }),
            Tie::Aslant => findings.push(Finding::Aslant { size: n }),
            Tie::NoView => findings.push(Finding::NotLaid { size: n }),
            Tie::NoWord => {}
        }
    }
    let steps: Vec<f64> = given.sizes.iter().map(|s| s.step).collect();
    let counted = count(&model, &x, &rows, &steps, solid.span());
    // The part goes by each size, to the last digit of all sizes that say the same thing in another way: one of them
    // may be rounded. A size that stands alone is met exactly.
    for row in &rows {
        let has = value(&row.form, &x);
        let ring = counted
            .rings
            .iter()
            .filter(|r| r.contains(&row.size))
            .flatten();
        let rounded: f64 = ring.map(|&s| steps[s] / 2.0).sum();
        if (has - row.rhs).abs() > row.per * rounded + 1e-7 * solid.span() {
            findings.push(Finding::NotBy {
                size: row.size,
                has: has / row.per,
            });
        }
    }
    findings.extend(
        counted
            .contradict
            .iter()
            .map(|(sizes, by)| Finding::Contradict {
                sizes: sizes.clone(),
                by: *by,
            }),
    );
    findings.extend(
        counted
            .twice
            .iter()
            .map(|(size, with, same)| Finding::Twice {
                size: *size,
                with: with.clone(),
                same: *same,
            }),
    );
    findings.extend(
        counted
            .loose
            .iter()
            .filter(|&&unknown| !by_no_word(given, &model, unknown))
            .map(|&unknown| Finding::Loose { unknown }),
    );
    findings.extend(
        moves(&model, &sizes, &rows, &counted)
            .into_iter()
            .map(|m| match m {
                Moved::Nothing { size } => Finding::Nothing { size },
                Moved::NotItsOwn { size } => Finding::NotItsOwn { size },
                Moved::Another { size, other } => Finding::Another { size, other },
            }),
    );
    // 3. Each number against its line.
    let mut witnessed = vec![false; given.sizes.len()];
    for (size, ..) in &counted.twice {
        witnessed[*size] = true;
    }
    let (more, exact) = exact(given, &model, &x, &views, &circles, &witnessed, fine);
    findings.extend(more);
    Verdict { findings, exact }
}

/// Whether a size that the check has no word for, or that begins where the part has nothing, goes into this number: then a size says it, and only the check cannot ask it.
fn by_no_word(given: &Given, model: &Model, unknown: usize) -> bool {
    let is = |size: &usize| {
        let its = given.sizes.get(*size);
        its.is_some_and(|s| s.place == Place::NoWord || s.from_nothing)
    };
    model.unknowns[unknown]
        .num
        .by
        .iter()
        .any(|(size, _)| is(size))
}

/// The sentences of a verdict, the questions first.
pub fn words(given: &Given, verdict: &Verdict) -> Vec<String> {
    let sizes = given.values();
    let model = Model::of(&given.part, &sizes);
    let mut all: Vec<&Finding> = verdict.findings.iter().collect();
    all.sort_by_key(|f| std::cmp::Reverse(f.weight()));
    all.into_iter().map(|f| f.words(given, &model)).collect()
}
