//! Reads a drawing that is only a picture: a screenshot, a scan or a saved PNG, JPEG or WebP. It finds the lines, circles, arrows and
//! letters, and gives them to the rules for the sizes as if a program had drawn them. No size from here is ever sure.
//! Provenance: port of `web/page/scan.js` and what it uses, of this repository. The letters are read by a net of our own.

mod arrows;
mod axes;
mod bare;
mod beside;
mod blunt;
mod closed;
mod continued;
mod crowd;
mod cut;
mod dots;
mod ends;
mod fit;
mod floors;
mod grey;
mod head;
mod heavy;
mod heights;
mod held;
mod is_text;
mod joined;
mod leader;
mod letters;
mod light;
mod lines;
#[cfg(test)]
mod looks;
mod marks;
mod meant;
mod meet;
mod mirror;
mod net;
mod open;
#[cfg(feature = "picture")]
mod paint;
mod passes;
mod pens;
mod points;
mod profile;
mod rejoined;
mod rhythm;
mod round_arrows;
mod rounds;
mod second;
mod shade;
mod sharp;
mod sheet;
mod signs;
mod slim;
mod small;
mod specks;
mod spent;
mod split;
mod square;
mod tail;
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
mod unread;
mod walls;
mod wash;
mod ways;
mod words;
mod worn;

pub use light::Light;
pub use open::{Format, format_of};
pub use sheet::{CAPITAL_HIGH, Doubtful, Quality};

use crate::{Page, Refusal};
use grey::{Grey, Ink};
use letters::Lettered;
use spent::{ANEW, PIXELS, Spent};

/// Pixels: letters are made at least this high before they are looked at.
const CAP: f64 = 24.0;
/// Pixels of the picture as it came: so far a pale line is seen beside a black one.
const REACH: usize = 3;
/// The picture is only made larger when that is so many times.
const ENLARGED: f64 = 1.05;
const MOST_PIXELS: f64 = 12.5e6;
/// Pieces of ink: with more of them a first look, only to know how much larger the picture is to be, takes too long.
const FIRST_LOOK: usize = 2000;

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
        self.look().map_err(|why| match why {
            Refusal::TooMuch => Refusal::FullPicture,
            why => why,
        })
    }

    fn look(&self) -> Result<Page, Refusal> {
        let paper = self.pic.paper().ok_or(Refusal::Photo)?;
        let (mut inked, mut heights, mut first) = looked(&self.pic, paper)?;
        let washed = wash::washed(&self.pic, paper, first);
        if let Some(pic) = &washed {
            (inked, heights, first) = looked(pic, paper)?;
        }
        let pic = washed.as_ref().unwrap_or(&self.pic);
        let least = heights.iter().copied().fold(first, f64::min);
        let most = (MOST_PIXELS / pic.g.len() as f64).sqrt();
        let by = |cap: f64| (CAP / cap).min(3.0).min(most).max(1.0);
        let mut spent = Spent::default();
        let soft = (pic.edge_blur(&inked.ink, paper), pic.has_no_grey());
        let as_it_came = |seen: Lettered| -> Result<Page, Refusal> {
            let trace = traced(pic, seen, paper, (pic, 1.0), soft.0)?;
            Ok(trace.page(pic.clone(), paper, soft.1))
        };
        // The letters of the sizes are to be large enough. With several heights, which ones those are is known when they are read.
        let is_quick = inked.all.list.len() <= FIRST_LOOK;
        let mut page = if heights.len() > 1 && by(least) > ENLARGED && is_quick {
            let seen = letters::lettered(pic, inked, paper, &mut spent)?;
            let k = by(seen.cap);
            if k > ENLARGED {
                larger(pic, k, paper, &mut spent.of_first_look(), soft)?
            } else {
                as_it_came(seen)?
            }
        } else if by(first) > ENLARGED {
            drop(inked);
            match larger(pic, by(first), paper, &mut spent, soft) {
                // It can still be read as it came: each speck of a larger one is a larger piece of ink.
                Err(Refusal::TooMuch) if !is_quick => {
                    let inked = specks::inked(pic, paper, REACH).ok_or(Refusal::TooMuch)?;
                    spent.lines += ANEW * pic.g.len() / PIXELS;
                    let seen = letters::lettered(pic, inked, paper, &mut spent)?;
                    as_it_came(seen)?
                }
                page => page?,
            }
        } else {
            let seen = letters::lettered(pic, inked, paper, &mut spent)?;
            as_it_came(seen)?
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

/// The page from a picture that is made `k` times larger. `spent`: what was done before, and then this too. `soft`: how wide its edges
/// are, and whether it has no grey.
fn larger(
    pic: &Grey,
    k: f64,
    paper: u8,
    spent: &mut Spent,
    soft: (f64, bool),
) -> Result<Page, Refusal> {
    let large = pic.enlarged(k);
    let reach = (REACH as f64 * k).round() as usize;
    let inked = specks::inked(&large, paper, reach).ok_or(Refusal::TooMuch)?;
    let seen = letters::lettered(&large, inked, paper, spent)?;
    let trace = traced(&large, seen, paper, (pic, k), soft.0)?;
    Ok(trace.page(large, paper, soft.1))
}

/// The ink of a picture in pieces, how high its letters are, and the most common one of these heights.
fn looked(pic: &Grey, paper: u8) -> Result<(specks::Inked, Vec<f64>, f64), Refusal> {
    let inked = specks::inked(pic, paper, REACH).ok_or(Refusal::TooMuch)?;
    let heights = heights::heights(&inked.all.list);
    let first = *heights.first().ok_or(Refusal::NoNumbers)?;
    Ok((inked, heights, first))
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
    seen: Lettered,
    paper: u8,
    first: (&Grey, f64),
    edge_blur: f64,
) -> Result<sheet::Trace, Refusal> {
    let Lettered {
        ink,
        lines,
        tones,
        mut said,
        bars,
        cap,
        shaded,
        lies,
        mut unread,
        frame,
        has_time,
    } = seen;
    lies.upright()?;
    // Behind all that says what is a letter and what is a line: a number from here changes nothing of the drawing.
    if has_time {
        let more = second::rows(first, &said, paper);
        second::added(&mut said, &more, first.1);
        unread.retain(|place| !second::has_read(&said, place));
    }
    let is_line = |i: usize| lines[i] != 0;
    let look = Look {
        pic,
        paper,
        cap,
        frame,
    };
    let follow = |ink: &Ink| {
        let thin = thin::thinned(ink, is_line);
        let mut found = look.at(ink).lines_of(thin.chains());
        found.dots.extend(thin.alone());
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
    arrows.extend(round_arrows::arrows_on_bows(layers, &mut found.bows));
    if let Some(p) = part {
        found.strokes.extend(p.strokes);
        found.bows.extend(p.bows);
        found.dots.extend(p.dots);
    }
    leader::unweighed(&mut found.strokes, &arrows);
    let unread = unread::places(&unread, &found.strokes, &found.bows, &arrows, cap);
    let (fit_px, skew) = sheet::measure_strokes(&found.strokes, [pic.w, pic.h], cap);
    let slack = tidy::Slack::of(cap);
    tidy::levelled(&mut found, &slack, &sight);
    tidy::cornered(&mut found.strokes, &slack);
    meet::joined(&mut found, &slack);
    tidy::to_circles(&mut found.strokes, &found.bows, &slack);
    tidy::tipped(&mut arrows, &found.strokes, &slack);
    // What the thinning makes of a wide head looks like a sign before the number.
    let of_head = |s: &lines::Stroke| arrows.iter().any(|a| a.has_barb([s.a, s.b]));
    found.strokes.retain(|s| !of_head(s));
    let pens = pens::Pens::of(&found).told_by(&arrows, &found.strokes);
    let held = held::Held::of(&found.strokes, &found.bows, cap, Some(&sight));
    let mut lines = pens::drawn(&found, &held, &pens, cap);
    axes::centered(&mut lines, &found.bows, &pens, cap);
    walls::walls(&mut lines, cap);
    let mut tips = marks::slashed(&mut lines, &mut found.bows, &mut arrows, &said, ink, cap);
    tips.extend(arrows.iter().map(|a| a.tip));
    tips.extend(dots.iter().map(|d| d.centre));
    let bare = bare::bare(&lines, &tips, &said, cap);
    // The bar of a fraction was taken out with its numbers, and the rules look for it. A sheet with no other line is no drawing.
    let width = lines.iter().map(|l| l.width).min_by(f64::total_cmp);
    let bars = bars.into_iter().filter_map(|ends| {
        Some(pens::Drawn {
            ends,
            width: width?,
            dash: "none",
        })
    });
    lines.extend(bars.collect::<Vec<_>>());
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
        bare,
        said,
        outside,
        pens,
        shaded,
        unread,
    })
}
