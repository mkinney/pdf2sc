//! Can the lines be as long as the sizes say (#301)? All views of a part have one scale. When most sizes agree on it, the one that
//! does not fit its line is named, with what its line says, and with what the chain of the others says there. Nothing is corrected:
//! the person decides.
//! Provenance: original code; plane geometry. What is checked where: docs/decisions/301-sanity.md.

use super::Given;
use super::given::Turn;
use super::not_to_scale;
use super::one_scale::{Apart, Half, Held, half, one_scale, whole_too};
use super::page::{P, View, bounds, circle, dist, near, views_of};
use super::true_scale::{against, all, limit};
use super::unplaced::is_round;
use super::views::Chosen;
use crate::assume::is_measured;
use crate::file::{File, Kind, Unit};
use crate::measure::tidy;
use crate::neat::{number, places};

/// Points, and a share: how far the marks of a size may be from what it says where no line of a view was found at them.
const MARKED: f64 = 1.0;
const SHARE: f64 = 0.02;
/// Points: two marks at one place, and mm: two ways that say the same.
const PLACE: f64 = 0.4;
const SAME: f64 = 0.05;

/// A size that the others contradict.
#[derive(Clone, Debug, PartialEq)]
pub struct Odd {
    pub size: usize,
    /// Only two sizes speak, and one of them is wrong: the other one.
    pub or: Option<usize>,
    /// What its line says by the scale of the others, in words.
    line: String,
    /// The chain of the others gives the same.
    chain: bool,
    hint: &'static str,
}

/// A size and how long its line is.
pub(super) struct Seen {
    pub given: Given,
    pub points: f64,
    /// Points: how exactly that is known, and mm: how exactly the number is.
    off: f64,
    rounded: f64,
    /// The same when a number without decimals is a rounded one (one_scale.rs).
    most: f64,
}

impl Seen {
    /// mm of the part for a point of the page.
    pub fn by(&self) -> f64 {
        self.given.value / self.points
    }

    fn held(&self) -> Held {
        let half = Half {
            sure: self.rounded,
            most: self.most,
        };
        Held {
            half,
            ..Held::new(&self.given, self.points, self.off)
        }
    }

    /// Whether it fits the scale that the other one says.
    pub fn fits(&self, other: &Seen) -> bool {
        let by = other.by();
        let share = self.points / other.points;
        let slack = (self.off + other.off * share) * by + self.rounded + other.rounded * share;
        (self.points * by - self.given.value).abs() <= slack
    }
}

/// mm: half of the last decimal that stands there, and what the tolerance allows. A whole number can be exact or rounded: it counts
/// as exact.
pub fn rounded(file: &File, i: usize) -> f64 {
    let d = &file.dimensions[i];
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let text = d.text.as_deref().unwrap_or("").replace(',', ".");
    let after = text.split_once('.').map_or("", |(_, after)| after);
    let decimals = after.chars().take_while(char::is_ascii_digit).count();
    if decimals == 0 {
        return 0.0;
    }
    0.5 * factor * 10_f64.powi(-(decimals as i32))
}

fn seen(file: &File, turn: &Turn, views: &[View], i: usize) -> Option<Seen> {
    let d = &file.dimensions[i];
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let is_size = matches!(d.kind, Kind::Length | Kind::Diameter | Kind::Radius);
    let value = d.value.filter(|v| *v > 0.0 && is_size && !is_measured(d))?;
    let given = Given {
        value: value * factor,
        points: d.points.iter().map(|p| turn.at(*p)).collect(),
        one_reading: d.other_readings.is_empty(),
        ..Given::new(i, d.kind)
    };
    let band = d
        .tolerance
        .map_or(0.0, |t| t.upper.abs().max(t.lower.abs()));
    let rounded = rounded(file, i) + band * factor;
    let most = rounded.max(half(file, i).most + band * factor);
    // On a turned part a diameter stands from edge to edge.
    let round = circle(&given.points).filter(|_| given.kind == Kind::Diameter);
    let across = round.into_iter().flat_map(|([x, y], r)| {
        [[[x, y - r], [x, y + r]], [[x - r, y], [x + r, y]]].map(|ends| Given {
            kind: Kind::Length,
            points: ends.to_vec(),
            ..given.clone()
        })
    });
    let ways: Vec<Given> = std::iter::once(given.clone()).chain(across).collect();
    let ways = ways.iter().find_map(|way| {
        let found = views.iter().flat_map(|v| all(v, &[way]));
        found.map(|c| c.points).next()
    });
    let (points, off) = match (ways, given.points.as_slice()) {
        (Some(points), _) => (points, limit(&file.drawing)),
        (None, &[p, q]) => (dist(p, q), MARKED + SHARE * dist(p, q)),
        (None, points) => {
            let r = circle(points)?.1;
            let long = if given.kind == Kind::Radius {
                r
            } else {
                2.0 * r
            };
            (long, MARKED + SHARE * long)
        }
    };
    (points > MARKED).then_some(Seen {
        given,
        points,
        off,
        rounded,
        most,
    })
}

/// How far it is in mm from one place to another along the paper's k by the lengths without this one.
fn chain(all: &[Seen], without: usize, k: usize, [from, to]: [f64; 2]) -> Option<f64> {
    let level = |s: &Seen| match s.given.points[..] {
        [p, q] if near(p[1 - k], q[1 - k], 0.3) && s.given.size != without => {
            Some((p[k], q[k], s.given.value))
        }
        _ => None,
    };
    let steps: Vec<(f64, f64, f64)> = all.iter().filter_map(level).collect();
    let mut came = vec![(from, 0.0)];
    let mut i = 0;
    while let Some(&(at, sum)) = came.get(i) {
        if near(at, to, PLACE) {
            return Some(f64::abs(sum));
        }
        for &(p, q, mm) in &steps {
            let mm = if q > p { mm } else { -mm };
            for (here, next, by) in [(p, q, mm), (q, p, -mm)] {
                if near(here, at, PLACE) && came.iter().all(|c| !near(c.0, next, PLACE)) {
                    came.push((next, sum + by));
                }
            }
        }
        i += 1;
    }
    None
}

const OTHER_UNIT: &str = "it may be in another unit than the others";

/// What the number may be instead of what it is, when it is as far off as a usual slip.
fn hint(as_long: f64) -> &'static str {
    let is = |times: f64| near(as_long, times, 0.03 * times);
    if is(10.0) || is(100.0) {
        "the decimal point may be missing"
    } else if is(0.1) || is(0.01) {
        "its decimal point may be at a wrong place"
    } else if is(25.4) || is(1.0 / 25.4) {
        OTHER_UNIT
    } else if is(2.0) || is(0.5) {
        "it may be a radius and not a diameter, or the other way round"
    } else {
        ""
    }
}

fn odd_one(file: &File, all: &[Seen], s: &Seen, by: &Seen) -> Odd {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let mm = s.points * by.by();
    let off = (s.off + by.off * s.points / by.points) * by.by();
    // A neat number, when there is one as near as the lines can tell.
    let line = number(mm / unit.factor(), off / unit.factor(), unit).value;
    let digits = places(off / unit.factor()) + 1;
    let ends = match s.given.points[..] {
        [p, q] => (0..2)
            .find(|k| near(p[1 - k], q[1 - k], 0.3))
            .map(|k| (k, [p[k], q[k]])),
        _ => None,
    };
    let chain = ends.and_then(|(k, ends)| chain(all, s.given.size, k, ends));
    let agrees = chain.filter(|c| near(*c, mm, off + SAME));
    let line = agrees.map_or(line, |c| c / unit.factor());
    let hint = hint(s.given.value / mm);
    // Twice as long is only a slip of a round.
    let hint = if hint.contains("radius") && !is_round(&s.given) {
        ""
    } else {
        hint
    };
    Odd {
        size: s.given.size,
        or: None,
        line: format!("{} {}", tidy(line, digits.max(1)), unit.sign()),
        chain: agrees.is_some(),
        hint,
    }
}

/// The views of the sheet, when they can be told; else a size is measured from mark to mark.
fn views(file: &File, turn: &Turn) -> (Vec<View>, Vec<usize>) {
    let page: P = turn.at([file.drawing.page.width, file.drawing.page.height]);
    let Ok(chosen) = Chosen::new(file, turn) else {
        return Default::default();
    };
    let sizes = super::views::marks(file, turn);
    let views = views_of(&chosen.groups, [&sizes, &[]], bounds(&[[0.0, 0.0], page]));
    let skip = chosen.skip.iter().copied().collect();
    (views.map_or_else(|_| Vec::new(), |v| v.0), skip)
}

/// Whether these two may be right in a scale of their own, as at a detail. Two of another unit are no detail.
fn of_a_detail(a: &Seen, b: &Seen, by: &Seen) -> bool {
    let unit = |s: &Seen| hint(s.by() / by.by()) == OTHER_UNIT;
    a.given.size != b.given.size && a.fits(b) && !unit(a)
}

/// The sizes that do not fit their lines, when most of the others agree on the scale. None on a sheet that says that it is not to
/// scale, in a picture, and when no side has more witnesses.
pub fn odd(file: &File) -> Vec<Odd> {
    odd_of(file).0
}

/// The sizes of the part with their lines.
pub(super) fn seen_all(file: &File, turn: &Turn) -> Vec<Seen> {
    if file.drawing.lines.is_none() || file.drawing.is_picture() {
        return Vec::new();
    }
    let (views, skip) = views(file, turn);
    let mine = (0..file.dimensions.len()).filter(|i| !skip.contains(i));
    mine.filter_map(|i| seen(file, turn, &views, i)).collect()
}

/// The one whose scale most of them agree on. A number with a second reading may have been read by its line: it proves nothing.
pub(super) fn best<'a>(all: &[&'a Seen]) -> Option<&'a Seen> {
    let fit = |by: &Seen| all.iter().filter(|s| s.fits(by)).count();
    let sure = all.iter().filter(|s| s.given.one_reading);
    let best = sure.max_by(|a, b| {
        let long = a.points.total_cmp(&b.points);
        fit(a).cmp(&fit(b)).then(long)
    });
    best.copied()
}

/// Whether a size is not as long as its line by the scale of the others, whatever the sheet says about its scale.
pub fn is_uneven(file: &File) -> bool {
    let all = Turn::new(file.drawing.turn).map(|turn| seen_all(file, &turn));
    let all = all.unwrap_or_default();
    let by = best(&all.iter().collect::<Vec<_>>());
    by.is_some_and(|by| all.iter().any(|s| !s.fits(by)))
}

/// Whether all sizes fit one scale, and only because their whole numbers count as rounded (#641). Then none of them is odd here.
pub(super) fn by_whole(file: &File) -> bool {
    let its = not_to_scale::sizes(file);
    if !its.is_empty() {
        return not_to_scale::as_drawn(file, &its).is_some_and(|drawn| by_whole(&drawn));
    }
    let all = Turn::new(file.drawing.turn).map(|turn| seen_all(file, &turn));
    let held: Vec<Held> = all.iter().flatten().map(Seen::held).collect();
    whole_too(&held) && matches!(one_scale(&held), Some(Ok(_)))
}

/// The same, and how many do not fit, with those of a detail.
fn odd_of(file: &File) -> (Vec<Odd>, usize) {
    // What the sheet calls not to scale is no witness, and nobody blames it.
    let its = not_to_scale::sizes(file);
    if !its.is_empty() {
        let drawn = not_to_scale::as_drawn(file, &its);
        return drawn.map_or_else(Default::default, |drawn| odd_of(&drawn));
    }
    let Ok(turn) = Turn::new(file.drawing.turn) else {
        return Default::default();
    };
    if against(file).is_some() {
        return Default::default();
    }
    let all = seen_all(file, &turn);
    let Some(best) = best(&all.iter().collect::<Vec<_>>()) else {
        return Default::default();
    };
    // Each of them can fit the best one, and still there is no ONE scale for all (#641).
    let held: Vec<Held> = all.iter().map(Seen::held).collect();
    let apart = match one_scale(&held) {
        Some(Err(apart)) => apart,
        _ => return Default::default(),
    };
    let mut best = best;
    let mut others: Vec<&Seen> = all.iter().filter(|s| !s.fits(best)).collect();
    match apart {
        Apart::Two(a, b) if others.is_empty() => {
            let odd = Odd {
                or: Some(all[b].given.size),
                ..odd_one(file, &all, &all[a], &all[b])
            };
            return (vec![odd], 1);
        }
        Apart::These(out) if others.is_empty() => {
            let (wrong, right): (Vec<_>, Vec<_>) =
                all.iter().enumerate().partition(|(i, _)| out.contains(i));
            others = wrong.into_iter().map(|s| s.1).collect();
            let long = right.into_iter().map(|s| s.1);
            best = long
                .max_by(|a, b| a.points.total_cmp(&b.points))
                .unwrap_or(best);
        }
        _ => {}
    }
    let odd = match (all.len() - others.len(), others.as_slice()) {
        (1, &[other]) => vec![Odd {
            or: Some(best.given.size),
            ..odd_one(file, &all, other, best)
        }],
        (n, others) if n > 1 && n > others.len() => {
            let alone = |s: &&&Seen| !others.iter().any(|o| of_a_detail(s, o, best));
            let one = |s: &&Seen| odd_one(file, &all, s, best);
            others.iter().filter(alone).map(one).collect()
        }
        _ => Vec::new(),
    };
    (odd, others.len())
}

impl Odd {
    /// What speaks against it, with the number of the size as `{3}`.
    pub fn told(&self) -> String {
        let hint = match self.hint {
            "" => String::new(),
            hint => format!(" ({hint})"),
        };
        match self.or {
            Some(or) => format!(
                "{{{}}} and {{{or}}} are not drawn in one scale: one of them is wrong",
                self.size
            ),
            None => format!("{{{}}} does not fit: {}{hint}", self.size, self.says()),
        }
    }

    fn says(&self) -> String {
        let who = if self.chain {
            "its line and the chain of the others say"
        } else {
            "by the scale of the others its line says"
        };
        format!("{who} {}", self.line)
    }

    /// The question at the size, when there is a part all the same.
    pub fn ask(&self) -> String {
        match self.or {
            Some(_) => "it does not fit the scale of the other size".into(),
            None => format!("its line says {}. Is it right?", self.line),
        }
    }

    pub fn sizes(&self) -> impl Iterator<Item = usize> {
        std::iter::once(self.size).chain(self.or)
    }
}

/// More odd sizes than this say nothing about one of them.
const MOST: usize = 3;

/// Behind the reason why there is no part: which size is probably wrong, as sentences with `{3}` for size 3. Empty when none stands
/// out.
pub fn why(file: &File) -> String {
    let (odd, many) = odd_of(file);
    if many > MOST {
        return String::new();
    }
    let told: Vec<String> = odd.iter().map(Odd::told).collect();
    told.join(". ")
}
