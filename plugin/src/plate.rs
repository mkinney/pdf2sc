//! "Is this one flat plate, cut right through? How thick is it?" (#201): which view the question is about, and what the lines
//! beside it say of its thickness. Only a yes of the person makes a plate of it. The importer and the page both ask here.
//! Provenance: original code. Whether a part can be built, only build/ says.

use crate::answers::{has_thickness, thick};
use crate::assume::{take_all, undo};
use crate::build::flat::says_thickness;
use crate::build::given::Turn;
use crate::build::lack::Lack;
use crate::build::page::{Bounds, P};
use crate::build::speaks::speaks_of_a_depth;
use crate::build::views::{Chosen, marks};
use crate::file::{File, Kind};
use crate::measured::measure;

/// So many views are tried, the largest first.
const TRIED: usize = 6;
/// A share of the largest view: a smaller one is the edge of the plate, or no view of it at all.
const FACE: f64 = 0.5;

pub struct Plate {
    /// The middle of its outline, on the page of the file.
    pub at: P,
    /// Left, top, right and bottom of the outline, on the page as it is turned.
    pub bounds: Bounds,
    /// How thick it is in mm, when a size says it. The person says whether that is right.
    pub thick: Option<f64>,
    /// What the views of its edge say of it in mm, each number once.
    pub beside: Vec<f64>,
    /// With a yes there is a part. Else a length is still missing, and that is the next question.
    pub whole: bool,
    /// All other views show only the edge of such a plate.
    pub edges_only: bool,
}

/// The person has said that this is one flat plate, cut right through. How thick it is, `answers::thick` puts there.
pub fn is_plate(file: &mut File, plate: &Plate) {
    file.plate = Some(plate.at);
}

/// Whether a text of the drawing speaks of a depth.
fn has_a_depth(file: &File) -> bool {
    let sizes = file.dimensions.iter();
    let sizes = sizes.flat_map(|d| [(d.text.as_ref(), false), (d.words.as_ref(), true)]);
    let sizes = sizes.filter_map(|(text, beside)| Some((text?, beside)));
    let mut texts = sizes.chain(file.texts.iter().map(|t| (t, false)));
    texts.any(|(t, beside)| speaks_of_a_depth(t, beside))
}

/// The view that would make a part if it were the outline of a flat plate, or None. The file is as it was then. `middle`: as in
/// `assume`.
pub fn plate_of(file: &mut File, middle: bool) -> Option<Plate> {
    let mut against = None;
    plate_or_view(file, middle, &mut against)
}

/// The same. `against`: which view says that it is none, when only that stands against it.
pub fn plate_or_view(file: &mut File, middle: bool, against: &mut Option<String>) -> Option<Plate> {
    if file.plate.is_some() || !file.picked.is_empty() {
        return None;
    }
    // Where a text speaks of a depth, not all goes through, and the depth is the question.
    if has_a_depth(file) {
        return None;
    }
    let turn = Turn::new(file.drawing.turn).ok()?;
    let chosen = Chosen::new(file, &turn).ok()?;
    let sizes = marks(file, &turn);
    let factor = file.drawing.unit?.factor();
    let own = file.dimensions.iter().find(|d| says_thickness(d));
    let own = own.and_then(|d| d.value).map(|v| v * factor);
    let lengths = file.dimensions.iter().filter(|d| d.kind != Kind::Angle);
    let largest = lengths.filter_map(|d| d.value).fold(1.0, f64::max) * factor;
    let mut next = None;
    let views = chosen.by_size();
    let area = |b: &Bounds| (b[2] - b[0]) * (b[3] - b[1]);
    let least = FACE * views.first().map_or(0.0, area);
    let faces = views.into_iter().filter(|b| area(b) >= least);
    for bounds in faces.take(TRIED) {
        let [x0, y0, x1, y1] = bounds;
        let middle_of = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        if chosen.no_plate(middle_of, &sizes) {
            continue;
        }
        let shape = chosen.no_flat_side(file, middle_of);
        let (beside, edges_only) = chosen.thick_beside(file, &sizes, middle_of);
        // Two numbers contradict each other.
        let one = Some(&beside).filter(|b| b.len() == 1).map(|b| b[0]);
        let plate = Plate {
            at: turn.back(middle_of),
            bounds,
            thick: own.or(one),
            beside,
            whole: true,
            edges_only,
        };
        is_plate(file, &plate);
        let typed = !has_thickness(file);
        if typed {
            // Only to see whether there is a part: so thick that each depth fits into it.
            thick(file, plate.thick.unwrap_or(largest));
        }
        let (taken, stop) = take_all(file, middle);
        undo(file, taken);
        // What is still missing is the next question: one length, or the list of all of them.
        let is_next = stop.as_ref().is_some_and(|s| {
            next.is_none()
                && shape.is_none()
                && (s.gap.is_some() || matches!(s.lack.as_deref(), Some(Lack::Round(..))))
        });
        let n = file.dimensions.len();
        let helps = is_next && measure(file, middle).is_ok();
        file.dimensions.truncate(n);
        if typed {
            file.dimensions.pop();
        }
        file.plate = None;
        match stop {
            None if shape.is_some() => *against = against.take().or(shape),
            None => return Some(plate),
            Some(_) if helps => {
                next = Some(Plate {
                    whole: false,
                    ..plate
                });
            }
            Some(_) => {}
        }
    }
    next
}
