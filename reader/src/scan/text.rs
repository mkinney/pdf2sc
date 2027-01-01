//! What a row of letters on a picture says. Each sign is looked at alone; what is not sure is said so, and what no sign explains stays
//! a sign that cannot be read. A row that says nothing is given back: it was lines.
//! Provenance: original code; how pieces above each other and gaps are taken follows `web/page/scan-letters.js`, of this repository.

use super::is_text::{is_text, sure_for};
use super::meant::{
    are_letters, bars, diameters, hole_signs, inches, is_lower, is_point, is_point_of_number,
    meant, trim,
};
use super::net::{NONE, Net, SIGNS};
use super::sheet::Doubtful;
use super::signs::{Frame, Sheet, Span, Way};
use super::words::Word;

/// A sign is sure when the net gives it at least this much.
pub const SURE: f32 = 0.97;
/// Below this it is not read at all.
pub const LEAST: f32 = 0.5;
/// So much of a capital letter is a gap between two words, whose letters stand close.
const WORD_GAP: f64 = 0.33;
/// The same beside a number.
const GAP: f64 = 0.45;
/// The same beside a slim sign, as a 1 has more room.
const SLIM_GAP: f64 = 0.62;
/// Signs that look the same but for their size, or stand for the same.
const TWINS: [&str; 15] = [
    "0Oo", "1|I", "cC", "sS", "vV", "wW", "xX", "zZ", "uU", "kK", "pP", "yY", "mM", ".,", "jJ",
];

/// Are these the same sign, or two that look the same?
pub fn is_twin(a: char, b: char) -> bool {
    a == b || TWINS.iter().any(|t| t.contains(a) && t.contains(b))
}

/// Signs that can be wider than they are high.
const WIDE: &str = "MWmwØ-=±+%&\u{fffd}";

pub struct Reader {
    net: Net,
    signs: Vec<char>,
}

/// One sign of a row.
#[derive(Clone, Debug)]
pub(super) struct Sign {
    pub c: char,
    pub sure: f32,
    /// What else it can be.
    pub other: Option<char>,
    pub span: Span,
    pub ids: Vec<u16>,
}

/// What a row says, and where.
#[derive(Clone, Debug)]
pub struct Said {
    pub text: String,
    pub unsure: Vec<Doubtful>,
    pub way: Way,
    /// In pixels: where its first letter stands on the row, how long it is, and how high a capital is.
    pub at: [f64; 2],
    pub long: f64,
    pub cap: f64,
    /// The numbers of its pieces.
    pub ids: Vec<u16>,
    /// Where each letter of the text ends, from the start of the row.
    pub ends: Vec<f64>,
}

impl Said {
    /// Its first or its last sign is not sure: another one can be meant, or one is lost beside it.
    pub fn doubt(&mut self, first: bool) {
        let mut all = self.text.chars();
        let sign = if first { all.next() } else { all.last() };
        // Before the point of .500 a 1 can be lost, and behind that of 2.
        let is_of_number = |c: &char| c.is_ascii_digit() || ".,".contains(*c);
        if let Some(sign) = sign.filter(is_of_number) {
            self.unsure_at(first, sign);
        }
    }

    /// The text ends with a point, and a digit behind it is lost.
    pub fn doubt_end(&mut self) {
        if let Some(sign) = self.text.chars().last() {
            self.unsure_at(false, sign);
        }
    }

    fn unsure_at(&mut self, first: bool, sign: char) {
        let u = 0.2 * self.cap;
        let u = if first { u } else { self.long - u };
        let [a, b] = self.way.map(|n| n as f64);
        let v = -self.cap / 2.0;
        self.unsure.push(Doubtful {
            at: [self.at[0] + a * u - b * v, self.at[1] + b * u + a * v],
            sign,
            other: None,
            lost: false,
            second: false,
        });
    }
}

fn median(mut all: Vec<usize>) -> Option<usize> {
    all.sort_unstable();
    all.get(all.len() / 2).copied()
}

/// The row as it is read, while its signs are looked at.
pub(super) struct Row<'a> {
    pub sheet: &'a Sheet<'a>,
    frame: Frame,
    /// Where the letters end and where they stand.
    pub line: [f64; 2],
    pub cap: f64,
}

impl Row<'_> {
    /// A place on the row in the picture.
    pub fn place(&self, u: f64, v: f64) -> [f64; 2] {
        let [a, b] = self.frame.way.map(|n| n as f64);
        let (x, y) = (self.frame.x as f64, self.frame.y as f64);
        [x + a * u - b * v, y + b * u + a * v]
    }
}

impl Reader {
    pub fn new() -> Option<Self> {
        Some(Self {
            net: Net::new()?,
            signs: SIGNS.chars().collect(),
        })
    }

    /// The best sign for the ink of these pieces in a box, with its twins counted in.
    fn sign(&self, row: &Row, span: Span, ids: &[u16]) -> Sign {
        if let (Some(known), [id]) = (row.sheet.known, ids)
            && let Some(c) = known.signs.get(id)
        {
            return Sign {
                c: *c,
                sure: 1.0,
                other: None,
                span,
                ids: ids.to_vec(),
            };
        }
        if row.sheet.known.is_some() && is_point(span, row.line) {
            return Sign {
                c: '.',
                sure: 1.0,
                other: None,
                span,
                ids: ids.to_vec(),
            };
        }
        let likely = self
            .net
            .likely(&row.sheet.input(row.frame, span, ids, row.line));
        let mut order: Vec<usize> = (0..likely.len()).collect();
        order.sort_by(|a, b| likely[*b].total_cmp(&likely[*a]));
        let c = self.signs[order[0]];
        let twins = TWINS.iter().find(|t| t.contains(c)).copied().unwrap_or("");
        let is_twin = |k: &usize| self.signs[*k] == c || twins.contains(self.signs[*k]);
        let sure = order.iter().filter(|k| is_twin(k)).map(|k| likely[*k]);
        let other = order.iter().find(|k| !is_twin(k));
        Sign {
            c,
            sure: sure.sum(),
            other: other.map(|k| self.signs[*k]).filter(|c| *c != NONE),
            span,
            ids: ids.to_vec(),
        }
    }

    /// Letters that touch: cut where there is the least ink, so that each part is a sign.
    fn apart(&self, row: &Row, whole: &Sign) -> Option<Vec<Sign>> {
        let ink = row.sheet.columns(row.frame, whole.span, &whole.ids);
        let most = ink.iter().copied().fold(0.0, f32::max);
        let low = |k: usize| {
            let v = ink[k];
            v < 0.45 * most && v <= ink[k - 1] && v < ink[k + 1]
        };
        let mut cuts: Vec<usize> = (1..ink.len().saturating_sub(1))
            .filter(|k| low(*k))
            .collect();
        cuts.retain(|k| *k as f64 > 0.12 * row.cap && ((ink.len() - k) as f64) > 0.12 * row.cap);
        if cuts.is_empty() || cuts.len() > 24 {
            return None;
        }
        // From the left: the best way to read up to each cut, by its worst sign.
        cuts.push(ink.len());
        let mut best: Vec<(f32, Vec<Sign>)> = Vec::new();
        for (k, to) in cuts.iter().enumerate() {
            let mut own: (f32, Vec<Sign>) = (0.0, Vec::new());
            for from in 0..=k {
                let (start, sofar) = if from == 0 {
                    (0, (1.0, Vec::new()))
                } else {
                    (cuts[from - 1] + 1, best[from - 1].clone())
                };
                let wide = (to - start) as f64;
                if wide > 1.25 * row.cap || sofar.0 <= own.0 {
                    continue;
                }
                let span = Span {
                    u0: whole.span.u0 + start,
                    u1: whole.span.u0 + to - 1,
                    ..whole.span
                };
                let Some(span) = row.sheet.tight(row.frame, span, &whole.ids) else {
                    continue;
                };
                let sign = self.sign(row, span, &whole.ids);
                let worst = sofar.0.min(sign.sure);
                if sign.c != NONE && worst > own.0 {
                    let all = sofar.1.into_iter().chain([sign]);
                    own = (worst, all.collect());
                }
            }
            best.push(own);
        }
        let (worst, signs) = best.pop()?;
        (worst > 0.8 && signs.len() > 1).then_some(signs)
    }

    /// Pieces above each other are one sign: ±, :, %, i.
    fn signs_of(&self, row: &Row, word: &Word) -> Vec<Sign> {
        let mut parts: Vec<(Span, u16)> = word
            .items
            .iter()
            .map(|p| (row.frame.span(p), p.id))
            .collect();
        parts.sort_by_key(|(s, id)| (s.u0, *id));
        let mut columns: Vec<(Span, Vec<(Span, u16)>)> = Vec::new();
        for (s, id) in parts {
            if let Some((own, ids)) = columns.last_mut() {
                let both = (own.u1.min(s.u1) + 1).saturating_sub(s.u0);
                if 2 * both > own.wide().min(s.wide()) {
                    *own = own.and(&s);
                    ids.push((s, id));
                    continue;
                }
            }
            columns.push((s, vec![(s, id)]));
        }
        let mut out = Vec::new();
        for (span, parts) in columns {
            let ids: Vec<u16> = parts.iter().map(|p| p.1).collect();
            let whole = self.sign(row, span, &ids);
            // Digits are never as wide as they are high.
            let wide = span.wide() as f64 > 1.05 * row.cap && !WIDE.contains(whole.c);
            if whole.sure > 0.9 && whole.c != NONE && !wide {
                out.push(whole);
                continue;
            }
            if parts.len() > 1 {
                let each: Vec<Sign> = parts
                    .iter()
                    .map(|(s, id)| self.sign(row, *s, &[*id]))
                    .collect();
                if each.iter().all(|s| s.c != NONE && s.sure > 0.9) {
                    out.extend(each);
                    continue;
                }
            }
            // A letter of a file is one shape, and no two that touch.
            let is_one = |id: &u16| row.sheet.known.is_some_and(|k| k.letters.contains(id));
            if !wide && ids.iter().any(is_one) {
                out.push(whole);
                continue;
            }
            match self.apart(row, &whole) {
                Some(signs) => out.extend(signs),
                None => out.push(whole),
            }
        }
        out
    }

    /// What it says when it is read this way, and how sure its worst sign is.
    pub fn read_as(&self, sheet: &Sheet, word: &Word, way: Way, cap: f64) -> Option<(Said, f32)> {
        let frame = Frame::new(way, [word.x0, word.x1], [word.y0, word.y1]);
        let spans: Vec<Span> = word.items.iter().map(|p| frame.span(p)).collect();
        let tall = || spans.iter().filter(|s| s.high() as f64 > 0.6 * cap);
        let head = median(tall().map(|s| s.v0).collect())? as f64;
        let foot = median(tall().map(|s| s.v1 + 1).collect())? as f64;
        let row = Row {
            sheet,
            frame,
            line: [head, foot],
            cap: foot - head,
        };
        let mut signs = self.signs_of(&row, word);
        trim(&mut signs, row.cap, sheet.known);
        inches(&mut signs, row.cap);
        let known = sheet.known.filter(|k| are_letters(&signs, k));
        // Plain strokes alone are lines.
        if known.is_some() {
            bars(&mut signs);
            hole_signs(&mut signs);
            diameters(&mut signs, row.cap);
        } else if signs.iter().all(|s| "|I-/\u{fffd}".contains(s.c)) {
            return None;
        }
        meant(&mut signs);
        let worst = signs.iter().map(|s| s.sure).fold(1.0, f32::min);
        Some((said(&signs, &row, known.is_some())?, worst))
    }
}

/// `are_letters`: what it was read from cannot be lines.
fn said(signs: &[Sign], row: &Row, are_letters: bool) -> Option<Said> {
    let all: Vec<(char, f32)> = signs.iter().map(|s| (s.c, s.sure)).collect();
    let sideways = row.frame.way[0] == 0;
    let is_sign = |s: &(char, f32)| s.0 != NONE && s.1 >= LEAST;
    let is_read = are_letters && 2 * all.iter().filter(|s| is_sign(s)).count() > all.len();
    if !is_read && !is_text(&all, sideways) {
        return None;
    }
    let sure = sure_for(signs.len(), sideways);
    let mut text = String::new();
    let mut unsure = Vec::new();
    let start = signs.iter().map(|s| s.span.u0).min()?;
    let mut ends = Vec::new();
    let mut before: Option<&Sign> = None;
    for (k, s) in signs.iter().enumerate() {
        if let Some(b) = before {
            let slim = |s: &Sign| {
                (s.span.wide() as f64) < 0.45 * row.cap && s.span.high() as f64 > 0.7 * row.cap
            };
            let word = |s: &Sign| s.c.is_alphabetic() && !"ØRMXx".contains(s.c);
            let least = if word(b) && word(s) {
                WORD_GAP
            } else if slim(b) || slim(s) {
                SLIM_GAP
            } else {
                GAP
            };
            // 2 1/2 with a small 1/2: there the space is small too.
            let digits = b.c.is_ascii_digit() && s.c.is_ascii_digit();
            let small = (s.span.high() as f64) < 0.8 * b.span.high() as f64;
            let fraction = digits && small && signs[k..].iter().any(|s| s.c == '/');
            let is_apart = s.span.u0 as f64 - b.span.u1 as f64 - 1.0 > least * row.cap;
            let is_one = are_letters && is_point_of_number(signs, k, row.cap);
            let is_small = are_letters && is_lower(signs, k);
            if fraction || is_small || is_apart && !is_one {
                text.push(' ');
                ends.push((s.span.u0 - start) as f64);
            }
            if digits && row.sheet.known.is_none() && row.has_room(b, s) {
                unsure.push(row.lost_point(b, s));
            }
        }
        let c = if s.sure < LEAST { NONE } else { s.c };
        text.push(c);
        ends.push((s.span.u1 + 1 - start) as f64);
        let can_be_speck = row.sheet.specked && ".,:".contains(c);
        if (s.sure < sure || can_be_speck) && c != NONE {
            let u = s.span.u0 as f64 + s.span.wide() as f64 / 2.0;
            let v = (row.line[0] + row.line[1]) / 2.0;
            unsure.push(Doubtful {
                at: row.place(u, v),
                sign: c,
                other: s.other,
                lost: false,
                second: false,
            });
        }
        before = Some(s);
    }
    let whole = signs.iter().map(|s| s.span).reduce(|a, b| a.and(&b))?;
    Some(Said {
        text,
        unsure,
        way: row.frame.way,
        at: row.place(whole.u0 as f64 - 0.5, row.line[1] - 0.5),
        long: whole.wide() as f64,
        cap: row.cap,
        ids: signs.iter().flat_map(|s| s.ids.iter().copied()).collect(),
        ends,
    })
}
