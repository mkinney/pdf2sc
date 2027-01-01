//! What the check found, in plain words: each finding is a question (no part without an answer), a mark (the part, with
//! "check this" at a size or a place) or a note (a witness, or something that could not be asked and did no harm).
//! Provenance: original code. The three weights are those of docs/decisions/301-slices.md: asked, marked, and silent.

use crate::compare::{Odd, Which};
use crate::given::Given;
use crate::model::Model;
use crate::part::plain;

#[derive(Clone, Debug, PartialEq)]
pub enum Finding {
    /// A line that the view of the sheet has and the part has not, or the other way round.
    Line { view: usize, odd: Odd },
    /// The same for a hidden line, in a view whose dashes are strokes as wide as its edges: the pen does not say for sure that they
    /// are dashes, so it is no question.
    Unsure { view: usize, odd: Odd },
    /// The view and the part, drawn again, have no line in common.
    Nowhere { view: usize },
    /// The size stands where the part has nothing.
    NoPlace { size: usize },
    /// The part is `has` long where the size stands.
    NotBy { size: usize, has: f64 },
    /// These sizes say one thing in two ways and do not agree, by `by`.
    Contradict { sizes: Vec<usize>, by: f64 },
    /// No size fixes this number of the part.
    Loose { unknown: usize },
    /// Moving the size moves nothing of the part.
    Nothing { size: usize },
    /// Moving the size moves the part, and not what the size measures.
    NotItsOwn { size: usize },
    /// Moving the size moves what the other one measures.
    Another { size: usize, other: usize },
    /// The line of the size is `line` long, and that is farther from its number than the sheet is exact.
    Off { size: usize, line: f64 },
    /// The sheet is not exact enough to show a wrong last digit of this size.
    Coarse { size: usize },
    /// No line of the sheet can speak for this size (a depth that no view shows, a view that is broken), and no other size does.
    Unproved { size: usize },
    /// A letter stands there and no number.
    NoNumber { size: usize },
    /// Its dimension line runs aslant, and such sizes are not counted yet.
    Aslant { size: usize },
    /// No view shows this body with a seen line, and its hidden lines could not be compared.
    Unseen { body: usize },
    /// The sheet has one width of line, so a line of a size cannot be told from an edge.
    OneWidth,
    /// Two bodies of the part meet in a curve that the check cannot draw, or a view looks at the part aslant.
    CannotDraw,
    /// The others say this size in another way, and closer than half of its last digit: its second witness. `same`: they say
    /// just this number, and not one that is rounded to it.
    Twice {
        size: usize,
        with: Vec<usize>,
        same: bool,
    },
    /// The size stands in a view that could not be laid on the part, such as a detail: nothing was asked about it.
    NotLaid { size: usize },
    /// A section has dashes that the part does not have.
    Dashes { view: usize, round: bool },
    /// The size stands at something that the check has no word for, or begins where the part has nothing: whether the part goes by it was
    /// not asked, and the look of the builder answers for that. Its number has its own findings.
    NoWord { size: usize },
    /// The hidden lines of this view were not compared: it draws none, or it is a section.
    HiddenNotCompared { view: usize },
    /// So many short strokes of the view are as wide as its edges, and nothing says whether they are edges, dashes or middle lines.
    Undecided { view: usize, count: usize },
    /// Only such strokes lie where the part has a line.
    InDoubt { view: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    Note,
    Mark,
    Ask,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing to say: the part shows the sheet, and the sizes fix it.
    Fits,
    /// The part, with marks.
    Marked,
    /// No part without an answer.
    Asked,
}

impl Finding {
    pub fn weight(&self) -> Weight {
        match self {
            Finding::Line { .. }
            | Finding::Nowhere { .. }
            | Finding::NoPlace { .. }
            | Finding::NotBy { .. }
            | Finding::Contradict { .. } => Weight::Ask,
            Finding::Twice { .. } | Finding::NoWord { .. } | Finding::HiddenNotCompared { .. } => {
                Weight::Note
            }
            _ => Weight::Mark,
        }
    }

    /// The size that it is about, where it is about one: there the mark goes.
    pub fn size(&self) -> Option<usize> {
        match *self {
            Finding::NoPlace { size }
            | Finding::NotBy { size, .. }
            | Finding::Nothing { size }
            | Finding::NotItsOwn { size }
            | Finding::Another { size, .. }
            | Finding::Off { size, .. }
            | Finding::Coarse { size }
            | Finding::Unproved { size }
            | Finding::NoNumber { size }
            | Finding::Aslant { size }
            | Finding::NotLaid { size }
            | Finding::NoWord { size }
            | Finding::Twice { size, .. } => Some(size),
            _ => None,
        }
    }

    /// Whether it says something about this size, also where it names several and any of them may be the wrong one.
    pub fn is_at(&self, size: usize) -> bool {
        match self {
            Finding::Another { size: s, other } => *s == size || *other == size,
            Finding::Contradict { sizes, .. } => sizes.contains(&size),
            _ => self.size() == Some(size),
        }
    }

    /// One plain sentence for the person.
    pub fn words(&self, given: &Given, model: &Model) -> String {
        let values = given.values();
        let size = |i: usize| {
            given.sizes.get(i).map_or_else(
                || "a size".to_string(),
                |s| {
                    if s.words.is_empty() {
                        s.value.map_or_else(|| "a size".to_string(), plain)
                    } else {
                        s.words.clone()
                    }
                },
            )
        };
        let view = |i: usize| given.views.get(i).map_or("a", |v| v.frame.name());
        let list = |some: &[usize]| some.iter().map(|&i| size(i)).collect::<Vec<_>>().join(", ");
        match self {
            // What these strokes are is not known, so they are not called a hidden line: letters in strokes can stand in such rows.
            Finding::Unsure { view: v, odd } if odd.which == Which::SheetHidden => format!(
                "The {} view has short strokes in a row where the part has no hidden {}. They are as wide as its edges, so the check is not sure: compare them.",
                view(*v),
                if odd.round { "circle or arc" } else { "line" },
            ),
            Finding::Unsure { view, odd } => {
                let line = Finding::Line { view: *view, odd: *odd };
                format!("{} Its dashes are as wide as its edges, so the check is not sure: compare them.", line.words(given, model))
            }
            Finding::Line { view: v, odd } => {
                let what = if odd.round { "a circle or an arc" } else { "a line" };
                let whose = odd.of.map_or_else(String::new, |b| format!(" (of {})", given.part.named(b, &values)));
                match odd.which {
                    Which::SheetSeen => format!("The {} view has {what} that the part does not have.", view(*v)),
                    Which::PartSeen => format!("The part has {what}{whose} that the {} view does not have.", view(*v)),
                    Which::SheetHidden => format!("The {} view has a hidden {} that the part does not have.", view(*v), if odd.round { "circle or arc" } else { "line" }),
                    Which::PartHidden => format!("The part has a hidden {}{whose} that the {} view does not have.", if odd.round { "circle or arc" } else { "line" }, view(*v)),
                }
            }
            Finding::Nowhere { view: v } => format!("The {} view and the part have no line in common.", view(*v)),
            Finding::NoPlace { size: s } => format!("The size {} stands where the part has nothing.", size(*s)),
            Finding::NotBy { size: s, has } => format!("The part does not go by the size {}: it is {} there.", size(*s), plain(*has)),
            Finding::Contradict { sizes, by } => format!("The sizes {} do not agree: they are {} apart.", list(sizes), plain(*by)),
            Finding::Loose { unknown } => format!("No size on the sheet says {}. It was taken as drawn: check it.", model.named(*unknown, &given.part, &values)),
            Finding::Nothing { size: s } => format!("The size {} changes nothing of the part: it may belong to another place.", size(*s)),
            Finding::NotItsOwn { size: s } => format!("The size {} does not move what it measures: it may belong to another place.", size(*s)),
            Finding::Another { size: s, other } => format!("The size {} moves what {} measures: one of them may stand at the place of the other.", size(*s), size(*other)),
            Finding::Off { size: s, line } => format!("The size {} does not fit its line, which is {} long: check the number.", size(*s), plain(*line)),
            Finding::Coarse { size: s } => format!("The drawing is too coarse to show whether the last digit of {} is right: compare it with the sheet.", size(*s)),
            Finding::Unproved { size: s } => format!("Nothing but its number says the size {}: no line of the sheet shows it to scale. Compare it with the sheet.", size(*s)),
            Finding::NoNumber { size: s } => format!("The size {} is a letter without a number.", size(*s)),
            Finding::Aslant { size: s } => format!("The size {} runs aslant and was not checked.", size(*s)),
            Finding::NotLaid { size: s } => format!("The size {} stands in a view that could not be compared: compare it with the sheet.", size(*s)),
            Finding::NoWord { size: s } => format!("The size {} was not checked here.", size(*s)),
            Finding::Dashes { view: v, round } => format!("The {} view has a dashed {} that the part does not have.", view(*v), if *round { "circle or arc" } else { "line" }),
            Finding::Unseen { body } => format!("No view shows {} with a full line, and its hidden lines could not be compared.", given.part.named(*body, &values)),
            Finding::OneWidth => "The sheet has one width of line: only whether each edge of the part is drawn was checked.".to_string(),
            Finding::CannotDraw => "The part has a shape that the check cannot draw again: it was not compared in full.".to_string(),
            Finding::Twice { size: s, with, .. } => format!("The size {} follows from {}, and they agree.", size(*s), list(with)),
            Finding::Undecided { view: v, count: 1 } => format!("1 short stroke of the {} view could not be told apart, so it was not compared.", view(*v)),
            Finding::Undecided { view: v, count } => format!("{count} short strokes of the {} view could not be told apart, so they were not compared.", view(*v)),
            Finding::InDoubt { view: v } => format!("No second check of one place in the {} view: only strokes that can be dashes or edges lie there. Compare it with the sheet.", view(*v)),
            Finding::HiddenNotCompared { view: v } => format!("The hidden lines of the {} view were not compared.", view(*v)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Verdict {
    pub findings: Vec<Finding>,
    /// How exact the sheet is: so far, in points, most of its sizes are from their lines.
    pub exact: f64,
}

impl Verdict {
    pub fn state(&self) -> State {
        match self.findings.iter().map(Finding::weight).max() {
            Some(Weight::Ask) => State::Asked,
            Some(Weight::Mark) => State::Marked,
            _ => State::Fits,
        }
    }

    /// The sizes that say this one in another way, and could tell it from its neighbour. None: it has no such witness.
    pub fn others_say(&self, size: usize) -> Option<&[usize]> {
        self.findings.iter().find_map(|f| match f {
            Finding::Twice { size: s, with, .. } if *s == size => Some(with.as_slice()),
            _ => None,
        })
    }

    /// Those that say just this number: only they may answer a doubt about it. A 40 beside 14.4 and 26 can be 40.4, rounded, and
    /// it can have lost its decimal.
    pub fn others_say_the_same(&self, size: usize) -> Option<&[usize]> {
        self.findings.iter().find_map(|f| match f {
            Finding::Twice {
                size: s,
                with,
                same: true,
            } if *s == size => Some(with.as_slice()),
            _ => None,
        })
    }

    /// Whether something at this size itself is a mark or a question.
    pub fn marked_at(&self, size: usize) -> bool {
        let at = |f: &Finding| f.weight() >= Weight::Mark && f.is_at(size);
        self.findings.iter().any(at)
    }

    pub fn of(&self, weight: Weight) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(move |f| f.weight() == weight)
    }
}
