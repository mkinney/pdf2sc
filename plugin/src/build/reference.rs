//! A round that has only a size for reference, and the lengths for reference that a part needs.
//! Provenance: original code.

use super::follows::{COUNT, EITHER, MIDDLE, WHICH};
use super::given::Sizes;
use super::heard::HEARD;
use super::num::sizes_in;
use super::page::{P, circle, dist, near};
use super::places::NO_SIZE;
use super::plan::Plan;
use super::unplaced::is_round;
use super::{Given, Res, Stop, stop};
use crate::file::Kind;
use std::cell::RefCell;
use std::collections::BTreeSet;

/// A round that has no other size than one for reference is made with that one. `turned`: diameters stand beside each other
/// along one axis. Takes them out of those that were set aside.
pub fn only_for_reference(sizes: &mut Sizes, turned: bool) -> Res<Vec<String>> {
    let mut told = Vec::new();
    for (s, usable) in std::mem::take(&mut sizes.aside) {
        let has_other = |(c, r): (P, f64)| {
            sizes.used.iter().filter(|o| is_round(o)).any(|o| {
                let there = circle(&o.points).filter(|(_, own)| near(*own, r, 0.6));
                let same = |(m, _): (P, f64)| {
                    turned && near(m[1], c[1], 1.0) || o.count > 1 || o.typical || dist(m, c) < 1.0
                };
                there.is_some_and(same)
            })
        };
        if !is_round(&s) || circle(&s.points).is_none_or(has_other) {
            sizes.aside.push((s, usable));
            continue;
        }
        if !usable {
            return Err(stop("a size that nobody has confirmed", &s.name()));
        }
        told.push(format!(
            "{} is for reference only, and it is taken because this round has no other size",
            s.name()
        ));
        sizes.used.push(s);
    }
    Ok(told)
}

/// Why there is no part, and which size is for reference only: it is not used, but it may be what the person looks for.
pub fn hint(why: Stop, aside: &[(Given, bool)]) -> Stop {
    // A length is no help at a round.
    let round = !why.rule.contains("place");
    let is = |s: &&(Given, bool)| matches!(s.0.kind, Kind::Diameter | Kind::Radius) == round;
    match aside.iter().find(is) {
        Some((s, _)) if why.rule.contains("without a size") => Stop {
            about: format!("{}; {} is only for reference", why.about, s.name()),
            ..why
        },
        _ => why,
    }
}

/// The part with the lengths for reference that no other size stands for.
/// `made`: builds it from its sizes.
pub fn by_reference(all: &Sizes, made: impl Fn(Sizes) -> Res<Plan>) -> Res<Plan> {
    let with = |wanted: &dyn Fn(usize) -> bool| {
        let is = |(s, usable): &(Given, bool)| {
            *usable && s.kind == Kind::Length && s.points.len() == 2 && wanted(s.size)
        };
        let mut sizes = all.clone();
        let (taken, aside): (Vec<_>, Vec<_>) = sizes.aside.into_iter().partition(is);
        let names: Vec<String> = taken.iter().map(|s| s.0.name()).collect();
        sizes.used.extend(taken.into_iter().map(|s| s.0));
        sizes.aside = aside;
        made(sizes).map(|plan| (plan, names))
    };
    // With all of them it shows which ones a place goes by. The others stay aside.
    let (plan, _) = with(&|_| true)?;
    let texts: Vec<String> = plan.steps.iter().map(|s| s.1.to_string()).collect();
    let needed: BTreeSet<usize> = texts.iter().flat_map(|t| sizes_in(t)).collect();
    let (mut plan, names) = with(&|size| needed.contains(&size))?;
    plan.assumed.extend(names.iter().map(|name| {
        format!(
            "{name} is for reference only, and it is taken because no other size gives this place"
        )
    }));
    Ok(plan)
}

/// `out`, and when a place has no size in it, once more with the lengths for reference.
pub fn or_by_reference(
    all: &Sizes,
    out: Res<Plan>,
    made: impl Fn(Sizes) -> Res<Plan>,
) -> Res<Plan> {
    match out {
        // Without any size for reference it would be the same again, and a list of missing sizes asks many times.
        Err(why) if all.aside.is_empty() => Err(why),
        Err(why) if [NO_SIZE, COUNT, EITHER, MIDDLE, WHICH, HEARD].contains(&why.rule.as_str()) => {
            // What stops the part with them says more, unless it is about the lengths again.
            let again = ["place", "add up", "length"];
            by_reference(all, made).map_err(|other| {
                // A size for reference goes before one that is measured.
                let same = again.iter().any(|words| other.rule.contains(words));
                if same && other.rule != NO_SIZE {
                    why
                } else {
                    other
                }
            })
        }
        out => out,
    }
}

/// What a length for reference has that contradicts a middle line.
pub const OFF_THE_LINE: &str = "does not fit a middle line that is drawn in the middle of its view";

/// `made`, and it is kept which length for reference spoke against a middle line.
pub fn noted(heard: &RefCell<Option<String>>, made: Res<Plan>) -> Res<Plan> {
    made.inspect_err(|why| {
        if why.rule == HEARD {
            heard.borrow_mut().get_or_insert_with(|| why.about.clone());
        }
    })
}

/// `made`, and when there is no part because of such a length, once more as if the sheet had no middle line. The lengths for reference
/// that the part goes by then have a mark, because the drawing contradicts itself.
pub fn or_without(
    all: Sizes,
    heard: &RefCell<Option<String>>,
    made: impl Fn(Sizes) -> Res<Plan>,
) -> Res<Plan> {
    let first = made(all.clone());
    let Some(name) = first.as_ref().err().and_then(|_| heard.borrow().clone()) else {
        return first;
    };
    let aside: BTreeSet<usize> = all.aside.iter().map(|s| s.0.size).collect();
    let mut plan = made(Sizes {
        no_middle: true,
        ..all
    })?;
    let text =
        format!("{name} is for reference only and {OFF_THE_LINE}: the part goes by the numbers");
    let its = plan.sizes.iter().filter(|i| aside.contains(i));
    let its = its.map(|i| (*i, text.clone()));
    plan.rounded.extend(its);
    plan.assumed.push(text);
    Ok(plan)
}
