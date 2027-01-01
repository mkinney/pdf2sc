//! The strokes of the page as the check takes them (slices/11-check): each by its pen, and those that the builder takes for edges.
//! Provenance: original code.

use pdf2sc_check::dashes::{CHAIN, DASHES, put_together};
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Look, Stroke};
use pdf2sc_plugin::build::by_kind::groups;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::{Group, MARK_OFF, View, near};
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::build::sheet::{Sheet, Shown};
use pdf2sc_plugin::file::{Dash, File};

/// A line narrower than this share of the edges is none for the check (ink.rs there).
const THIN: f64 = 0.8;

/// The lines of the views as the builder has sorted them, for a part that it reads on a page turned by a quarter: the file has the
/// page as it is.
fn sorted(sheet: &Sheet) -> Vec<Stroke> {
    let mut out = Vec::new();
    for view in &sheet.views {
        let kinds = [
            (&view.seen, 1.0, &[][..]),
            (&view.hidden, 0.5, &DASHES),
            (&view.middles, 0.5, &CHAIN),
        ];
        for (all, width, dash) in kinds {
            let lines = all.lines.iter().map(|&(a, b)| Path::Line { a, b });
            let arcs = all.arcs.iter().map(|c| Path::Arc {
                c: c.centre,
                r: c.radius,
                from: c.from,
                sweep: c.sweep,
            });
            out.extend(lines.chain(arcs).map(|path| Stroke {
                path,
                width,
                dash: dash.to_vec(),
            }));
        }
    }
    out
}

/// Where the note of a hole names a thread, the dashed lines in the views are those that the look of the builder compares: without the end
/// of the thread and where it runs out, and drawn through where the words say so (tap_marks.rs, tap_words.rs), which has its own row.
/// `full`: the pens that draw full lines. Another one draws each dash as a line of its own (dashes.rs). Where a pen draws dashes and other
/// lines, the builder has no hidden line in the view, and it is one without them here too.
/// `edges`: how wide the edges are.
fn as_drilled(strokes: &mut Vec<Stroke>, sheet: &Sheet, full: &[f64], edges: f64) {
    let bare = |s: &Shown| s.hidden.lines.is_empty() && s.hidden.arcs.is_empty();
    let views: Vec<(View, bool)> = sheet.views.iter().map(|v| (v.view(), bare(v))).collect();
    let is_full = |s: &Stroke| full.iter().any(|w| near(*w, s.width, 1e-6));
    let gone = |s: &Stroke| {
        let solid = s.dash.is_empty();
        let hidden = s.dash == DASHES || solid && !is_full(s);
        views.iter().any(|(v, bare)| match s.path {
            Path::Line { a, b } => {
                let thin = solid && s.width < THIN * edges;
                (hidden || *bare && thin) && v.holds(&a) && v.holds(&b)
            }
            Path::Arc { c, .. } => hidden && v.holds(&c),
        })
    };
    strokes.retain(|s| !gone(s));
    strokes.extend(sorted(sheet).into_iter().filter(|s| s.dash == DASHES));
}

/// The strokes of the page by their pen, and for each view the longest gap between dashes that are strokes as wide as the edges
/// (`put_together` of the check). What the builder has read on a turned page is taken as it has sorted it. `near`: how far from its
/// place a line may lie.
pub fn strokes(file: &File, plan: &Plan, looks: &[Look], near: f64) -> (Vec<Stroke>, Vec<f64>) {
    let sheet = &plan.sheet;
    if plan.stands {
        return (sorted(sheet), Vec::new());
    }
    let mut out = Vec::new();
    for kind in file.drawing.lines.as_deref().unwrap_or_default() {
        let dash = match kind.dash {
            Dash::None => &[][..],
            Dash::Dash => &DASHES,
            Dash::Chain => &CHAIN,
        };
        let lines = kind.lines.iter().map(|&[x, y, u, v]| Path::Line {
            a: [x, y],
            b: [u, v],
        });
        let arcs = kind.arcs.iter().map(|&[x, y, r, from, sweep]| Path::Arc {
            c: [x, y],
            r,
            from,
            sweep,
        });
        out.extend(lines.chain(arcs).map(|path| Stroke {
            path,
            width: kind.width,
            dash: dash.to_vec(),
        }));
    }
    let turn = Turn::new(file.drawing.turn).ok();
    let kinds = turn.map(|turn| (groups(&file.drawing, &turn), turn));
    let full = kinds.as_ref().map(|(all, _)| {
        let full = all.iter().filter(|g| !g.dash);
        full.map(|g| g.width).collect::<Vec<f64>>()
    });
    let passed_over = kinds.map_or(Vec::new(), |(all, turn)| turns(&out, &all, &turn));
    let edges = as_wide_as_edges(&mut out, sheet);
    for i in passed_over {
        out[i].width = out[i].width.min(0.5 * edges);
    }
    if let Some(full) = &full {
        as_thin(&mut out, full, edges);
    }
    // Before anything asks what is hidden: a dash as wide as an edge is a piece of a hidden line too.
    let (mut out, gaps) = put_together(out, looks, edges, near);
    if let (false, Some(full)) = (plan.taps.is_empty(), full) {
        as_drilled(&mut out, sheet, &full, edges);
    }
    (out, gaps)
}

/// The strokes that the builder takes for the turns of a thread that are drawn one by one (drawn_turns.rs), by their number. They are no
/// edges for it, and the report says how many they are, so they are none here. What lies on a line that it has kept is not among them.
fn turns(strokes: &[Stroke], kinds: &[Group], turn: &Turn) -> Vec<usize> {
    let mut out = Vec::new();
    for kind in kinds.iter().filter(|g| g.turns > 0) {
        let lines = kind.lines.iter().map(|&(a, b)| Path::Line { a, b });
        let arcs = kind.arcs.iter().map(|c| Path::Arc {
            c: c.centre,
            r: c.radius,
            from: c.from,
            sweep: c.sweep,
        });
        let kept: Vec<Path> = lines.chain(arcs).collect();
        let gone = |s: &Stroke| {
            let at = [0.0, 0.5, 1.0].map(|t| turn.at(s.path.at(t)));
            let on = |e: &Path| at.iter().all(|p| e.off(*p) < MARK_OFF);
            s.dash.is_empty() && near(s.width, kind.width, 1e-6) && !kept.iter().any(on)
        };
        out.extend((0..strokes.len()).filter(|i| gone(&strokes[*i])));
    }
    out
}

/// A pen that draws nothing but dashes, each as a line of its own, is that of the hidden lines for the builder (dashes.rs), however wide
/// it is. The check goes by the pen, and has it as a thin one. `full`: the pens that draw full lines.
fn as_thin(strokes: &mut [Stroke], full: &[f64], edges: f64) {
    let is_full = |s: &Stroke| full.iter().any(|w| near(*w, s.width, 1e-6));
    let own = |s: &&mut Stroke| s.dash.is_empty() && s.width < edges && !is_full(s);
    let its = strokes.iter_mut().filter(own);
    its.for_each(|s| s.width = s.width.min(0.5 * edges));
}

/// Some sheets draw their holes thinner than the outline. What the builder takes for an edge is one here too, as wide as the widest;
/// what it does not take stays as it is drawn, so that it is still missed when it is an edge. Says how wide that is.
fn as_wide_as_edges(strokes: &mut [Stroke], sheet: &Sheet) -> f64 {
    let edges = sorted(sheet).into_iter().filter(|s| s.dash.is_empty());
    let edges: Vec<Path> = edges.map(|s| s.path).collect();
    let on = |s: &Stroke| {
        let lies = |e: &Path| {
            let all = [0.0, 0.5, 1.0].iter();
            e.is_round() == s.path.is_round() && { all }.all(|t| e.off(s.path.at(*t)) < MARK_OFF)
        };
        s.dash.is_empty() && edges.iter().any(lies)
    };
    let its: Vec<usize> = (0..strokes.len()).filter(|i| on(&strokes[*i])).collect();
    let widest = its.iter().map(|i| strokes[*i].width).fold(0.0, f64::max);
    for i in its {
        strokes[i].width = widest;
    }
    widest
}
