//! Holes that stand evenly on a circle about the axis of a turned part (#301): `6X Ø.18 EQ SP ON Ø1.10 B.C.`, or a diameter at the
//! dash-dot circle through their middles. That circle is no edge of the part: its size says where the holes are. The one in the words
//! beside a hole becomes a size of its own behind those of the file, so that it is a parameter that a person can correct.
//! Provenance: original code; plane geometry. The rule is docs/decisions/301-bolt-circle.md.

use super::apart::apart;
use super::axis_holes::{is_at, outside, without};
use super::given::pieces;
use super::no_round::NO_ROUND;
use super::num::Num;
use super::page::{Arc, Group, P, View, circle, dist, near};
use super::places::{AGREE, NO_SIZE};
use super::unplaced::{EQUAL, marks, own};
use super::{Given, Res, stop};
use crate::file::{Dimension, File, Kind, New};
use crate::number::decimal_of;

/// How many a size counts, and how many there are.
pub const COUNTS: &str = "a round size that counts more or fewer rounds than the view shows";
pub const NOT_EVEN: &str = "holes around the axis that are not drawn evenly";
/// How a text of `assumed` about such holes ends.
pub const AS_IT_IS_DRAWN: &str = "no text says at which angles they stand";

/// Points: the middle of a hole lies so near to its true place on the circle, and the marks of a size to its circle.
const SLIP: f64 = 0.3;
const MARK: f64 = 1.0;

/// What a diameter has to do with a bolt circle, by the words beside it or by the line at its marks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bolt {
    /// It is the one of the circle through the middles. `even`: a word says that the holes on it are equally spaced.
    Circle { even: bool },
    /// It is the one of the holes.
    Holes { even: bool },
}

impl Bolt {
    pub fn is_circle(self) -> bool {
        matches!(self, Bolt::Circle { .. })
    }

    fn is_even(self) -> bool {
        let (Bolt::Circle { even } | Bolt::Holes { even }) = self;
        even
    }
}

#[derive(Default, Debug, PartialEq)]
struct Said {
    even: bool,
    circle: bool,
    /// The number of the circle.
    wide: Option<String>,
}

/// What the words beside a diameter say of a bolt circle. None when one of them is about something else, or when nothing is said.
fn said(words: &str) -> Option<Said> {
    let mut out = Said::default();
    let (mut equally, mut bolt) = (false, false);
    let all = pieces(words).map(|w| w.trim_end_matches('.').to_uppercase());
    let all: Vec<String> = all.filter(|w| !w.is_empty()).collect();
    for (i, word) in all.iter().enumerate() {
        match word.as_str() {
            "ON" | "A" | "HOLE" | "HOLES" | "THRU" | "THROUGH" | "ALL" | "DIA" | "Ø" => {}
            "EQ" | "EQUALLY" | "EVENLY" => equally = true,
            "SP" | "SPACED" if equally => out.even = true,
            "EQ.SP" | "EQSP" => (equally, out.even) = (true, true),
            "BC" | "B.C" => out.circle = true,
            "BOLT" => bolt = true,
            "CIRCLE" if bolt => out.circle = true,
            number => {
                // HOLES 6 EQ SP B.C.: a number alone can be how many there are. In DIA 6 HOLES the DIA is that of the hole.
                let before = i.checked_sub(1).map_or("", |i| all[i].as_str());
                let after = all.get(i + 1).map_or("", String::as_str);
                let is_wide = number.starts_with('Ø')
                    || ["ON", "A", "DIA", "Ø"].contains(&before)
                        && !["HOLE", "HOLES"].contains(&after)
                    || ["DIA", "Ø"].contains(&after);
                let number = number.trim_start_matches('Ø');
                decimal_of(number).filter(|_| is_wide)?;
                if out.wide.replace(number.into()).is_some() {
                    return None;
                }
            }
        }
    }
    // Each half of what is said needs its other one.
    let whole = equally == out.even && (out.circle || !bolt && out.wide.is_none());
    (whole && (out.even || out.circle)).then_some(out)
}

/// Puts the circles that the words beside holes give behind the sizes of the file.
pub fn own_sizes(file: &mut File) {
    let new = |d: &Dimension| {
        let words = d.words.as_deref().filter(|_| d.kind == Kind::Diameter)?;
        let wide = said(words)?.wide?;
        Some(Dimension {
            id: format!("{}-circle", d.id),
            key: d.key.as_ref().map(|k| format!("{k}-circle")),
            name: None,
            text: Some(format!("Ø{wide}")),
            value: decimal_of(&wide),
            words: New::says("B.C.".into()),
            belongs_to: New::says(d.id.clone()),
            tolerance: None,
            role: None,
            count: 1.0,
            points: Vec::new(),
            confidence: None,
            other_readings: Vec::new(),
            corrected_from: None,
            in_the_middle: false,
            of_thread: true,
            ..d.clone()
        })
    };
    let all: Vec<Dimension> = file.dimensions.iter().filter_map(new).collect();
    let room = crate::MAX_ROWS.saturating_sub(file.dimensions.len());
    file.dimensions.extend(all.into_iter().take(room));
}

/// Says of each diameter what the words beside it make it. The words stay: only the builder of turned parts goes by them.
pub fn by_words(sizes: &mut [Given]) {
    for s in sizes.iter_mut().filter(|s| s.kind == Kind::Diameter) {
        let one = s.count == 1;
        s.bolt = s.other.as_deref().and_then(said).map(|said| {
            let even = said.even;
            // One hole is not equally spaced: `Ø68 EQ SP B.C.` is the circle, and `4X Ø9 EQ SP B.C.` are the holes.
            if said.wide.is_none() && said.circle && (one || !even) {
                Bolt::Circle { even }
            } else {
                Bolt::Holes { even }
            }
        });
    }
}

/// Whether a diameter stands at a dash-dot circle about the axis, and at no edge.
fn at_a_middle_line(views: &[View], groups: &[Group], s: &Given) -> bool {
    let Some((c, r)) = circle(&s.points).filter(|_| s.kind == Kind::Diameter) else {
        return false;
    };
    let is = |a: &Arc| dist(a.centre, c) < MARK && near(a.radius, r, MARK);
    let chain = groups.iter().filter(|g| g.chain).flat_map(|g| &g.arcs);
    let about_axis = views.iter().filter_map(outside);
    let mut about_axis = about_axis.filter(|o| dist(o.centre, c) < MARK && r < o.radius);
    chain.into_iter().any(is)
        && about_axis.next().is_some()
        && views.iter().all(|v| own(v, s).is_none())
}

/// The sizes as the builder of turned parts takes them: the words that it goes by are gone, and a circle has its place, which the
/// one from the words beside a hole does not have. Returns what is told about that.
pub fn ready(views: &[View], groups: &[Group], sizes: &mut [Given]) -> Vec<String> {
    let beside = without(views).1;
    let mut told = Vec::new();
    let from_words = |s: &Given| s.other.as_deref().and_then(said).and_then(|s| s.wide);
    let given = sizes.iter().any(|s| from_words(s).is_some());
    for s in sizes {
        match s.bolt {
            Some(_) => s.other = None,
            None if s.count == 1 && at_a_middle_line(views, groups, s) => {
                s.bolt = Some(Bolt::Circle { even: false });
            }
            None => continue,
        }
        if !s.bolt.is_some_and(Bolt::is_circle) || !s.points.is_empty() {
            continue;
        }
        // Only when all holes are equally far from the axis is there one circle that it can be.
        let far = |(n, a): &(usize, Arc)| {
            let axis = outside(&views[*n])?.centre;
            Some((axis, dist(axis, a.centre)))
        };
        let mut all = beside.iter().filter_map(far);
        let Some((axis, off)) = all.next() else {
            continue;
        };
        if all.all(|(_, o)| near(o, off, SLIP)) {
            s.points = marks(axis, off);
            if !given {
                told.push(format!(
                    "{} has no place on the drawing and belongs to the only circle of holes",
                    s.name()
                ));
            }
        }
    }
    told
}

/// Equal holes around the axis.
pub struct Ring {
    pub view: usize,
    pub given: Given,
    pub circle: Given,
    /// Each with how far it is from the axis on the paper: to the right, and up.
    pub holes: Vec<(Arc, [Num; 2])>,
    pub told: Option<String>,
}

/// The rings of the views, with their sizes, taken out of what was `found` and of the sizes.
pub fn rings(
    views: &[View],
    found: &mut Vec<(usize, Arc)>,
    sizes: &mut Vec<Given>,
) -> Res<Vec<Ring>> {
    let is_circle = |s: &mut Given| s.bolt.is_some_and(Bolt::is_circle);
    let circles: Vec<Given> = sizes.extract_if(.., is_circle).collect();
    let marked = |s: &Given, a: &Arc| circle(&s.points).is_some_and(|(c, r)| is_at(a, c, r));
    let many = |s: &mut Given| {
        s.kind == Kind::Diameter && s.count > 1 && found.iter().any(|(_, a)| marked(s, a))
    };
    // Without a circle there is none of this here.
    let holes: Vec<Given> = if circles.is_empty() {
        Vec::new()
    } else {
        sizes.extract_if(.., many).collect()
    };
    let (mut out, mut used) = (Vec::new(), vec![false; circles.len()]);
    for given in holes {
        let Some(&(view, one)) = found.iter().find(|(_, a)| marked(&given, a)) else {
            return Err(stop("two sizes for one round", &given.name()));
        };
        let axis = outside(&views[view]).map_or(one.centre, |c| c.centre);
        let off = dist(one.centre, axis);
        let same = |(v, a): &mut (usize, Arc)| {
            *v == view && near(a.radius, one.radius, EQUAL) && near(dist(a.centre, axis), off, SLIP)
        };
        let mine: Vec<Arc> = found.extract_if(.., same).map(|f| f.1).collect();
        if mine.len() != given.count as usize {
            let about = format!(
                "{}: {} times, and {} in {}",
                given.name(),
                given.count,
                mine.len(),
                views[view].called()
            );
            return Err(stop(COUNTS, &about));
        }
        let mut its = None::<&Given>;
        for (c, used) in circles.iter().zip(&mut used) {
            let here =
                circle(&c.points).is_some_and(|(m, r)| dist(m, axis) < MARK && near(r, off, MARK));
            if !here {
                continue;
            }
            if let Some(other) = its
                && (other.value - c.value).abs() > AGREE
            {
                return Err(apart(&other.num().sub(&c.num())));
            }
            (*used, its) = (true, its.or(Some(c)));
        }
        let Some(its) = its else {
            let about = format!("the circle on which the holes {} stand", given.name());
            return Err(stop(NO_SIZE, &about));
        };
        let (places, told) = evenly(&given, its, axis, &mine)?;
        out.push(Ring {
            view,
            circle: its.clone(),
            holes: mine.into_iter().zip(places).collect(),
            told,
            given,
        });
    }
    match circles.iter().zip(used).find(|(_, used)| !used) {
        Some((c, _)) => Err(stop(NO_ROUND, &c.name())),
        None => Ok(out),
    }
}

/// So far along a way that lies at this angle to the radius.
fn along(radius: &Num, what: &str, degrees: f64) -> Num {
    let turn = degrees.to_radians();
    let share = if what == "cos" {
        turn.cos()
    } else {
        turn.sin()
    };
    let plain = [0.0, 0.5, -0.5, 1.0, -1.0];
    match plain.into_iter().find(|p| near(*p, share, 1e-9)) {
        Some(0.0) => Num::zero(),
        Some(by) => radius.times(by),
        None => {
            let degrees = crate::measure::tidy(degrees, 9);
            radius.by(&format!("* {what}({degrees} deg)"), share)
        }
    }
}

/// The true places of holes that stand evenly around the axis. The first one stands on one of the two middle lines of the view, or
/// these lines run between two holes: any other angle is a question. The page only says which of them it is.
fn evenly(
    given: &Given,
    circle: &Given,
    axis: P,
    holes: &[Arc],
) -> Res<(Vec<[Num; 2]>, Option<String>)> {
    let step = 360.0 / holes.len() as f64;
    // Up is where the page's y is small.
    let angle = |a: &Arc| {
        let (x, y) = (a.centre[0] - axis[0], axis[1] - a.centre[1]);
        (y.atan2(x).to_degrees(), x.hypot(y))
    };
    let from = |start: f64| -> Option<Vec<f64>> {
        let mut seats = vec![false; holes.len()];
        let mut out = Vec::new();
        for hole in holes {
            let (at, far) = angle(hole);
            let seat = ((at - start) / step).round();
            let true_one = start + seat * step;
            let seat = seat.rem_euclid(holes.len() as f64) as usize;
            let near = (at - true_one).to_radians().abs() * far < SLIP;
            if !near || std::mem::replace(seats.get_mut(seat)?, true) {
                return None;
            }
            out.push(true_one.rem_euclid(360.0));
        }
        Some(out)
    };
    let starts = [0.0, 90.0, step / 2.0, 90.0 + step / 2.0];
    let found = starts.iter().enumerate();
    let found = found.filter_map(|(i, start)| Some((i, from(*start)?)));
    let Some((which, angles)) = found.into_iter().next() else {
        return Err(stop(NOT_EVEN, &given.name()));
    };
    let on_lines = |a: &f64| near((a / 90.0).round() * 90.0, *a, 1e-6);
    let even = [given, circle]
        .iter()
        .any(|s| s.bolt.is_some_and(Bolt::is_even));
    // A hole at a middle line is there, as one at the height of the axis is (axis_holes.rs).
    let clear = angles.iter().all(on_lines) || even && which < 2;
    let told = (!clear).then(|| {
        format!(
            "the hole {} is there {} times, evenly around the axis as it is drawn: {AS_IT_IS_DRAWN}",
            given.name(),
            holes.len()
        )
    });
    let radius = circle.num().times(0.5);
    let place = |a: f64| [along(&radius, "cos", a), along(&radius, "sin", a)];
    Ok((angles.into_iter().map(place).collect(), told))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_beside_holes_say_their_circle_or_nothing() {
        let all = "EQ SP ON Ø1.10 B.C. = even circle 1.10
            EQ. SP. ON A Ø68 BC = even circle 68
            EQUALLY SPACED ON 68 DIA BOLT CIRCLE = even circle 68
            HOLES EQ SP = even
            B.C. = circle
            BOLT CIRCLE = circle
            ON Ø68 B.C. = circle 68
            EQ SP ON 68 B.C. = even circle 68
            EQ SP ON A 68 B.C. = even circle 68
            EQ SP DIA 68 B.C. = even circle 68
            THRU EQ SP = even";
        for line in all.lines() {
            let (words, right) = line.trim().split_once(" = ").unwrap();
            let s = said(words).unwrap_or_default();
            let text = [(s.even, "even"), (s.circle, "circle")];
            let mut text: Vec<String> = text.iter().filter(|t| t.0).map(|t| t.1.into()).collect();
            text.extend(s.wide);
            assert_eq!(text.join(" "), right, "{words}");
        }
        for words in "EQ; SPACED; ON Ø68; BOLT; EQ SP ON Ø68; Ø68 Ø70 B.C.; EQ SP ON 1,250 B.C.; NOT EQ SP; HOLES 6 EQ SP B.C.; 6 HOLES EQ SP B.C.; DIA 6 HOLES EQ SP B.C.; DIA ... 6 HOLES EQ SP B.C.; ON 6 HOLES EQ SP B.C.; ON A 1 HOLE B.C.; EQ SP 68 B.C.; HOLES 6 EQ SP ON Ø68 B.C.; C'BORE EQ SP; REF".split("; ") {
            assert_eq!(said(words), None, "{words}");
        }
    }
}
