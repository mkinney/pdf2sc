//! Finishes a size: its points, whether it fits, and what a person should know about it.
//! Provenance: port of `finish`, `pointsOf` and `doubted` in `web/page/read.js` and of `web/page/read-count.js`, of this
//! repository.

use super::angles::sides;
use super::areas::Sheet;
use super::assign::Got;
use super::doubt::Doubt;
use super::geometry::{middle, round};
use super::ground::Ground;
use super::guard::Unknown;
use super::join::{Drawn, Item, Place};
use super::leaders::{Circle, on_circle};
use super::pairs::APART;
use super::reading::{Reading, Sort};
use super::scale::is_off;
use super::sound;
use super::times::Counts;
use super::underline::is_underlined;
use super::zero_edge::as_places;
use super::{Kind, Size};
use crate::Page;
use crate::shapes::{Point, distance};

/// Points: a CAD program draws equal holes equally large.
const LIKE: f64 = 0.12;
/// Of the 6.28 of a full circle.
const WHOLE: f64 = 6.2;

/// A number that is no certain size: among words, without a line, at a circle without its sign, or not as long as its line.
pub fn is_stray(
    main: &Reading,
    place: Option<&Place>,
    drawn: &Drawn,
    per_point: Option<f64>,
) -> bool {
    let (Some(place), Some(value)) = (place, main.value) else {
        return true;
    };
    value == 0.0
        || main.loose
        || (main.sort == Sort::Length && place.circle.is_some())
        || (place.turn.is_none()
            && per_point.is_some_and(|s| is_off(value, drawn.length_of(main.sort, place), s)))
}

/// The circle of a round size at its place. A shaft from its side: the one that has the dimension line as its diameter.
fn circle_of(place: &Place, drawn: &Drawn) -> Option<(Circle, Point)> {
    let pair = place.pair.map(|p| &drawn.pairs[p]);
    if let Some(c) = place.circle.map(|c| &drawn.circles[c]) {
        let tip = place.leader.map(|l| drawn.leaders[l].path[0]);
        let own = Circle {
            arcs: c.arcs.clone(),
            ..*c
        };
        return Some((own, tip.or(pair.map(|d| d.p))?));
    }
    let d = pair?;
    let own = Circle {
        centre: middle(d.p, d.q),
        radius: distance(d.p, d.q) / 2.0,
        sweep: 7.0,
        dash: false,
        arcs: Vec::new(),
    };
    Some((own, d.p))
}

/// The two ends of a length, three points on a circle, or the corner of an angle with a point on each side; none when they are not all on this page.
pub fn points_of(kind: Kind, place: &Place, drawn: &Drawn, ground: &Ground) -> Vec<Point> {
    let points = if let Some(turn) = place.turn {
        vec![turn.centre, turn.tips[0], turn.tips[1]]
    } else if kind == Kind::Length {
        let pair = place.pair.map(|p| &drawn.pairs[p]);
        pair.map_or(Vec::new(), |d| vec![d.p, d.q])
    } else {
        circle_of(place, drawn).map_or(Vec::new(), |(c, at)| on_circle(ground, &c, at))
    };
    let points: Vec<Point> = points.into_iter().map(round).collect();
    let apart =
        (0..points.len()).all(|i| points[..i].iter().all(|p| distance(*p, points[i]) >= 0.05));
    if apart && points.iter().all(|p| ground.is_on(*p)) {
        points
    } else {
        Vec::new()
    }
}

/// The circle with the same middle that this size fits.
fn other_circle(main: &Reading, place: &Place, drawn: &Drawn, scale: f64) -> Option<usize> {
    let own = &drawn.circles[place.circle?];
    (0..drawn.circles.len()).find(|i| {
        let there = Place {
            circle: Some(*i),
            ..*place
        };
        let long = drawn.length_of(main.sort, &there);
        distance(drawn.circles[*i].centre, own.centre) < 0.5
            && main.value.is_some_and(|v| !is_off(v, long, scale))
    })
}

/// What the page as a whole says about its sizes.
pub struct Whole<'a> {
    pub drawn: &'a Drawn,
    pub ground: &'a Ground,
    pub sheet: &'a Sheet,
    pub per_point: Option<f64>,
    pub counts: Counts<'a>,
    /// The texts with something beside them that nobody knows.
    pub unknown: &'a Unknown,
}

impl Whole<'_> {
    /// A single view with a scale of its own, which this size fits.
    fn view(&self, value: f64, long: f64) -> Option<String> {
        let per_point = self.per_point?;
        let own = self.sheet.scale.as_ref().map_or(1.0, |s| s.of / s.to);
        let mut views = self.sheet.views.iter();
        let view = views.find(|v| !is_off(value, long, per_point * own * v.to / v.of))?;
        Some(format!(
            "It fits the scale {}, which stands beside one view.",
            view.text
        ))
    }

    /// Whether the size fits its place, which can become another one here.
    fn fits(&self, main: &mut Reading, place: &mut Place) -> Option<bool> {
        let value = main.value?;
        if let Some(turn) = &mut place.turn {
            let (tips, fits) = sides(&self.drawn.fans, turn, value);
            turn.tips = tips;
            return Some(fits);
        }
        let scale = self.per_point?;
        let long = self.drawn.length_of(main.sort, place);
        if !is_off(value, long, scale) {
            return Some(true);
        }
        if let Some(same) = other_circle(main, place, self.drawn, scale) {
            place.circle = Some(same);
            main.doubt(Doubt::OtherCircle);
            return Some(true);
        }
        main.told.extend(self.view(value, long));
        Some(false)
    }

    /// Whether the number before an X is a count, or the other side of a slot.
    fn times(&self, main: &mut Reading, got: Option<&Got>) {
        let Some(either) = main.either.clone() else {
            return;
        };
        let clear = got.filter(|g| g.next.is_none() && g.near.is_none() && !g.moved && !g.pushed);
        if !clear.is_some_and(|g| self.counts.is_count(main, &g.place)) {
            main.doubt(Doubt::TimesOrBy(either.n, either.number));
            main.others.push(either.n.to_string());
        }
    }
}

/// The first sign of a size that only its shape tells and that nothing on the sheet confirms: the size does not fit a known scale,
/// and for a Ø no whole round is there either. What a note of the same text says is asked at the note.
fn unproved(item: &Item, fits: Option<bool>, at_round: bool, ground: &Ground) -> Option<char> {
    let in_note = |c: char| item.more.iter().any(|n| n.text.contains(c));
    let mut signs = item.run.by_shape(&item.run.text, ground).into_iter();
    let sign = signs.find(|c| !in_note(*c) && !(*c == 'Ø' && at_round));
    sign.filter(|_| fits != Some(true))
}

/// Is the place so short that the reader lets nearly each small number pass there?
fn is_narrow(place: &Place, drawn: &Drawn) -> bool {
    let its = place.pair.filter(|_| place.circle.is_none());
    its.is_some_and(|p| drawn.pairs[p].long < APART)
}

/// Has one of the tips of this place nothing there (bare_ends.rs)? The tips are asked, not the kind of the place: a new kind names its
/// own here. Of a size on a picture pictured.rs says it.
fn is_bare(place: &Place, whole: &Whole) -> bool {
    let Place {
        pair,
        leader,
        turn,
        circle: _,
    } = *place;
    let drawn = whole.drawn;
    let of_pair = pair.map(|p| &drawn.pairs[p]).filter(|d| !d.row);
    let led = leader.map(|l| drawn.leaders[l].arrow);
    let its = of_pair.into_iter().flat_map(|d| d.of).chain(led);
    let its = its.map(|a| drawn.arrows.all[a].tip);
    let mut tips = its.chain(turn.into_iter().flat_map(|t| t.tips));
    let bare = &whole.ground.bare;
    !whole.ground.pictured && tips.any(|tip| bare.iter().any(|end| end[0] == tip))
}

/// Is this number put together from one that has decimals already, and a second one? Then the second can be another size, whose
/// text touches it (#78): so few digits more do not show in the length of its line.
fn is_glued(first: &str, second: &str, whole: &str) -> bool {
    let has_decimals = first
        .split_once(['.', ','])
        .is_some_and(|(_, d)| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()));
    let is_number = !second.is_empty() && second.chars().all(|c| c.is_ascii_digit());
    has_decimals && is_number && whole.ends_with(&format!("{first}{second}"))
}

/// The size of an item, and the circle that it stands at.
pub fn finish(item: &Item, got: Option<&Got>, whole: &Whole) -> (Size, Option<(Point, f64)>) {
    let Item { run: r, main, .. } = item;
    let mut main = main.clone();
    if got.is_some_and(|g| g.place.pair.is_some() && g.place.circle.is_none()) {
        sound::at_line(&mut main);
    }
    let mut kind = match main.sort {
        Sort::Radius => Kind::Radius,
        Sort::Diameter => Kind::Diameter,
        Sort::Angle => Kind::Angle,
        _ => Kind::Length,
    };
    whole.times(&mut main, got);
    let (mut points, mut fits, mut round_at) = (Vec::new(), None, None);
    let (mut at_round, mut at_bare) = (false, false);
    if let Some(got) = got {
        let mut place = got.place;
        if let Some(other) = got.near {
            let name = other.name(whole.drawn, whole.per_point);
            main.doubt(Doubt::AsNear(Some(name)));
        } else if got.next.is_some_and(|next| next - got.score < 0.25) {
            main.doubt(Doubt::AsNear(None));
        } else if got.moved {
            main.doubt(Doubt::OnlyFits);
        } else if got.pushed {
            main.doubt(Doubt::Pushed);
        } else if got.twin {
            main.doubt(Doubt::Twin);
        }
        if kind == Kind::Length && place.circle.is_some() {
            kind = Kind::Diameter;
            // A text that was not read has no number that a sign could stand before (#206).
            if !main.is_unread() {
                if place.pair.is_none() {
                    main.others.push(format!("R{}", main.text));
                }
                main.text.insert(0, 'Ø');
                main.doubt(Doubt::NoSign);
            }
        }
        fits = whole.fits(&mut main, &mut place);
        // Only now an angle has its two tips.
        at_bare = is_bare(&place, whole);
        let circle = place.circle.map(|c| &whole.drawn.circles[c]);
        at_round = circle.is_some_and(|c| c.sweep > WHOLE);
        points = points_of(kind, &place, whole.drawn, whole.ground);
        if kind == Kind::Diameter && !points.is_empty() {
            round_at = circle_of(&place, whole.drawn).map(|(c, _)| (c.centre, c.radius));
        }
    }
    let at_circle = got.is_some_and(|g| g.place.circle.is_some());
    if main.letter && !(at_circle && fits == Some(true)) {
        main.doubt(Doubt::LetterN);
    }
    if !points.is_empty() && fits == Some(true) {
        // A count or the number of a steel stands at no line that is as long as it says.
        main.doubts
            .retain(|d| !matches!(d, Doubt::Odd(o) if o.only_alone()));
    }
    if points.is_empty() {
        main.doubt(Doubt::NotJoined);
    } else if fits != Some(true) && is_underlined(r, whole.ground) {
        main.doubt(Doubt::Underlined);
    } else if fits == Some(false) {
        main.doubt(Doubt::DoesNotFit);
    } else if got.is_some_and(|g| is_narrow(&g.place, whole.drawn)) {
        main.doubt(Doubt::Narrow);
    } else if let Some(sign) = unproved(item, fits, at_round, whole.ground) {
        main.doubt(Doubt::ByShape(sign));
    }
    if at_bare {
        main.doubt(Doubt::NoArrows);
    }
    if r.odd && r.frame.is_none() {
        main.doubt(Doubt::OddSign);
    } else if whole.unknown.has(r) {
        main.doubt(Doubt::Beside);
    }
    if let [a, b] = r.pieces.as_slice()
        && is_glued(&a.text, &b.text, &main.text)
    {
        main.others.push(a.text.clone());
        main.doubt(Doubt::Glued(a.text.clone(), b.text.clone()));
    }
    if !r.vague.is_empty() {
        main.doubt(Doubt::MaybeLimits(r.vague.clone()));
    }
    let from_zero = got.is_some_and(|g| whole.drawn.is_from_zero(&g.place));
    if from_zero {
        as_places(&mut main);
    }
    let size = Size {
        kind,
        text: main.text,
        value: main.value,
        tolerance: main.tolerance,
        count: main.count,
        counted: main.counted,
        others: main.others,
        words: main.words,
        points,
        fits,
        reference: main.reference,
        basic: r.frame.as_ref().is_some_and(|f| f.cells() == 1),
        from_zero,
        doubts: main.doubts,
        told: main.told,
        alike: Vec::new(),
        corners: item.own.unwrap_or_else(|| r.corners(0.0).map(round)),
        at: round(r.middle()),
    };
    (size, round_at)
}

/// Points: so near to a place of a size the tip of an arrow head is its own. Half the height of a capital.
const AT_TIP: f64 = 3.3;

/// Does this size end at an arrow head that was hard to see?
fn at_faint_head(page: &Page, size: &Size) -> bool {
    let near = |p: &Point| page.faint_heads.iter().any(|t| distance(*p, *t) < AT_TIP);
    size.points.iter().any(near)
}

/// What is doubtful about the whole file is so about each size of it, and what is doubtful about its arrow heads.
pub fn doubt_file(page: &Page, size: &mut Size) {
    let all = [
        (
            page.unsure > 0 && !size.points.is_empty(),
            Doubt::UnsureLines,
        ),
        (page.lines_left > 0, Doubt::LinesLeft),
        (at_faint_head(page, size), Doubt::FaintHead),
        (page.comments_left > 0, Doubt::MoreComments),
        (page.font_missing, Doubt::FontMissing),
    ];
    let its = all.into_iter().filter(|d| d.0).map(|d| d.1);
    size.doubts.extend(its);
}

/// The circle at a size, and how often the callout says that it is there.
pub struct Round {
    pub centre: Point,
    pub radius: f64,
    pub times: u32,
}

/// Are there as many circles of a size as its callouts say? `at`: the circle at each size.
pub fn count_circles(sizes: &mut [Size], at: &[Option<Round>], circles: &[Circle]) {
    let whole: Vec<&Circle> = circles.iter().filter(|c| c.sweep > WHOLE).collect();
    let like = |a: &Circle, b: &Circle| a.dash == b.dash && (a.radius - b.radius).abs() < LIKE;
    // The sizes with their circles, those of one size together.
    let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
    for (i, round) in at.iter().enumerate() {
        let Some(Round { centre, radius, .. }) = round else {
            continue;
        };
        let own = whole
            .iter()
            .position(|c| (c.radius - radius).abs() < LIKE && distance(c.centre, *centre) < 0.5);
        let Some(own) = own else { continue };
        match groups.iter_mut().find(|g| like(whole[g[0].1], whole[own])) {
            Some(g) => g.push((i, own)),
            None => groups.push(vec![(i, own)]),
        }
    }
    for g in groups {
        let found = whole.iter().filter(|c| like(c, whole[g[0].1])).count();
        // Two texts at one circle speak of the same holes.
        let count_at = |own: usize| {
            let all = g.iter().filter(|x| x.1 == own);
            all.filter_map(|x| Some(at[x.0].as_ref()?.times as usize))
                .max()
                .unwrap_or(0)
        };
        let mut owns: Vec<usize> = g.iter().map(|x| x.1).collect();
        owns.sort_unstable();
        owns.dedup();
        let said = owns.iter().map(|own| count_at(*own)).sum();
        let free = whole.iter().enumerate();
        let free = free.filter(|(k, c)| like(c, whole[g[0].1]) && !owns.contains(k));
        let free: Vec<Point> = free.map(|(_, c)| round(c.centre)).collect();
        for (i, _) in &g {
            // With several callouts of one size it is only known which circles belong to which when the numbers say so.
            if owns.len() == 1 || free.len() + 1 == sizes[*i].count as usize {
                sizes[*i].alike.clone_from(&free);
            }
            if said != found {
                sizes[*i].doubts.push(Doubt::Circles { said, found });
            }
        }
    }
}
