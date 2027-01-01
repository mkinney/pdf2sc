//! Which views are of one part (#360). No sign alone says it: two different plates can be equally wide and stand in line, and a view
//! with a line too many is in line with none. So each sign is a witness with a weight, for one part or against it, and what they say
//! together is one part, several parts, or "not sure" with the reason. The weights stand in docs/decisions/360-one-or-several.md.
//! Provenance: original code; plane geometry. The signs are those that issue #360 names: views of one part stand in line, an edge goes on
//! from one into the next, a third view is as deep as the second, and no length is given twice.

use super::Given;
use super::given::Turn;
use super::heaps::Heap;
use super::page::Group;
use super::pictures::{pictures, specks};
use super::views::{Chosen, listed, marks, owners};
pub use super::witnesses::Witness;
use super::witnesses::{Pair, Seen, depths, has_length, say};
use crate::file::{File, Kind};

/// One shaded or slanted picture is on the sheet.
const PICTURE: i32 = 1;
/// From here on two views are of one part.
const ENOUGH: i32 = 3;

/// More shapes than this are no views, but pieces of something.
const VIEWS: usize = 12;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    One,
    Several,
    NotSure,
}

/// What the importer knows of the sheet besides its lines. Never in a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signs {
    /// How many shaded pictures of a part are on it.
    pub pictures: usize,
    /// Item numbers, a list of parts, a title: what says that there are several parts, when that is enough.
    pub several: Option<String>,
    /// One such sign alone, which can mean something else.
    pub one_sign: Option<String>,
}

impl Signs {
    /// The same with so many more pictures, which are drawn in lines.
    pub fn with(&self, more: usize) -> Self {
        Signs {
            pictures: self.pictures + more,
            several: self.several.clone(),
            one_sign: self.one_sign.clone(),
        }
    }
}

pub struct Together {
    /// The views of each part, by their numbers from 0.
    pub parts: Vec<Vec<usize>>,
    pub answer: Answer,
    /// Why it is not sure, or which parts there are.
    pub reason: String,
    pub witnesses: Vec<Witness>,
    /// Which views of one part stand in line: along x or y.
    pub links: Vec<([usize; 2], usize)>,
    against: Option<String>,
}

impl Together {
    /// The views of a file. None when the person chose them, or when the file has no lines to go by.
    pub fn of(file: &File) -> Option<Self> {
        if !file.picked.is_empty() || file.plate.is_some() {
            return None;
        }
        let turn = Turn::new(file.drawing.turn).ok()?;
        let sizes = marks(file, &turn);
        let chosen = Chosen::new(file, &turn).ok()?;
        let shapes = &chosen.shapes;
        let pictures = pictures(shapes, &sizes);
        let gone = [pictures.clone(), specks(shapes, &sizes)].concat();
        let is_view = |i: &usize| shapes[*i].goes_around() && !gone.contains(i);
        let views: Vec<usize> = (0..shapes.len()).filter(is_view).collect();
        let signs = file.how_many.with(pictures.len());
        Some(Together::new(
            &chosen.groups,
            shapes,
            &views,
            &sizes,
            &signs,
        ))
    }

    /// `views`: which of the shapes are views, by their numbers from 0. The others are pictures of the part, or marks.
    pub fn new(
        groups: &[Group],
        shapes: &[Heap],
        views: &[usize],
        sizes: &[Given],
        signs: &Signs,
    ) -> Self {
        let mut out = Together {
            parts: views.iter().map(|i| vec![*i]).collect(),
            answer: Answer::One,
            reason: String::new(),
            witnesses: Vec::new(),
            links: Vec::new(),
            against: None,
        };
        if views.len() < 2 {
            return out;
        }
        if views.len() > VIEWS || shapes.len() > 2 * VIEWS {
            out.answer = Answer::NotSure;
            out.reason = format!("{} shapes on the sheet can be views", views.len());
            return out;
        }
        let seen: Vec<Seen<'_>> = shapes.iter().map(|h| Seen::new(h, groups)).collect();
        let mut pairs: Vec<Pair> = Vec::new();
        for (n, a) in views.iter().enumerate() {
            pairs.extend(
                views[n + 1..]
                    .iter()
                    .map(|b| Pair::new([*a, *b], &seen, shapes, sizes)),
            );
        }
        depths(&mut pairs, &seen);
        let picture = i32::from(signs.pictures == 1) * PICTURE;
        // A picture shows one part, and not which views are of it: it joins no two views that a strong sign keeps apart.
        let with_picture = |p: &Pair| p.sum() + if p.is_doubted() { 0 } else { picture };
        let is_joined = |p: &Pair| p.in_line.is_some() && with_picture(p) >= ENOUGH;
        for p in pairs.iter().filter(|p| is_joined(p)) {
            let with = |part: &Vec<usize>| part.iter().any(|i| p.of.contains(i));
            let (mine, rest): (Vec<_>, Vec<_>) = out.parts.into_iter().partition(with);
            let mut mine = mine.concat();
            mine.sort_unstable();
            out.parts = rest;
            out.parts.push(mine);
            out.links.extend(p.in_line.map(|k| (p.of, k)));
        }
        out.parts.sort();
        out.judge(&pairs, picture, signs, |i| {
            (0..2).all(|k| has_length(i, k, &seen, shapes, sizes))
                || shapes[i].is_round()
                    && sizes
                        .iter()
                        .any(|s| s.kind == Kind::Diameter && owners(s, shapes) == [i])
        });
        for p in pairs {
            out.witnesses.extend(p.witnesses);
        }
        if signs.pictures == 1 {
            out.witnesses.push(say(
                "one shaded picture stands for one part".into(),
                PICTURE,
            ));
        }
        out
    }

    /// `is_full`: whether a view has all sizes that a part of its own needs from it.
    fn judge(
        &mut self,
        pairs: &[Pair],
        picture: i32,
        signs: &Signs,
        is_full: impl Fn(usize) -> bool,
    ) {
        let n = self.parts.len();
        if let Some(sign) = &signs.several {
            (self.answer, self.reason) = (Answer::Several, sign.clone());
            return;
        }
        let part = |i: usize| self.parts.iter().position(|p| p.contains(&i));
        // One strong sign against it is a doubt, whatever speaks for it. And two views can be joined by a third one only, as the side of
        // one block that stands beside another block.
        let odd = pairs.iter().find(|p| {
            let is_against = p.is_doubted() || p.sum() + picture < 1;
            p.in_line.is_some() && is_against && part(p.of[0]) == part(p.of[1])
        });
        if let Some(p) = odd {
            let these = listed(&p.of);
            let why = format!("views {these} stand in line, but too much speaks against one part");
            self.against = Some(why.clone());
            (self.answer, self.reason) = (Answer::NotSure, why);
            return;
        }
        if n == 1 {
            if let Some(sign) = &signs.one_sign {
                let why =
                    format!("the views fit one part, but the sheet says something else: {sign}");
                (self.answer, self.reason) = (Answer::NotSure, why);
            }
            return;
        }
        let open = pairs.iter().filter(|p| part(p.of[0]) != part(p.of[1]));
        let in_line = open.clone().find(|p| p.in_line.is_some());
        self.against = in_line.map(|p| {
            format!(
                "views {} stand in line, but too little else says that they are of one part",
                listed(&p.of)
            )
        });
        // What speaks for one part, and is not enough.
        let maybe = open
            .filter(|p| p.sum() > 0 && p.sum() + picture > 0)
            .max_by_key(|p| p.sum());
        let lone = self.parts.iter().find(|p| !p.iter().any(|i| is_full(*i)));
        (self.answer, self.reason) = if let Some(p) = maybe {
            let these = listed(&p.of);
            (
                Answer::NotSure,
                format!("views {these} may be of one part, and may not"),
            )
        } else if let Some(part) = lone {
            let (view, has) = if part.len() == 1 {
                ("view", "is")
            } else {
                ("views", "are")
            };
            (
                Answer::NotSure,
                format!(
                    "{view} {} {has} in line with no other and without a full set of sizes",
                    listed(part)
                ),
            )
        } else if signs.pictures == 1 {
            (
                Answer::NotSure,
                "one shaded picture stands for one part, and the views are not in line".into(),
            )
        } else {
            let all: Vec<String> = self.parts.iter().map(|p| listed(p)).collect();
            (
                Answer::Several,
                format!("each has its own sizes: view {}", all.join("; view ")),
            )
        };
    }

    /// Two views that the builder takes for one part, because they are in line, though too much speaks against it.
    pub fn against(&self) -> Option<&str> {
        self.against.as_deref()
    }

    /// All witnesses with their weights, for the person.
    pub fn told(&self) -> String {
        let one = |w: &Witness| format!("{} ({:+})", w.text, w.weight);
        let all: Vec<String> = self.witnesses.iter().map(one).collect();
        all.join("; ")
    }
}
