//! What limits a general tolerance to some sizes: a range (OVER 100 MM), another value, a kind of feature or a material, in the lines
//! around it, and each text right at it that is not understood (understood.rs). Which sizes are meant is not worked out: the drawing
//! asks.
//! Provenance: port of `web/page/read-limited.js`, of this repository; what is not understood, and headings in larger letters: #73.

use super::captions::{Near, values_of};
use super::ground::Ground;
use super::letters::tidy;
use super::pattern::patterns;
use super::run::Run;
use super::statement::statement;
use super::understood::{is_cut, is_understood};
use super::value::plain;

const NO: &str = "(?<![A-ZÄÖÜß])";
const END: &str = "(?![A-ZÄÖÜß])";
const BOUND: &str = r"(\d+(?:[.,]\d+)?)";
const UNIT: &str = r#"(?: ?(?:MM|IN(?:CH(?:ES)?)?\.?|"))?"#;
const FINE: &str = "(?:R[AZ]|RMS|AA)";

patterns! {
    RANGE = any_case(r"{NO}(?:OVER|UP TO|UNDER|ABOVE|BELOW|BEYOND|BETWEEN|EXCEEDS?|EXCEEDING|(?:LESS|MORE) THAN|(?:GREAT|LARG|SMALL|LONG|SHORT)ER|INCL(?:USIVE)?|ÜBER|UNTER|BIS|AB){END}");
    SIGNS = any_case(r"[<>≤≥]|\d.*\b(?:MAX|MIN)\b");
    /// A whole range line, with its name or without. THRU needs both bounds: a hole marked just THRU is no range.
    SPAN = any_case(r"^\(?(?:(?:SIZES?|DIMENSIONS?|LENGTHS?) )?{BOUND}(?: ?(?:-|TO|THRU|THROUGH|\.{{2,3}}) ?{BOUND}{UNIT}|{UNIT} AND (?:MORE|UP))\)?$");
    PART = any_case(r"{NO}(?:HOLES?|BORES?|SHAFTS?|SLOTS?|THREADS?|KEYWAYS?|CASTINGS?|FORGINGS?|WELD(?:S|ED|MENTS?)?|MACHINED|CAST|SURFACES?|ONLY|BOHRUNG(?:EN)?|WELLEN?|STEEL|ALUMIN(?:I?UM)|BRASS|BRONZE|COPPER|TITANIUM|IRON|PLASTICS?|WOOD|SHEET METAL|STAHL|MESSING|KUNSTSTOFF){END}");
    /// Another field of the title block, or a surface: the lines of the tolerance end here.
    OTHER = any_case(r"^(?:MATERIAL|MAT'?L|WERKSTOFF|FINISH|OBERFL|PLATING|COATING|HEAT TREAT|TITLE|DWG|DRAWING (?:NO|NUMBER|TITLE)|PART (?:NO|NUMBER|NAME)|REV|SCALE|SHEET(?! METAL)|DATE|DRAWN|CHECKED|APPR|WEIGHT|BENENNUNG|MA(?:SS|ß)STAB)");
    /// How rough a surface may be, as a line of its own: SURFACES 63 RA UNLESS OTHERWISE NOTED. It says nothing about a length.
    ROUGH = any_case(r"^(?:\d{{1,2}}[.)] )?(?:(?:ALL|MACHINED|OTHER) )*(?=.*(?:{FINE}|FINISH|ROUGHNESS|TEXTURE)\b)(?:SURFACES?|(?:SURFACE )?(?:FINISH|ROUGHNESS|TEXTURE))(?: (?:FINISH|ROUGHNESS|TEXTURE))?(?: (?:TO BE|IS|ARE))?[ :=]*(?:{FINE} ?)?\d+(?:[.,]\d+)? ?(?:[µμ] ?(?:M|IN)\.?|MICRO ?-?INCH(?:ES)?|MICRONS?)? ?{FINE}?(?: MAX\.?| OR BETTER)?(?:,? UNLESS OTHERWISE (?:NOTED|SPECIFIED|STATED|SHOWN|INDICATED))?\.?$");
    WORD = any_case(r"[A-ZÄÖÜ]{{3}}");
    /// A note of its own begins.
    NUMBERED = new(r"^\d{{1,2}}[.)] ");
}

const LINES: usize = 12;
/// Of the nearest texts: a page can hold thousands on one place.
const MOST: usize = 150;
/// Letters of one line are as large as the others; a heading can be so many times larger.
const ALIKE: f64 = 1.3;
const HEADING: f64 = 2.2;

/// Does a word stand with a value, as in HOLES ±0.1?
pub fn is_of_a_kind(text: &str) -> bool {
    WORD.is(&tidy(text))
}

/// Another field of the title block?
pub(super) fn is_field(text: &str) -> bool {
    OTHER.is(text)
}

pub(super) fn is_rough(text: &str) -> bool {
    ROUGH.is(text)
}

pub fn is_range(text: &str) -> bool {
    let is_span = || {
        let Some(m) = SPAN.find(text) else {
            return false;
        };
        let bound = |i: usize| m.group(i).and_then(|n| plain(&n));
        bound(2).is_none_or(|to| bound(1).is_some_and(|from| from < to))
    };
    RANGE.is(text) || SIGNS.is(text) || is_span()
}

/// A text near the tolerance. `field`: another field begins; `first`: a note with its number begins; `taken`: it is the value of a
/// label.
struct Line {
    id: usize,
    text: String,
    field: bool,
    first: bool,
    taken: bool,
}

impl Line {
    fn of(id: usize, r: &Run) -> Self {
        let text = tidy(&r.text);
        Self {
            id,
            field: OTHER.is(&text),
            first: NUMBERED.is(&text),
            taken: false,
            text,
        }
    }
}

/// The texts of the page that can limit a value: `texts` those that can, `values` the ones with a ± that was not taken.
pub struct Around<'a> {
    pub runs: &'a [Run],
    pub ground: &'a Ground,
    pub texts: Vec<usize>,
    pub values: Vec<usize>,
    /// Is it a size of the drawing, whose words speak of itself?
    pub is_size: Vec<bool>,
}

/// Where a text stands to the value: `next`: in the next line or close beside; `close`: also behind lines of nothing but known words;
/// `over`: above it.
#[derive(Clone, Copy)]
struct Place {
    next: bool,
    close: bool,
    over: bool,
}

impl Around<'_> {
    fn says(&self, r: &Run, n: &Line, at: Place) -> bool {
        !n.field
            && !ROUGH.is(&n.text)
            && (is_range(&n.text)
                || self.values.contains(&n.id)
                || (at.close && !self.is_size[n.id] && self.is_of_some(r, n, at)))
    }

    /// Does a text right at the value name some sizes, or something that is not understood?
    fn is_of_some(&self, r: &Run, n: &Line, at: Place) -> bool {
        let o = &self.runs[n.id];
        let times = o.size / r.size;
        let is_line = times.max(1.0 / times) < ALIKE;
        let is_part = PART.is(&n.text);
        if is_line && is_part && at.next {
            return true;
        }
        // A word in the next cell of the title block, or the value of another field, is not about the tolerance.
        (is_line || (at.over && (1.0..HEADING).contains(&times)))
            && (is_part || !is_understood(&n.text))
            && !is_cut(r, o, self.ground)
            && !n.taken
    }

    /// The text that limits the value at `i`.
    pub fn limit_of(&self, i: usize) -> Option<usize> {
        let r = &self.runs[i];
        let aside = |o: &Run| (o.x0 - r.x1).max(r.x0 - o.x1);
        let far = |o: &Run| (o.y - r.y).abs() + aside(o).max(0.0);
        let mut ids: Vec<usize> = self.texts.iter().copied().filter(|k| *k != i).collect();
        ids.retain(|k| {
            let o = &self.runs[*k];
            far(o) < 2.6 * LINES as f64 * r.size && r.same_way(o)
        });
        ids.sort_by(|a, b| far(&self.runs[*a]).total_cmp(&far(&self.runs[*b])));
        ids.truncate(MOST);
        let mut near: Vec<Line> = ids.iter().map(|k| Line::of(*k, &self.runs[*k])).collect();
        let texts: Vec<Near> = near.iter().map(|n| (n.id, n.text.as_str())).collect();
        let taken = values_of(self.runs, r, &texts);
        for n in &mut near {
            n.taken = taken.contains(&n.id);
        }
        let at = |next| Place {
            next,
            close: next,
            over: false,
        };
        let beside = near.iter().find(|n| {
            let o = &self.runs[n.id];
            (o.y - r.y).abs() < 0.5 * r.size
                && aside(o) < 15.0 * r.size
                && self.says(r, n, at(aside(o) < 4.0 * r.size))
        });
        if let Some(n) = beside {
            return Some(n.id);
        }
        let own = Line::of(i, r);
        self.in_lines(r, &own, &near, true)
            .or_else(|| self.in_lines(r, &own, &near, false))
    }

    /// Line by line, up or down, as long as they follow each other closely. Another field or note right there ends them, also when
    /// what stands behind it is still near. The number of the own note stands in its first line: nothing above it counts.
    fn in_lines(&self, r: &Run, own: &Line, near: &[Line], up: bool) -> Option<usize> {
        // In points: which of two is nearer does not depend on their letters.
        let gap = |n: &Line, a: &Line| {
            let (n, a) = (self.runs[n.id].y, self.runs[a.id].y);
            if up { n - a } else { a - n }
        };
        let next = |n: &Line, a: &Line, wide: f64| {
            let (o, b) = (&self.runs[n.id], &self.runs[a.id]);
            // The room below a heading is that of its own letters.
            let size = if up { b.size.max(o.size) } else { b.size };
            gap(n, a) > 0.5 * size
                && gap(n, a) < 2.6 * size
                && o.x0 < b.x1 + wide * b.size
                && o.x1 > b.x0 - wide * b.size
        };
        let mut row = vec![own];
        let mut close = true;
        for i in 0..LINES {
            row.retain(|a| !up || !a.first);
            let from: Vec<(&Line, f64)> = row
                .iter()
                .map(|a| {
                    let ends = near.iter();
                    let ends = ends.filter(|n| (n.field || n.first) && next(n, a, 0.0));
                    (*a, ends.map(|n| gap(n, a)).fold(f64::INFINITY, f64::min))
                })
                .collect();
            let follows = |n: &&Line| {
                !row.iter().any(|a| a.id == n.id)
                    && !n.field
                    && (up || !n.first)
                    && from.iter().any(|(a, end)| {
                        next(n, a, 2.0) && gap(n, a) <= end + 0.3 * self.runs[a.id].size
                    })
            };
            let here: Vec<&Line> = near.iter().filter(follows).collect();
            let at = Place {
                next: i == 0,
                close,
                over: up,
            };
            if let Some(n) = here.iter().find(|n| self.says(r, n, at)) {
                return Some(n.id);
            }
            close &= here.iter().all(|n| statement(&n.text).unknown == 0);
            if here.is_empty() {
                break;
            }
            row = here;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{ROUGH, is_range};

    #[test]
    fn a_range_is_known_by_its_words_or_its_bounds() {
        for text in [
            "OVER 100 MM",
            "6 - 30",
            "0 TO 6 IN",
            "Ø > 10",
            "UP TO 24",
            "120 AND UP",
        ] {
            assert!(is_range(text), "{text}");
        }
        for text in ["30 - 6", "THRU", "±0.1", "ANGLES"] {
            assert!(!is_range(text), "{text}");
        }
    }

    #[test]
    fn the_roughness_of_a_surface_is_no_limit() {
        assert!(ROUGH.is("SURFACES 63 RA UNLESS OTHERWISE NOTED"));
        assert!(ROUGH.is("SURFACE FINISH 32"));
        assert!(!ROUGH.is("MACHINED SURFACES ±.1") && !ROUGH.is("ON SURFACES 63 RA"));
    }
}
