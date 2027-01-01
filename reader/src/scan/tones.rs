//! Many drawings have the part in black, and its sizes in grey that is painted over it. Then each tone is followed alone: an outline does
//! not fall apart where a leader crosses it, and an arrow that lies over an outline is still a whole one.
//! Provenance: original code.

use super::grey::{Grey, Ink, Piece, Pieces};

/// How dark black is at least, in hundredths of the paper, and between which two values a grey lies.
const BLACK: usize = 80;
const PALE: [usize; 2] = [20, 68];
/// So far from its most common value a grey is still the same one.
const SAME: usize = 14;
/// Pixels in the middle of solid grey shapes, such as arrows. With fewer, grey is only the edge of thin black lines.
const SOLID: usize = 24;

/// The two tones of a drawing.
pub struct Tones {
    /// The part.
    pub black: Ink,
    /// Its sizes and its thin lines.
    pub pale: Ink,
}

/// Is there ink of one grey so far to all sides of the place?
fn is_solid(pic: &Grey, ink: &Ink, i: usize, far: usize) -> bool {
    let (w, own) = (ink.w, pic.g[i]);
    (0..=2 * far).all(|j| {
        let row = i + j * w - far * w - far;
        (row..=row + 2 * far).all(|k| ink.b[k] == 1 && usize::from(pic.g[k].abs_diff(own)) <= SAME)
    })
}

/// The grey of the solid shapes, and how dark ink is from which on it is black. None: there are no two tones.
fn found(
    pic: &Grey,
    ink: &Ink,
    paper: u8,
    inner: impl Iterator<Item = usize>,
) -> Option<[usize; 2]> {
    let w = ink.w;
    let (mut lines, mut solid) = ([0_usize; 256], [0_usize; 256]);
    for i in inner.filter(|i| ink.b[*i] == 1) {
        let own = pic.g[i];
        let dark = usize::from(paper.saturating_sub(own));
        // The darkest place of a line is its middle.
        let least = [i - w, i, i + w].map(|k| pic.g[k - 1].min(pic.g[k]).min(pic.g[k + 1]));
        lines[dark] += usize::from(least.iter().all(|v| *v >= own));
        solid[dark] += usize::from(is_solid(pic, ink, i, 2));
    }
    let part = |share: usize| share * usize::from(paper) / 100;
    let count =
        |of: &[usize; 256], from: usize, to: usize| -> usize { of[from.min(to)..to].iter().sum() };
    let near = |v: &usize| count(&solid, v.saturating_sub(SAME), v + SAME);
    let grey = (part(PALE[0])..part(PALE[1])).max_by_key(near)?;
    let black = count(&lines, part(BLACK), 256);
    // A thin line is paler than a solid shape of the same grey.
    let pale = count(&lines, part(PALE[0]) / 2, grey + SAME);
    let between = count(&lines, grey + 2 * SAME, part(BLACK));
    let all = black + pale;
    if near(&grey) < SOLID || 20 * black < all || 20 * pale < all || 4 * between > black.min(pale) {
        return None;
    }
    Some([grey, (grey + part(BLACK)) / 2])
}

/// Places with ink of this kind on two opposite sides of them, up to `far` away.
fn between(mask: &[u8], w: usize, i: usize, far: usize) -> bool {
    [1, w, w + 1, w - 1].iter().any(|step| {
        (1..=far).any(|k| mask[i + k * step] == 1) && (1..=far).any(|k| mask[i - k * step] == 1)
    })
}

impl Tones {
    /// None: the drawing has one tone only, or its grey is no color of its own.
    pub fn of(pic: &Grey, ink: &Ink, paper: u8, cap: f64) -> Option<Self> {
        let (w, h) = (ink.w, ink.h);
        let far = ((0.12 * cap).round() as usize).max(3);
        let edge = far + 1;
        let inner = |i: &usize| (edge..w.saturating_sub(edge)).contains(&(i % w));
        let places = || (edge * w..h.saturating_sub(edge) * w).filter(inner);
        let [grey, limit] = found(pic, ink, paper, places())?;
        let same = |i: usize| usize::from(paper.saturating_sub(pic.g[i])).abs_diff(grey) <= SAME;
        let core = pic.g.iter().zip(&ink.b).map(|(g, b)| {
            let black = usize::from(paper.saturating_sub(*g)) >= limit;
            *b & u8::from(black)
        });
        let core: Vec<u8> = core.collect();
        let mut black = core.clone();
        // A thin grey line that runs along a black one, or crosses it, is painted over it.
        for i in places().filter(|i| ink.b[*i] == 1 && core[*i] == 0) {
            black[i] = u8::from(between(&core, w, i, far));
        }
        // The edge of a black line is grey as well.
        let rim = ((0.07 * cap).round() as usize).max(1);
        let mut pale = vec![0; ink.b.len()];
        for i in places().filter(|i| ink.b[*i] == 1 && core[*i] == 0) {
            let beside = (0..=2 * rim).any(|j| {
                let row = i + j * w - rim * w - rim;
                core[row..=row + 2 * rim].contains(&1)
            });
            let own = || {
                let around = [i - w, i, i + w].map(|k| [k - 1, k, k + 1]);
                let mut corners = around.iter().flatten();
                corners.any(|k| same(*k) && is_solid(pic, ink, *k, 1))
            };
            pale[i] = u8::from(!beside || own());
        }
        let ink = |b| Ink { w, h, b };
        Some(Self {
            black: ink(black),
            pale: ink(pale),
        })
    }

    /// A sign has one tone. A small hole with its center lines looks like one, and has two. Returns what was taken out: a digit
    /// with an edge of the part through it has two tones as well (beside.rs).
    pub fn without_mixed(&self, all: &mut Pieces) -> Vec<Piece> {
        let mut seen = vec![
            [0_usize; 2];
            all.list
                .iter()
                .map(|p| usize::from(p.id))
                .max()
                .unwrap_or(0)
                + 1
        ];
        for (i, id) in all.id.iter().enumerate() {
            if let Some(own) = seen.get_mut(usize::from(*id)) {
                own[0] += usize::from(self.black.b[i]);
                own[1] += usize::from(self.pale.b[i] & (1 - self.black.b[i]));
            }
        }
        let is_mixed = |p: &Piece| {
            let [a, b] = seen[usize::from(p.id)];
            20 * a.min(b) >= a.max(b)
        };
        let mixed = all.list.iter().filter(|p| is_mixed(p)).copied().collect();
        all.list.retain(|p| !is_mixed(p));
        mixed
    }
}

#[cfg(test)]
mod tests {
    use super::super::heights::heights;
    use super::super::{CAP, REACH, Shot};
    use super::*;

    /// A grey 0 with a black edge through it has two tones: it is no sign, and it is handed on, so that the number beside it
    /// gets a doubt. A grey 1 beside it stays.
    #[test]
    fn a_digit_with_an_edge_through_it_is_taken_out_and_handed_on() {
        let (w, h) = (40, 30);
        let mut id = vec![0_u16; w * h];
        let (mut black, mut pale) = (vec![0_u8; w * h], vec![0_u8; w * h]);
        let mut fill = |tone: &mut Vec<u8>, piece: u16, xs: [usize; 2], ys: [usize; 2]| {
            for y in ys[0]..=ys[1] {
                for x in xs[0]..=xs[1] {
                    (id[y * w + x], tone[y * w + x]) = (piece, 1);
                }
            }
        };
        fill(&mut pale, 1, [5, 7], [5, 24]);
        fill(&mut pale, 2, [15, 26], [5, 24]);
        fill(&mut black, 2, [20, 21], [5, 24]);
        let piece = |id, [x0, x1]: [usize; 2]| Piece {
            id,
            x0,
            x1,
            y0: 5,
            y1: 24,
            n: 0,
        };
        let list = vec![piece(1, [5, 7]), piece(2, [15, 26])];
        let mut all = Pieces { id, list };
        let ink = |b| Ink { w, h, b };
        let tones = Tones {
            black: ink(black),
            pale: ink(pale),
        };
        let mixed = tones.without_mixed(&mut all);
        let ids = |list: &[Piece]| list.iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!((ids(&all.list), ids(&mixed)), (vec![1], vec![2]));
    }

    /// The made-up L of tests/looks: its sizes are painted in grey over the black part, and lines of them run across its edges. The
    /// black tone is the outline and its four holes, each in one piece, and nothing of a size.
    #[test]
    fn the_black_tone_is_the_part_alone_and_whole() {
        let bytes = include_bytes!("../../../tests/pictures/two-tones.png");
        let small = Shot::open(bytes).unwrap().pic;
        let paper = small.paper().unwrap();
        // As large as the reader makes it (mod.rs).
        let height = |pic: &Grey, far| {
            let all = pic.ink(paper, far).pieces().unwrap();
            heights(&all.list)[0]
        };
        let k = CAP / height(&small, REACH);
        let pic = small.enlarged(k);
        let far = (REACH as f64 * k).round() as usize;
        let ink = pic.ink(paper, far);
        let tones = Tones::of(&pic, &ink, paper, height(&pic, far)).expect("two tones");
        let black = tones.black.pieces().unwrap().list;
        let mut black: Vec<f64> = black.iter().map(|p| p.wide() as f64 / k).collect();
        black.sort_by(f64::total_cmp);
        // At 3 : 1 and 150 dpi: three holes of 6 mm, one of 9 and the outline of 44, each with its edge, 3 pixels wide.
        let part = [6.0, 6.0, 6.0, 9.0, 44.0].map(|mm| mm * 3.0 * 150.0 / 25.4 + 3.0);
        let same = |(a, b): (&f64, &f64)| (a - b).abs() < 3.0;
        assert!(
            black.len() == 5 && black.iter().zip(&part).all(same),
            "{black:?}"
        );
    }
}
