//! A small case of one slice: a few lines, texts and sizes in plain words, as tools/score/README.md lists them. The lines that begin with
//! `=` are the right answer: only the judge reads them (tools/score/cases.py), and this program never sees what is right.
//! Provenance: original code.

use crate::drawn;
use pdf2sc_reader::shapes::{Arc, Point};
use pdf2sc_reader::{Drawing, Page, Pen, Text};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const THICK: f64 = 1.4;
const THIN: f64 = 0.5;
/// How high letters are, in points, and how wide one of them is.
const HIGH: f64 = 9.0;
const WIDE: f64 = 0.56;
/// An arrow: how long, and half as wide.
const TIP: [f64; 2] = [8.0, 1.6];

#[derive(Default)]
pub struct Case {
    pub page: Page,
    /// How wide an edge and a thin line are, when the case says it.
    pens: Option<[f64; 2]>,
    /// Lines with their dashes as the operators of a PDF page (drawn.rs). The reader says what they are.
    drawn: String,
    /// Where the case asks which kind of line is there.
    pub which: Vec<Point>,
    /// The operators of a PDF page, for slice 1.
    pub pdf: String,
    /// The sizes with what is true about them: a dimension of docs/format.md each.
    pub sizes: Vec<Value>,
    pub unit: Option<String>,
    pub projection: Option<String>,
    /// Points for one unit of the sheet.
    pub scale: Option<f64>,
    /// Texts that stand on the sheet and are in no size.
    pub notes: Vec<String>,
}

/// The first words as numbers, and what follows them.
pub fn numbers<const N: usize>(rest: &str) -> Result<([f64; N], String), String> {
    let mut words = rest.split_whitespace();
    let mut out = [0.0; N];
    for n in &mut out {
        let word = words.next().ok_or(format!("it needs {N} numbers"))?;
        *n = word
            .parse()
            .map_err(|_| format!("\"{word}\" is no number"))?;
    }
    Ok((out, words.collect::<Vec<_>>().join(" ")))
}

impl Case {
    pub fn read(text: &str) -> Result<Self, String> {
        let mut out = Self::default();
        (out.page.width, out.page.height) = (600.0, 400.0);
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(['#', '=']) {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            out.add(word, rest.trim())
                .map_err(|why| format!("line {}: {why}", n + 1))?;
        }
        if !out.drawn.is_empty() {
            let read = Drawing::open(out.file_of(&out.drawn)).and_then(|d| d.read(0));
            let page = read.map_err(|why| why.to_string())?;
            out.page.lines.extend(page.lines);
            out.page.arcs.extend(page.arcs);
        }
        Ok(out)
    }

    pub fn pen(&self, word: &str) -> Option<Pen> {
        let [thick, thin] = self.pens.unwrap_or([THICK, THIN]);
        let (width, dash) = match word {
            "edge" => (thick, "none"),
            "thin" => (thin, "none"),
            "dashed" => (thin, "dash"),
            "chain" => (thin, "chain"),
            _ => return None,
        };
        let color = None;
        Some(Pen { width, dash, color })
    }

    fn add(&mut self, word: &str, rest: &str) -> Result<(), String> {
        if let Some(pen) = self.pen(word) {
            let ([a, b, c, d], _) = numbers(rest)?;
            self.page.lines.push(([[a, b], [c, d]], Some(pen)));
            return Ok(());
        }
        match word {
            "page" => {
                ([self.page.width, self.page.height], _) = numbers(rest)?;
            }
            "pens" => self.pens = Some(numbers(rest)?.0),
            "drawn" | "strokes" => self.drawn += &drawn::line(self, word == "strokes", rest)?,
            "which" => self.which.push(numbers(rest)?.0),
            "pdf" => self.pdf += &format!("{rest}\n"),
            "box" => {
                let ([a, b, c, d], more) = numbers(rest)?;
                let corners = [[a, b], [c, b], [c, d], [a, d]];
                self.path(&corners, true, &more)?;
            }
            "path" => self.corners(rest, false)?,
            "shape" => self.corners(rest, true)?,
            "round" => {
                let ([x, y, r], more) = numbers(rest)?;
                self.arc([x, y, r, 0.0, 360.0], &more)?;
            }
            "arc" => {
                let (of, more) = numbers(rest)?;
                self.arc(of, &more)?;
            }
            "arrow" => {
                let ([x, y, dx, dy], _) = numbers(rest)?;
                self.arrow([x, y], [dx, dy]);
            }
            "text" => {
                let ([x, y], words) = numbers(rest)?;
                self.text([x, y], [1.0, 0.0], &words);
            }
            "upright" => {
                let ([x, y], words) = numbers(rest)?;
                self.text([x, y], [0.0, -1.0], &words);
            }
            "dim" => self.dim(rest)?,
            "unit" => self.unit = Some(rest.into()),
            "projection" => self.projection = Some(rest.into()),
            "scale" => self.scale = Some(numbers::<1>(rest)?.0[0]),
            "note" => self.notes.push(rest.into()),
            "size" => self.size(rest)?,
            "doubt" => self.nth(numbers::<1>(rest)?.0[0])?["doubtful"] = json!(true),
            "limits" => {
                let ([which, upper, lower], _) = numbers(rest)?;
                self.nth(which)?["tolerance"] = json!({"upper": upper, "lower": lower});
            }
            _ => return Err(format!("\"{word}\" is no word of a case")),
        }
        Ok(())
    }

    fn nth(&mut self, which: f64) -> Result<&mut Value, String> {
        let size = self.sizes.get_mut((which as usize).wrapping_sub(1));
        size.ok_or("of a size that is not there".into())
    }

    fn path(&mut self, corners: &[Point], closed: bool, more: &str) -> Result<(), String> {
        let pen = self
            .pen(if more.is_empty() { "edge" } else { more })
            .ok_or("no such pen")?;
        let n = corners.len();
        for i in 0..if closed { n } else { n - 1 } {
            let line = [corners[i], corners[(i + 1) % n]];
            self.page.lines.push((line, Some(pen.clone())));
        }
        Ok(())
    }

    /// Corners as `x,y x,y x,y`, and a pen behind them.
    fn corners(&mut self, rest: &str, closed: bool) -> Result<(), String> {
        let (mut all, mut more) = (Vec::new(), "");
        for word in rest.split_whitespace() {
            match word.split_once(',') {
                Some((x, y)) => {
                    let n = |t: &str| t.parse::<f64>().map_err(|_| format!("\"{t}\"?"));
                    all.push([n(x)?, n(y)?]);
                }
                None => more = word,
            }
        }
        if all.len() < 2 {
            return Err("it needs two corners".into());
        }
        self.path(&all, closed, more)
    }

    /// Its middle, its radius, from which degree and how many, clockwise as the page is seen.
    fn arc(&mut self, [x, y, radius, from, sweep]: [f64; 5], more: &str) -> Result<(), String> {
        let pen = self
            .pen(if more.is_empty() { "edge" } else { more })
            .ok_or("no such pen")?;
        let sweep = if sweep >= 360.0 {
            TAU
        } else {
            sweep.to_radians()
        };
        let arc = Arc {
            centre: [x, y],
            radius,
            from: from.to_radians(),
            sweep,
            off: 0.0,
            flat: None,
        };
        self.page.arcs.push((arc, pen));
        Ok(())
    }

    fn arrow(&mut self, tip: Point, way: Point) {
        let long = way[0].hypot(way[1]).max(1e-9);
        let [a, b] = [way[0] / long, way[1] / long];
        let back = [tip[0] - TIP[0] * a, tip[1] - TIP[0] * b];
        let side = [-TIP[1] * b, TIP[1] * a];
        let (p, q) = (
            [back[0] + side[0], back[1] + side[1]],
            [back[0] - side[0], back[1] - side[1]],
        );
        self.page.fills.push(vec![tip, p, q]);
    }

    /// `middle`: that of the words.
    fn text(&mut self, middle: Point, along: Point, words: &str) {
        let width = WIDE * HIGH * words.chars().count() as f64;
        let (u, v) = (-width / 2.0, 0.35 * HIGH);
        let at = [
            middle[0] + along[0] * u - along[1] * v,
            middle[1] + along[1] * u + along[0] * v,
        ];
        self.page.texts.push(Text {
            text: words.into(),
            at,
            along,
            width,
            height: HIGH,
            unsure: false,
            parts: Vec::new(),
            by_shape: Vec::new(),
            unclear: Vec::new(),
        });
    }

    /// A whole dimension as a CAD program draws it: `dim x1 y1 x2 y2 off words`: from a place to another one, level or upright, its line
    /// `off` points to the right or below.
    fn dim(&mut self, rest: &str) -> Result<(), String> {
        let ([x1, y1, x2, y2, off], words) = numbers(rest)?;
        let level = (x2 - x1).abs() >= (y2 - y1).abs();
        let along = if level { [1.0, 0.0] } else { [0.0, 1.0] };
        let at = |p: Point, by: f64| {
            if level {
                [p[0], p[1] + by]
            } else {
                [p[0] + by, p[1]]
            }
        };
        let far = y1.max(y2).max(0.0);
        let far = if level { far } else { x1.max(x2) };
        let foot = |p: Point| if level { [p[0], far] } else { [far, p[1]] };
        let thin = self.pen("thin");
        let (p, q) = (foot([x1, y1]), foot([x2, y2]));
        for end in [p, q] {
            let line = [
                at(end, 2.0 * off.signum()),
                at(end, off + 3.0 * off.signum()),
            ];
            self.page.lines.push((line, thin.clone()));
        }
        let (a, b) = (at(p, off), at(q, off));
        self.page.lines.push(([a, b], thin));
        let way = (b[0] - a[0] + b[1] - a[1]).signum();
        self.arrow(a, [-along[0] * way, -along[1] * way]);
        self.arrow(b, [along[0] * way, along[1] * way]);
        let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        if level {
            self.text([middle[0], middle[1] - 6.0], [1.0, 0.0], &words);
        } else {
            self.text([middle[0] - 6.0, middle[1]], [0.0, -1.0], &words);
        }
        Ok(())
    }

    /// `size length 40 100 200 220 200`, `size diameter 6 at 150 150 9 THRU`, `size depth 10 of 2`, `size thickness 5`. Behind it may stand
    /// `x4` and words.
    fn size(&mut self, rest: &str) -> Result<(), String> {
        let (kind, rest) = rest.split_once(' ').ok_or("a size of which kind?")?;
        let ([value], rest) = numbers(rest)?;
        let n = self.sizes.len() + 1;
        let (mut points, mut of, mut more, mut about) = (json!([]), None, rest.clone(), None);
        let (mut kind, mut name) = (kind, None);
        match kind {
            "length" => {
                let ([a, b, c, d], words) = numbers(&rest)?;
                (points, more) = (json!([[a, b], [c, d]]), words);
            }
            "diameter" | "radius" => {
                let rest = rest.strip_prefix("at ").ok_or("at which round?")?;
                let ([x, y, r], words) = numbers(rest)?;
                let on = |turn: f64| [x + r * turn.cos(), y + r * turn.sin()];
                (points, more) = (json!([on(0.3), on(2.4), on(4.5)]), words);
            }
            "depth" => {
                let rest = rest.strip_prefix("of ").ok_or("of which size?")?;
                let ([which], words) = numbers(rest)?;
                let at = self.sizes.get((which as usize).wrapping_sub(1));
                let at = at.ok_or("of a size that is not there")?;
                points = json!([at["points"][0]]);
                (of, more, about) = (Some(format!("d{which}")), words, Some("depth"));
                kind = "note";
            }
            "thickness" => (kind, name) = ("length", Some("thickness")),
            _ => return Err(format!("\"{kind}\" is no kind of a size")),
        }
        let (count, words) = match more.split_once(' ').unwrap_or((&more, "")) {
            (x, words) if x.starts_with('x') => (x[1..].parse().unwrap_or(1), words.to_string()),
            _ => (1, more.clone()),
        };
        let is_note = kind == "note";
        let sign = match kind {
            "diameter" => "\u{d8}",
            "radius" => "R",
            _ => "",
        };
        let text = match is_note {
            true => format!("{value} DEEP"),
            false => format!("{sign}{value}"),
        };
        self.sizes.push(json!({
            "id": format!("d{n}"), "key": format!("{n:016x}"), "kind": kind, "about": about, "name": name, "text": text,
            "words": (!words.is_empty()).then_some(words), "belongs_to": of, "value": if is_note { Value::Null } else { json!(value) },
            "unit": null, "tolerance": null, "count": count, "points": points, "view": null,
            "read_by": {"who": "reader", "name": "a case"}, "confidence": null, "doubtful": false, "other_readings": [],
            "corrected_from": null, "confirmed": true,
        }));
        Ok(())
    }

    /// The lines and the sizes as the builder gets them. A case that names no unit is in mm.
    pub fn file(&self) -> Result<pdf2sc_plugin::file::File, String> {
        let unit = self.unit.as_deref().unwrap_or("mm");
        let mut page = self.page.clone();
        if self.pens.is_some_and(|[thick, thin]| thick == thin) {
            // As the program looks at a sheet with one pen for all (opened.rs).
            page.thin_by_one_pen();
        }
        let kinds = page.line_kinds(None);
        let lines: Vec<Value> = kinds
            .iter()
            .map(|k| json!({"width": k.width, "dash": k.dash, "lines": k.lines, "arcs": k.arcs}))
            .collect();
        let mut sizes = self.sizes.clone();
        for size in sizes.iter_mut().filter(|s| s["kind"] != "note") {
            size["unit"] = json!(unit);
        }
        let scale = self.scale.map(|k| {
            json!({"from": [100, 300], "to": [200, 300], "distance": 100.0 / k, "text": "scale"})
        });
        let file = json!({
            "format": "pdf2sc-dimensions", "version": 2, "dimensions": sizes,
            "drawing": {
                "sha256": "0".repeat(64), "file_name": null, "kind": "pdf", "turn": 0, "unit": unit, "unit_from": "drawing",
                "page": {"number": 1, "of": 1, "width": self.page.width, "height": self.page.height, "unit": "pt"},
                "scale": scale, "projection": self.projection, "lines": lines, "views": [],
                "title_block": {"part_name": null, "drawing_number": null, "revision": null, "material": null, "scale": null},
            },
        });
        let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes())
            .map_err(|why| format!("{why:?}"))?;
        file.texts.clone_from(&self.notes);
        // The whole sheet is there, and nothing on it is left unread.
        (file.unread, file.in_cells) = (Some(Vec::new()), Some(Vec::new()));
        Ok(file)
    }

    /// The page that a case of slice 1 writes itself.
    pub fn bytes(&self) -> Vec<u8> {
        self.file_of(&self.pdf)
    }

    /// The whole file of a PDF with these operators as its one page. Nothing in it is packed.
    fn file_of(&self, page: &str) -> Vec<u8> {
        let (w, h) = (self.page.width, self.page.height);
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>"
            ),
            format!("<< /Length {} >>\nstream\n{page}\nendstream", page.len()),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .into(),
        ];
        let (mut out, mut places) = (String::from("%PDF-1.4\n"), Vec::new());
        for (n, object) in (1..).zip(&objects) {
            places.push(out.len());
            out += &format!("{n} 0 obj\n{object}\nendobj\n");
        }
        let start = out.len();
        out += &format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for place in &places {
            out += &format!("{place:010} 00000 n \n");
        }
        let size = objects.len() + 1;
        out += &format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n");
        out.into_bytes()
    }
}
