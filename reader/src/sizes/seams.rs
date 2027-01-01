//! What the five steps of reading a page (read.rs) hand to each other (#301), and each of it once more in the types of the crate
//! `sheet`, so that a slice can be scored alone. The steps hand on the reader's own values, as before: the seam types are a
//! second look at them, and nothing in the reader goes by them yet.
//! Provenance: original code. Decision: docs/decisions/301-slices.md.

use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::assembly::Sign;
use super::assign::Got;
use super::budget::Budget;
use super::doubt::Doubt;
use super::ground::Ground;
use super::guard::Unknown;
use super::inspected::Numbered;
use super::join::{Drawn, Item, Place};
use super::named::Named;
use super::reading::{About, Reading, Sort};
use super::run::Run;
use super::scale::Lines;
use super::works::Work;
use super::{Unit, angles::FanId};
use crate::Page;
use crate::shapes::Point;
use pdf2sc_sheet::{Area, Claim, Holds, Kind, Margin, Shows, Slice, Span, Tied};
use std::collections::HashSet;

/// What every step sees: the page, and its texts as a person sees them.
pub(super) struct Seen<'a> {
    pub page: &'a Page,
    pub budget: Budget,
    pub ground: Ground,
    pub runs: Vec<Run>,
    pub sheet: Sheet,
    /// The texts beside which something is drawn that nobody knows.
    pub unknown: Unknown,
    /// The numbers of an inspection. Neither the ground nor the runs have them.
    pub numbered: Vec<Numbered>,
}

/// The unit that was taken, and what the last steps have to know about it.
#[derive(Clone, Copy)]
pub(super) struct Taken {
    /// None: nothing says it.
    pub unit: Option<Unit>,
    /// The same, but not when a person chose against the sheet: that person has the last word, and the numbers stay as they are.
    pub own: Option<Unit>,
    pub is_chosen: bool,
    /// Most sizes stand there in both units.
    pub is_both: bool,
}

/// After step 1 (slice 3): which pieces are one text, and which texts belong to the sheet and not to the part.
pub struct Texts<'a> {
    pub(super) seen: Seen<'a>,
    pub(super) arrows: Arrows,
    /// The texts of tables that only convert mm and inches.
    pub(super) tables: HashSet<usize>,
}

/// After step 2 (slice 4): what each text says by itself. Today the unit is taken here already, by the words and the signs.
pub struct Statements<'a> {
    pub(super) seen: Seen<'a>,
    pub(super) arrows: Arrows,
    pub(super) named: Named,
    pub(super) taken: Taken,
    /// The texts that find their lines when the others have theirs.
    pub(super) late: HashSet<usize>,
    pub(super) is_of_sheet: Vec<bool>,
    pub(super) is_text: Vec<bool>,
    pub(super) items: Vec<Item>,
}

/// After step 3 (slice 6): the places at which a size can stand. Today they are found after the statements, because the pieces
/// of a callout are put together with the unit known, and a text in the gap of a line is a part of its place.
pub struct Places<'a> {
    pub(super) seen: Seen<'a>,
    pub(super) named: Named,
    pub(super) taken: Taken,
    /// The texts that find their lines when the others have theirs.
    pub(super) late: HashSet<usize>,
    pub(super) is_of_sheet: Vec<bool>,
    pub(super) is_text: Vec<bool>,
    pub(super) items: Vec<Item>,
    pub(super) drawn: Drawn,
}

/// After step 4 (slice 7): which text stands at which place, and which texts beside a size belong to it.
pub struct Ties<'a> {
    pub(super) seen: Seen<'a>,
    pub(super) named: Named,
    pub(super) taken: Taken,
    pub(super) items: Vec<Item>,
    pub(super) got: Vec<Option<Got>>,
    /// Of each item how often its note says that the hole is there, when the lines say no scale (rings.rs).
    pub(super) times: Option<Vec<u32>>,
    pub(super) drawn: Drawn,
    pub(super) lines: Option<Lines>,
    pub(super) bare: Vec<[Point; 2]>,
    pub(super) plan: Option<usize>,
    /// What says that the sheet shows several parts.
    pub(super) assembly: Vec<Sign>,
    /// Around each word that is drawn as lines. A size beside one has its doubt already.
    pub(super) strokes: Vec<[f64; 4]>,
}

fn area_of(corners: [Point; 4]) -> Area {
    let side = |i: usize, most: bool| {
        let all = corners.iter().map(|c| c[i]);
        if most {
            all.fold(f64::MIN, f64::max)
        } else {
            all.fold(f64::MAX, f64::min)
        }
    };
    Area::of([side(0, false), side(1, false), side(0, true), side(1, true)])
}

/// What the sheet itself shows about a text. The last three are found by later steps and are no kind of a text.
fn kind_of(why: Option<Why>) -> Kind {
    match why {
        None | Some(Why::Second | Why::Joined | Why::Tolerance | Why::Nil) => Kind::Free,
        Some(Why::Title) => Kind::Title,
        Some(Why::Table) => Kind::Table,
        Some(Why::Zone | Why::Outside) => Kind::Zone,
        Some(Why::Frame) => Kind::Frame,
        Some(Why::Scale) => Kind::Scale,
        Some(Why::Letter) => Kind::Letter,
        Some(Why::Flag) => Kind::Flag,
        Some(Why::Finish | Why::Work(Work::Finish)) => Kind::Finish,
        // The seam has no kind of its own for a hardness, a torque or a weight.
        Some(Why::Note | Why::Work(_)) => Kind::Note,
        Some(Why::Strange) => Kind::Strange,
    }
}

fn runs_of(seen: &Seen) -> Vec<pdf2sc_sheet::Run> {
    let all = seen.runs.iter().zip(&seen.sheet.others);
    all.map(|(r, why)| pdf2sc_sheet::Run {
        words: r.text.clone(),
        area: area_of(r.corners(0.0)),
        from: (r.from.iter())
            .flat_map(|t| seen.ground.on_page[*t].iter().copied())
            .collect(),
        kind: kind_of(*why),
    })
    .collect()
}

/// One reading as a claim. Of another reading the reader keeps only the text, and it does not say how far behind it is: so the
/// margin is narrow whenever there is one. Each doubt is named as raised here; which earlier step found it is not kept today.
fn reading_of(run: usize, read: &Reading) -> Claim<pdf2sc_sheet::Reading, Doubt> {
    let sort = match read.sort {
        Sort::Length => pdf2sc_sheet::Sort::Length,
        Sort::Diameter => pdf2sc_sheet::Sort::Diameter,
        Sort::Radius => pdf2sc_sheet::Sort::Radius,
        Sort::Angle => pdf2sc_sheet::Sort::Angle,
        Sort::Note(About::Thread) => pdf2sc_sheet::Sort::Thread,
        Sort::Note(About::Depth) => pdf2sc_sheet::Sort::Depth,
        Sort::Note(About::Other) => pdf2sc_sheet::Sort::Other,
    };
    let one = |text: &str, value: Option<f64>| pdf2sc_sheet::Reading {
        run,
        sort,
        text: text.to_string(),
        value,
        limits: read.tolerance.map(|t| [t.upper, t.lower]),
        count: read.count,
        counted: read.counted,
        reference: read.reference,
        unit: read.unit.map(|u| match u {
            Unit::Mm => pdf2sc_sheet::Unit::Mm,
            Unit::Inch => pdf2sc_sheet::Unit::Inch,
        }),
        holds: Holds::Here,
    };
    let others = read.others.iter().map(|o| one(o, None)).collect();
    let mut claim = Claim::among(
        Slice::Statements,
        one(&read.text, read.value),
        others,
        Margin::Narrow,
    );
    for doubt in &read.doubts {
        claim.doubt(Slice::Statements, doubt.clone());
    }
    claim
}

/// Of each item what its text says first, then what else it says, such as the depth of a hole.
fn readings_of(items: &[Item]) -> Vec<Claim<pdf2sc_sheet::Reading, Doubt>> {
    let of = |i: &Item| {
        let all = std::iter::once(&i.main).chain(&i.more);
        all.map(|read| reading_of(i.id, read)).collect::<Vec<_>>()
    };
    items.iter().flat_map(of).collect()
}

/// The pairs of arrows first, then the circles, then the round lines of angles. The ends are the tips of the arrows: what a
/// size measures, the edges behind its extension lines, has no value in the reader yet. No span has a view: the reader knows none.
fn spans_of(drawn: &Drawn) -> Vec<Span> {
    let span = |from: Point, to: Point, shows: Shows| Span {
        view: None,
        from,
        to,
        shows,
    };
    let pairs = drawn.pairs.iter().map(|d| span(d.p, d.q, Shows::Length));
    let circles = drawn.circles.iter().map(|c| {
        let shows = Shows::Round {
            middle: c.centre,
            radius: c.radius,
        };
        span(c.centre, c.centre, shows)
    });
    let fans = drawn.fans.iter().map(|f| {
        let shows = Shows::Angle { corner: f.centre };
        span(f.centre, f.centre, shows)
    });
    pairs.chain(circles).chain(fans).collect()
}

/// The number of a place in `spans_of`.
fn span_at(drawn: &Drawn, place: &Place) -> Option<usize> {
    let (pairs, circles) = (drawn.pairs.len(), drawn.circles.len());
    let led = place.leader.and_then(|l| drawn.leaders.get(l));
    let fan = place.turn.and_then(|t| match t.id {
        FanId::Drawn(i) => Some(pairs + circles + i),
        FanId::Bent(..) => None,
    });
    let round = place.circle.or(led.map(|l| l.circle));
    place.pair.or(round.map(|c| pairs + c)).or(fan)
}

impl Texts<'_> {
    /// Slice 3 in the seam types: each text with its box and its kind, in the order of the reader. Before the pieces of a
    /// callout are put together. `Run::from` counts in `Page::texts`; of a text that stands there twice it has both numbers.
    pub fn runs(&self) -> Vec<pdf2sc_sheet::Run> {
        runs_of(&self.seen)
    }
}

impl Statements<'_> {
    /// Slice 3 once more, with the pieces of each callout put together: `Reading::run` counts in this list.
    pub fn runs(&self) -> Vec<pdf2sc_sheet::Run> {
        runs_of(&self.seen)
    }

    /// Slice 4 in the seam types: what each free text says, with what else it can say and its doubts.
    pub fn readings(&self) -> Vec<Claim<pdf2sc_sheet::Reading, Doubt>> {
        readings_of(&self.items)
    }

    /// The unit that the words and the signs of the sheet name, or that the person chose. Slice 8 will choose it later.
    pub fn unit(&self) -> Option<Unit> {
        self.taken.unit
    }
}

impl Places<'_> {
    /// Slice 6 in the seam types.
    pub fn spans(&self) -> Vec<Span> {
        spans_of(&self.drawn)
    }
}

impl Ties<'_> {
    /// The readings as they are after this step: a text that got a line is a size now, and one in a list of notes is none.
    pub fn readings(&self) -> Vec<Claim<pdf2sc_sheet::Reading, Doubt>> {
        readings_of(&self.items)
    }

    pub fn spans(&self) -> Vec<Span> {
        spans_of(&self.drawn)
    }

    /// Slice 7 in the seam types: for each text that says a size, at which place it stands. `Tied::reading` counts in
    /// `readings`, `Tied::span` in `spans`. Whether the number is as long as its line is found by the last step, and so are the
    /// doubts of a tie. An angle at two arrows without a whole round line `stands`, but has no span: the types cannot say it yet.
    pub fn tied(&self) -> Vec<Tied> {
        let mut at = 0;
        let mut out = Vec::new();
        for (item, got) in self.items.iter().zip(&self.got) {
            if item.main.is_size() {
                out.push(Tied {
                    reading: at,
                    span: got.as_ref().and_then(|g| span_at(&self.drawn, &g.place)),
                    stands: got.is_some(),
                    fits: None,
                });
            }
            at += 1 + item.more.len();
        }
        out
    }
}
