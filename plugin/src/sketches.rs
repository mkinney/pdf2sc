//! What a person gets when no part can be made (#201): the outline of each view as a sketch in true size, on its place of the
//! sheet. It is no part, and its name says so. Whether the scale is sure is said at each view, never guessed in silence.
//! With its sizes a sketch has the dimensions of the drawing, and follows when one is changed (#359). The views of one part lie on their
//! own planes, folded round one corner (#360).
//! Provenance: original code; the fields of a sketch are those of SolidCraft's design format (crates/doc, v0.75.0).

mod agree;
mod folded;
mod held;
mod outlines;
mod rounded;
mod said;
mod sized;
mod solve;
mod ties;
mod views_told;
mod written;

pub use outlines::Outline;
pub use said::{above, as_written, go_on, rows};
pub use sized::{Off, Told};
pub use written::Called;

use crate::build::by_kind::groups;
use crate::build::given::Turn;
use crate::build::heaps::{Heap, heaps, line_up, numbered};
use crate::build::page::{Arc, Group, Line, P, bounds, circle, dist, outlines};
use crate::build::pictures::{pictures, specks};
use crate::build::together::{Answer, Together};
use crate::build::views::{at_places, marks, owners};
use crate::build::witnesses::without_ends;
use crate::build::{Given, frame::without_frame, scale::scale};
use crate::file::{Drawing, File, Kind};
use crate::measure::tidy;
use crate::unit::is_known;
use crate::{CHECK, short};
use folded::{Place, begins, folded};
use held::Held;
use serde_json::{Value, json};
use views_told::{projection, told};
use written::{Pen, sketch};

/// The first words of a design without a part.
pub const NO_PART: &str = "NOT A FINISHED PART";

/// More lines than this in the outlines, or in one view with its dashed ones, are a picture or an engraving.
const MOST: usize = 4000;
/// So near is the length of a line to its number, with a slip of so many points.
const NEAR: f64 = 0.01;
const SLIP: f64 = 0.6;
/// mm for a point of the paper.
const POINT: f64 = 25.4 / 72.0;

struct Drawn {
    /// Its number, as the reasons for no part have it.
    number: usize,
    shape: Heap,
    /// Dashed: they are no outline.
    hidden: (Vec<Line>, Vec<Arc>),
    sure: bool,
    /// A size at it does not fit the scale.
    against: bool,
    /// With its sizes, when they were asked for.
    held: Option<Held>,
    /// On its own plane, or as it stands on the sheet.
    place: Place,
    /// Of which part it is, by its number from 0, when the sheet shows several.
    part: Option<usize>,
}

impl Drawn {
    fn many(&self) -> usize {
        let (lines, arcs) = &self.hidden;
        self.shape.lines.len() + self.shape.arcs.len() + lines.len() + arcs.len()
    }

    fn name(&self) -> String {
        let (seen, n) = (self.place.seen.words(), self.number);
        let part = self.part.map(|n| format!("Part {}, view ", n + 1));
        if self.sure {
            format!("{}{n}{seen} (no part)", part.unwrap_or("View ".into()))
        } else {
            let part = part.map_or("view ".into(), |p| p.to_lowercase());
            format!("{CHECK}size of {part}{n}{seen} (no part)")
        }
    }

    /// The outline is real lines, so that a person can make a solid of it. What is hidden is only for construction, and comes
    /// behind it: how many curves and how many places the outline has.
    fn pen(&self, place: &Place) -> (Pen, [usize; 2]) {
        let mut pen = Pen::new(place.clone());
        pen.draw(&self.shape.lines, &self.shape.arcs);
        let edges = [pen.shape.curves.len(), pen.shape.spots.len()];
        pen.draw(&self.hidden.0, &self.hidden.1);
        (pen, edges)
    }

    fn plane(&self) -> Value {
        let plane = json!({"type": "origin", "name": self.place.plane});
        let far = self.place.offset;
        if far.abs() < 1e-9 {
            return plane;
        }
        json!({"type": "offset", "base": plane, "distance": format!("{} mm", tidy(far, 6))})
    }
}

/// The views of a drawing, to be written as sketches.
pub struct Sketches {
    views: Vec<Drawn>,
    /// All shapes with their numbers, also those that are taken for no view: left, upper, right and lower end.
    shapes: Vec<(usize, [f64; 4])>,
    /// Where anything was drawn in the pen of the outlines, also what is too small for a shape.
    drawn: Vec<[f64; 4]>,
    /// mm of the part for one unit of the page.
    pub by: f64,
    /// The page as it lies in the design: x to the right and y up, in mm of the part.
    flat: Place,
    begins: Option<f64>,
    of_views: Vec<[String; 2]>,
    is_one: bool,
    /// Two sizes or more, or the title block, say how large the views are, in a unit that is known.
    is_known: bool,
    can_be_known: bool,
    called: Called,
    /// The sizes that belong to no view.
    without: Vec<usize>,
}

/// Where a circle with a number in it stands that can be a hole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hole {
    /// In the view of this number, or in a shape that was taken for no view: from its left side to the right one and from the lower one
    /// to the upper one, as shares.
    In(usize, P),
    /// In no view that was found, but something around it can be an outline.
    Unknown,
}

/// Can a circle that was taken as a number of an inspection be a hole of the part (#366)? This is the one judgement about that, for the
/// importer and for the lines that the web page saves. `views`: found without these circles. `outside`: the reader saw that nothing can
/// be an outline around it. That counts only in no view, because the reader does not know the views.
pub fn can_be_hole(views: Option<&Sketches>, circle: P, outside: bool) -> Option<Hole> {
    let found = views.and_then(|v| v.place_of(circle));
    let found = found.map(|(number, at)| Hole::In(number, at));
    found.or_else(|| (!outside).then_some(Hole::Unknown))
}

/// The name of a design without a part. `name`: that of the drawing's file.
pub fn title(name: Option<&str>) -> String {
    let what = format!("{NO_PART}, only sketches and sizes");
    name.map_or(what.clone(), |n| format!("{what}: {}", short(n, 80)))
}

/// The name of a design whose part has a guess in it, or a size that is not sure. `name`: that of the drawing's file.
pub fn check_title(name: Option<&str>) -> String {
    let bare = |n: &str| {
        let ends = [".json", ".pdf2sc", ".pdf", ".PDF"];
        ends.iter().fold(n.to_string(), |n, end| {
            n.strip_suffix(end).map(String::from).unwrap_or(n)
        })
    };
    format!("CHECK: {}", short(&name.map_or("part".into(), bare), 80))
}

/// What one unit of the page is on the part, by each size that has a line or a round.
fn says(file: &File, sizes: &[Given]) -> Vec<(usize, f64, f64)> {
    let unit = file.drawing.unit.map_or(1.0, |u| u.factor());
    let one = |s: &Given| {
        let value = file.dimensions[s.size].value.filter(|v| *v > 0.0)? * unit;
        let long = match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => dist(p, q),
            (Kind::Diameter, all) => 2.0 * circle(all)?.1,
            (Kind::Radius, all) => circle(all)?.1,
            _ => return None,
        };
        (long > 1.0).then_some((s.size, value / long, long))
    };
    sizes.iter().filter_map(one).collect()
}

fn fits(by: f64, (_, ratio, long): &(usize, f64, f64)) -> bool {
    (ratio / by - 1.0).abs() < NEAR + SLIP / long
}

/// The scale that most sizes say, when two or more do. A longer line says it more exactly.
fn by_sizes(all: &[(usize, f64, f64)]) -> Option<f64> {
    let group = |by: f64| all.iter().filter(move |s| fits(by, s));
    let best = all.iter().map(|s| s.1);
    let best = best.max_by_key(|by| group(*by).count())?;
    let n = group(best).count();
    let long: f64 = group(best).map(|s| s.2).sum();
    let mean = group(best).map(|s| s.1 * s.2).sum::<f64>() / long;
    (n >= 2 && 2 * n > all.len()).then_some(mean)
}

/// `1:2` and `1/2` of the title block, for one unit of the page.
fn by_title(drawing: &Drawing) -> Option<f64> {
    let said = drawing.title_block.scale.as_deref()?;
    let (paper, part) = said.split_once([':', '/'])?;
    let number = |t: &str| t.trim().replace(',', ".").parse::<f64>().ok();
    let (paper, part) = (number(paper)?, number(part)?);
    let by = POINT * part / paper;
    (!drawing.is_picture() && paper > 0.0 && (1e-4..1e4).contains(&by)).then_some(by)
}

/// The kind of line of the outlines; when no size points at one, the widest.
fn outline<'a>(groups: &'a [Group], sizes: &[Given]) -> Option<&'a Group> {
    let whole = groups.iter().filter(|g| !g.dash && g.lines.len() > 2);
    let widest = || whole.max_by(|a, b| a.width.total_cmp(&b.width));
    let found = outlines(groups, sizes).ok().or_else(widest)?;
    (found.lines.len() + found.arcs.len() <= MOST).then_some(found)
}

impl Sketches {
    /// None when the file has no lines that make a view. `against`: something on the drawing speaks against the unit of the file,
    /// or it is only a guess. Then no view is sure, whoever chose the unit. The file does not say it, so who calls has to.
    pub fn new(file: &File, against: bool) -> Option<Self> {
        let d = &file.drawing;
        let turn = Turn::new(d.turn).ok()?;
        let groups = groups(d, &turn);
        let page = bounds(&[[0.0, 0.0], turn.at([d.page.width, d.page.height])]);
        let sizes = marks(file, &turn);
        let outline = outline(&groups, &sizes)?;
        let all = heaps(&without_frame(outline, &groups, &sizes, page).0);
        let drawn = all.iter().map(|h| h.bounds).collect();
        let shapes = numbered(all, page);
        let all = says(file, &sizes);
        let known = by_sizes(&all);
        let by = known.or_else(|| scale(d)).or_else(|| by_title(d));
        let by = by.filter(|by| by.is_finite() && *by > 0.0).unwrap_or(POINT);
        // A view can have a scale of its own: only its sizes show that it has not, or those of a view in line with it. A size
        // whose ends are at no place of the view can be one of another view: it speaks against the scale, never for it.
        let mut votes = vec![(0, 0); shapes.len()];
        for one in &all {
            let its = sizes.iter().find(|s| s.size == one.0);
            if let Some(&[i]) = its.map(|s| owners(s, &shapes)).as_deref() {
                let fits = fits(by, one);
                let its = its.is_some_and(|s| at_places(s, &shapes[i]));
                votes[i].0 += usize::from(fits && its);
                votes[i].1 += usize::from(!fits || its);
            }
        }
        // In a wrong unit the sizes agree with each other just as well.
        let can_be_known = is_known(file) && !against;
        let titled = by_title(d).is_some_and(|title| (title / by - 1.0).abs() < NEAR);
        let is_known = can_be_known && (known.is_some() || titled);
        let known = known.is_some() && can_be_known;
        let own = |i: usize| known && votes[i].0 > 0 && 2 * votes[i].0 > votes[i].1;
        let sure = |i: usize| {
            let beside = |k: usize| own(k) && line_up(&shapes[k].bounds, &shapes[i].bounds);
            own(i) || votes[i].1 == 0 && (0..shapes.len()).any(beside)
        };
        let sure: Vec<bool> = (0..shapes.len()).map(sure).collect();
        let dashed = || groups.iter().filter(|g| g.dash && !g.chain);
        let hidden = |b: &[f64; 4]| {
            let holds = |p: &P| (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0);
            let lines = dashed().flat_map(|g| &g.lines);
            let arcs = dashed().flat_map(|g| &g.arcs);
            let lines = lines.filter(|l| holds(&l.0) && holds(&l.1)).copied();
            let arcs = arcs.filter(|c| c.extremes().iter().all(holds)).copied();
            (lines.collect(), arcs.collect())
        };
        let is_view: Vec<bool> = shapes.iter().map(Heap::goes_around).collect();
        let mut gone = pictures(&shapes, &sizes);
        gone.extend(specks(&shapes, &sizes));
        // Without the pictures the person would have nothing.
        if !(0..shapes.len()).any(|i| is_view[i] && !gone.contains(&i)) {
            gone.clear();
        }
        let every = (1..).zip(shapes.iter().map(|s| s.bounds)).collect();
        let seen: Vec<usize> = (0..shapes.len())
            .filter(|i| is_view[*i] && !gone.contains(i))
            .collect();
        let signs = file.how_many.with(pictures(&shapes, &sizes).len());
        let together = Together::new(&groups, &shapes, &seen, &sizes, &signs);
        let boxes: Vec<[f64; 4]> = shapes.iter().map(without_ends).collect();
        let (projection, is_said) = projection(d, &together, &boxes);
        let folded = folded(&together, &boxes, projection, by);
        let flat = Place::flat(page, by);
        let place = |i: usize| {
            let its = folded.iter().flatten().find(|(n, _)| *n == i);
            its.map_or_else(|| flat.clone(), |(_, place)| place.clone())
        };
        let are_several = together.answer == Answer::Several && together.parts.len() > 1;
        let part = |i: usize| {
            let its = together.parts.iter().position(|p| p.contains(&i));
            its.filter(|_| are_several)
        };
        let views = shapes.into_iter().zip(sure).enumerate();
        let views: Vec<Drawn> = views
            .filter(|(i, _)| is_view[*i] && !gone.contains(i))
            .map(|(i, (shape, sure))| Drawn {
                number: i + 1,
                hidden: hidden(&shape.bounds),
                shape,
                sure,
                against: votes[i].1 > votes[i].0,
                held: None,
                place: place(i),
                part: part(i),
            })
            .filter(|v| v.many() <= MOST)
            .collect();
        (!views.is_empty()).then_some(Sketches {
            views,
            by,
            begins: folded.as_ref().map(|all| begins(all, &boxes)),
            is_one: together.answer == Answer::One,
            of_views: told(&together, folded.is_some().then_some(projection), is_said),
            flat,
            is_known,
            can_be_known,
            called: Called::default(),
            without: Vec::new(),
            shapes: every,
            drawn,
        })
    }

    pub fn count(&self) -> usize {
        self.views.len()
    }

    /// The number of the view at this place of the page as it is turned.
    pub fn number_at(&self, p: P) -> Option<usize> {
        let views = self.views.iter().map(|v| (v.number, v.shape.bounds));
        smallest(views, p).map(|its| its.0)
    }

    /// The same, and where it is in that view: from its left side to the right one and from the lower one to the upper one, as shares.
    /// In no view, it is looked for in the shapes that were taken for none.
    fn place_of(&self, p: P) -> Option<(usize, P)> {
        let views = self.views.iter().map(|v| (v.number, v.shape.bounds));
        let (number, b) =
            smallest(views, p).or_else(|| smallest(self.shapes.iter().copied(), p))?;
        let share = |k: usize| ((p[k] - b[k]) / (b[k + 2] - b[k]).max(1e-9)).clamp(0.0, 1.0);
        Some((number, [share(0), 1.0 - share(1)]))
    }

    /// How many views are marked, because nothing shows that their scale is right.
    pub fn unsure(&self) -> usize {
        self.views.iter().filter(|v| !v.sure).count()
    }

    /// Where the views begin along X. None when they stay as they stand on the sheet.
    pub fn begins(&self) -> Option<f64> {
        self.begins
    }

    /// What was found out about the views: which are of one part, and from where they are seen. Each row with what stands behind it.
    pub fn of_views(&self) -> &[[String; 2]] {
        &self.of_views
    }

    /// All views are of one part, and nothing speaks against it: the first row of `of_views` is then no doubt.
    pub fn is_one(&self) -> bool {
        self.is_one
    }

    /// One sketch for each view, with the ids from `first` on, and the parameters of their dimensions.
    pub fn features(&self, first: u64) -> (Vec<Value>, Vec<Value>) {
        let (mut features, mut params, mut dimensions) = (Vec::new(), Vec::new(), 0);
        for (id, v) in (first..).zip(&self.views) {
            let (pen, [edges, _]) = v.pen(&v.place);
            let bare;
            let held = match &v.held {
                Some(held) => held,
                None => {
                    bare = Held::still(pen.shape, Vec::new(), Vec::new());
                    &bare
                }
            };
            let (sketch, its) = sketch(held, edges, &self.called, &mut dimensions);
            params.extend(its);
            features.push(json!({
                "id": id, "name": v.name(), "type": "sketch", "plane": v.plane(),
                "sketch": sketch,
            }));
        }
        (features, params)
    }
}

/// The smallest one that holds this place.
fn smallest(all: impl Iterator<Item = (usize, [f64; 4])>, p: P) -> Option<(usize, [f64; 4])> {
    let holds = |b: &[f64; 4]| (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0);
    let area = |b: &[f64; 4]| (b[2] - b[0]) * (b[3] - b[1]);
    all.filter(|(_, b)| holds(b))
        .min_by(|a, b| area(&a.1).total_cmp(&area(&b.1)))
}
