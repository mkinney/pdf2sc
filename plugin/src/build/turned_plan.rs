//! The part of the plan that is about a turned part alone: its round edges and the cuts across it are taken out of the views, it is
//! turned, and they are put back.
//! Provenance: original code.

use super::axis_holes::side_of;
use super::chamfers::Chamfers;
use super::cross_cuts::{CrossCuts, NO_CUT};
use super::diameters::threads_inside;
use super::given::{Sizes, Turn};
use super::lack::with_lack;
use super::page::{Group, Role, View};
use super::round_edges::RoundEdges;
use super::sheet::Section;
use super::sides::toward;
use super::sink_cuts::turned_sinks;
use super::turned::{hatching, turned_roles};
use super::{Draft, Given, Res, Stop, stop};
use crate::file::File;

/// What was taken out of the views.
pub struct Body {
    rounds: RoundEdges,
    cuts: Option<CrossCuts>,
    /// The views with round edges, and without the cuts.
    pub drawn: Vec<View>,
}

/// What the plan knows so far.
pub struct Known<'a> {
    pub file: &'a File,
    pub turn: &'a Turn,
    pub groups: &'a [Group],
    pub edges: &'a Chamfers,
    /// How many mm of the part a point of the page is.
    pub by: Option<f64>,
    /// In first-angle projection.
    pub first: bool,
}

impl Body {
    /// With `all.across` a cut across the axis has to be there: else it would be the same part again. `read`: the views are read in
    /// another way (turned_reading.rs), and nobody has looked at cuts across those yet.
    pub fn taken(views: &mut Vec<View>, all: &Sizes, file: &File, read: bool) -> Res<Self> {
        let mut cuts = None;
        if all.across {
            cuts = CrossCuts::taken(views, &all.used).filter(|_| file.plate.is_none() && !read);
            if cuts.is_none() {
                return Err(stop(NO_CUT, ""));
            }
        }
        let (rounds, drawn) = RoundEdges::taken(views, &all.used, file.plate.is_some());
        Ok(Body {
            rounds,
            cuts,
            drawn,
        })
    }

    /// The number of the view from the side of a turned part. What the person calls a flat plate is none, though one without holes
    /// looks like it. A part whose cuts were taken out has to be one.
    pub fn side(&self, views: &[View], all: &Sizes, file: &File) -> Res<Option<usize>> {
        let side = side_of(views, all.beside_axis)?.filter(|_| file.plate.is_none());
        match &self.cuts {
            Some(cuts) if side != Some(cuts.side) => Err(stop(NO_CUT, "")),
            _ => Ok(side),
        }
    }

    /// The turned part, whose view from the side has the number `i`. `views`, `sizes`: afterwards they are whole again. `hint`: what else
    /// there is to say to a question.
    pub fn turned(
        &mut self,
        known: &Known,
        (views, i): (&mut Vec<View>, usize),
        (all, sizes): (&Sizes, &mut Vec<Given>),
        assumed: &mut Vec<String>,
        hint: impl Fn(Stop) -> Stop,
    ) -> Res<(Draft, Option<Section>)> {
        let Known {
            file, turn, groups, ..
        } = *known;
        turned_roles(views, i, known.first);
        if let Some(s) = sizes.iter().find(|s| s.points.is_empty()) {
            return Err(stop("a size without a place on the drawing", &s.name()));
        }
        let lacks = |why, views: &[View]| with_lack(why, file, turn, views, all, Some(i));
        let mut notes = all.threads.clone();
        let mut cut = None;
        if let Some(cuts) = &mut self.cuts {
            cuts.roles(views, known.first);
            cuts.taps(&mut notes, known.by, sizes, assumed)?;
            let sized = cuts.sized(sizes);
            let sized = sized.map_err(|why| lacks(why, &cuts.drawn))?;
            cut = Some((&*cuts, sized));
        }
        let sized = self.rounds.sized(&self.drawn, sizes, assumed);
        let (bends, radii) = sized.map_err(|why| lacks(why, &self.drawn))?;
        let (axis, sign) = toward(Role::Front);
        let section = (hatching(groups, &views[i]) > 0).then_some(Section {
            view: i,
            axis,
            sign,
            at: 0.0,
        });
        threads_inside(&notes, views, i, known.by, sizes, assumed)?;
        let edges = (known.edges.edges.as_slice(), &all.angles, bends.as_slice());
        let draft = super::axis_holes::turned_with_holes(groups, views, i, sizes, edges);
        let mut draft = draft.map_err(|why| lacks(hint(why), views))?;
        if let Some((cuts, sized)) = cut {
            let done = cuts.cut((groups, views), &sized, sizes, &mut draft);
            done.map_err(|why| lacks(why, &cuts.drawn))?;
            sizes.extend(sized.used);
        }
        let drawn = (groups, views.as_slice(), i);
        turned_sinks(drawn, known.edges, sizes, &mut draft)
            .map_err(|why| lacks(hint(why), views))?;
        sizes.extend(radii);
        self.rounds.restored(views, &self.drawn);
        if let Some(cuts) = &self.cuts {
            views.clone_from(&cuts.drawn);
        }
        Ok((draft, section))
    }
}
