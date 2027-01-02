//! What the built part is compared with: the lines of the views as the drawing has them, and the marks of its
//! sizes. Kept small, because a plugin may keep only 64 KiB between two clicks.
//! Provenance: original code, the same rules as tools/roundtrip/looks.py of this repository.

use super::Given;
use super::axes::{compare, middle_of};
use super::axis_holes::is_at_a_hole;
use super::beyond::Across;
use super::bolt_circle::Bolt;
use super::diagonal::{aslant, each_way, holes};
use super::look_middle::usual;
use super::look_thread::{Threaded, threaded};
use super::page::{Arc, Group, Line, P, Role, View, circle, dist, near};
use super::rims::before_the_bites;
use crate::file::Kind;
use serde::{Deserialize, Serialize};

/// Straight and round lines in points of the page.
#[derive(Default, Clone)]
pub struct Lines {
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
}

/// The same, in hundredths of a point, and the angles in 1/100,000: for the record between two clicks.
type Small = (Vec<[i64; 4]>, Vec<[i64; 5]>);

fn hundredths(x: f64) -> i64 {
    (x * 100.0).round() as i64
}

fn fine(x: f64) -> i64 {
    (x * 1e5).round() as i64
}

impl Serialize for Lines {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let lines = self.lines.iter();
        let lines = lines.map(|(a, b)| [a[0], a[1], b[0], b[1]].map(hundredths));
        let arcs = self.arcs.iter().map(|c| {
            let [x, y, r] = [c.centre[0], c.centre[1], c.radius].map(hundredths);
            [x, y, r, fine(c.from), fine(c.sweep)]
        });
        let small: Small = (lines.collect(), arcs.collect());
        small.serialize(s)
    }
}

impl<'de> Deserialize<'de> for Lines {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let (lines, arcs) = Small::deserialize(d)?;
        let places = lines.into_iter().map(|l| l.map(|n| n as f64 / 100.0));
        let arcs = arcs
            .into_iter()
            .enumerate()
            .map(|(id, [x, y, r, from, sweep])| Arc {
                centre: [x as f64 / 100.0, y as f64 / 100.0],
                radius: r as f64 / 100.0,
                from: from as f64 / 1e5,
                sweep: sweep as f64 / 1e5,
                id,
                other: None,
            });
        Ok(Lines {
            lines: places.map(|[x, y, u, v]| ([x, y], [u, v])).collect(),
            arcs: arcs.collect(),
        })
    }
}

/// One view of the sheet.
#[derive(Serialize, Deserialize, Clone)]
pub struct Shown {
    /// The number of its side, as in `ROLES`.
    side: u8,
    /// Left, top, right, bottom.
    pub bounds: [f64; 4],
    pub seen: Lines,
    pub hidden: Lines,
    pub middles: Lines,
}

const ROLES: [Role; 5] = [
    Role::Front,
    Role::Above,
    Role::Right,
    Role::Left,
    Role::Below,
];

impl Shown {
    /// The view with no lines in it: its side and where it stands.
    pub fn view(&self) -> View {
        let [x0, y0, x1, y1] = self.bounds;
        let mut view = View::new(vec![([x0, y0], [x1, y1])], &[]);
        view.role = ROLES[usize::from(self.side).min(4)];
        view
    }
}

/// A size and its marks.
#[derive(Serialize, Deserialize, Clone)]
pub enum Marked {
    /// Along the paper's x or y: which size, how long in mm, and its two ends.
    Length(usize, f64, usize, [f64; 2]),
    /// Which size, its radius in mm, and its middle and radius on the page.
    Round(usize, f64, P, f64),
    /// Which size, and how thick the part is towards the eye, in mm: no view shows it.
    Thick(usize, f64),
    /// A hole seen only from the side: which size, its radius in mm, and `(view, across_k, middle)`.
    Side(usize, f64, Vec<(usize, usize, f64)>),
    /// The circle through the middles of holes: which size, and its radius in mm (bolt_circle.rs).
    Pitch(usize, f64),
}

/// A length as the drawing has it: which size, how long in mm, along the paper's x or y, and its two ends.
pub type Length = (usize, f64, usize, [f64; 2]);

/// The view that is a section: what stands on the side of the eye, from `at` on along the axis, is cut away in it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub view: usize,
    pub axis: usize,
    pub sign: f64,
    /// In mm.
    pub at: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Sheet {
    pub views: Vec<Shown>,
    pub sizes: Vec<Marked>,
    /// The side view of a turned part.
    pub side: Option<usize>,
    pub section: Option<Section>,
    /// A view is hatched as a section, also when nothing shows where it is cut.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
    pub threads: Vec<Threaded>,
    /// Floors that no view shows and that the person is asked about (bites.rs): the axis, and how far along it on the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asked: Vec<(usize, f64)>,
    /// Floors of holes whose note says how deep they are, as above (#374).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub noted: Vec<(usize, f64)>,
    /// How far a length can be off by its last decimal, in mm, by its number in the file (rounded.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rounded: Vec<(usize, f64)>,
    /// How far each number can be off by its rounding, in mm, when that can be seen on the page (look_rounded.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prints: Vec<(usize, f64)>,
    /// How far a middle line goes on past its round (look_middle.rs).
    #[serde(default = "usual")]
    pub beyond: f64,
    /// It is not to scale and says so, and its sizes do not fit its lines: these are no witness (not_to_scale.rs).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_witness: bool,
    /// The views with a middle line through their middle, and the paper's way across it: a size can end there (middle_line.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evens: Vec<(usize, usize)>,
    /// The lengths from a line where the part has nothing, as the drawing has them: in `sizes` stands what each is compared by (axes.rs).
    #[serde(skip)]
    pub from_axis: Vec<Length>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub across: Vec<Across>,
}

impl Marked {
    pub fn size(&self) -> usize {
        match self {
            Marked::Length(size, ..)
            | Marked::Round(size, ..)
            | Marked::Thick(size, _)
            | Marked::Side(size, ..)
            | Marked::Pitch(size, _) => *size,
        }
    }

    fn length(&self) -> Option<Length> {
        match *self {
            Marked::Length(size, mm, k, ends) => Some((size, mm, k, ends)),
            _ => None,
        }
    }
}

impl Sheet {
    /// The lengths as the drawing has them, also those from an axis.
    pub fn lengths(&self) -> impl Iterator<Item = Length> {
        let all = self.sizes.iter().filter_map(Marked::length);
        all.map(|l| self.by_axis(l.0).unwrap_or(l))
    }

    /// The length from an axis that this size is on the drawing. None: it is none, or it is compared as it stands there.
    pub fn by_axis(&self, size: usize) -> Option<Length> {
        self.from_axis.iter().find(|l| l.0 == size).copied()
    }

    pub fn slack(&self, size: usize) -> f64 {
        let its = self.rounded.iter().find(|r| r.0 == size);
        its.map_or(0.0, |r| r.1)
    }

    pub fn new(
        groups: &[Group],
        views: Vec<View>,
        sizes: &[Given],
        side: Option<usize>,
        section: Option<Section>,
    ) -> Self {
        // Above or below the view of an end stands a diameter that is measured across the page (unseen.rs).
        let whole = before_the_bites(&views).map_or_else(|| views.clone(), |w| w.0);
        let middle = side.and_then(|i| whole.get(i)).map(|v| (v.y0 + v.y1) / 2.0);
        let level = |y: f64| middle.filter(|m| !near(*m, y, 1.0)).unwrap_or(y);
        let along_axis = |s: &Given| side.is_some() && s.tap.is_none() && !is_at_a_hole(&whole, s);
        let marked = |s: &Given| match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => {
                let k = usize::from(!near(p[1], q[1], 0.3));
                Some(Marked::Length(s.size, s.value, k, [p[k], q[k]]))
            }
            (kind, points) => {
                let (c, r) = circle(points)?;
                Some(match kind {
                    _ if s.bolt.is_some_and(Bolt::is_circle) => {
                        Marked::Pitch(s.size, s.value * 0.5)
                    }
                    // On a turned part it is as good at the side view, from one side of it to the other.
                    Kind::Diameter if along_axis(s) => {
                        let y = level(c[1]);
                        Marked::Length(s.size, s.value, 1, [y - r, y + r])
                    }
                    Kind::Diameter => Marked::Round(s.size, s.value * 0.5, c, r),
                    _ => Marked::Round(s.size, s.value, c, r),
                })
            }
        };
        // A slanted one is looked for both ways.
        let all = |s: &Given| match holes(&views, s) {
            Some((_, [a, b])) => {
                let way = |k: usize| Marked::Length(s.size, each_way(s), k, [a[k], b[k]]);
                vec![way(0), way(1)]
            }
            None if aslant(s).is_some() => Vec::new(),
            None => marked(s).into_iter().collect(),
        };
        let mut marks: Vec<Marked> = sizes.iter().flat_map(all).collect();
        let before: Vec<Option<Length>> = marks.iter().map(Marked::length).collect();
        compare(&views, &mut marks);
        let both = before.into_iter().zip(&marks);
        let from_axis = both.filter(|(b, m)| *b != m.length());
        let from_axis = from_axis.filter_map(|(b, _)| b).collect();
        let ways = (0..views.len()).flat_map(|i| [(i, 0), (i, 1)]);
        let evens = ways.filter(|(i, k)| middle_of(&views[*i], *k, section.is_some()).is_some());
        Sheet {
            evens: evens.collect(),
            from_axis,
            sizes: marks,
            threads: threaded(&views, sizes),
            views: views.iter().map(|v| shown(groups, v)).collect(),
            side,
            section,
            cut: section.is_some(),
            asked: Vec::new(),
            noted: Vec::new(),
            rounded: Vec::new(),
            prints: super::look_rounded::prints(sizes),
            beyond: usual(),
            no_witness: false,
            across: Vec::new(),
        }
    }

    pub(super) fn with_side_holes(
        &mut self,
        holes: &[super::side_holes::SideHole],
        sizes: &[Given],
    ) {
        if holes.is_empty() {
            return;
        }
        let mut by_size: Vec<usize> = holes.iter().map(|h| h.size).collect();
        by_size.sort_unstable();
        by_size.dedup();
        self.sizes.retain(|m| !by_size.contains(&m.size()));
        for size in by_size {
            let Some(s) = sizes.iter().find(|s| s.size == size) else {
                continue;
            };
            let sides: Vec<(usize, usize, f64)> = holes
                .iter()
                .filter(|h| h.size == size)
                .flat_map(|h| h.sides.iter().map(|sw| (sw.view, sw.across_k, sw.middle)))
                .collect();
            self.sizes.push(Marked::Side(size, s.value * 0.5, sides));
        }
        self.threads
            .extend(super::side_drill::threaded(holes, sizes));
    }
}

fn shown(groups: &[Group], v: &View) -> Shown {
    let (mut hidden, mut middles) = (Lines::default(), Lines::default());
    for group in groups.iter().filter(|g| g.dash) {
        let into = if group.chain {
            &mut middles
        } else {
            &mut hidden
        };
        let mine = |(a, b): &&Line| v.holds(a) && v.holds(b) && dist(*a, *b) > 0.05;
        into.lines.extend(group.lines.iter().filter(mine));
        into.arcs
            .extend(group.arcs.iter().filter(|c| v.holds(&c.centre)));
    }
    let long = |(a, b): &&Line| dist(*a, *b) > 0.05;
    let role = ROLES.iter().position(|r| *r == v.role).unwrap_or(0);
    Shown {
        side: role as u8,
        bounds: [v.x0, v.y0, v.x1, v.y1],
        seen: Lines {
            lines: v.lines.iter().filter(long).copied().collect(),
            arcs: v.arcs.clone(),
        },
        hidden,
        middles,
    }
}
