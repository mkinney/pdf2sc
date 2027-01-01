//! Do the sizes of a view agree with its lines? Only then something that looks even or equal there can be taken as such (#201).
//! Each size that the drawing gives is compared with the lines of each view that has both of its ends.
//! Provenance: original code; plane geometry. The limit is explained in docs/decisions/201-assumed.md.

use super::Given;
use super::diagonal::{aslant, ends};
use super::page::{P, View, dist, near};
use super::unplaced::{is_round, own};
use crate::file::{Drawing, File, Kind};

/// Points of the paper: how far a length on the paper may be from what its number says. A length that is measured can be off by
/// as much, because its ends are drawn no better.
pub const LIMIT: f64 = 0.2;
/// Pixels: the same on a picture, at each resolution. How many points a pixel is only says how large the page was made for its letters.
/// 95 of 100 lengths on made-up pictures at 100 to 300 dots per inch were within 0.31 to 0.41 (docs/decisions/201-assumed.md).
const PIXELS: f64 = 0.4;
/// Points: the end of a size stands at a line of the view, as in `Solver::view_of`.
const AT: f64 = 0.4;

/// The limit for this drawing, in points of its page.
pub fn limit(drawing: &Drawing) -> f64 {
    drawing.pixel.map_or(LIMIT, |points| PIXELS * points)
}

/// A size against the lines of a view.
pub struct Compared<'a> {
    pub given: &'a Given,
    /// Points from one end to the other; for a radius from the middle to the edge.
    pub points: f64,
    pub mm: f64,
    /// Whether it runs along the paper's x, and its y; a round counts for both.
    pub along: [bool; 2],
}

/// Where a line, a middle or the edge of a round of this view stands, nearest to this place along the paper's k.
fn line_at(v: &View, k: usize, at: f64) -> Option<f64> {
    let straight = v.lines.iter().chain(&v.dashed);
    let ends = straight.flat_map(|(a, b)| [a[k], b[k]]);
    let middles = v.middles.iter().filter(|(a, b)| near(a[k], b[k], 0.05));
    let rounds = v.arcs.iter().flat_map(|c| {
        let outermost = c.extremes();
        std::iter::once(c.centre[k]).chain(outermost.into_iter().map(move |p| p[k]))
    });
    let all = ends.chain(middles.map(|l| l.0[k])).chain(rounds);
    let far = |p: &f64| (p - at).abs();
    all.min_by(|a, b| far(a).total_cmp(&far(b)))
        .filter(|p| far(p) < AT)
}

fn compared<'a>(v: &View, given: &'a Given) -> Option<Compared<'a>> {
    if given.value <= 0.0 {
        return None;
    }
    if is_round(given) {
        let arc = own(v, given)?;
        let by = if given.kind == Kind::Diameter {
            2.0
        } else {
            1.0
        };
        return Some(Compared {
            given,
            points: by * arc.radius,
            mm: given.value,
            along: [true; 2],
        });
    }
    let (Kind::Length, &[p, q]) = (given.kind, given.points.as_slice()) else {
        return None;
    };
    if aslant(given).is_some() {
        let [a, b] = ends(v, given)?;
        return Some(Compared {
            given,
            points: dist(a, b),
            mm: given.value,
            along: [false; 2],
        });
    }
    let k = usize::from(!near(p[1], q[1], 0.3));
    let ends = [line_at(v, k, p[k])?, line_at(v, k, q[k])?];
    let points = (ends[1] - ends[0]).abs();
    (points > LIMIT).then_some(Compared {
        given,
        points,
        mm: given.value,
        along: [k == 0, k == 1],
    })
}

pub fn longest<'a, 'b>(all: impl Iterator<Item = &'b Compared<'a>>) -> Option<&'b Compared<'a>>
where
    'a: 'b,
{
    all.max_by(|a, b| a.points.total_cmp(&b.points))
}

/// What the drawing says about this view. What was measured before is no witness.
pub fn all<'a>(v: &View, sizes: &[&'a Given]) -> Vec<Compared<'a>> {
    let given = sizes.iter().filter(|s| !s.measured);
    given.filter_map(|s| compared(v, s)).collect()
}

/// How large a point of this view is on the part, by its longest size.
pub fn mm_per_point(v: &View, sizes: &[&Given]) -> Option<f64> {
    longest(all(v, sizes).iter()).map(|c| c.mm / c.points)
}

/// What a sheet says when nobody may measure on it, in capital letters and in the languages of the sheets that were seen.
const NOT_DRAWN_SO: [&str; 10] = [
    "NO SCALE",
    "OUT OF SCALE",
    "NICHT MASSST",
    "UNMASSST",
    "OHNE MASSSTAB",
    "PAS \u{c0} L'\u{c9}CHELLE",
    "SANS \u{c9}CHELLE",
    "SIN ESCALA",
    "FUORI SCALA",
    "\u{4e0d}\u{6309}\u{6bd4}\u{4f8b}", // not by the scale
];
/// May not be ... by.
const NOT_BY: &str = "\u{4e0d}\u{53ef}\u{6309}";
/// So many words can stand between NOT and what is not to be done: NOT DRAWN TO SCALE, NOT TO BE USED FOR SCALING.
const BETWEEN: usize = 4;
const DONE: [&str; 5] = ["SCALE", "SCALED", "SCALING", "MEASURE", "MEASURED"];
const LABEL: [&str; 2] = ["SCALE", "MASSSTAB"];
const NONE: [&str; 4] = ["NONE", "N/A", "OHNE", "KEINER"];

/// In capital letters, with one blank between its words and without the signs around them.
fn plain(text: &str) -> String {
    let text = text.replace('\u{2019}', "'").to_uppercase();
    let is_word = |c: char| c.is_alphanumeric() || "'./".contains(c);
    let words = text.split(|c| !is_word(c)).map(|w| w.trim_matches('.'));
    words
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_not(word: &str) -> bool {
    matches!(word, "NOT" | "CANNOT" | "NEVER") || word.ends_with("N'T")
}

/// Whether this text says that the drawing is not to scale, or that nobody shall measure on it.
pub fn is_against(text: &str) -> bool {
    let text = plain(text);
    let words: Vec<&str> = text.split(' ').collect();
    let forbids = |(i, w): (usize, &&str)| {
        let mut then = words[i + 1..].iter().take(BETWEEN + 1);
        is_not(w) && then.any(|w| DONE.contains(w))
    };
    NOT_DRAWN_SO.iter().any(|t| text.contains(t))
        || text.contains(NOT_BY)
        || words.iter().any(|w| w.replace('.', "") == "NTS")
        || words.iter().enumerate().any(forbids)
        || words
            .windows(2)
            .any(|w| LABEL.contains(&w[0]) && NONE.contains(&w[1]))
}

/// Whether this text says that the drawing is not to scale. That nobody shall measure on it does not say so.
pub fn is_not_drawn_so(text: &str) -> bool {
    let said = plain(text);
    let words: Vec<&str> = said.split(' ').collect();
    let phrase = |i: usize| {
        matches!(
            &words[i..],
            ["NOT", "TO", "SCALE", ..] | ["NOT", "DRAWN" | "SHOWN", "TO", "SCALE", ..]
        )
    };
    let none = |w: &[&str]| LABEL.contains(&w[0]) && NONE.contains(&w[1]);
    NOT_DRAWN_SO.iter().any(|t| said.contains(t))
        || words.iter().any(|w| w.replace('.', "") == "NTS")
        || (0..words.len()).any(phrase)
        || words.windows(2).any(none)
}

/// The same for the value of the field "scale" of a title block: NONE alone says it there.
pub fn is_no_scale(value: &str) -> bool {
    is_against(value) || is_against(&format!("{} {value}", LABEL[0]))
}

/// A text of the sheet that forbids to go by its lines, wherever it stands.
pub fn against(file: &File) -> Option<&String> {
    let sizes = file.dimensions.iter();
    let texts = sizes.flat_map(|d| d.text.iter().chain(d.words.iter()));
    let scale = file.drawing.title_block.scale.as_ref();
    let mut all = texts.chain(&file.texts);
    let field = || scale.filter(|t| is_no_scale(t));
    all.find(|t| is_against(t)).or_else(field)
}

/// How far the nearest corner of a text is behind and below this one, and how far its middle is above the line of this one, all in
/// heights of its letters. None when it is nowhere or no text with four corners.
fn beside(label: &[P], other: &[P]) -> Option<[f64; 3]> {
    let (&[a, b, _, d], &[p, _, r, _]) = (label, other) else {
        return None;
    };
    let (long, high) = (dist(a, b), dist(a, d));
    if long < SMALL || high < SMALL {
        return None;
    }
    let on = |p: P, to: P, by: f64| {
        let way = [(to[0] - a[0]) / by, (to[1] - a[1]) / by];
        (p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]
    };
    let ends = other.iter().map(|p| on(*p, b, long));
    let first = ends.fold(f64::INFINITY, f64::min);
    let top = other.iter().map(|p| on(*p, d, high));
    let top = top.fold(f64::NEG_INFINITY, f64::max);
    let middle = (on(p, d, high) + on(r, d, high)) / 2.0 - high / 2.0;
    Some([(first - long) / high, -top / high, middle / high])
}

/// Points: no letter is smaller.
const SMALL: f64 = 0.1;
/// Letters: how far the value stands from its label at most, behind it in a row or below it in a cell.
const BEHIND: f64 = 25.0;
const BELOW: f64 = 4.0;

/// What two texts say only together: the label SCALE of a title block, and NONE right behind it or below it. Also a note in two rows,
/// DO NOT over SCALE DRAWING. `texts`: each with its four corners, the lower left one first and then on along its line.
pub fn no_scale_in_two(texts: &[(&str, &[P])]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, (label, at)) in texts.iter().enumerate() {
        let said = plain(label);
        let last: Vec<&str> = said.rsplit(' ').take(BETWEEN).collect();
        let is_open = LABEL.contains(&said.as_str()) || last.iter().any(|w| is_not(w));
        if !is_open || is_against(label) {
            continue;
        }
        let others = texts.iter().enumerate().filter(|(k, _)| *k != i);
        let others: Vec<(&str, [f64; 3])> = others
            .filter_map(|(_, (text, on))| Some((*text, beside(at, on)?)))
            .collect();
        let behind = others
            .iter()
            .filter(|(_, [right, _, up])| up.abs() < 0.5 && (-0.5..BEHIND).contains(right));
        let below = others
            .iter()
            .filter(|(_, [right, down, _])| *right < BELOW && (-0.3..BELOW).contains(down));
        let next = behind.min_by(|a, b| a.1[0].total_cmp(&b.1[0]));
        let under = below.min_by(|a, b| {
            let far = |at: &[f64; 3]| at[0].max(0.0) + at[1].max(0.0);
            far(&a.1).total_cmp(&far(&b.1))
        });
        let both = next.into_iter().chain(under);
        let both = both.map(|(text, _)| format!("{} {}", label.trim(), text.trim()));
        out.extend(both.filter(|t| is_against(t)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_can_forbid_to_measure() {
        for text in [
            "DO NOT SCALE DRAWING",
            "Do not scale",
            "DON\u{2019}T SCALE",
            "NOT TO SCALE",
            "DETAIL B (N.T.S.)",
            "SCALE: NTS",
            "Scale:  none",
            "nicht ma\u{df}st\u{e4}blich",
            "DRAWING NOT TO BE SCALED",
            "NOT DRAWN TO SCALE",
            "NOT TO BE USED FOR SCALING",
            "NOT-TO-SCALE",
            "DO NOT MEASURE",
            "SCALE - NONE",
            "SCALE N/A",
        ] {
            assert!(is_against(text), "{text}");
        }
        for text in [
            "SCALE 1:2",
            "1:1",
            "VENTS",
            "FULL SCALE",
            "PARTS",
            "THRU",
            "NONE",
            "FINISH: NONE",
        ] {
            assert!(!is_against(text), "{text}");
        }
        assert!(is_no_scale("NONE") && is_no_scale("nts") && !is_no_scale("1:2"));
    }

    /// A text of letters 8 points high whose line begins here; the page counts down.
    fn at(x: f64, y: f64, wide: f64) -> [P; 4] {
        [[x, y], [x + wide, y], [x + wide, y - 8.0], [x, y - 8.0]]
    }

    #[test]
    fn a_label_and_its_value_say_it_together() {
        let label = at(100.0, 200.0, 24.0);
        let said = |all: &[(&str, [P; 4])]| {
            let all: Vec<(&str, &[P])> = all.iter().map(|(t, on)| (*t, &on[..])).collect();
            no_scale_in_two(&all)
        };
        for value in [at(225.0, 200.0, 20.0), at(110.0, 212.0, 20.0)] {
            assert_eq!(said(&[("SCALE:", label), ("NONE", value)]), ["SCALE: NONE"]);
            // Upright on the page, as on a sheet that lies on its side.
            let up = |on: [P; 4]| on.map(|[x, y]| [y, -x]);
            assert_eq!(said(&[("NONE", up(value)), ("SCALE", up(label))]).len(), 1);
        }
        let below = at(100.0, 212.0, 60.0);
        assert_eq!(
            said(&[("DO NOT", label), ("SCALE DRAWING", below)]).len(),
            1
        );
        // The value of another label: its own one is nearer, or it stands in another row or far away.
        let finish = [
            ("FINISH", at(160.0, 200.0, 24.0)),
            ("NONE", at(160.0, 212.0, 20.0)),
        ];
        let [head, none] = finish;
        assert!(
            said(&[
                ("SCALE", label),
                ("1:2", at(100.0, 212.0, 12.0)),
                head,
                none
            ])
            .is_empty()
        );
        assert!(said(&[("SCALE", label), ("1:2", at(150.0, 200.0, 12.0)), none]).is_empty());
        assert!(said(&[("SCALE", label), ("NONE", at(100.0, 300.0, 20.0))]).is_empty());
    }
}
