//! Reads what the check is given from a file of plain lines: the format in which tools/truth.py writes the true input of a
//! made-up sheet, and in which a slice before this one can hand its output over for a trial. README.md says what each line
//! is. A file is hostile input: sizes are capped, and a line that cannot be read ends with a sentence that names it.
//! Provenance: original code.

use crate::draw::Frame;
use crate::flat::Path;
use crate::given::{Cut, Given, Kind, Look, Place, Size, Stroke};
use crate::part::{Body, Corner, Does, Num, Shape};
use pdf2sc_sheet::Area;

pub const HEAD: &str = "pdf2sc check case 1";
/// No file of a sheet is longer; a longer one is refused.
pub const MOST_LINES: usize = 200_000;
const MOST_CORNERS: usize = 2_000;

/// A sheet by its name, what it must lead to, and what the check gets.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Case {
    pub name: String,
    pub unit: String,
    /// Why no part may come from this sheet without a question, if so.
    pub must_ask: Option<String>,
    pub given: Given,
}

struct Words<'a> {
    left: std::str::SplitWhitespace<'a>,
    line: usize,
}

impl<'a> Words<'a> {
    fn word(&mut self) -> Result<&'a str, String> {
        self.left
            .next()
            .ok_or_else(|| format!("line {}: it ends too early", self.line))
    }

    fn number(&mut self) -> Result<f64, String> {
        let word = self.word()?;
        match word.parse::<f64>() {
            Ok(n) if n.is_finite() && n.abs() < 1e9 => Ok(n),
            _ => Err(format!(
                "line {}: \"{word}\" is no number that a drawing can have",
                self.line
            )),
        }
    }

    fn count(&mut self, most: usize) -> Result<usize, String> {
        let word = self.word()?;
        match word.parse::<usize>() {
            Ok(n) if n <= most => Ok(n),
            _ => Err(format!(
                "line {}: \"{word}\" is no count, or too large",
                self.line
            )),
        }
    }

    fn numbers<const N: usize>(&mut self) -> Result<[f64; N], String> {
        let mut out = [0.0; N];
        for n in &mut out {
            *n = self.number()?;
        }
        Ok(out)
    }

    /// A formula: `rest|size:times|size:times`.
    fn num(&mut self) -> Result<Num, String> {
        let word = self.word()?;
        let bad = || format!("line {}: \"{word}\" is no formula of sizes", self.line);
        let mut pieces = word.split('|');
        let rest: f64 = pieces
            .next()
            .and_then(|r| r.parse().ok())
            .filter(|r: &f64| r.is_finite())
            .ok_or_else(bad)?;
        let mut by = Vec::new();
        for piece in pieces {
            let (size, times) = piece.split_once(':').ok_or_else(bad)?;
            by.push((
                size.parse::<usize>().map_err(|_| bad())?,
                times
                    .parse::<f64>()
                    .ok()
                    .filter(|t| t.is_finite())
                    .ok_or_else(bad)?,
            ));
        }
        Ok(Num { rest, by })
    }

    fn dash(&mut self) -> Result<Vec<f64>, String> {
        let word = self.word()?;
        if word == "-" {
            return Ok(Vec::new());
        }
        word.split(',')
            .map(|n| {
                n.parse::<f64>()
                    .map_err(|_| format!("line {}: \"{word}\" is no row of dashes", self.line))
            })
            .collect()
    }
}

/// The sheet of a file, or a sentence that says which line cannot be read.
pub fn read(text: &str) -> Result<Case, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some(HEAD) {
        return Err(format!(
            "this is no file for the check: its first line is not \"{HEAD}\""
        ));
    }
    let mut case = Case::default();
    for (n, line) in lines.enumerate() {
        if n >= MOST_LINES {
            return Err(format!("the file has more than {MOST_LINES} lines"));
        }
        let (line, words_of_size) = line.split_once(" | ").map_or((line, ""), |(a, b)| (a, b));
        let mut w = Words {
            left: line.split_whitespace(),
            line: n + 2,
        };
        let Some(what) = w.left.next() else { continue };
        match what {
            "name" => case.name = w.word()?.to_string(),
            "unit" => case.unit = w.word()?.to_string(),
            "must_ask" => case.must_ask = Some(w.left.collect::<Vec<_>>().join(" ")),
            "view" => {
                let (_name, kind) = (w.word()?, w.word()?);
                let scale = w.number()?;
                let area = Area::of(w.numbers()?);
                let [rx, ry, rz, ux, uy, uz] = w.numbers()?;
                let more: Vec<f64> = w
                    .word()?
                    .split(',')
                    .filter_map(|n| n.parse().ok())
                    .collect();
                let cut = match (kind, more.as_slice()) {
                    ("plain", _) => Cut::Plain,
                    ("detail", _) => Cut::Detail,
                    ("section", [at]) => Cut::Section { at: *at },
                    ("broken", [from, to, room]) => Cut::Broken {
                        from: *from,
                        to: *to,
                        room: *room,
                    },
                    _ => {
                        return Err(format!(
                            "line {}: \"{kind}\" is no kind of view, or its numbers are missing",
                            n + 2
                        ));
                    }
                };
                if scale <= 0.0 {
                    return Err(format!("line {}: a view has no scale", n + 2));
                }
                case.given.views.push(Look {
                    area,
                    frame: Frame {
                        right: [rx, ry, rz],
                        up: [ux, uy, uz],
                    },
                    scale,
                    cut,
                });
            }
            "size" => {
                let kind = match w.word()? {
                    "length" => Kind::Length,
                    "diameter" => Kind::Diameter,
                    "radius" => Kind::Radius,
                    "depth" => Kind::Depth,
                    other => return Err(format!("line {}: \"{other}\" is no kind of size", n + 2)),
                };
                let value = match w.word()? {
                    "-" => None,
                    word => Some(
                        word.parse::<f64>()
                            .ok()
                            .filter(|v| v.is_finite())
                            .ok_or_else(|| format!("line {}: \"{word}\" is no value", n + 2))?,
                    ),
                };
                let step = w.number()?;
                let count = w.count(10_000)? as u32;
                let view = w.count(1_000)?;
                let flags = w.word()?;
                let place = match w.word()? {
                    "points" => {
                        let [a, b, c, d, e, f, g, h] = w.numbers()?;
                        Place::Between {
                            from: [a, b],
                            to: [c, d],
                            line: [[e, f], [g, h]],
                        }
                    }
                    "circle" => {
                        let [x, y, radius] = w.numbers()?;
                        Place::Round {
                            middle: [x, y],
                            radius,
                        }
                    }
                    other => {
                        return Err(format!("line {}: \"{other}\" is no place of a size", n + 2));
                    }
                };
                let not_to_scale = flags.split(',').any(|f| f == "broken");
                case.given.sizes.push(Size {
                    kind,
                    value,
                    step,
                    count,
                    view,
                    place,
                    from_nothing: false,
                    not_to_scale,
                    words: words_of_size.trim().to_string(),
                });
            }
            "body" => {
                let does = match w.word()? {
                    "add" => Does::Add,
                    "cut" => Does::Cut,
                    other => {
                        return Err(format!(
                            "line {}: a body is added or cut, not \"{other}\"",
                            n + 2
                        ));
                    }
                };
                let shape = match w.word()? {
                    "pushed" => {
                        let axis = w.count(2)?;
                        let (from, to) = (w.num()?, w.num()?);
                        let mut corners = Vec::new();
                        for _ in 0..w.count(MOST_CORNERS)? {
                            corners.push(Corner {
                                at: [w.num()?, w.num()?],
                                round: w.num()?,
                            });
                        }
                        Shape::Pushed {
                            axis,
                            corners,
                            from,
                            to,
                        }
                    }
                    "round" => Shape::Round {
                        axis: w.count(2)?,
                        at: [w.num()?, w.num()?],
                        wide: [w.num()?, w.num()?],
                        from: w.num()?,
                        to: w.num()?,
                    },
                    other => {
                        return Err(format!("line {}: \"{other}\" is no shape of a body", n + 2));
                    }
                };
                case.given.part.bodies.push(Body { shape, does });
            }
            "stroke" => {
                let path = match w.word()? {
                    "line" => {
                        let [a, b, c, d] = w.numbers()?;
                        Path::Line {
                            a: [a, b],
                            b: [c, d],
                        }
                    }
                    "arc" => {
                        let [x, y, r, from, sweep] = w.numbers()?;
                        Path::Arc {
                            c: [x, y],
                            r,
                            from: from.to_radians(),
                            sweep: sweep.to_radians(),
                        }
                    }
                    other => return Err(format!("line {}: \"{other}\" is no stroke", n + 2)),
                };
                case.given.strokes.push(Stroke {
                    path,
                    width: w.number()?,
                    dash: w.dash()?,
                });
            }
            other => {
                return Err(format!(
                    "line {}: \"{other}\" is no line of this format",
                    n + 2
                ));
            }
        }
    }
    Ok(case)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_file_is_read_and_a_broken_one_ends_with_a_sentence() {
        let text = "pdf2sc check case 1\nname block/tidy/0\nunit inch\nview front plain 72 10 20 110 70 1 0 0 0 0 1 -\n\
                    size length 3 0.001 1 0 - points 10 70 110 70 10 90 110 90 | 3.000\n\
                    body add pushed 1 0 0|0:1 3 0 0 0 0|0:1 0 0 0 1.25 0\nbody cut round 2 1 0.75 0.4 0.4 0 1.25\n\
                    stroke line 10 70 110 70 1.3 -\nstroke arc 50 50 14.6 0 -360 1.3 4,2\n";
        let case = read(text).unwrap();
        assert_eq!(
            (
                case.name.as_str(),
                case.given.sizes.len(),
                case.given.part.bodies.len(),
                case.given.strokes.len()
            ),
            ("block/tidy/0", 1, 2, 2)
        );
        assert_eq!(case.given.sizes[0].words, "3.000");
        assert_eq!(case.given.strokes[1].dash, [4.0, 2.0]);
        assert!(
            read("something else")
                .unwrap_err()
                .contains("no file for the check")
        );
        assert!(
            read("pdf2sc check case 1\nview front plain 72 1 2")
                .unwrap_err()
                .contains("line 2")
        );
        assert!(
            read("pdf2sc check case 1\nsize length 1e999 1 1 0 - circle 1 2 3")
                .unwrap_err()
                .contains("no value")
        );
        assert!(
            read("pdf2sc check case 1\nbody add pushed 1 0 1 99999999")
                .unwrap_err()
                .contains("too large")
        );
    }
}
