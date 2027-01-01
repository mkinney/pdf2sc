//! Rounds whose size has no place of its own on the drawing: a note about a thread, a diameter or a radius that nobody
//! marked, and TYP, which stands for more rounds than its own. Each goes to the one group of equal rounds without a size
//! that it fits; when none fits or more than one, it is a question. What was taken this way is told as an assumption.
//! Provenance: original code. The scale of the paper only says which round is meant, never how large it is.

use super::alike::{by_typ, can_be_for, in_two_widths, typical};
use super::bolt_circle::Bolt;
use super::given::Sizes;
use super::look_thread::{EITHER, shown_as, with_size};
use super::no_drill::{measured_drill, without_drill};
use super::page::{Arc, P, View, circle, dist, near};
use super::tap_words::is_said_again;
use super::thread_depth::{deep_told, fits_in};
use super::thread_groups::{in_pieces, no_count};
use super::thread_note::Note;
use super::threads::{Tap, Thread, drill_told};
use super::{Given, Res, stop};
use crate::file::Kind;

pub const WHICH_ROUND: &str = "a size that fits more than one group of equal rounds";

/// Points: equal rounds of a view.
pub const EQUAL: f64 = 0.12;

/// How much smaller or larger than it is a round may be drawn, as a share of it: as in measure.rs for a size with its marks.
/// Never a length on the paper, because that is much on the part when the sheet is small.
pub const OFF: f64 = 0.02;
/// Points: what the numbers of the lines are rounded.
pub const ROUNDED: f64 = 0.02;
/// Points: how far apart two places that are one may lie, each of them rounded along x and y.
pub const ONE_PLACE: f64 = 3.0 * ROUNDED;

/// Points: how far the middle, and the radius, of the circle through three marks may be from those of their round.
const MARKED: f64 = 1.0;

/// Equal rounds of one view without a size.
pub(super) struct Open {
    pub view: usize,
    whole: bool,
    /// On the page.
    pub radius: f64,
    pub middles: Vec<P>,
    /// Then TYP does not say that it is for all of them.
    two_widths: bool,
}

/// The arc of a view that a size stands at: the nearest one to its marks, because the two rounds of a thin wall are both near.
pub fn own<'a>(view: &'a View, s: &Given) -> Option<&'a Arc> {
    let (centre, r) = circle(&s.points)?;
    let fits = |a: &&Arc| dist(a.centre, centre) < MARKED && near(a.radius, r, MARKED);
    let off = |a: &Arc| dist(a.centre, centre) + (a.radius - r).abs();
    let all = view.arcs.iter().filter(fits);
    all.min_by(|a, b| off(a).total_cmp(&off(b)))
        .or_else(|| view.only_arc(&s.points))
}

/// Whether the marks of a size do not lie exactly on the round that it stands at, and can be those of this one too.
pub fn can_mean(view: &View, s: &Given, other: &Arc) -> bool {
    let off = |a: &Arc| {
        let each = s
            .points
            .iter()
            .map(|p| (dist(*p, a.centre) - a.radius).abs());
        each.fold(0.0, f64::max)
    };
    // As far as `own` takes a mark, by the middle and by the radius.
    off(other) < 2.0 * MARKED && own(view, s).is_some_and(|its| off(its) > ONE_PLACE)
}

pub fn is_round(s: &Given) -> bool {
    matches!(s.kind, Kind::Diameter | Kind::Radius)
}

/// The middles of the rounds of a view that are like this one.
pub fn equal(view: &View, like: &Arc, free: impl Fn(&Arc) -> bool) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for a in &view.arcs {
        let same = a.whole() == like.whole() && near(a.radius, like.radius, EQUAL);
        if same && free(a) && out.iter().all(|p| dist(*p, a.centre) > 0.3) {
            out.push(a.centre);
        }
    }
    out
}

pub(super) fn open_rounds(views: &[View], sizes: &[Given]) -> Vec<Open> {
    let mut out: Vec<Open> = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let given: Vec<(&Arc, u32)> = sizes
            .iter()
            .filter(|s| is_round(s))
            .filter_map(|s| Some((own(v, s)?, s.count)))
            .collect();
        let free = |a: &Arc| {
            given.iter().all(|(g, count)| {
                let same = can_be_for(v, g, *count, a);
                g.id != a.id && !(same && (*count > 1 || dist(g.centre, a.centre) < 0.3))
            })
        };
        for a in v.arcs.iter().filter(|a| free(a)) {
            let known =
                |o: &Open| o.view == i && o.whole == a.whole() && near(o.radius, a.radius, EQUAL);
            if !out.iter().any(known) {
                out.push(Open {
                    view: i,
                    whole: a.whole(),
                    radius: a.radius,
                    middles: equal(v, a, free),
                    two_widths: in_two_widths(v, a),
                });
            }
        }
    }
    out
}

/// Three points of a round, as a mark on the drawing has them.
pub fn marks(middle: P, radius: f64) -> Vec<P> {
    let at = |t: f64| [middle[0] + radius * t.cos(), middle[1] + radius * t.sin()];
    vec![at(0.3), at(2.4), at(4.5)]
}

fn times(n: usize) -> String {
    format!("{n} {}", if n == 1 { "time" } else { "times" })
}

/// The groups that a round of this many and of this diameter on the part can be. `slack`: how much smaller and larger the
/// drawing may show it, as shares.
pub(super) struct Wanted {
    pub whole: bool,
    pub count: u32,
    pub typical: bool,
    /// The least and the greatest radius in mm.
    pub radius: [f64; 2],
}

pub(super) fn fitting(open: &[Open], want: &Wanted, scale: Option<f64>) -> Vec<usize> {
    let fits = |o: &Open| {
        let all = want.typical && want.count == 1 && !o.two_widths;
        let many = o.middles.len() == want.count as usize || all;
        let size = scale.is_none_or(|by| {
            let slip = ROUNDED * by;
            want.radius[0] - slip <= o.radius * by && o.radius * by <= want.radius[1] + slip
        });
        o.whole == want.whole && many && size
    };
    (0..open.len()).filter(|i| fits(&open[*i])).collect()
}

/// The holes that a note about a thread is for.
pub(super) fn wanted(note: &Note, tap: &Tap) -> Wanted {
    Wanted {
        whole: true,
        count: note.count,
        typical: tap.typical,
        radius: shown_as(tap),
    }
}

/// The hole of a note about a thread, before it has a place.
pub fn tapped(note: &Note, tap: &Tap) -> Given {
    Given {
        value: tap.value(),
        through: tap.through,
        count: note.count,
        typical: tap.typical,
        depth: note.depth.clone(),
        tap: Some(tap.clone()),
        drilled: note.drilled.clone(),
        ..Given::new(note.size, Kind::Diameter)
    }
}

/// Gives the sizes without a place theirs. `scale`: how many mm of the part a point of the page is. In `told` stands what
/// was assumed.
pub fn placed(views: &[View], sizes: &Sizes, scale: Option<f64>) -> Res<(Vec<Given>, Vec<String>)> {
    let mut out = sizes.used.clone();
    let mut told = Vec::new();
    typical(views, &mut out, &mut told);
    let open = open_rounds(views, &out);
    let mut taken: Vec<(usize, usize)> = Vec::new();
    let mut take = |size: usize, name: String, many: usize, found: &[usize], none: &str| match found
    {
        [one] => match taken.iter().find(|t| t.0 == *one) {
            Some((_, other)) => Err(stop(WHICH_ROUND, &format!("{{{other}}} and {name}"))),
            None => {
                taken.push((*one, size));
                Ok(*one)
            }
        },
        [] => Err(stop(none, &format!("{name}, {}", times(many)))),
        _ => Err(stop(WHICH_ROUND, &format!("{name}, {}", times(many)))),
    };
    for s in out
        .iter_mut()
        .filter(|s| is_round(s) && s.points.is_empty())
    {
        let none = "a size without a place on the drawing";
        if s.bolt.is_some_and(Bolt::is_circle) {
            return Err(stop(none, &s.name()));
        }
        let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
        let want = Wanted {
            whole: s.kind == Kind::Diameter,
            count: s.count,
            typical: s.typical,
            radius: [1.0 - OFF, 1.0 + OFF].map(|share| share * by * s.value),
        };
        let found = fitting(&open, &want, scale.or_else(|| sizes.scale()));
        let o = &open[take(s.size, s.name(), s.count as usize, &found, none)?];
        s.points = marks(o.middles[0], o.radius);
        s.count = o.middles.len() as u32;
        let what = if s.count > 1 { "rounds" } else { "round" };
        told.push(format!(
            "{} has no place on the drawing and belongs to the only {what} that it fits",
            s.name()
        ));
    }
    for note in &sizes.threads {
        if let Thread::Hole(tap) = &note.thread
            && is_said_again(note, &sizes.threads)
            && fitting(&open, &wanted(note, tap), scale).len() == 1
        {
            continue; // The hole has the other note.
        }
        in_pieces(views, &open, note, &out, scale)?;
        no_count(views, &open, note, &sizes.threads, &out, scale)?;
        if let Thread::NoDrill(tap) = &note.thread
            && let Some(text) = measured_drill(views, note, tap, &mut out)?
        {
            told.extend(text);
            continue;
        }
        // A thread at holes that have their size, or on a part without holes, stays a note.
        if !open.iter().any(|o| o.whole) {
            if let Thread::Hole(tap) = &note.thread
                && let Some(s) = with_size(&out, note, tap)
            {
                fits_in(note, s)?;
            }
            continue;
        }
        let name = format!("{{{}}}", note.size);
        let tap = match &note.thread {
            Thread::Outside(_) => continue,
            Thread::Open(rule, word) => return Err(stop(rule, &format!("{word}, {name}"))),
            Thread::NoDrill(tap) => {
                let its = fitting(&open, &wanted(note, tap), scale);
                let alone = its.len() == 1 && with_size(&out, note, tap).is_none();
                let one = its.first().filter(|_| alone).map(|i| &open[*i]);
                let one = one.map(|o| (o.view, o.middles[0], o.radius));
                return Err(without_drill(views, note, tap, one, scale));
            }
            Thread::Hole(tap) => tap,
        };
        if !note.confirmed {
            return Err(stop("a size that nobody has confirmed", &name));
        }
        let mut hole = tapped(note, tap);
        hole.noted = sizes.noted && hole.depth.is_none();
        let found = fitting(&open, &wanted(note, tap), scale);
        if let Some(s) = with_size(&out, note, tap) {
            if found.is_empty() {
                fits_in(note, s)?;
                continue; // The note is the one of that hole.
            }
            return Err(stop(EITHER, &format!("{name}, {}", s.name())));
        }
        let none = "a thread that fits no group of equal holes";
        let o = &open[take(note.size, name, note.count as usize, &found, none)?];
        hole.points = marks(o.middles[0], o.radius);
        hole.count = o.middles.len() as u32;
        if note.counted {
            told.push(format!(
                "{} counts for {} holes, because the text of its note says so",
                hole.name(),
                note.count
            ));
        }
        if hole.count > note.count {
            told.push(by_typ(&hole.name(), hole.count as usize));
        }
        told.extend(drill_told(tap, &hole));
        told.extend(deep_told(note, &hole));
        out.push(hole);
    }
    Ok((out, told))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn round(x: f64, radius: f64) -> Arc {
        Arc {
            centre: [x, 0.0],
            radius,
            from: 0.0,
            sweep: TAU,
            id: 0,
            other: None,
        }
    }

    fn view(rounds: &[Arc]) -> View {
        View::new(vec![([-50.0, -50.0], [500.0, 50.0])], rounds)
    }

    fn hole(size: usize, value: f64, count: u32) -> Given {
        Given {
            value,
            through: true,
            count,
            ..Given::new(size, Kind::Diameter)
        }
    }

    fn sizes(used: Vec<Given>) -> Sizes {
        Sizes {
            used,
            ..Sizes::default()
        }
    }

    #[test]
    fn a_round_that_fits_one_place_finds_it_and_says_so() {
        let views = [view(&[
            round(0.0, 5.0),
            round(100.0, 8.0),
            round(200.0, 8.0),
        ])];
        let (got, told) = placed(&views, &sizes(vec![hole(0, 16.0, 2)]), None).unwrap();
        assert_eq!(circle(&got[0].points).unwrap().1.round(), 8.0);
        assert!(told[0].contains("{0} has no place"), "{told:?}");
        // Two of the same size: only the scale tells which one is meant.
        let two = [view(&[round(0.0, 5.0), round(100.0, 8.0)])];
        let one = sizes(vec![hole(0, 16.0, 1)]);
        assert!(
            placed(&two, &one, None)
                .unwrap_err()
                .rule
                .contains("more than one")
        );
        let (got, _) = placed(&two, &one, Some(1.0)).unwrap();
        assert_eq!(circle(&got[0].points).unwrap().0[0].round(), 100.0);
        assert!(
            placed(&two, &one, Some(3.0))
                .unwrap_err()
                .rule
                .contains("without a place")
        );
    }

    #[test]
    fn two_sizes_never_share_one_round() {
        let views = [view(&[round(0.0, 5.0)])];
        let both = sizes(vec![hole(0, 10.0, 1), hole(1, 10.1, 1)]);
        let why = placed(&views, &both, Some(1.0)).unwrap_err();
        assert_eq!(why.about, "{0} and {1}");
    }

    #[test]
    fn typ_counts_for_the_equal_rounds_without_a_size() {
        let views = [view(&[
            round(0.0, 8.0),
            round(100.0, 8.0),
            round(200.0, 8.0),
        ])];
        let mut typ = hole(0, 16.0, 1);
        (typ.typical, typ.points) = (true, marks([0.0, 0.0], 8.0));
        let mut own = hole(1, 16.1, 1);
        own.points = marks([200.0, 0.0], 8.0);
        let (got, told) = placed(&views, &sizes(vec![typ, own]), None).unwrap();
        assert_eq!((got[0].count, got[1].count), (2, 1));
        assert!(told[0].contains("counts for 2 equal rounds"));
    }
}
