//! The unit that a drawing names: by its words, by the units at its sizes, or by which of two numbers at a size was converted.
//! Provenance: the first two are a port of `unitOf` in `web/page/read.js`, of this repository; the last one is original code (#301).

use super::areas::Why;
use super::callouts::callouts;
use super::dual::Dual;
use super::ground::Ground;
use super::join::Item;
use super::letters::{tidy, upper};
use super::main_unit::Sign;
use super::read_texts::{Try, take};
use super::run::Run;
use super::second::second_units;
use super::unclear::is_of_second;
use super::unit_word::{UnitWord, alone, stated};
use super::{Both, Unit, unit, unit_rule};
use std::collections::HashSet;

pub struct Named {
    pub unit: Option<(Unit, unit::By)>,
    pub units: Vec<Unit>,
    pub marks: unit::Marks,
    pub foreign: Option<&'static str>,
    pub both: Option<Both>,
    /// The only word that names the unit (unit_word.rs).
    pub word: Option<UnitWord>,
    /// Which numbers of the sheet are one size in two units.
    pub dual: Dual,
}

/// `views`, `tables`: see `Dual::of`. `tried`: how the sheet is read. `is_picture`: its signs were recognized.
pub fn named(
    runs: &[Run],
    others: &[Option<Why>],
    views: &[usize],
    tables: &HashSet<usize>,
    ground: &Ground,
    tried: Try,
    is_picture: bool,
) -> Named {
    let second = (0..runs.len()).filter(|i| is_of_second(&runs[*i], ground));
    let second: HashSet<usize> = second.collect();
    let texts = runs
        .iter()
        .enumerate()
        .filter(|(i, r)| !r.text.starts_with('[') && !tables.contains(i))
        .map(|(i, r)| (i, upper(&tidy(&r.text))));
    let (quiet, texts): (Vec<_>, Vec<_>) = texts.partition(|t| second.contains(&t.0));
    let sayings: Vec<String> = texts.iter().map(|t| t.1.clone()).collect();
    // The sizes say their unit too. They are asked on a copy: the pieces of a callout are put together for good only when the
    // unit is known, because a size of the other one has no value.
    let mut in_words = tried.heard.units_of(&sayings);
    let gives_way = |one: Unit| {
        let other = tried.against;
        other.is_some_and(|other| unit_rule::gives_way(&sayings, one, other))
    };
    if matches!(in_words[..], [one] if gives_way(one)) {
        in_words = vec![Unit::Mm, Unit::Inch];
    }
    let word = match in_words[..] {
        [one] => {
            alone(runs, &texts, one, tried.heard).or_else(|| stated(runs, &texts, one, tried.heard))
        }
        _ => None,
    };
    let is_deaf = tried.is_deaf && word.is_some();
    if is_deaf {
        in_words.clear();
    }
    let before = match in_words[..] {
        [one] => Some(one),
        _ => None,
    };
    let (mut copy, mut whys) = (runs.to_vec(), others.to_vec());
    callouts(&mut copy, &mut whys, ground, before);
    let mut asked = take(&copy, &whys, before);
    let both = second_units(&mut asked, before, ground, &Dual::default()).into_iter();
    let both = both.filter_map(|s| s.both);
    let both = both.max_by(|a, b| a.apart.total_cmp(&b.apart));
    let heard = asked.iter().filter(|i| !is_of_second(&i.run, ground));
    let heard: Vec<Item> = heard.cloned().collect();
    let marks = unit::marks_of(&heard);
    let dual = Dual::of(runs, others, views, tables, &second);
    if let Some(main) = &dual.main {
        let by = match main.by {
            Sign::Note | Sign::Title => unit::By::Words,
            _ => unit::By::Sizes,
        };
        return Named {
            unit: Some((main.unit, by)),
            units: vec![main.unit],
            marks,
            foreign: None,
            word: None,
            both: dual.both.clone(),
            dual,
        };
    }
    let (unit, units) = unit::named(&in_words, marks);
    // Words that only the second reader saw do not say the unit. But when they name the other one, the sheet names both.
    let quiet: Vec<String> = quiet.into_iter().map(|t| t.1).collect();
    let quiet = tried.heard.units_of(&quiet);
    let (unit, units) = match unit {
        Some((one, _)) if quiet.iter().any(|q| *q != one) => (None, vec![Unit::Mm, Unit::Inch]),
        _ => (unit, units),
    };
    let foreign = if units.is_empty() && !is_deaf {
        unit::foreign_of(&sayings, &asked, tried.heard.in_feet(is_picture))
    } else {
        None
    };
    Named {
        // Words that name one unit leave no choice.
        both: both.filter(|_| unit.is_some_and(|u| u.1 == unit::By::Sizes)),
        unit,
        units,
        marks,
        foreign,
        word: word
            .filter(|w| is_deaf || (!w.is_stated && unit.is_some_and(|u| u.1 == unit::By::Words))),
        dual,
    }
}
