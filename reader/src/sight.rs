//! Joins the letters of a page to texts, and leaves out what a person does not see: the same rule as in
//! `web/page/in-sight.js` and `shares` in `web/page/content.js`, but here each letter says itself whether it is seen, so
//! nothing has to be matched. A text on a layer that is off never gets here: hayro leaves it out.
//! Provenance: original code.

use crate::loose::{Blank, Gap, Loose, no_blanks};
use crate::scan::Doubtful;
use crate::shapes::{Point, distance};
use hayro_interpret::Paint;
use hayro_interpret::kurbo::{Point as KPoint, Rect};

/// Less than this part of a letter in its clip path: nobody sees it. Less than the second one: not for sure.
const NONE: f64 = 0.05;
const ENOUGH: f64 = 0.6;
/// Texts of one row whose sizes differ more than this are not put together by the page either (`web/page/read-texts.js`).
const SMALL: f64 = 0.7;
/// Digits of one number differ less than this.
const NUMBER: f64 = 0.85;

/// Nobody sees what is painted with a color that lets all through.
pub fn is_clear(paint: &Paint<'_>) -> bool {
    matches!(paint, Paint::Color(c) if c.to_rgba().to_rgba8()[3] == 0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub text: String,
    pub at: Point,
    /// The way of the letters, as a unit vector.
    pub along: Point,
    pub width: f64,
    pub height: f64,
    /// A part of it is hidden, or nobody can say for sure whether it is seen: never a size without a look.
    pub unsure: bool,
    /// When its letters are not all of one size: the pieces of one size each. Else it is empty.
    pub parts: Vec<Part>,
    /// Its signs that only their shape in the font tells (own_letters.rs).
    pub by_shape: Vec<char>,
    /// On a picture: its signs that were not clear. They stay with it wherever it goes.
    pub unclear: Vec<Doubtful>,
}

impl Text {
    /// The box around it, from a little below its foot to a little above its head: left, top, right, bottom.
    pub(crate) fn area(&self) -> [f64; 4] {
        let [a, b] = self.along;
        let on = |u: f64, v: f64| [self.at[0] + a * u - b * v, self.at[1] + b * u + a * v];
        let (low, high) = (0.3 * self.height, -0.9 * self.height);
        let all = [low, high].map(|v| [on(0.0, v), on(self.width, v)]);
        crate::shape::area_of(all.iter().flatten())
    }

    /// Did only the second reader of a picture see it (scan/second.rs)? Each number of it has a doubt.
    pub(crate) fn is_second(&self) -> bool {
        self.unclear.iter().any(|d| d.second)
    }

    /// Can it be two texts that only look like one? Letters of two sizes touch in it (4 with a small 5 can mean 4.5), or some are
    /// much smaller than others.
    pub fn is_mixed(&self) -> bool {
        let is_number = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/');
        self.parts.windows(2).any(|p| {
            let [a, b] = [p[0].height, p[1].height];
            let ends = p[0].text.chars().last().zip(p[1].text.chars().next());
            let touch = |(a, b): (char, char)| {
                (is_number(a) && is_number(b)) || (a.is_alphabetic() && b.is_alphabetic())
            };
            a.min(b) < SMALL * a.max(b) || ends.is_some_and(touch)
        })
    }
}

/// Letters of one size in a text, with where they begin and end along it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub text: String,
    pub from: f64,
    pub to: f64,
    pub height: f64,
}

impl Part {
    fn of(letter: &Letter, place: f64) -> Self {
        Self {
            text: letter.text.clone(),
            from: place,
            to: place + letter.width,
            height: letter.height,
        }
    }
}

/// One letter with its place, as the page draws it.
#[derive(Clone)]
pub struct Letter {
    pub text: String,
    pub at: Point,
    pub along: Point,
    pub width: f64,
    pub height: f64,
    /// How long the unit of the font is along the row: the height, but for letters that are stretched.
    pub em: f64,
    /// It is a sign that only its shape tells.
    pub by_shape: bool,
}

/// The later one counts when two of them come together.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sight {
    Seen,
    Unsure,
    Hidden,
}

impl Letter {
    /// Not too small or too large to be read, and at a place.
    pub fn is_readable(&self) -> bool {
        self.em > 0.0
            && self.height > 0.5
            && self.height < 500.0
            && [self.at[0], self.at[1], self.width]
                .iter()
                .all(|n| n.is_finite())
    }

    fn signs(&self) -> impl Iterator<Item = char> {
        self.text.chars().filter(|_| self.by_shape)
    }

    /// How much of it can be seen through this box.
    pub fn through(&self, clip: Rect) -> Sight {
        let ([x, y], [u, v]) = (self.at, self.along);
        let corner = |s: f64, t: f64| KPoint::new(x + u * s + v * t, y + v * s - u * t);
        // A font without widths: the place is known, but not how long the letter is.
        let wide = if self.width < 0.01 * self.height {
            0.5 * self.height
        } else {
            self.width
        };
        let high = 0.7 * self.height;
        let whole = Rect::from_points(corner(0.0, 0.0), corner(wide, high))
            .union(Rect::from_points(corner(wide, 0.0), corner(0.0, high)));
        let part = whole.intersect(clip);
        let share = part.width().max(0.0) * part.height().max(0.0) / whole.area().max(1e-9);
        match share {
            s if s < NONE => Sight::Hidden,
            s if s < ENOUGH => Sight::Unsure,
            _ => Sight::Seen,
        }
    }
}

/// Letters that follow each other in one row, with those that nobody sees.
#[derive(Clone)]
struct Row {
    seen: Text,
    start: Point,
    last: Point,
    /// Where the seen part begins and ends, and where all of the row ends.
    from: f64,
    to: f64,
    end: f64,
    hidden: bool,
    parts: Vec<Part>,
    /// Before each letter but the first, when nothing but the gap can part it.
    gaps: Vec<Gap>,
}

impl Row {
    /// Takes out the blanks that are none, the last one first.
    fn tighten(&mut self, all: &[Loose]) {
        for blank in no_blanks(&self.gaps, self.seen.height, all).iter().rev() {
            self.seen.text.remove(blank.in_text);
            if let Some((part, at)) = blank.in_part {
                self.parts[part].text.remove(at);
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct Rows {
    rows: Vec<Row>,
    letters: usize,
    /// A space stands behind the last letter.
    space: bool,
    /// The letters of a fill that nobody sees, until it is known whether their outline takes their place.
    held: Vec<Letter>,
}

impl Rows {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn letters(&self) -> usize {
        self.letters + self.held.len()
    }

    pub fn hold(&mut self, letter: Letter) {
        self.held.push(letter);
    }

    pub fn forget(&mut self) {
        self.held.clear();
    }

    /// No outline came for them.
    pub fn release(&mut self) {
        for letter in std::mem::take(&mut self.held) {
            self.add(letter, Sight::Hidden);
        }
    }

    /// Where a row ends, as pdf.js 5 does it, whose texts the rules of the page were made for: only the places count, not
    /// the spaces. A gap of more than a tenth of an em is a space, and one of more than 0.6, or a step back, or up or down by
    /// more than a quarter of the height, begins another text. Another size does not: the text then knows its parts.
    pub fn add(&mut self, letter: Letter, sight: Sight) {
        self.letters += 1;
        if letter.text.chars().all(char::is_whitespace) {
            self.space = true;
            return;
        }
        let space = std::mem::take(&mut self.space);
        let hidden = sight == Sight::Hidden;
        if let Some(row) = self.rows.last_mut() {
            let way = row.seen.along;
            let from = |p: Point| [letter.at[0] - p[0], letter.at[1] - p[1]];
            let ([dx, dy], [sx, sy]) = (from(row.start), from(row.last));
            let place = dx * way[0] + dy * way[1];
            let gap = (place - row.end) / letter.em;
            let step = (sy * way[0] - sx * way[1]).abs();
            let same = way[0] * letter.along[0] + way[1] * letter.along[1] > 0.9999;
            let high = row.parts.last().map_or(row.seen.height, |p| p.height);
            let other = (letter.height / high - 1.0).abs() > 0.02;
            if same && step <= 0.25 * row.seen.height && (-0.2..=0.6).contains(&gap) {
                row.end = place + letter.width;
                row.last = letter.at;
                row.hidden |= hidden;
                let text = &mut row.seen.text;
                // 40 with a small 2X right behind it is no 402.
                let small = letter.height.min(high) < NUMBER * letter.height.max(high);
                let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
                let parted =
                    small && digit(text.chars().last()) && digit(letter.text.chars().next());
                let is_first = text.is_empty();
                let is_known = hidden || space || parted || text.ends_with(' ');
                let is_blank = !is_first && !text.ends_with(' ') && (is_known || gap > 0.102);
                let mut blank = is_blank.then_some(Blank {
                    in_text: text.len(),
                    in_part: None,
                });
                if is_blank {
                    text.push(' ');
                }
                if !hidden {
                    let parts = row.parts.len();
                    if text.is_empty() {
                        row.from = place;
                    }
                    match row.parts.last_mut().filter(|_| !other) {
                        Some(part) => {
                            if text.ends_with(' ') {
                                if let Some(blank) = &mut blank {
                                    blank.in_part = Some((parts - 1, part.text.len()));
                                }
                                part.text.push(' ');
                            }
                            part.text.push_str(&letter.text);
                            part.to = row.end;
                        }
                        None => row.parts.push(Part::of(&letter, place)),
                    }
                    text.push_str(&letter.text);
                    if !is_first && !is_known {
                        row.gaps.push(Gap { wide: gap, blank });
                    }
                    row.seen.by_shape.extend(letter.signs());
                    row.to = row.end;
                    row.seen.unsure |= sight == Sight::Unsure;
                }
                return;
            }
        }
        self.rows.push(Row {
            start: letter.at,
            last: letter.at,
            from: 0.0,
            to: letter.width,
            end: letter.width,
            hidden,
            gaps: Vec::new(),
            parts: (!hidden)
                .then(|| Part::of(&letter, 0.0))
                .into_iter()
                .collect(),
            seen: Text {
                parts: Vec::new(),
                by_shape: letter.signs().filter(|_| !hidden).collect(),
                text: if hidden { String::new() } else { letter.text },
                at: letter.at,
                along: letter.along,
                width: letter.width,
                height: letter.height,
                unsure: sight == Sight::Unsure,
                unclear: Vec::new(),
            },
        });
    }

    /// The texts that a person sees, and how many others there are.
    pub fn finish(mut self) -> (Vec<Text>, usize) {
        self.release();
        let mut out: Vec<Text> = Vec::new();
        let mut unseen = 0;
        let loose = |row: &Row| Loose::of(&row.gaps, row.seen.height);
        let loose: Vec<Loose> = self.rows.iter().filter_map(loose).collect();
        for mut row in self.rows {
            row.tighten(&loose);
            unseen += usize::from(row.hidden);
            let Row {
                seen,
                from,
                to,
                mut parts,
                ..
            } = row;
            if parts.len() < 2 {
                parts.clear();
            }
            for part in &mut parts {
                (part.from, part.to) = (part.from - from, part.to - from);
            }
            let text = seen.text.trim_end().to_string();
            if text.trim().is_empty() {
                continue;
            }
            let text = Text {
                text,
                at: [0, 1].map(|k| row.start[k] + seen.along[k] * from),
                width: to - from,
                unsure: seen.unsure || row.hidden,
                parts,
                ..seen
            };
            // The same text twice at one place, as some programs draw bold letters: a person sees one.
            if let Some(twin) = out.iter_mut().find(|t| is_twin(t, &text)) {
                twin.unsure &= text.unsure;
            } else {
                out.push(text);
            }
        }
        (out, unseen)
    }
}

fn is_twin(a: &Text, b: &Text) -> bool {
    distance(a.at, b.at) < 0.1 * a.height
        && (a.height - b.height).abs() < 0.1 * a.height
        && a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.99
        && a.text == b.text
}
