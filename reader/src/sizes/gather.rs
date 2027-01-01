//! Which texts of a sheet speak about its general tolerance: those that are used, with the names of their values, and those that
//! are only asked.
//! Provenance: port of `sorted`, `sidesOf` and a part of `generalOf` in `web/page/read-general.js`, of this repository.

use super::agree::together;
use super::areas::Why;
use super::general::{Open, Question};
use super::letters::tidy;
use super::limited::is_range;
use super::pattern::patterns;
use super::rows::{Changes, goes_on, is_placed, is_under, names_of};
use super::run::Run;
use super::statement::{For, LONG, Rule, Statement};
use crate::shapes::distance;
use std::collections::HashSet;

/// Values without a name, and names without a value, that are looked at.
const MOST: usize = 200;
const SHOWN: usize = 120;

patterns! {
    /// What only a table of tolerances has: .XX, or PLACE DECIMAL.
    TABLE = any_case(r"(?:^|[^A-Z\d])X{{0,3}}[.,]X{{1,5}}(?![A-Z\d])|\bPLACES?[ -]DEC");
    /// Of all sizes, without the word tolerance: ALL DIMENSIONS ±0.1.
    EACH = any_case(r"(?:^|[^A-Z])(?:ALL|DIMENSIONS?|DIMS?|SIZES|ALLE|MA(?:SS|ß)E)(?![A-Z])");
    NAMED = any_case(r"ISO ?(?:2768|13920)(?!\d)");
    DIGIT = new(r"\d");
    LONE_X = any_case(r"^X$");
}

pub type Said = (usize, Statement);

pub fn is_strong(s: &Statement) -> bool {
    // A value for a whole class of lengths, FRACTIONS ±1/64 or LINEAR ±0.5, is for no single place. ANGLES ±1° can be.
    let classed = s.classed && !s.rules.is_empty() && s.rules.iter().all(|r| r.of != For::Angles);
    s.speaks || s.unless || s.standard.is_some() || is_placed(s) || classed
}

pub fn short(text: &str) -> String {
    text.chars().take(SHOWN).collect()
}

/// Does `short` leave all of it?
pub fn is_whole(text: &str) -> bool {
    text.chars().count() <= SHOWN
}

/// A text that is used, with the name of its value when that is a text of its own.
pub struct Used {
    pub id: usize,
    pub name: Option<usize>,
    pub s: Statement,
}

impl Used {
    pub fn ids(&self) -> Vec<usize> {
        [Some(self.id), self.name].into_iter().flatten().collect()
    }
}

pub struct Finder<'a> {
    pub runs: &'a [Run],
    pub others: &'a [Option<Why>],
    pub questions: Vec<Question>,
    pub used: Vec<Used>,
    pub weak: Vec<Used>,
    pub labels: Vec<Said>,
    pub frees: Vec<Said>,
    /// Values that are for nothing that is known: a word that is not known can stand over one.
    pub nameless: Vec<usize>,
    pub angles: Vec<usize>,
}

impl<'a> Finder<'a> {
    pub fn new(runs: &'a [Run], others: &'a [Option<Why>]) -> Self {
        Self {
            runs,
            others,
            questions: Vec::new(),
            used: Vec::new(),
            weak: Vec::new(),
            labels: Vec::new(),
            frees: Vec::new(),
            nameless: Vec::new(),
            angles: Vec::new(),
        }
    }

    pub fn ask(&mut self, id: usize, why: Open) {
        let text = tidy(&self.runs[id].text);
        self.questions.push(Question {
            text: short(&text),
            why,
            says: None,
            from: Vec::from_iter(is_whole(&text).then_some(id)),
        });
    }

    pub fn in_title(&self, id: usize) -> bool {
        self.others[id] == Some(Why::Title)
    }

    /// Is a text with words that are not known one to ask about? UNLESS OTHERWISE SPECIFIED, FINISH 125 says nothing about
    /// tolerances; HOLE TOLERANCE ±.002 does.
    fn asks(&self, id: usize, s: &Statement) -> bool {
        let text = &self.runs[id].text;
        let digit = DIGIT.is(text);
        s.standard.is_some()
            || NAMED.is(text)
            || (!s.turns.is_empty() && (EACH.is(text) || is_range(&tidy(text))))
            || (s.speaks && digit)
            || is_placed(s)
            || (s.unless && !s.rules.is_empty() && s.unknown < 3)
            || (digit && TABLE.is(text))
    }

    pub fn sort(&mut self, list: &[Said], changes: &Changes) {
        for (id, s) in list {
            let id = *id;
            let says = !s.rules.is_empty() || s.standard.is_some();
            let is_value = says || s.free.is_some();
            let turned = !s.turns.is_empty() && s.turns.iter().all(|t| *t);
            if is_value && changes.has(self.runs, id) {
                self.ask(id, Open::Changes);
            } else if s.unknown > 0 {
                if s.standard.is_none() && turned && (s.angular || self.in_title(id)) {
                    self.angles.push(id); // MACH ±1° BEND ±2°
                } else if self.asks(id, s) {
                    self.ask(id, Open::Words);
                }
            } else if is_value && goes_on(id, self.runs) {
                self.ask(id, Open::Words);
            } else if says && !self.in_title(id) && is_under(id, s, self.runs) {
                self.ask(id, Open::Alone);
            } else if says {
                let used = Used {
                    id,
                    name: None,
                    s: s.clone(),
                };
                match is_strong(s) {
                    true => self.used.push(used),
                    false => self.weak.push(used),
                }
            } else if s.free.is_some() {
                self.frees.push((id, s.clone()));
            } else if s.label.is_some() {
                self.labels.push((id, s.clone()));
            }
        }
    }

    pub fn away(&self, a: usize, b: usize) -> f64 {
        distance(self.runs[a].middle(), self.runs[b].middle()) / self.runs[a].size
    }

    /// Gives the values their names. Returns the names that have one.
    pub fn name(&mut self) -> HashSet<usize> {
        let (mut nameless, mut named) = (Vec::new(), HashSet::new());
        let labels = self.labels[..self.labels.len().min(MOST)].to_vec();
        for (id, mut s) in std::mem::take(&mut self.frees).into_iter().take(MOST) {
            let Some((tolerance, turned)) = s.free else {
                continue;
            };
            let found = names_of(id, &labels, self.runs);
            named.extend(found.iter().map(|n| labels[*n].0));
            let of = match found[..] {
                [one] => labels[one].1.label,
                _ => None,
            };
            let of = match of {
                Some(For::All) if turned => Some(For::Angles),
                of => of.filter(|of| *of == For::Angles || !turned),
            };
            if let Some(of) = of {
                let (name, label) = &labels[found[0]];
                (s.rules, s.speaks) = (vec![Rule { of, tolerance }], label.speaks);
                self.used.push(Used {
                    id,
                    name: Some(*name),
                    s,
                });
            } else if !found.is_empty() || self.in_title(id) || EACH.is(&self.runs[id].text) {
                self.ask(id, Open::Alone);
            } else {
                nameless.push(id);
            }
        }
        // A value without a name beside one that has one, or beside a name: a part of the same table.
        let used = self.used.iter().map(|u| u.id);
        let table = used.chain(self.labels.iter().map(|l| l.0)).take(MOST);
        let table: Vec<usize> = table.collect();
        for id in nameless {
            if table.iter().any(|o| self.away(id, *o) < 8.0) {
                self.ask(id, Open::Alone);
            } else {
                self.nameless.push(id);
            }
        }
        named
    }

    pub fn words_of(&self, all: &[&Used]) -> String {
        let mut out: Vec<String> = Vec::new();
        for u in all {
            let parts = u.name.iter().chain([&u.id]);
            let parts: Vec<String> = parts.map(|i| tidy(&self.runs[*i].text)).collect();
            let text = parts.join(" ");
            if !out.contains(&text) {
                out.push(text);
            }
        }
        out.join("; ").chars().take(LONG).collect()
    }

    /// The texts in `words`, which `words_of` made of them, when a person gets to see all of it.
    pub fn whole(&self, all: &[&Used], words: &str) -> Vec<usize> {
        let all = all.iter().filter(|_| is_whole(words));
        all.flat_map(|u| u.ids()).collect()
    }

    /// The sides of a sheet that contradicts itself, to choose one: each with all texts that agree with it.
    pub fn sides(&self, sure: &[&Used], is_limited: bool) -> Vec<Question> {
        let list = &sure[..sure.len().min(24)];
        let agree = |all: &[usize], k: usize| {
            let all = all.iter().chain([&k]).map(|i| &list[*i].s);
            together(all).is_some()
        };
        let is_common = |a: &usize| (0..list.len()).all(|b| agree(&[*a], b));
        let common: Vec<usize> = (0..list.len()).filter(is_common).collect();
        let mut sides: Vec<Vec<usize>> = Vec::new();
        for a in (0..list.len()).filter(|a| !common.contains(a)) {
            match sides.iter_mut().find(|side| agree(side, a)) {
                Some(side) => side.push(a),
                None => sides.push(vec![a]),
            }
        }
        let question = |side: Vec<usize>| {
            let all = (0..list.len()).filter(|i| side.contains(i) || common.contains(i));
            let all: Vec<&Used> = all.map(|i| list[i]).collect();
            let text = self.words_of(&all);
            Question {
                from: self.whole(&all, &text),
                text,
                why: Open::Two,
                says: together(all.iter().map(|u| &u.s)).filter(|_| !is_limited),
            }
        };
        sides.into_iter().map(question).collect()
    }
}
