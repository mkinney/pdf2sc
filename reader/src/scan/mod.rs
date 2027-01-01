//! Reads a drawing that is only a picture: a screenshot, a scan or a saved PNG, JPEG or WebP. It finds the lines, circles, arrows and
//! letters, and gives them to the rules for the sizes as if a program had drawn them. No size from here is ever sure.
//! Provenance: port of `web/page/scan.js` and what it uses, of this repository. The letters are read by a net of our own.

mod arrows;
mod axes;
mod beside;
mod blunt;
mod closed;
mod continued;
mod crowd;
mod dots;
mod fit;
mod floors;
mod grey;
mod head;
mod heavy;
mod is_text;
mod joined;
mod leader;
mod light;
mod lines;
#[cfg(test)]
mod looks;
mod meet;
mod mirror;
mod net;
mod open;
#[cfg(feature = "picture")]
mod paint;
mod pens;
mod profile;
mod rejoined;
mod rounds;
mod second;
mod shade;
mod sharp;
mod sheet;
mod signs;
mod slim;
mod split;
mod square;
#[doc(hidden)]
pub mod teach;
mod text;
mod thin;
mod through;
mod tidy;
#[cfg(test)]
mod tips;
mod tones;
mod twofold;
mod walls;
mod wash;
mod ways;
mod words;
mod worn;

pub use light::Light;
pub use open::{Format, format_of};
pub use sheet::{Doubtful, Quality};

use crate::{Page, Refusal};
use grey::{Grey, Ink, Pieces};

/// So many pieces like a square bracket stand on a sheet whose sizes have a second unit in brackets.
const BRACKETS: usize = 8;
/// Pixels: letters are made at least this high before they are looked at.
const CAP: f64 = 24.0;
/// Pixels of the picture as it came: so far a pale line is seen beside a black one.
const REACH: usize = 3;
/// Heights of a capital: no stroke of a letter is so long.
const LINE: f64 = 1.7;
const MOST_PIXELS: f64 = 12.5e6;
/// Pieces of letters: each one is looked at alone, and 34 000 took 22 of the 30 seconds that the plugin has.
const MOST_LETTERS: usize = 8000;

/// A picture that is open.
pub struct Shot {
    pic: Grey,
    /// It was light on dark.
    pub dark: bool,
}

impl Shot {
    pub fn open(bytes: &[u8]) -> Result<Self, Refusal> {
        let format = format_of(bytes).ok_or(Refusal::BadPicture)?;
        let (pic, dark) = open::open(bytes, format)?;
        Ok(Self { pic, dark })
    }

    /// How many pixels wide and high it is, and each in grey, row by row: dark lines on light paper.
    pub fn picture(&self) -> ([usize; 2], &[u8]) {
        ([self.pic.w, self.pic.h], &self.pic.g)
    }

    /// The page as the rules for the sizes know it, in points.
    pub fn read(&self) -> Result<Page, Refusal> {
        let paper = self.pic.paper().ok_or(Refusal::Photo)?;
        let (mut ink, mut all, mut seen) = looked(&self.pic, paper)?;
        let washed = wash::washed(&self.pic, paper, seen);
        if let Some(pic) = &washed {
            (ink, all, seen) = looked(pic, paper)?;
        }
        let pic = washed.as_ref().unwrap_or(&self.pic);
        let edge_blur = pic.edge_blur(&ink, paper);
        let no_grey = pic.has_no_grey();
        let most = (MOST_PIXELS / pic.g.len() as f64).sqrt();
        let k = (CAP / seen).min(3.0).min(most).max(1.0);
        let mut page = if k > 1.05 {
            drop((ink, all));
            let large = pic.enlarged(k);
            let ink = large.ink(paper, (REACH as f64 * k).round() as usize);
            let all = ink.pieces().ok_or(Refusal::TooMuch)?;
            let trace = traced(&large, ink, all, paper, (pic, k), edge_blur)?;
            trace.page(large, paper, no_grey)
        } else {
            let trace = traced(pic, ink, all, paper, (pic, 1.0), edge_blur)?;
            trace.page(pic.clone(), paper, no_grey)
        };
        page.washed = washed.is_some();
        if page.lines.is_empty() && page.arcs.is_empty() {
            let shaded = page.images > 0;
            return Err(if shaded {
                Refusal::Shaded
            } else {
                Refusal::Photo
            });
        }
        Ok(page)
    }
}

/// The ink of a picture, its pieces, and how high its letters are.
fn looked(pic: &Grey, paper: u8) -> Result<(Ink, Pieces, f64), Refusal> {
    let ink = pic.ink(paper, REACH);
    let all = ink.pieces().ok_or(Refusal::TooMuch)?;
    let seen = words::letter_height(&all.list).ok_or(Refusal::NoNumbers)?;
    Ok((ink, all, seen))
}

#[derive(Clone, Copy)]
struct Look<'a> {
    pic: &'a Grey,
    paper: u8,
    cap: f64,
    /// The frame of the sheet, when it has one.
    frame: Option<[f64; 4]>,
}

impl<'a> Look<'a> {
    fn at(self, ink: &'a Ink) -> lines::Sight<'a> {
        lines::Sight {
            pic: self.pic,
            ink,
            paper: f64::from(self.paper),
            cap: self.cap,
            frame: self.frame,
        }
    }
}

/// `first`: the picture as it came, but without its watermark, and how many times as large `pic` is.
fn traced(
    pic: &Grey,
    mut ink: Ink,
    mut all: Pieces,
    paper: u8,
    first: (&Grey, f64),
    edge_blur: f64,
) -> Result<sheet::Trace, Refusal> {
    let cap = words::letter_height(&all.list).ok_or(Refusal::NoNumbers)?;
    let shaded = shade::unshaded(pic, &mut ink, &mut all, cap);
    let frame = crowd::frame(&all, [pic.w, pic.h]);
    let tones = tones::Tones::of(pic, &ink, paper, cap);
    let gone = letters(&ink, all, cap).ok_or(Refusal::TooMuch)?;
    let (mut all, mut dropped, erased) = gone;
    if let Some(t) = &tones {
        dropped.extend(t.without_mixed(&mut all));
    }
    let mut words = words::words_of(&all.list, cap);
    if words.taken.len() > MOST_LETTERS {
        return Err(Refusal::TooMuch);
    }
    let chains = |ink: &Ink| thin::thinned(ink, |_| true).chains();
    let chains = match &tones {
        Some(t) => chains(&t.pale)
            .into_iter()
            .chain(chains(&t.black))
            .collect(),
        None => chains(&ink),
    };
    let mut load = crowd::Load::of(&chains, &all.id, ink.w, &words.taken);
    if load.is_too_much() {
        return Err(Refusal::TooMuch);
    }
    let view = signs::Sheet {
        pic,
        id: &all.id,
        paper,
    };
    let reader = text::Reader::new().ok_or(Refusal::BadPicture)?;
    let mut said = Vec::new();
    let rows = reader.rows(&view, &words.words, cap, &mut load)?;
    for (w, own) in words.words.iter().zip(rows) {
        // What says nothing was lines.
        for p in &w.items {
            if !own.as_ref().is_some_and(|s| s.ids.contains(&p.id)) {
                words.taken.remove(&p.id);
            }
        }
        said.extend(own);
    }
    twofold::told(&mut said, &all.list, &mut words.taken);
    beside::doubted(&mut said, &[&all.list[..], &erased].concat(), &dropped);
    let frame = frame.filter(|f| crowd::holds(f, said.iter().map(|s| s.at), 0.5 * cap));
    // Behind all that says what is a letter and what is a line: a number from here changes nothing of the drawing.
    if load.leaves_time() {
        let more = second::rows(first, &said, paper);
        second::added(&mut said, &more, first.1);
    }
    let is_line = |i: usize| !words.taken.contains(&all.id[i]);
    let look = Look {
        pic,
        paper,
        cap,
        frame,
    };
    let follow = |ink: &Ink| {
        let chains = thin::thinned(ink, is_line).chains();
        let mut found = look.at(ink).lines_of(chains);
        continued::completed(&mut found, look.at(ink).slip());
        found
    };
    // Arrows and dots belong to the sizes, so they are in their tone.
    let (mut found, part, ink) = match &tones {
        Some(t) => (follow(&t.pale), Some(follow(&t.black)), &t.pale),
        None => (follow(&ink), None, &ink),
    };
    let dots = dots::dots(ink, cap, is_line);
    if let Some(p) = &part {
        found.left += p.left;
        found.margin |= p.margin;
    }
    let mut outside = Vec::new();
    if let Some(frame) = frame.filter(|_| found.margin) {
        // What looks like letters out there is no drawing either. The person is told what it says.
        let is_in = |s: &text::Said| crowd::inside(&frame, s.at, 0.5 * cap);
        (said, outside) = said.into_iter().partition(is_in);
    }
    let sight = look.at(ink);
    let edges = tones.as_ref().map(|t| &t.black);
    let layers = arrows::Layers {
        sight: &sight,
        edges,
    };
    let round = part.iter().flat_map(|p| &p.bows).chain(&found.bows);
    let round: Vec<lines::Bow> = round.cloned().collect();
    continued::continued(&mut found, &round, sight.slip(), cap);
    let round = [round, found.bows.clone()].concat();
    let mut arrows = arrows::arrows_on(layers, &mut found.strokes, &round);
    worn::second(ink, cap, &mut found.strokes, &mut arrows);
    leader::reached(&mut found.strokes, &arrows, &sight);
    arrows.extend(arrows::arrows_on_bows(layers, &mut found.bows));
    if let Some(p) = part {
        found.strokes.extend(p.strokes);
        found.bows.extend(p.bows);
    }
    leader::unweighed(&mut found.strokes, &arrows);
    let (fit_px, skew) = sheet::measure_strokes(&found.strokes, [pic.w, pic.h], cap);
    let slack = tidy::Slack::of(cap);
    tidy::levelled(&mut found, &slack);
    tidy::cornered(&mut found.strokes, &slack);
    meet::joined(&mut found, &slack);
    tidy::to_circles(&mut found.strokes, &found.bows, &slack);
    tidy::tipped(&mut arrows, &found.strokes, &slack);
    // What the thinning makes of a wide head looks like a sign before the number.
    let of_head = |s: &lines::Stroke| arrows.iter().any(|a| a.has_barb([s.a, s.b]));
    found.strokes.retain(|s| !of_head(s));
    let pens = pens::Pens::of(&found);
    let mut lines = pens::drawn(&found.strokes, &pens, cap);
    axes::centered(&mut lines, &found.bows, cap);
    walls::walls(&mut lines, cap);
    Ok(sheet::Trace {
        size: [pic.w, pic.h],
        cap,
        enlarged: first.1,
        edge_blur,
        fit_px,
        skew,
        lines,
        left: found.left,
        bows: found.bows,
        arrows,
        dots,
        said,
        outside,
        pens,
        shaded,
    })
}

/// The pieces that can be letters. A number that touches its line stands free when the long lines are out; of what is cut so, only
/// pieces as large as a letter are taken, as the rest are ends of lines. Behind them those that are as large as a letter and were
/// taken for the barb of an arrow or the edge of a line: one of them can be a digit all the same (beside.rs). And so can one that went
/// whole as a line: where the title block has small letters, a 1 of a size is as long as a line. These have no number of their own.
fn letters(
    ink: &Ink,
    whole: Pieces,
    cap: f64,
) -> Option<(Pieces, Vec<grey::Piece>, Vec<grey::Piece>)> {
    let mut cut = ink.without_lines((LINE * cap) as usize).pieces()?;
    let mut from = vec![0_u16; cut.list.len() + 1];
    for (own, old) in cut.id.iter().zip(&whole.id) {
        from[usize::from(*own)] = *old;
    }
    let id = &cut.id;
    // 40 [1.575in] stands on its line with the brackets. There an n is a letter too, and so is a bracket.
    let brackets = cut.list.iter().filter(|p| is_bracket(p, cap)).count();
    let sizes = if brackets >= BRACKETS {
        0.65..1.45
    } else {
        0.8..1.25
    };
    let mut barbs = Vec::new();
    cut.list.retain(|p| {
        let old = usize::from(from[usize::from(p.id)]).checked_sub(1);
        let same = old
            .and_then(|k| whole.list.get(k))
            .is_some_and(|o| o.n == p.n);
        let [w, h] = [p.wide(), p.high()].map(|n| n as f64 / cap);
        let is_letter = |v: f64| sizes.contains(&v);
        // A point is small.
        if same || w.max(h) < 0.3 {
            return true;
        }
        let large = is_letter(w.max(h)) || is_letter(w.min(h));
        let barb = large && is_barb(ink, id, p);
        if barb {
            barbs.push(*p);
        }
        large && !barb
    });
    let left = cut.list.iter().map(|p| from[usize::from(p.id)]);
    let left: std::collections::HashSet<u16> = left.collect();
    let erased = whole.list.iter().filter(|p| !left.contains(&p.id));
    let erased = erased.map(|p| grey::Piece {
        id: beside::ERASED,
        ..*p
    });
    let erased = erased.collect();
    Some((cut, barbs, erased))
}

/// Higher than a capital, slim, and not one plain stroke.
fn is_bracket(p: &grey::Piece, cap: f64) -> bool {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    let (long, short) = (w.max(h) / cap, w.min(h) / cap);
    let share = p.n as f64 / (w * h);
    (1.22..1.5).contains(&long) && (0.15..0.42).contains(&short) && (0.25..0.75).contains(&share)
}

/// Is this left of an arrow or of a thick line that was taken out? It lies along that line, and it is one pixel thin
/// (the edge of the line) or narrows to one end (a barb). A 1 beside a line does neither.
fn is_barb(ink: &Ink, id: &[u16], p: &grey::Piece) -> bool {
    let (w, h) = (p.wide(), p.high());
    if 10 * w.min(h) > 4 * w.max(h) {
        return false;
    }
    let at = |along: usize, across: usize| {
        if w > h {
            across * ink.w + along
        } else {
            along * ink.w + across
        }
    };
    let [[from, to], [low, high]] = if w > h {
        [[p.x0, p.x1], [p.y0, p.y1]]
    } else {
        [[p.y0, p.y1], [p.x0, p.x1]]
    };
    let beside = |c: usize| {
        let gone = |i: usize| ink.b.get(i) == Some(&1) && id[i] == 0;
        (from..=to).filter(|k| gone(at(*k, c))).count()
    };
    let touch = beside(low.saturating_sub(1)).max(beside(high + 1));
    let third = w.max(h) / 3;
    let mass = |a: usize, b: usize| {
        (a..=b)
            .flat_map(|k| (low..=high).map(move |c| (k, c)))
            .filter(|(k, c)| id[at(*k, *c)] == p.id)
            .count()
    };
    let (one, two) = (mass(from, from + third), mass(to - third, to));
    let is_edge = 10 * p.n <= 13 * w.max(h);
    2 * touch > w.max(h) && (is_edge || 100 * one.max(two) > 135 * one.min(two))
}
