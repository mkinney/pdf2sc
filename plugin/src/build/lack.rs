//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, equal
//! rounds of which one has a size all have it, and any other length or round is measured from the lines when their scale is sure.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "?? check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::about::{About, Run, SAME, at_round, can_be_about, ends, is_about, middle, too_large};
use super::alike::in_two_widths;
use super::counts::is_counted;
use super::diameters::from_edge_to_edge;
use super::from_lines::{length, round};
use super::given::{Sizes, Turn};
use super::other_scale::{InLine, lent};
use super::page::{Arc, P, View, circle, near};
use super::places::Solver;
use super::scale::stated;
use super::sides::{page_at, place_on, runs};
use super::slots::half;
use super::sure_scale::{Scale, Sure, borrowed, can_be_stretched, scale_with};
use super::true_scale::{against, limit, mm_per_point};
use super::unplaced::own;
use super::{Given, Stop};
use crate::file::{File, Kind};
use crate::short;
use crate::unusable::{Unusable, unusable};

/// Points: how far the middle of a hole may be from that of its view, as for the word CENTERED.
const EVEN: f64 = 0.2;
/// mm: a length that can be off by more is not measured. A whole mm could not be told from the next one.
pub const COARSE: f64 = 0.25;

const NO_NUMBER: &str = "the number of a dimension line there could not be read";
const UNREAD: &str = " The number of a dimension line there could not be read: look for it on the drawing, it counts.";

/// What has no size, in the view with this number.
#[derive(Clone, Debug, PartialEq)]
pub enum Open {
    /// A place along the paper's k. `from`: the nearer end of the view that has a place, or else what is nearest and has one.
    Place {
        view: usize,
        k: usize,
        at: f64,
        from: Option<f64>,
    },
    /// So many equal rounds, and the size that stands at one of them.
    Rounds {
        view: usize,
        size: usize,
        many: usize,
        /// On the paper.
        radius: f64,
    },
    /// So many edges that are drawn as large as the one note about a chamfer says, in these views.
    Chamfers {
        size: usize,
        many: usize,
        views: Vec<usize>,
    },
    /// A length at 45 degrees between two holes (diagonal.rs).
    Aslant {
        view: usize,
        size: usize,
        ends: [P; 2],
    },
    /// The drill of the thread of this note goes from here to there along the paper's k, deeper than the thread (tap_drill.rs).
    Drill {
        note: usize,
        view: usize,
        k: usize,
        ends: [f64; 2],
    },
    /// The point of that drill, as it is drawn, and by how many degrees that can be off.
    Point {
        note: usize,
        view: usize,
        degrees: f64,
        off: f64,
    },
    /// A round without a size. Its middle can lie in another view than the one that it belongs to.
    Bare { view: usize, arc: Arc },
}

/// What can be taken there. The sizes have their numbers in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Lack {
    Middle(usize),
    Diagonal(usize),
    Equal(usize, usize),
    Chamfers(usize, usize),
    Lines(Lines),
    /// How deep the drill goes behind the thread of this note, and the angle of its point in degrees.
    Drill(usize, Lines),
    Point(usize, Lines),
    /// A diameter or a radius. Only the person says yes to it (measured.rs).
    Round(Kind, Lines),
    /// Nothing, and why.
    Not(String),
}

/// A length or a round as the lines show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    /// Its marks on the page of the file.
    pub points: Vec<P>,
    pub mm: f64,
    /// By how much that can be off.
    pub off: f64,
    /// Which way it runs in which view, or in which view the round is, in words for behind "measured".
    pub way: String,
    /// It is half of this size of the drawing, in mm, and nothing was measured.
    pub width: Option<f64>,
    /// What else the person has to know about it, as sentences that each begin with a blank.
    pub more: String,
}

pub struct Sheet<'a> {
    views: &'a [View],
    /// All sizes that the drawing gives.
    sizes: Vec<&'a Given>,
    /// Those of them that are only for reference and that the builder did not use.
    aside: Vec<&'a Given>,
    /// The view of a turned part from its side.
    side: Option<usize>,
    /// The dimension lines without a number that could be read.
    unread: Option<Vec<[P; 2]>>,
    /// The sizes that no part can go by.
    unusable: Vec<Unusable>,
    pub file: &'a File,
}

/// The same stop, with what can be taken there. `turned`: the number of the only view that the builder of turned parts knows.
pub fn with_lack(
    mut stop: Stop,
    file: &File,
    turn: &Turn,
    views: &[View],
    all: &Sizes,
    turned: Option<usize>,
) -> Stop {
    let Some(mut open) = stop.open.take().map(|o| *o) else {
        return stop;
    };
    if let (Open::Place { view, .. }, Some(side)) = (&mut open, turned) {
        *view = side;
    }
    let sheet = Sheet {
        views,
        sizes: all
            .used
            .iter()
            .chain(all.aside.iter().map(|a| &a.0))
            .collect(),
        aside: all.aside.iter().map(|a| &a.0).collect(),
        side: turned,
        unread: file.unread.as_ref().map(|all| {
            let turned = all.iter().map(|l| l.map(|p| turn.at(p)));
            turned.collect()
        }),
        unusable: unusable(file, turn),
        file,
    };
    let mut lack = sheet.lack(&open).unwrap_or_else(Lack::Not);
    if let Some(l) = lack.measured() {
        l.points.iter_mut().for_each(|p| *p = turn.back(*p));
    }
    stop.lack = Some(lack.into());
    stop
}

impl Solver<'_> {
    /// The nearest place of a line or a middle in this view that the sizes lead to, for when they lead to no end of it.
    pub fn beside(&self, view: usize, k: usize, on_page: f64) -> Option<f64> {
        let v = &self.views[view];
        let lines = v.lines.iter().flat_map(|(a, b)| [a[k], b[k]]);
        let all = lines.chain(v.arcs.iter().map(|c| c.centre[k]));
        let known = all.filter(|at| {
            let (axis, value) = self.on(view, k, *at);
            self.known(axis, value).is_some()
        });
        known.min_by(|a, b| (a - on_page).abs().total_cmp(&(b - on_page).abs()))
    }
}

impl Stop {
    /// Whether the same can be taken for both, though they call the view by another name.
    pub fn lacks_as(&self, other: &Stop) -> bool {
        let plain = |stop: &Stop| {
            let mut lack = stop.lack.as_deref().cloned();
            if let Some(l) = lack.as_mut().and_then(Lack::measured) {
                l.way.clear();
                l.more.clear();
            }
            lack.filter(|l| !matches!(l, Lack::Not(_)))
        };
        let own = plain(self);
        own.is_some() && self.rule == other.rule && own == plain(other)
    }
}

impl Sheet<'_> {
    fn lack(&self, open: &Open) -> Result<Lack, String> {
        if let Open::Rounds { view, size, .. } = *open
            && self.in_two_widths(&self.views[view], size)
        {
            return Err("one of these rounds is drawn in another width of line".into());
        }
        if matches!(open, Open::Bare { arc, .. } if arc.other.is_some()) {
            return Err("it is drawn in another width of line, so it can be only a mark".into());
        }
        if self.unread.is_none() {
            return Err("the file lacks the notes".into());
        }
        let half = match open {
            Open::Bare { view, arc } => half(&self.views[*view], arc, &self.sizes, &self.aside),
            _ => None,
        };
        if let Some(text) = against(self.file).filter(|_| half.is_none()) {
            return Err(format!("on the drawing stands \"{}\"", short(text, 40)));
        }
        let view = match open {
            Open::Chamfers { size, many, views } => return self.all_chamfers(*size, *many, views),
            Open::Place { view, .. }
            | Open::Rounds { view, .. }
            | Open::Aslant { view, .. }
            | Open::Drill { view, .. }
            | Open::Point { view, .. }
            | Open::Bare { view, .. } => view,
        };
        let v = &self.views[*view];
        let (scale, by_other) = match half {
            Some(_) => (Scale::Unknown(String::new()), String::new()),
            None => self.scale_or_other(*view, open),
        };
        // What looks even or equal there proves nothing. An angle has no scale, but it is another one when the view is stretched one way.
        if let Scale::Wrong(why) = &scale
            && (!matches!(open, Open::Point { .. }) || self.by_sizes(*view, can_be_stretched))
        {
            return Err(why.clone());
        }
        // What can be taken, and what a size that is not known has to be about to speak against it.
        let (about, found) = match *open {
            Open::Rounds { size, .. } if is_counted(self.file, size) => {
                return Err(format!("beside {{{size}}} stands how often it is there"));
            }
            Open::Rounds {
                size, many, radius, ..
            } => (About::Rounds(radius), Ok(Lack::Equal(size, many))),
            Open::Aslant { size, ends, .. } => {
                // A size that is not known and says where one of the two holes is can show that it is no square.
                let runs = ends.iter().flat_map(|p| [(0, p[0]), (1, p[1])]);
                let runs = runs.flat_map(|(k, at)| self.shown(v, k, at)).collect();
                (About::Along(runs), Ok(Lack::Diagonal(size)))
            }
            Open::Bare { arc, .. } => (
                About::Rounds(arc.radius),
                half.map_or_else(|| round(v, &arc, &scale, self.side == Some(*view)), Ok),
            ),
            Open::Chamfers { size, many, .. } => return Ok(Lack::Chamfers(size, many)),
            Open::Point {
                note, degrees, off, ..
            } => return self.pointed(v, note, degrees, off),
            Open::Drill { note, k, ends, .. } => {
                let about = About::Along(self.shown(v, k, ends[1]));
                let deep = |lack| match lack {
                    Lack::Lines(lines) => Lack::Drill(note, lines),
                    other => other,
                };
                (about, length(v, k, Some(ends), &scale).map(deep))
            }
            Open::Place { k, at, from, .. } => match self.in_the_middle(v, k, at) {
                Some(size) => (About::Middle, Ok(Lack::Middle(size))),
                None => {
                    // When nothing has a place, the first thing that is missing is how long all of it is.
                    let about = About::Along(self.shown(v, k, at));
                    (about, length(v, k, from.map(|from| [from, at]), &scale))
                }
            },
        };
        let unread = self.unread.iter().flatten().any(|l| is_about(l, &about, v));
        // Who wants the part with its guesses marked gets this one too, with a mark that says so (#469). A yes to one odd line is not that.
        if unread && !self.file.past_unread {
            return Err(NO_NUMBER.into());
        }
        if let Some(u) = self.can_be_about(&about, v) {
            return Err(format!(
                "the size \"{}\" can be about this, and it could not be used",
                short(&u.text, 40)
            ));
        }
        if let Some(s) = self.reference(&about, v) {
            return Err(format!(
                "this can follow from {}, which is only for reference and could not be used with the other sizes",
                s.name()
            ));
        }
        let mut found = found?;
        if unread && !matches!(found, Lack::Lines(_) | Lack::Round(..)) {
            return Err(NO_NUMBER.into());
        }
        // The one place that says from where a measured value is, whatever it is.
        if let Some(l) = found.measured() {
            l.more = by_other + if unread { UNREAD } else { "" };
        }
        Ok(found)
    }

    /// The scale of a view. In the view of a turned part from its side the diameters run from edge to edge, up and down only.
    pub fn scale(&self, view: usize) -> Scale {
        self.by_sizes(view, |v, sizes, limit| {
            scale_with(v, sizes, stated(self.file), limit)
        })
    }

    /// The same, or that of a view in line with this one, and what to say about that.
    fn scale_or_other(&self, view: usize, open: &Open) -> (Scale, String) {
        let own = self.scale(view);
        let lacks = match (&own, open) {
            // An angle has no scale.
            (_, Open::Point { .. }) => false,
            (Scale::Sure(s), Open::Place { k, .. } | Open::Drill { k, .. }) => !s.runs(*k),
            (own, _) => matches!(own, Scale::Unknown(_)),
        };
        let may = self.file.other_scale && lacks;
        let try_one =
            |from: &Sure, l: &InLine| self.by_sizes(view, |v, all, _| borrowed(v, all, from, l));
        let exact = limit(&self.file.drawing);
        let lent = may.then(|| lent(self.views, view, exact, |w| self.scale(w), try_one));
        lent.flatten().unwrap_or((own, String::new()))
    }

    /// Asks the sizes that can say the scale of this view.
    fn by_sizes<T>(&self, view: usize, ask: impl FnOnce(&View, &[&Given], f64) -> T) -> T {
        let side = self.side.filter(|side| *side == view);
        let across = side.map_or_else(Vec::new, |at| {
            from_edge_to_edge(self.views, at, &self.sizes)
        });
        let sizes: Vec<&Given> = self.sizes.iter().copied().chain(&across).collect();
        ask(&self.views[view], &sizes, limit(&self.file.drawing))
    }

    /// The axis of this place in each view that shows it: depth runs up and down in one view, and from left to right in another.
    fn shown(&self, v: &View, k: usize, at: f64) -> Vec<Run> {
        let long = |v: &View, k: usize| ends(v, k)[1] - ends(v, k)[0];
        let (axis, along) = place_on(v, k, at);
        let all = self.views.iter().flat_map(|w| [(w, 0), (w, 1)]);
        let same = all.filter(|(w, j)| runs(w.role)[*j].0 == axis);
        let run = |(w, j): (&View, usize)| Run {
            k: j,
            ends: ends(w, j),
            // The other view can have another scale.
            at: page_at(w, j, along * long(w, j) / long(v, k)),
        };
        same.map(run).collect()
    }

    /// A size for reference that can say what is missing, a length that ends there before any other. Those that fit the other sizes
    /// are used before anything is taken (plan.rs, reference.rs), so this one did not.
    fn reference(&self, about: &About, v: &View) -> Option<&Given> {
        let is = |s: &&&Given| match s.points[..] {
            [p, q] => s.kind == Kind::Length && is_about(&[p, q], about, v),
            _ => matches!(about, About::Rounds(r) if at_round(circle(&s.points), v, *r)),
        };
        let elsewhere = |s: &&Given| match about {
            About::Along(all) => !all.iter().any(|r| {
                let mut ends = s.points.iter();
                ends.any(|p| near(p[r.k], r.at, 2.0 * SAME))
            }),
            _ => false,
        };
        self.aside.iter().filter(is).copied().min_by_key(elsewhere)
    }

    /// Whether the equal rounds of this size are drawn in lines of two widths.
    fn in_two_widths(&self, v: &View, size: usize) -> bool {
        let its = self.sizes.iter().find(|s| s.size == size);
        let arc = its.and_then(|s| own(v, s));
        arc.is_some_and(|a| in_two_widths(v, a))
    }

    /// The hole that is drawn in the middle of its view, both ways, when the missing place is its own.
    fn in_the_middle(&self, v: &View, k: usize, at: f64) -> Option<usize> {
        let middle = middle(v);
        let is = |s: &&&Given| {
            let one = s.kind == Kind::Diameter && s.count == 1 && s.centered.is_none();
            let arc = own(v, s).filter(|a| one && a.whole() && near(a.centre[k], at, SAME));
            arc.is_some_and(|a| (0..2).all(|j| near(a.centre[j], middle[j], EVEN)))
        };
        self.sizes.iter().find(is).map(|s| s.size)
    }

    /// A size that was seen and could not be used, when it can be the missing one. A number that is larger than the whole view is
    /// neither a place nor a round in it.
    fn can_be_about(&self, about: &About, v: &View) -> Option<&Unusable> {
        let by = mm_per_point(v, &self.sizes);
        let mut all = self.unusable.iter();
        all.find(|u| !too_large(u, v, &self.sizes) && can_be_about(u, about, v, by))
    }
}
