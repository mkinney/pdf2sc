//! Whether the sizes of a view that stays as it is drawn agree with each other and with its lines (#359). Where no size moves the view,
//! nothing else shows that 20 + 80 is not 100.5. Only the places that a size measures are looked at, so that a full view is no trouble.
//! Provenance: original code.

use super::held::{Dim, Exact, How, places, rules, take, tried};
use super::solve::{Curve, Rule, Shape, System, Work, miss};
use std::collections::BTreeSet;
use std::rc::Rc;

/// The same rule with other numbers for its places and curves.
fn renumbered(
    rule: Rule,
    p: &mut dyn FnMut(usize) -> usize,
    c: &mut dyn FnMut(usize) -> usize,
) -> Rule {
    match rule {
        Rule::Level(k, a, b) => Rule::Level(k, p(a), p(b)),
        Rule::On(a, l) => Rule::On(p(a), c(l)),
        Rule::Touch(l, m, a) => Rule::Touch(c(l), c(m), p(a)),
        Rule::Equal(l, m) => Rule::Equal(c(l), c(m)),
        Rule::Parallel(l, m) => Rule::Parallel(c(l), c(m)),
        Rule::Closed(l) => Rule::Closed(c(l)),
        Rule::Hold(k, a) => Rule::Hold(k, p(a)),
        Rule::Along(k, a, b) => Rule::Along(k, p(a), p(b)),
        Rule::Far(a, b) => Rule::Far(p(a), p(b)),
        Rule::Apart(a, l) => Rule::Apart(p(a), c(l)),
        Rule::Wide(l, double) => Rule::Wide(c(l), double),
        Rule::Turn(l, m, back) => Rule::Turn(c(l), c(m), back),
    }
}

/// The places and curves that the sizes measure, and what the sizes say of them.
struct Part {
    shape: Shape,
    /// For each size: what a round got for it, what it says beside its number, and its rule.
    each: Vec<[Vec<Rule>; 3]>,
}

impl Part {
    fn new(shape: &Shape, dims: &[&Dim]) -> Self {
        let (mut spots, mut curves) = (BTreeSet::new(), BTreeSet::new());
        let each = dims.iter().map(|d| {
            let tie = &d.tie;
            [tie.own.clone(), tie.with.clone(), vec![tie.rule]]
        });
        let each: Vec<[Vec<Rule>; 3]> = each.collect();
        for rule in each.iter().flatten().flatten() {
            let mut spot = |p| {
                spots.insert(p);
                p
            };
            let mut curve = |c| {
                curves.insert(c);
                c
            };
            renumbered(*rule, &mut spot, &mut curve);
        }
        spots.extend(
            curves
                .iter()
                .flat_map(|c: &usize| places(&shape.curves[*c])),
        );
        let (spots, curves): (Vec<usize>, Vec<usize>) =
            (spots.into_iter().collect(), curves.into_iter().collect());
        // All of them are in the lists.
        let spot = |p: usize| spots.binary_search(&p).unwrap_or_default();
        let curve = |c: usize| curves.binary_search(&c).unwrap_or_default();
        let one = |c: &usize| match shape.curves[*c] {
            Curve::Line(a, b) => Curve::Line(spot(a), spot(b)),
            Curve::Circle(m) => Curve::Circle(spot(m)),
            Curve::Arc(m, a, b) => Curve::Arc(spot(m), spot(a), spot(b)),
        };
        let new = |rules: Vec<Rule>| -> Vec<Rule> {
            let rules = rules.into_iter();
            rules
                .map(|r| renumbered(r, &mut |p| spot(p), &mut |c| curve(c)))
                .collect()
        };
        Part {
            each: each.into_iter().map(|rules| rules.map(new)).collect(),
            shape: Shape {
                spots: spots.iter().map(|p| shape.spots[*p]).collect(),
                curves: curves.iter().map(one).collect(),
                radii: curves.iter().map(|c| shape.radii[*c]).collect(),
            },
        }
    }

    /// What each size would be when those before it hold. None when that takes too much work.
    fn said(&self, dims: &[&Dim], exact: Exact, work: &Rc<Work>) -> Option<Vec<f64>> {
        let drawn = &self.shape;
        let mut system = System::within(drawn.clone(), work.clone());
        for k in 0..2 {
            system.add(Rule::Hold(k, 0), drawn.spots.first()?[k]);
        }
        for rule in in_line(drawn, exact.level) {
            system.add(rule, 0.0);
        }
        for rule in rules(drawn, exact) {
            take(&mut system, rule, 0.0);
        }
        for own in self.each.iter().flat_map(|e| &e[0]) {
            system.add(*own, 0.0);
        }
        // Lengths along an axis and circles always come together. Behind a slope or an angle each one has to be tried.
        let mut bent = false;
        for ([_, with, rule], dim) in self.each.iter().zip(dims) {
            let side = |rule: Rule| drawn.measure(rule).unwrap_or(1.0).signum();
            let with = with.iter().map(|r| (*r, 0.0));
            let its = rule.iter().map(|r| (*r, dim.value * side(*r)));
            for (rule, wanted) in with.chain(its) {
                let easy = match rule {
                    Rule::Along(..) => true,
                    Rule::Wide(c, _) | Rule::Equal(c, _) => {
                        matches!(drawn.curves[c], Curve::Circle(_))
                    }
                    _ => false,
                };
                if easy && !bent {
                    system.add(rule, wanted);
                } else {
                    bent |= tried(&mut system, rule, wanted);
                }
            }
        }
        let comes = system.settle() && !work.is_over();
        let rules = self.each.iter().flat_map(|e| &e[2]);
        let is = rules.map(|r| system.shape.measure(*r).unwrap_or_default().abs());
        comes.then(|| is.collect())
    }
}

/// Places that are drawn at one height of an axis are there together, with or without a line between them.
fn in_line(shape: &Shape, level: f64) -> Vec<Rule> {
    let mut out = Vec::new();
    for k in 0..2 {
        let mut all: Vec<usize> = (0..shape.spots.len()).collect();
        let at = |p: usize| shape.spots[p][k];
        all.sort_by(|a, b| at(*a).total_cmp(&at(*b)));
        let mut first = None;
        for p in all {
            match first {
                Some(f) if at(p) - at(f) < level => out.push(Rule::Level(k, f, p)),
                _ => first = Some(p),
            }
        }
    }
    out
}

/// Of the sizes that only measure: which contradicts those before it, which is not as long as its line, and which could not be compared.
/// `shape`: the view as it is drawn, and as it stays.
pub fn compare(shape: &Shape, dims: &mut [Dim], exact: Exact, work: &Rc<Work>) {
    let asked: Vec<usize> = (0..dims.len())
        .filter(|i| dims[*i].how == How::Follows)
        .collect();
    if asked.is_empty() {
        return;
    }
    let its: Vec<&Dim> = asked.iter().map(|i| &dims[*i]).collect();
    let said = Part::new(shape, &its).said(&its, exact, work);
    for (n, i) in asked.into_iter().enumerate() {
        let dim = &mut dims[i];
        let turn = matches!(dim.tie.rule, Rule::Turn(..));
        let slack = 2.0 * exact.slack[usize::from(turn)] + 1e-6;
        let far = |is: f64| miss(dim.tie.rule, is, dim.value).abs();
        let now = shape.measure(dim.tie.rule).unwrap_or_default().abs();
        let said = said.as_ref().map(|all| all[n]);
        dim.how = match said {
            Some(others) if far(others) > slack => How::Off {
                now,
                others: Some(others),
            },
            // The two marks of a size are not more exact than that, and an angle was looked at before.
            _ if !turn && far(now) > slack + 2.0 * exact.mark => How::Off { now, others: None },
            Some(_) => How::Follows,
            None => How::Unknown,
        };
    }
}
