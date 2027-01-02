//! What the check is given beside the part: the views with the side that each shows and its scale, the sizes at their places,
//! and the strokes of the sheet. Places are points of 1/72 inch from the top left corner of the page, y down, as in the
//! crate `sheet`; lengths of the part are in the unit of the sheet.
//! Provenance: original code. The fields follow the labels of the made-up sheets (tests/sheets/README.md) and `sheet::Span`.

use crate::draw::Frame;
use crate::flat::Path;
use crate::geo::P2;
use crate::part::Part;
use pdf2sc_sheet::{Area, Reading, Shows, Sort, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Length,
    Diameter,
    Radius,
    Depth,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// Between two places of a view, measured along the dimension line `line`.
    Between { from: P2, to: P2, line: [P2; 2] },
    /// At a round of a view.
    Round { middle: P2, radius: f64 },
    /// At no line: how thick all of the part is towards the eye of its view, as a note says it.
    Thick,
    /// At something that the check has no word for, such as a thread. It says nothing about this size, so whoever makes the
    /// input has to look at it: no doubt about it is closed here, and what it fixes is not called loose.
    NoWord,
}

/// A size at its place: slices 4, 6 and 7 together.
#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    pub kind: Kind,
    /// In the unit of the sheet. None: a letter stands there and no number.
    pub value: Option<f64>,
    /// One of the last digit as it is written: 0.001 for 0.375, and an eighth for 3/8.
    pub step: f64,
    pub count: u32,
    /// The view that it is in, by its number.
    pub view: usize,
    pub place: Place,
    /// Its line is not as long as its number says, and that is no fault: a broken view, an underlined number.
    pub not_to_scale: bool,
    /// It is measured from a line where the part has nothing, such as the middle line of the outline. That the part has nothing there is no
    /// finding then, and only that: its number is held against its line as any other.
    pub from_nothing: bool,
    /// As it stands on the sheet, for a sentence about it.
    pub words: String,
}

impl Size {
    /// A size from the seams: the reading of slice 4 at the span of slice 6, as slice 7 tied them. None for what is no
    /// length and no round (an angle, a thread, a note), which the check does not count yet.
    pub fn of(reading: &Reading, span: &Span) -> Option<Self> {
        let kind = match reading.sort {
            Sort::Length => Kind::Length,
            Sort::Diameter => Kind::Diameter,
            Sort::Radius => Kind::Radius,
            Sort::Depth => Kind::Depth,
            _ => return None,
        };
        let place = match span.shows {
            // The seam has no dimension line, so the way between the two places is taken: right where they are level.
            Shows::Length => Place::Between {
                from: span.from,
                to: span.to,
                line: [span.from, span.to],
            },
            Shows::Round { middle, radius } => Place::Round { middle, radius },
            Shows::Angle { .. } => return None,
        };
        Some(Self {
            kind,
            value: reading.value,
            step: last_digit(&reading.text, reading.value.unwrap_or(0.0)),
            count: reading.count,
            view: span.view?,
            place,
            from_nothing: false,
            not_to_scale: false,
            words: reading.text.clone(),
        })
    }
}

/// One of the last digit of a number as it is written: 0.001 for 0.375 and for 0,375, 1 for 12, and an eighth for 1 3/8. Of a
/// text with several, the finest one. `value`: what was read there, in the unit of the text. Nothing is read here: a comma is
/// a decimal one, as the reader takes it, and in `1,250`, which can be two numbers, `value` says which of them it was.
pub fn last_digit(text: &str, value: f64) -> f64 {
    let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).count();
    let is_whole = |mark: usize, places: usize| {
        let before = text[..mark].chars().rev();
        let from = mark - before.take_while(char::is_ascii_digit).count();
        let bare = [&text[from..mark], &text[mark + 1..mark + 1 + places]].concat();
        text[mark..].starts_with(',') && bare.parse() == Ok(value)
    };
    let marks = text.match_indices(['.', ',']);
    let places = marks.map(|(i, _)| (i, digits(&text[i + 1..])));
    let places = places.filter(|&(i, n)| !is_whole(i, n)).map(|(_, n)| n);
    let places = places.max().unwrap_or(0);
    let part = text.split_once('/').and_then(|(over, under)| {
        let whole = over.ends_with(|c: char| c.is_ascii_digit());
        let n = under[..digits(under)].parse::<u32>().ok()?;
        (whole && n > 0).then(|| 1.0 / f64::from(n))
    });
    10f64.powi(-(places as i32)).min(part.unwrap_or(1.0))
}

/// What a view does with the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    Plain,
    /// All that is nearer to the eye than `at` is taken away.
    Section {
        at: f64,
    },
    /// A piece of its length is left out: from `from` to `to` along the paper's right, and `room` points stand for it.
    Broken {
        from: f64,
        to: f64,
        room: f64,
    },
    /// A small place of another view again, larger. It adds sizes and never a shape, so it is not compared.
    Detail,
}

/// A view: slice 5 says where it is, slice 8 its scale and, with the projection, from which side it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub area: Area,
    pub frame: Frame,
    /// Points of the page for one unit of the part.
    pub scale: f64,
    pub cut: Cut,
}

impl Look {
    /// A place of the view (to the right, up, in units) on the page, when the corner 0, 0 of the view is at `at`.
    pub fn put(&self, at: P2, p: P2) -> P2 {
        let u = match self.cut {
            Cut::Broken { from, to, room } if p[0] > from => {
                p[0].max(to) - (to - from) + room / self.scale
            }
            _ => p[0],
        };
        [at[0] + self.scale * u, at[1] - self.scale * p[1]]
    }

    /// A path of the view on the page; in two pieces where a line runs over what a broken view leaves out.
    pub fn paths(&self, at: P2, path: &Path) -> Vec<Path> {
        match (*path, self.cut) {
            (Path::Line { a, b }, Cut::Broken { from, to, .. })
                if a[0].min(b[0]) <= from && a[0].max(b[0]) >= to =>
            {
                let (a, b) = if a[0] <= b[0] { (a, b) } else { (b, a) };
                let on = |x: f64| [x, a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])];
                vec![
                    Path::Line {
                        a: self.put(at, a),
                        b: self.put(at, on(from)),
                    },
                    Path::Line {
                        a: self.put(at, on(to)),
                        b: self.put(at, b),
                    },
                ]
            }
            (Path::Line { a, b }, _) => vec![Path::Line {
                a: self.put(at, a),
                b: self.put(at, b),
            }],
            (Path::Arc { c, r, from, sweep }, _) => vec![Path::Arc {
                c: self.put(at, c),
                r: r * self.scale,
                from: -from,
                sweep: -sweep,
            }],
        }
    }
}

/// One stroke of the pen. `dash`: the lengths of its dashes and gaps, empty for a full line.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub path: Path,
    pub width: f64,
    pub dash: Vec<f64>,
}

/// All that the check gets for one sheet.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Given {
    pub part: Part,
    pub sizes: Vec<Size>,
    pub views: Vec<Look>,
    pub strokes: Vec<Stroke>,
    /// For each view the longest gap between dashes that whoever made this has put together from strokes as wide as the edges
    /// (dashes.rs), and 0, or nothing, where there are none.
    pub gaps: Vec<f64>,
}

impl Given {
    /// The values of the sizes, as the formulas of the part take them. A size without a number counts as 0.
    pub fn values(&self) -> Vec<f64> {
        self.sizes.iter().map(|s| s.value.unwrap_or(0.0)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 3/8 ends in an eighth and not in a whole inch: else 1/4 and 3/4 would count as one number, rounded.
    #[test]
    fn the_last_digit_of_a_fraction_is_one_part_of_it() {
        for (text, one) in [
            ("0.375", 0.001),
            ("40", 1.0),
            ("3/8\" DEEP", 0.125),
            ("2-1/2 DIA.", 0.5),
            ("0.375 (3/8)", 0.001),
            ("12 N/A", 1.0),
            ("5/0", 1.0),
        ] {
            assert_eq!(last_digit(text, 0.0), one, "{text}");
        }
    }

    /// A comma as a point, and the end of a sentence is none.
    #[test]
    fn a_decimal_comma_counts_as_a_point() {
        for (text, one) in [
            ("12,5", 0.1),
            ("8,2", 0.1),
            ("0,125", 0.001),
            (",50", 0.01),
            ("4X \u{d8}8,2 mm", 0.1),
            ("2,50 DEEP", 0.01),
            ("12, 3X", 1.0),
            ("0.5 DEEP.", 0.1),
            ("0,5 DEEP.", 0.1),
        ] {
            assert_eq!(last_digit(text, 0.0), one, "{text}");
        }
        // Which of its two numbers it was, the value says.
        assert_eq!(last_digit("1,250", 1.25), 0.001);
        assert_eq!(last_digit("1,250", 1250.0), 1.0);
    }
}
