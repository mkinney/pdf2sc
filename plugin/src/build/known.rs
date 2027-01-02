//! What was found on a sheet stays known as long as the sheet is open (#288): each way to a part, and each try on it, asks for the lines
//! by their kind again, and mostly for the same plan too. What is known goes by all that it was made from, never by a name or a time,
//! so it cannot be stale.
//! Provenance: original code.

use super::Res;
use super::page::Group;
use super::plan::{Plan, Which};
use crate::fields::nothing;
use crate::file::{Drawing, File, LineKind};
use std::cell::RefCell;

/// So many sets of lines at once: those of the sheet, and those where one line was put in line with the others (in_line.rs).
const SETS: usize = 4;
/// So many sizes in the files of all plans together. With more, the plans that come later are made each time.
const SIZES: usize = 20_000;

struct Lines {
    number: usize,
    of: Vec<LineKind>,
    /// Quarter turns: cosine and sine; and how many times as large as the sheet the page is.
    turn: [f64; 3],
    groups: Vec<Group>,
}

struct Planned {
    lines: usize,
    which: Which,
    /// All but its lines.
    file: File,
    plan: Res<Plan>,
}

#[derive(Default)]
struct Known {
    lines: Vec<Lines>,
    /// How many sets of lines there were.
    sets: usize,
    plans: Vec<Planned>,
    sizes: usize,
}

thread_local! {
    static KNOWN: RefCell<Option<Known>> = const { RefCell::new(None) };
}

/// As long as it lives, what was found stays known. Without one nothing is kept.
pub struct Open {
    before: Option<Known>,
}

impl Open {
    pub fn new() -> Self {
        Open {
            before: KNOWN.replace(Some(Known::default())),
        }
    }
}

impl Default for Open {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        KNOWN.replace(self.before.take());
    }
}

/// The lines by their kind (by_kind.rs), made by `make` only when these were not asked for before.
pub fn groups(of: &[LineKind], turn: [f64; 3], make: impl FnOnce() -> Vec<Group>) -> Vec<Group> {
    let known = KNOWN.with_borrow(|known| {
        let mut all = known.as_ref()?.lines.iter();
        let its = all.find(|k| k.turn == turn && k.of == of)?;
        Some(its.groups.clone())
    });
    known.unwrap_or_else(|| {
        let groups = make();
        KNOWN.with_borrow_mut(|known| {
            if let Some(known) = known {
                if known.lines.len() == SETS {
                    // The first is the sheet as it was read: it is asked for again.
                    known.lines.remove(1);
                }
                known.sets += 1;
                known.lines.push(Lines {
                    number: known.sets,
                    of: of.to_vec(),
                    turn,
                    groups: groups.clone(),
                });
            }
        });
        groups
    })
}

/// The file without its lines, which are many. Each field is named, so that a new one is not forgotten.
fn without_lines(file: &File) -> File {
    let d = &file.drawing;
    File {
        _format: file._format.clone(),
        version: file.version,
        drawing: Drawing {
            assumed: file.drawing.assumed.clone(),
            sha256: d.sha256.clone(),
            file_name: d.file_name.clone(),
            _kind: d._kind.clone(),
            page: d.page.clone(),
            turn: d.turn,
            larger: d.larger,
            pixel: d.pixel,
            unit: d.unit,
            unit_from: d.unit_from,
            general_tolerance: d.general_tolerance.clone(),
            general_open: d.general_open.clone(),
            all_basic: d.all_basic,
            scale: d.scale.clone(),
            projection: d.projection.clone(),
            lines: nothing(),
            title_block: d.title_block.clone(),
            views: d.views.clone(),
        },
        dimensions: file.dimensions.clone(),
        picked: file.picked.clone(),
        plate: file.plate,
        not_round: file.not_round,
        despite: file.despite,
        other_scale: file.other_scale,
        texts: file.texts.clone(),
        of_the_sheet: file.of_the_sheet.clone(),
        unread: file.unread.clone(),
        past_unread: file.past_unread,
        arrows: file.arrows.clone(),
        signs: file.signs.clone(),
        in_cells: file.in_cells.clone(),
        counted: file.counted.clone(),
        not_to_scale: file.not_to_scale.clone(),
        unusable: file.unusable.clone(),
        by_color: file.by_color,
        unexplained: file.unexplained.clone(),
        size_lines: file.size_lines.clone(),
        how_many: file.how_many.clone(),
        levels: file.levels,
    }
}

/// The plan of this file, made by `make` only when it was not asked for before.
pub fn plan(file: &File, which: Which, make: impl FnOnce() -> Res<Plan>) -> Res<Plan> {
    if !KNOWN.with_borrow(Option::is_some) {
        return make();
    }
    let of = file.drawing.lines.as_deref().unwrap_or_default();
    let number = |known: &Known| Some(known.lines.iter().find(|k| k.of == of)?.number);
    let bare = without_lines(file);
    let known = KNOWN.with_borrow(|known| {
        let known = known.as_ref()?;
        let lines = number(known)?;
        let is = |p: &&Planned| p.lines == lines && p.which == which && p.file == bare;
        Some(known.plans.iter().find(is)?.plan.clone())
    });
    known.unwrap_or_else(|| {
        let plan = make();
        KNOWN.with_borrow_mut(|known| {
            if let Some(known) = known
                && known.sizes <= SIZES
                && let Some(lines) = number(known)
            {
                known.sizes += bare.dimensions.len() + 1;
                known.plans.push(Planned {
                    lines,
                    which,
                    file: bare,
                    plan: plan.clone(),
                });
            }
        });
        plan
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::given::Turn;
    use crate::build::{by_kind, work};

    fn lines(x: f64) -> Vec<LineKind> {
        let lines = vec![[x, 0.0, 9.0, 9.0]];
        let dash = crate::file::Dash::None;
        vec![LineKind {
            width: 1.0,
            dash,
            lines,
            arcs: Vec::new(),
        }]
    }

    fn grouped(x: f64) -> u64 {
        let before = work::done().grouped;
        let lines = lines(x);
        let turn = Turn::new(0.0).expect("straight");
        let make = || by_kind::by_kind(&lines, &turn);
        let groups = groups(&lines, [turn.cos, turn.sin, 1.0], make);
        assert_eq!(groups[0].lines[0].0, [x, 0.0]);
        work::done().grouped - before
    }

    #[test]
    fn the_same_lines_are_grouped_once_and_others_again() {
        assert_eq!([grouped(1.0), grouped(1.0)], [1, 1], "nothing is open");
        {
            let _open = Open::new();
            assert_eq!([grouped(1.0), grouped(1.0), grouped(2.0)], [1, 0, 1]);
            // The first stays, however many others there are.
            assert_eq!([3.0, 4.0, 5.0, 6.0].map(grouped), [1; 4]);
            assert_eq!([grouped(1.0), grouped(2.0)], [0, 1]);
        }
        assert_eq!(grouped(1.0), 1, "closed again");
    }
}
