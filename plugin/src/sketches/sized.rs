//! The sizes of the drawing on the sketches of its views (#359): to which view each belongs, and what a person has to know of them.
//! Provenance: original code.

use super::agree::compare;
use super::held::{Dim, Exact, Held, How, MOST, TURNED, same};
use super::solve::{Rule, Shape, System, Work};
use super::ties::{Finder, Size};
use super::written::Called;
use super::{Drawn, NEAR, SLIP, Sketches, folded::Place};
use crate::build::flat::slack;
use crate::build::given::Turn;
use crate::build::page::{MARK_OFF, bounds};
use crate::build::views::marks;
use crate::file::{File, Kind};
use crate::general::Role;
use crate::holds::role;

/// Units of the page: how far a mark can be from its place, and how level a line is in a file that was drawn.
const MARK: f64 = 0.5;
const LEVEL: f64 = 0.05;
/// So much work goes into the sizes of one view, and into those of all views together (solve.rs). The fullest drawing in `tests/` takes 85
/// and 171 millions, and a plain outline of 100 places stays below the limit (tests/sketch_stays.rs).
const VIEW: u64 = 400_000_000;
const SHEET: u64 = 700_000_000;
/// The same for comparing the sizes of all views that stay.
const COMPARE: u64 = 200_000_000;

/// A size that the sketch does not have as the drawing says it.
pub struct Off {
    pub size: usize,
    pub is_angle: bool,
    /// What the sketch has, in mm or degrees, or what the other sizes say.
    pub now: f64,
    pub by_others: bool,
}

/// What a person has to know of the dimensions.
#[derive(Default)]
pub struct Told {
    /// How many sizes are dimensions.
    pub there: usize,
    /// How many of them move something.
    pub drives: usize,
    pub off: Vec<Off>,
    /// These only measure, and nothing says whether they agree with the others.
    pub unknown: Vec<usize>,
    /// A change of these changes nothing, because the others say them.
    pub follow: Vec<usize>,
    /// The numbers of the views that have dimensions, none of which moves anything, and the sizes that fit there all the same.
    pub still: Vec<usize>,
    pub idle: Vec<usize>,
    /// The numbers of the views without a dimension, when another view has one.
    pub bare: Vec<usize>,
    /// These have no place in a sketch.
    pub without: Vec<usize>,
    /// The number of a view that a size moves, and how many of its places no size holds.
    pub loose: Vec<(usize, usize)>,
}

fn off(dim: &Dim, now: f64, by_others: bool) -> Off {
    let is_angle = matches!(dim.tie.rule, Rule::Turn(..));
    Off {
        size: dim.size,
        is_angle,
        now: if is_angle { now.to_degrees() } else { now },
        by_others,
    }
}

impl Sketches {
    fn fits(&self, is: f64, wanted: f64) -> bool {
        wanted > 0.0 && (is / wanted - 1.0).abs() < NEAR + SLIP * self.by / wanted
    }

    /// The sizes in mm and radians: those that are to drive the sketch first. One that is only for reference comes last. A size
    /// that is not in Parameters is none here: the report says why it is not, and nothing would say what drives the sketch.
    fn sizes(&self, file: &File) -> Vec<Size> {
        let Ok(turn) = Turn::new(file.drawing.turn) else {
            return Vec::new();
        };
        let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
        let one = |s: crate::build::Given| {
            let d = &file.dimensions[s.size];
            self.called.names.get(s.size)?.as_ref()?;
            let value = d.value.filter(|v| *v > 0.0)?;
            let value = match s.kind {
                Kind::Length | Kind::Diameter | Kind::Radius => value * factor,
                Kind::Angle => value.to_radians(),
                Kind::Note => return None,
            };
            Some(Size {
                size: s.size,
                kind: s.kind,
                value,
                count: d.count as usize,
                marks: s.points.iter().map(|p| self.flat.at(*p)).collect(),
            })
        };
        let mut out: Vec<Size> = marks(file, &turn).into_iter().filter_map(one).collect();
        out.retain(|s| !s.marks.is_empty());
        out.sort_by_key(|s| {
            let last = matches!(role(&file.dimensions[s.size]), Some(Role::Reference));
            (last, self.called.asked.contains_key(&s.size), s.size)
        });
        out
    }

    /// The sizes that are in Parameters and have no marks on the drawing.
    fn unmarked(&self, file: &File, marked: &[Size]) -> Vec<usize> {
        let is_there = |i: &usize| matches!(self.called.names.get(*i), Some(Some(_)));
        let all = file.dimensions.iter().enumerate();
        let sizes = all.filter(|(_, d)| d.kind != Kind::Note && d.value.is_some());
        let sizes = sizes.map(|(i, _)| i).filter(is_there);
        sizes
            .filter(|i| !marked.iter().any(|s| s.size == *i))
            .collect()
    }

    /// The view of a size: the nearest one that has its two places. When it does not fit the lines there, it can be of another
    /// view, so only the nearest one of all counts. And whether it can drive the view: then it is as long as its line.
    fn view_of(&self, s: &Size, shapes: &[(Shape, usize)], exact: Exact) -> Option<(usize, bool)> {
        let mine = bounds(&s.marks);
        let far = |shape: &Shape| {
            let b = bounds(&shape.spots);
            let along = |k: usize| (mine[k] - b[k + 2]).max(b[k] - mine[k + 2]).max(0.0);
            along(0).hypot(along(1))
        };
        let least = shapes.iter().map(|v| far(&v.0)).fold(f64::MAX, f64::min);
        let one = |(i, (shape, outline)): (usize, &(Shape, usize))| {
            let mut system = System::new(shape.clone());
            let tie = Finder {
                system: &mut system,
                outline: *outline,
                off: exact.mark,
            }
            .tie(s)?;
            let is = system.shape.measure(tie.rule)?.abs();
            let is_so = |turned| same(tie.rule, is, s.value, turned, &|a, b| self.fits(a, b));
            let fits = is_so(0.1);
            let away = far(shape);
            (fits || away <= least).then(|| (!fits, away, (i, is_so(TURNED))))
        };
        let all = shapes.iter().enumerate().filter_map(one);
        all.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|a| a.2)
    }

    /// The same sketches with the sizes of the drawing that are in Parameters. Those that are not sure drive a sketch only behind
    /// the others.
    pub fn with_sizes(mut self, file: &File, called: Called) -> Self {
        self.called = called;
        let level = if file.drawing.is_picture() {
            MARK_OFF
        } else {
            LEVEL
        };
        let exact = Exact {
            mark: MARK * self.by,
            level: level * self.by,
            slack: [slack(file, false), slack(file, true).to_radians()],
        };
        // Whose each size is the sheet says, where no view lies on another one. Then each view is worked out on its own plane.
        let shape = |v: &Drawn, place: &Place| {
            let (pen, [_, outline]) = v.pen(place);
            (pen.shape, outline)
        };
        let on_sheet = self.views.iter().map(|v| shape(v, &self.flat));
        let shapes: Vec<(Shape, usize)> = on_sheet.collect();
        let mut each: Vec<Vec<Size>> = vec![Vec::new(); shapes.len()];
        let sizes = self.sizes(file);
        self.without = self.unmarked(file, &sizes);
        let mut fit = vec![0; shapes.len()];
        for s in sizes {
            match self.view_of(&s, &shapes, exact) {
                Some((i, fits)) => {
                    let place = &self.views[i].place;
                    let marks = s.marks.iter().map(|m| place.at(self.flat.back(*m)));
                    let marks = marks.collect();
                    each[i].push(Size { marks, ..s });
                    fit[i] += usize::from(fits);
                }
                None => self.without.push(s.size),
            }
        }
        let fits = |is: f64, wanted: f64| self.fits(is, wanted);
        // First those that a size can move, and the simple ones of them before the full ones: no view takes the work that they need.
        let folded = self.views.iter().map(|v| shape(v, &v.place));
        let mut all: Vec<_> = folded.zip(&each).enumerate().collect();
        all.sort_by_key(|(i, ((shape, _), sizes))| {
            let moves = fit[*i] > 0 && 2 * fit[*i] >= sizes.len() && shape.spots.len() <= MOST;
            (!moves, shape.curves.len())
        });
        let (mut held, mut left, compared) = (Vec::new(), SHEET, Work::new(COMPARE));
        for (i, ((shape, outline), sizes)) in all {
            let work = Work::new(VIEW.min(left));
            let mut its = Held::new(
                shape,
                outline,
                self.views[i].place.corner,
                sizes,
                exact,
                &fits,
                &work,
            );
            if its.stays {
                let shape = &its.system.shape;
                compare(shape, &mut its.dims, exact, &compared);
                compare(shape, &mut its.gone, exact, &compared);
            }
            held.push((i, its));
            left = left.saturating_sub(work.done());
        }
        held.sort_by_key(|(i, _)| *i);
        for (v, (_, held)) in self.views.iter_mut().zip(held) {
            let long = |r: Rule| !matches!(r, Rule::Turn(..));
            let long = held.dims.iter().filter(|d| long(d.tie.rule)).count();
            let odd = |d: &Dim| matches!(d.how, How::Off { .. } | How::Unknown);
            let same = !held.dims.iter().any(odd);
            // Two sizes that agree with their lines say how large the view is, and so does one with the others of the sheet.
            let scale = long > 1 && self.can_be_known || long > 0 && self.is_known;
            v.sure |= scale && same && !held.other_scale && !v.against;
            v.held = Some(held);
        }
        self
    }

    pub fn told(&self) -> Told {
        let mut out = Told {
            without: self.without.clone(),
            ..Told::default()
        };
        for v in &self.views {
            let Some(held) = &v.held else { continue };
            out.there += held.dims.len();
            // Of a view in another scale only this is said: that its sizes contradict each other.
            let mut named = Vec::new();
            for dim in &held.gone {
                match dim.how {
                    How::Off {
                        others: Some(others),
                        ..
                    } => out.off.push(off(dim, others, true)),
                    How::Unknown => out.unknown.push(dim.size),
                    _ => continue,
                }
                named.push(dim.size);
            }
            let untied = held.untied.iter().filter(|i| !named.contains(i));
            out.without.extend(untied);
            if held.dims.is_empty() {
                out.bare.push(v.number);
                continue;
            }
            let drives = held.dims.iter().filter(|d| d.how == How::Drives).count();
            out.drives += drives;
            if drives == 0 {
                out.still.push(v.number);
            } else if held.loose > 0 {
                out.loose.push((v.number, held.loose));
            }
            for dim in &held.dims {
                match dim.how {
                    How::Drives => {}
                    How::Follows if drives == 0 => out.idle.push(dim.size),
                    How::Follows => out.follow.push(dim.size),
                    How::Unknown => out.unknown.push(dim.size),
                    // The lines can have the odd number too. Then the sketch does not show it, and only the others say it.
                    How::Off { now, others } => out.off.push(match others {
                        Some(o) if (now - o).abs() >= (now - dim.value).abs() => off(dim, o, true),
                        _ => off(dim, now, false),
                    }),
                }
            }
        }
        // A sheet without any dimension promises nothing.
        if out.there == 0 {
            out.bare.clear();
        }
        out
    }
}
