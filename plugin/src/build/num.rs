//! A number in mm that knows how it follows from the sizes of the drawing. So each place of the part is
//! written as a formula of the parameters, and changing a parameter changes the part.
//! Provenance: original code; school arithmetic. How a formula is written follows SolidCraft's guide to
//! parameters (docs/book/src/guide/parameters.md).

use std::collections::BTreeMap;

/// A formula has `{3}` where the name of the parameter of size 3 will stand.
#[derive(Clone, Debug, PartialEq)]
enum Form {
    /// So many times each size, and so many mm.
    Sum(BTreeMap<usize, f64>, f64),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub value: f64,
    form: Form,
}

/// Below this a factor is none: sums of sizes only add, subtract, halve and double.
const NONE: f64 = 1e-9;

impl Num {
    pub fn size(index: usize, value: f64) -> Self {
        let form = Form::Sum(BTreeMap::from([(index, 1.0)]), 0.0);
        Num { value, form }
    }

    /// A length of ours, which no size gives: zero, or how far a cut goes on past the part.
    pub fn plain(value: f64) -> Self {
        let form = Form::Sum(BTreeMap::new(), value);
        Num { value, form }
    }

    pub fn zero() -> Self {
        Num::plain(0.0)
    }

    pub fn add(&self, other: &Num) -> Num {
        self.with(other, 1.0)
    }

    pub fn sub(&self, other: &Num) -> Num {
        self.with(other, -1.0)
    }

    fn with(&self, other: &Num, sign: f64) -> Num {
        let value = self.value + sign * other.value;
        let form = match (&self.form, &other.form) {
            (Form::Sum(a, c), Form::Sum(b, d)) => {
                let mut all = a.clone();
                for (i, n) in b {
                    *all.entry(*i).or_insert(0.0) += sign * n;
                }
                all.retain(|_, n| n.abs() > NONE);
                Form::Sum(all, c + sign * d)
            }
            _ if other.is_zero() => self.form.clone(),
            _ if self.is_zero() && sign > 0.0 => other.form.clone(),
            _ if sign > 0.0 => Form::Text(format!("{} + {}", self.text(), other.text())),
            _ => Form::Text(format!("{} - {}", self.text(), other.atom())),
        };
        Num { value, form }
    }

    pub fn times(&self, by: f64) -> Num {
        let form = match &self.form {
            Form::Sum(all, c) => Form::Sum(all.iter().map(|(i, n)| (*i, n * by)).collect(), c * by),
            _ if by == 1.0 => self.form.clone(),
            _ if by == -1.0 => Form::Text(format!("0 mm - {}", self.atom())),
            _ => Form::Text(format!("{by} * {}", self.atom())),
        };
        Num {
            value: self.value * by,
            form,
        }
    }

    pub fn mul(&self, other: &Num) -> Num {
        Num {
            value: self.value * other.value,
            form: Form::Text(format!("{} * {}", self.atom(), other.atom())),
        }
    }

    pub fn div(&self, other: &Num) -> Num {
        Num {
            value: self.value / other.value,
            form: Form::Text(format!("{} / {}", self.atom(), other.atom())),
        }
    }

    /// Times a number that stands in the formula as `what`: `* cos({3})`.
    pub fn by(&self, what: &str, by: f64) -> Num {
        Num {
            value: self.value * by,
            form: Form::Text(format!("{} {what}", self.atom())),
        }
    }

    /// The formula of a sum of angles: what is plain in it are degrees, and no mm.
    pub fn degrees(&self) -> String {
        self.text().replace(" mm", " deg")
    }

    /// The root of a sum of squares: each with its sign.
    pub fn root(squares: &[(f64, &Num)]) -> Num {
        let mut text = String::new();
        let mut value = 0.0;
        for (sign, n) in squares {
            value += sign * n.value * n.value;
            let join = match (text.is_empty(), *sign > 0.0) {
                (true, true) => "",
                (true, false) => "0 mm^2 - ",
                (false, true) => " + ",
                (false, false) => " - ",
            };
            text += &format!("{join}{}^2", n.atom());
        }
        Num {
            value: value.max(0.0).sqrt(),
            form: Form::Text(format!("sqrt({text})")),
        }
    }

    fn is_zero(&self) -> bool {
        matches!(&self.form, Form::Sum(all, c) if all.is_empty() && *c == 0.0)
    }

    /// Whether no size of the drawing stands in it.
    pub fn is_plain(&self) -> bool {
        matches!(&self.form, Form::Sum(all, _) if all.is_empty())
    }

    /// The one size that it is, when it is that and nothing else.
    pub fn only(&self) -> Option<usize> {
        match &self.form {
            Form::Sum(all, c) if all.len() == 1 && *c == 0.0 => all
                .iter()
                .next()
                .filter(|(_, n)| (n.abs() - 1.0).abs() < NONE)
                .map(|(i, _)| *i),
            _ => None,
        }
    }

    /// The formula in brackets when something stands beside it.
    fn atom(&self) -> String {
        let text = self.text();
        let one = text.starts_with('{') && text.find('}') == Some(text.len() - 1);
        if one { text } else { format!("({text})") }
    }

    pub fn text(&self) -> String {
        let (all, constant) = match &self.form {
            Form::Text(text) => return text.clone(),
            Form::Sum(all, constant) => (all, *constant),
        };
        let mut terms: Vec<(f64, String)> = all
            .iter()
            .map(|(i, n)| {
                let by = n.abs();
                let term = if (by - 1.0).abs() < NONE {
                    format!("{{{i}}}")
                } else if (by - 0.5).abs() < NONE {
                    format!("{{{i}}} / 2")
                } else {
                    format!("{by} * {{{i}}}")
                };
                (*n, term)
            })
            .collect();
        if constant != 0.0 {
            terms.push((constant, format!("{} mm", constant.abs())));
        }
        // What is added first, so that a formula seldom begins with a minus.
        terms.sort_by_key(|(n, _)| *n < 0.0);
        let mut out = String::new();
        for (n, term) in terms {
            out += match (out.is_empty(), n < 0.0) {
                (true, false) => "",
                (true, true) => "-",
                (false, false) => " + ",
                (false, true) => " - ",
            };
            out += &term;
        }
        if out.is_empty() { "0 mm".into() } else { out }
    }
}

/// The sizes that stand in a formula.
pub fn sizes_in(text: &str) -> impl Iterator<Item = usize> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split('}').next()?.parse().ok())
}

/// Words of the drawing for the text of a plan, where `{3}` and `<12>` stand for a size and a length.
pub fn plain(words: &str) -> String {
    words.replace(['<', '{'], "(").replace(['>', '}'], ")")
}

/// The formula with the names of the parameters.
pub fn named(text: &str, name: impl Fn(usize) -> String) -> String {
    let mut parts = text.split('{');
    let mut out: String = parts.next().unwrap_or_default().into();
    for part in parts {
        match part
            .split_once('}')
            .and_then(|(i, rest)| Some((i.parse().ok()?, rest)))
        {
            Some((i, rest)) => out += &(name(i) + rest),
            None => out += part,
        }
    }
    out
}

/// How deep a hole is.
#[derive(Clone, Debug, PartialEq)]
pub struct Depth {
    pub size: usize,
    /// In mm.
    pub value: f64,
}

impl Depth {
    pub fn num(&self) -> Num {
        Num::size(self.size, self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_formula_says_how_a_place_follows() {
        let (a, b, d) = (
            Num::size(0, 120.0),
            Num::size(3, 15.0),
            Num::size(4, 9.0).times(0.5),
        );
        assert_eq!(a.sub(&b).add(&d).text(), "{0} + {4} / 2 - {3}");
        assert_eq!(b.sub(&b).text(), "0 mm");
        assert_eq!(b.times(-1.0).text(), "-{3}");
        assert_eq!(a.add(&Num::plain(1.0)).text(), "{0} + 1 mm");
        assert_eq!(a.sub(&b).only(), None);
        assert_eq!(a.add(&Num::zero()).only(), Some(0));
        let root = Num::root(&[(1.0, &a), (-1.0, &a.sub(&b))]);
        assert_eq!(root.text(), "sqrt({0}^2 - ({0} - {3})^2)");
        assert!((root.value - (120.0_f64 * 120.0 - 105.0 * 105.0).sqrt()).abs() < 1e-12);
        assert_eq!(a.sub(&root).text(), "{0} - (sqrt({0}^2 - ({0} - {3})^2))");
        assert_eq!(b.add(&root).times(2.0).value, 2.0 * (15.0 + root.value));
        assert_eq!(a.mul(&b).div(&d).text(), "({0} * {3}) / ({4} / 2)");
    }

    #[test]
    fn names_stand_in_the_place_of_the_sizes() {
        let name = |i: usize| format!("size_{i}");
        assert_eq!(named("{0} + {12} / 2", name), "size_0 + size_12 / 2");
        assert_eq!(named("1 mm", name), "1 mm");
        assert_eq!(sizes_in("{0} + {12} / 2").collect::<Vec<_>>(), vec![0, 12]);
    }
}
