//! Which pieces of ink stand together as a row, and which way the row is read. Pieces of like height beside each other are
//! a row, level or on its side; three or more can say that it lies aslant. Small marks are put to the row at which they
//! stand. A sign alone is read as the text near it is read.
//! Provenance: original code. The gaps follow `reader/src/scan/text.rs` of pull request #275.

use crate::draft::{Draft, Made};
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::ink::Refusal;
use crate::pieces::LARGEST;
pub use crate::row::{Lead, Row};

/// Two pieces are of like height when the lower one has this part of the higher one.
const LIKE: f64 = 0.55;
/// So much of the higher one they share down the row.
const SHARED: f64 = 0.5;
/// So far apart they may stand, in heights of the higher one.
const GAP: f64 = 0.9;
/// A small mark stands at most this far before or behind its row, and above or below it, in heights of a capital.
const BESIDE: f64 = 0.6;
const ABOVE: f64 = 0.4;
/// No sign is wider or higher than this many heights of a capital of its row.
const WIDEST: f64 = 1.7;
const HIGHEST: f64 = 2.2;
/// A piece lies flat when it is lower than this part of its width.
const FLAT: f64 = 0.35;
/// A sign alone that is smaller than this part of the capitals of a row near it is not led by that row: were it a mark of
/// the row, it would stand in it.
const LEAST: f64 = 0.45;
/// Of two pieces, one is a line that ends at the other when it is this many times as long, and slimmer than this part
/// of its length.
const LONGER: f64 = 2.2;
const SLIM: f64 = 0.25;
/// So many pairs are looked at, then the page is too much.
const MOST_PAIRS: usize = 50_000_000;

struct Link {
    a: usize,
    b: usize,
    tight: f64,
}

/// How tightly two pieces stand beside each other as signs of one row: 1 where there is no room between them. None: they do not.
pub(crate) fn tight(a: &Span, b: &Span) -> Option<f64> {
    let (high, low) = (a.high().max(b.high()), a.high().min(b.high()));
    let [along, down] = a.shared(b);
    let beside = low >= LIKE * high && down >= SHARED * high && -along <= GAP * high;
    beside.then(|| 1.0 - (-along).max(0.0) / (GAP * high))
}

fn links(spans: &[Span], pairs: &mut usize) -> Result<Vec<Link>, Refusal> {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_by(|a, b| spans[*a].u0.total_cmp(&spans[*b].u0));
    let mut out = Vec::new();
    for (k, i) in order.iter().enumerate() {
        let a = &spans[*i];
        for j in &order[k + 1..] {
            let b = &spans[*j];
            if b.u0 > a.u1 + GAP * LARGEST {
                break;
            }
            *pairs += 1;
            if *pairs > MOST_PAIRS {
                return Err(Refusal::TooMuch);
            }
            if let Some(tight) = tight(a, b) {
                out.push(Link {
                    a: *i,
                    b: *j,
                    tight,
                });
            }
        }
    }
    Ok(out)
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

/// The pieces that hang together by these links: for each piece the first of its group.
fn groups<'a>(count: usize, links: impl Iterator<Item = &'a Link>) -> Vec<usize> {
    let mut parents: Vec<usize> = (0..count).collect();
    for l in links {
        let (p, q) = (root(&mut parents, l.a), root(&mut parents, l.b));
        parents[p.max(q)] = p.min(q);
    }
    (0..count).map(|i| root(&mut parents, i)).collect()
}

/// How far a box is from a lead, and the nearest lead that is at most two of its capitals away.
fn gap(here: &Span, l: &Lead) -> f64 {
    let [x, y] = here.shared(&l.area);
    (-x).max(-y).max(0.0)
}

fn near<'a>(here: &Span, leads: &'a [Lead]) -> Option<&'a Lead> {
    let near = leads.iter().filter(|l| gap(here, l) <= 2.0 * l.cap);
    near.min_by(|a, b| gap(here, a).total_cmp(&gap(here, b)))
}

type SpanOf<'a> = &'a dyn Fn(&[usize], &Frame) -> Span;
/// The way in which a piece is read, where that is known before: a whole fraction that stands for one piece.
type StandsOf<'a> = &'a dyn Fn(usize) -> Option<Frame>;

/// The rows as their pieces stand: each piece is read the way in which more pieces stand with it, and of two ways with
/// as many, the way in which its neighbour is nearer. A piece alone is level.
fn drafts(
    count: usize,
    (span, stands): (SpanOf, StandsOf),
    named: &[Lead],
    pairs: &mut usize,
) -> Result<Vec<Draft>, Refusal> {
    let frames = [LEVEL, UPRIGHT];
    let mut found = Vec::new();
    let mut size = vec![[1_usize; 2]; count];
    let mut tight = vec![[0.0_f64; 2]; count];
    for (way, frame) in frames.iter().enumerate() {
        let spans: Vec<Span> = (0..count).map(|i| span(&[i], frame)).collect();
        let all = links(&spans, pairs)?;
        let of = groups(count, all.iter());
        let mut sizes = vec![0_usize; count];
        of.iter().for_each(|g| sizes[*g] += 1);
        for (i, g) in of.iter().enumerate() {
            size[i][way] = sizes[*g];
        }
        for l in &all {
            tight[l.a][way] = tight[l.a][way].max(l.tight);
            tight[l.b][way] = tight[l.b][way].max(l.tight);
        }
        found.push(all);
    }
    let upright = |i: usize| match stands(i) {
        Some(frame) => frame == UPRIGHT,
        None => size[i][1] > size[i][0] || (size[i][1] == size[i][0] && tight[i][1] > tight[i][0]),
    };
    let way: Vec<usize> = (0..count).map(|i| usize::from(upright(i))).collect();
    let chosen = found.iter().enumerate().flat_map(|(o, all)| {
        let way = &way;
        all.iter().filter(move |l| way[l.a] == o && way[l.b] == o)
    });
    let of = groups(count, chosen);
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); count];
    of.iter().enumerate().for_each(|(i, g)| members[*g].push(i));
    let members = members.into_iter().filter(|g| !g.is_empty());
    let mut drafts: Vec<Draft> = members
        .map(|g| Draft::new(g.clone(), frames[way[g[0]]], span))
        .collect();
    // Two pieces that are a row one way and one sign the other way (±, =) are read as the text near them is read. Where
    // nothing is near, they are level when one of them lies flat: a bar below a plus, and not two digits on their side.
    // A fraction says itself which way it stands.
    let two =
        |d: &&mut Draft| d.members.len() == 2 && d.members.iter().all(|p| stands(*p).is_none());
    for d in drafts.iter_mut().filter(two) {
        let here = span(&d.members, &LEVEL);
        let lead = near(&here, named);
        let wanted = lead.map_or(LEVEL, |l| l.frame);
        if wanted != d.frame {
            let other = Draft::new(d.members.clone(), wanted, span);
            let flat = other.spans.iter().any(|s| s.high() < FLAT * s.wide());
            if other.signs().len() == 1 && (lead.is_some() || flat) {
                *d = other;
            }
        }
    }
    Ok(drafts)
}

/// How high the capitals of the page usually are: the middle one of its rows of three signs or more and of the texts that
/// the file names. What is much higher is a line of the drawing.
fn usual(drafts: &[Draft], named: &[Lead]) -> Option<f64> {
    let rows = drafts.iter().filter(|d| d.members.len() > 2);
    let mut caps: Vec<f64> = rows.map(|d| d.lines.cap()).collect();
    caps.extend(named.iter().map(|l| l.cap));
    caps.sort_by(f64::total_cmp);
    caps.get(caps.len() / 2).copied()
}

/// A flat bar above or below one sign, as wide as that sign: the bar of a ± can be wider than a capital is high.
fn of_one_sign(bar: &Span, signs: &[Span], cap: f64) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 0.1 * cap;
    bar.wide() <= WIDEST * cap
        && bar.high() < FLAT * bar.wide()
        && signs
            .iter()
            .any(|s| near(s.u0, bar.u0) && near(s.u1, bar.u1))
}

/// Small marks go to the row at which they stand: a point, a comma, a degree sign, a minus. Two together (the two strokes
/// of an inch sign) go only to a row that is much higher, so that two small letters stay a text of their own.
fn marks(
    drafts: &mut Vec<Draft>,
    (span, stands): (SpanOf, StandsOf),
    named: &[Lead],
    usual: Option<f64>,
    pairs: &mut usize,
) -> Result<(), Refusal> {
    let on_page: Vec<Span> = drafts.iter().map(|d| span(&d.members, &LEVEL)).collect();
    let mut moves: Vec<(usize, usize)> = Vec::new();
    let mut robbed: Vec<usize> = Vec::new();
    let few = drafts
        .iter()
        .enumerate()
        .filter(|(_, d)| d.members.len() <= 2);
    for (from, small) in few {
        for piece in small.members.iter().filter(|p| stands(**p).is_none()) {
            let here = span(&[*piece], &LEVEL);
            let mut best: Option<(f64, usize)> = None;
            let mut inside: Vec<usize> = Vec::new();
            for (to, host) in drafts.iter().enumerate().filter(|(to, _)| *to != from) {
                *pairs += 1;
                if *pairs > MOST_PAIRS {
                    return Err(Refusal::TooMuch);
                }
                let cap = host.high();
                let [x, y] = here.shared(&on_page[to]);
                // What is much larger than the capitals of a text near the mark is a line of the drawing, and no host.
                let size = on_page[to].high().max(on_page[to].wide());
                let lone = host.members.len() == 1;
                let alone = lone && stands(host.members[0]).is_none();
                if alone && near(&here, named).is_some_and(|l| size > HIGHEST * l.cap) {
                    continue;
                }
                if alone && usual.is_some_and(|u| size > HIGHEST * u) {
                    continue;
                }
                if -x > cap || -y > cap || (small.members.len() > 1 && small.high() > 0.3 * cap) {
                    continue;
                }
                let (own, all) = (span(&[*piece], &host.frame), host.all());
                let [along, _] = own.shared(&all);
                let mid = (own.v0 + own.v1) / 2.0;
                let (top, base) = match lone {
                    false => (host.lines.top, host.lines.base),
                    true => (all.v0, all.v1),
                };
                let fits = own.high() < LIKE * cap
                    && (own.wide() <= cap || of_one_sign(&own, &host.spans, cap))
                    && -along <= BESIDE * cap
                    && mid >= top - ABOVE * cap
                    && mid <= base + ABOVE * cap;
                // Of the rows at which it can stand, the one with the smallest letters: the nearest in its own measure.
                // A row before a piece alone, which can be a mark itself that goes elsewhere: a fraction is none.
                let far =
                    (-along).max(0.0) / cap + cap / LARGEST + f64::from(u8::from(alone)) * 10.0;
                if fits && best.is_none_or(|(least, _)| far < least) {
                    best = Some((far, to));
                }
                // Between head and foot of a row that does not get it: the point of a limit that goes to the limit below.
                if fits && (top..=base).contains(&mid) {
                    inside.push(to);
                }
            }
            if let Some((_, to)) = best {
                moves.push((*piece, to));
                robbed.extend(inside.into_iter().filter(|i| *i != to));
            }
        }
    }
    robbed.iter().for_each(|i| drafts[*i].robbed = true);
    for (piece, to) in moves {
        drafts.iter_mut().for_each(|d| d.take_out(piece));
        let own = span(&[piece], &drafts[to].frame);
        drafts[to].put_in(piece, own);
    }
    drafts.retain(|d| !d.members.is_empty());
    Ok(())
}

/// `count` pieces; `span` gives the box of some of them in a frame. `cap`: how high a capital is, where the one who asks
/// knows it. `named`: the texts that the PDF names, which lead a sign that stands alone beside them.
pub fn rows(
    count: usize,
    (span, stands): (SpanOf, StandsOf),
    cap: Option<f64>,
    named: &[Lead],
) -> Result<Vec<Row>, Refusal> {
    let mut pairs = 0;
    let mut drafts = drafts(count, (span, stands), named, &mut pairs)?;
    let usual = usual(&drafts, named);
    marks(&mut drafts, (span, stands), named, usual, &mut pairs)?;
    // A sign alone does not say how high a capital is, nor which way it is read: the one who asks does, or what is near.
    let rows_lead = drafts.iter().filter(|d| d.lines.placed).map(|d| Lead {
        area: span(&d.members, &LEVEL),
        frame: d.frame,
        cap: d.lines.cap(),
    });
    let leads: Vec<Lead> = named.iter().copied().chain(rows_lead).collect();
    let mut out = Vec::new();
    for d in drafts {
        let mut signs = d.signs();
        let (mut frame, mut lines, mut led) = (d.frame, d.lines, true);
        // What is much wider or higher than a capital of its row is no sign: a line of the drawing that runs through.
        let before = signs.len();
        // Two pieces of which one is slim and much longer than the other: a line of the drawing that ends at a sign.
        // The sign may lie on its side in this row, so the line is told by itself, not by the capitals of the row.
        if let [a, b] = signs.as_slice() {
            let size = |m: &Made| m.span.wide().max(m.span.high());
            let slim = |m: &Made| m.span.wide().min(m.span.high()) < SLIM * size(m);
            let (long, short) = if size(a) > size(b) { (a, b) } else { (b, a) };
            if size(long) > LONGER * size(short) && slim(long) {
                let most = size(short);
                signs.retain(|m| size(m) <= most);
            }
        }
        if signs.len() > 1 {
            let cap = lines.cap();
            let fits = |s: &Made| s.span.wide() <= WIDEST * cap && s.span.high() <= HIGHEST * cap;
            signs.retain(|s| fits(s) || s.read.iter().any(|p| stands(*p).is_some()));
        }
        let here = span(&d.members, &LEVEL);
        // Two small marks beside a named text are one sign of the size of its letters: the two strokes of an inch sign.
        let lead = near(&here, named).filter(|l| lines.cap() < LIKE * l.cap);
        if let ([a, b], Some(_)) = (signs.as_slice(), lead) {
            let both = Draft::new([&a.read[..], &b.read[..]].concat(), d.frame, span);
            signs = both.signs();
            signs.truncate(1);
            if let Some(one) = signs.first_mut() {
                one.read = both.members.clone();
            }
        }
        let Some(first) = signs.first() else {
            continue;
        };
        lines.placed = signs.len() > 1;
        // A row stands beside a named text when its capitals are not much higher; a sign alone, when that text leads it.
        let like: Vec<Lead> = named
            .iter()
            .filter(|l| lines.cap() <= 1.6 * l.cap)
            .copied()
            .collect();
        let mut beside = near(&here, &like).is_some();
        if !lines.placed {
            let own = span(&first.read, &LEVEL);
            let own = own.high().max(own.wide());
            // A sign is not much higher than the capitals of its lead; two letters that touch are wider.
            let fits = |l: &&Lead| {
                let s = span(&first.read, &l.frame);
                let small = s.high().max(s.wide()) < LEAST * l.cap && !named.contains(l);
                s.high() <= 1.6 * l.cap && s.wide() <= 2.0 * WIDEST * l.cap && !small
            };
            let fit: Vec<Lead> = leads.iter().filter(fits).copied().collect();
            let near = near(&here, &fit);
            beside = near.is_some_and(|l| named.contains(l));
            if let Some(lead) = near.filter(|l| l.frame != frame) {
                frame = lead.frame;
            }
            // The line that was left out made the row: the one sign that is left does not say which way it stands.
            if signs.len() < before && near.is_none() {
                frame = LEVEL;
            }
            let all = span(&first.read, &frame);
            led = cap.is_some() || near.is_some();
            let high = cap.or(near.map(|l| l.cap)).unwrap_or(own).max(all.high());
            lines = Lines {
                top: all.v1 - high,
                base: all.v1,
                placed: false,
            };
            let whole: Vec<usize> = first.read.iter().chain(&first.ring).copied().collect();
            signs[0].span = span(&whole, &frame);
        } else if let Some(cap) = cap.filter(|cap| lines.cap() < 0.85 * cap) {
            lines.top = lines.base - cap;
        }
        out.push(Row {
            frame,
            lines,
            spans: signs.iter().map(|s| s.span).collect(),
            rings: signs.iter().map(|s| s.ring.clone()).collect(),
            crossed: signs.len() < before,
            signs: signs.into_iter().map(|s| s.read).collect(),
            led,
            beside,
            guests: d.guests.clone(),
            fractions: Vec::new(),
            parted: d.robbed,
            large: usual.is_some_and(|u| lines.cap() > HIGHEST * u),
        });
    }
    Ok(out)
}
