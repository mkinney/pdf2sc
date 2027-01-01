//! The second witness: kept examples of each sign, as a program draws them, and how far the picture of a sign is from each.
//! It works in another way than the network, so the two are seldom wrong together. Two measures were tried (the decision
//! names the trial): the distance map, which stayed, and the ink in zones.
//! Provenance: original code. The distance of each place to the nearest ink in two sweeps with steps of 3 and 4 is the
//! textbook way that is known as the chamfer distance; no source was copied.

use crate::net::{EXTRA, INPUT, SIDE};

const PLACES: usize = SIDE * SIDE;
const BYTES: usize = PLACES / 8;
const MAGIC: &[u8; 4] = b"p2E1";
const MOST: usize = 20_000;
/// A place counts as ink from here on.
const INK: f32 = 0.5;
/// How many places of the picture one height of a capital in the numbers beside it counts for.
const BESIDE: f32 = 6.0;
const ZONES: usize = 6;

/// How the picture is held against an example.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    /// For each place with ink, how far the nearest ink of the other is, both ways.
    Map,
    /// The ink in 6 x 6 zones.
    Zones,
}

struct Example {
    sign: char,
    beside: [f32; EXTRA],
    ink: Vec<usize>,
    far: Vec<u8>,
    zones: [f32; ZONES * ZONES],
}

pub struct Kept {
    examples: Vec<Example>,
}

/// For each place, how far the nearest place with ink is, in thirds of a place; 255 where there is no ink at all.
fn far(ink: &[bool]) -> Vec<u8> {
    let mut d: Vec<u16> = ink.iter().map(|i| if *i { 0 } else { 255 }).collect();
    let at = |d: &[u16], x: isize, y: isize| {
        let inside = x >= 0 && y >= 0 && x < SIDE as isize && y < SIDE as isize;
        if inside {
            d[y as usize * SIDE + x as usize]
        } else {
            255
        }
    };
    for i in 0..PLACES {
        let (x, y) = ((i % SIDE) as isize, (i / SIDE) as isize);
        let near = (at(&d, x - 1, y) + 3)
            .min(at(&d, x, y - 1) + 3)
            .min(at(&d, x - 1, y - 1) + 4)
            .min(at(&d, x + 1, y - 1) + 4);
        d[i] = d[i].min(near);
    }
    for i in (0..PLACES).rev() {
        let (x, y) = ((i % SIDE) as isize, (i / SIDE) as isize);
        let near = (at(&d, x + 1, y) + 3)
            .min(at(&d, x, y + 1) + 3)
            .min(at(&d, x + 1, y + 1) + 4)
            .min(at(&d, x - 1, y + 1) + 4);
        d[i] = d[i].min(near);
    }
    d.into_iter().map(|n| n.min(255) as u8).collect()
}

fn zones(picture: &[f32]) -> [f32; ZONES * ZONES] {
    let mut out = [0.0; ZONES * ZONES];
    let step = SIDE / ZONES;
    for (i, v) in picture.iter().enumerate().take(PLACES) {
        out[(i / SIDE / step) * ZONES + i % SIDE / step] += v / (step * step) as f32;
    }
    out
}

impl Example {
    fn new(sign: char, beside: [f32; EXTRA], ink: &[bool]) -> Self {
        let grey: Vec<f32> = ink.iter().map(|i| f32::from(*i)).collect();
        let places = (0..PLACES).filter(|i| ink[*i]).collect();
        Self {
            sign,
            beside,
            ink: places,
            far: far(ink),
            zones: zones(&grey),
        }
    }
}

/// One example as it stands in the file: the sign, the numbers beside the picture in steps of 1/32, and a bit for each place.
pub fn to_bytes(sign: char, input: &[f32; INPUT]) -> Vec<u8> {
    let mut out = u32::from(sign).to_le_bytes().to_vec();
    out.extend(
        input[PLACES..]
            .iter()
            .map(|n| ((n * 32.0).round().clamp(-127.0, 127.0) as i8).cast_unsigned()),
    );
    let bits = input[..PLACES].chunks(8).map(|eight| {
        eight
            .iter()
            .enumerate()
            .fold(0u8, |b, (i, v)| b | (u8::from(*v > INK) << i))
    });
    out.extend(bits);
    out
}

/// The head of the file, before the examples.
pub fn head(count: usize) -> Vec<u8> {
    [&MAGIC[..], &(count as u32).to_le_bytes()].concat()
}

impl Kept {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (head, rest) = bytes.split_at_checked(8)?;
        let count = u32::from_le_bytes(head[4..].try_into().ok()?) as usize;
        let each = 4 + EXTRA + BYTES;
        if &head[..4] != MAGIC || count > MOST || rest.len() != count * each {
            return None;
        }
        let one = |b: &[u8]| {
            let sign = char::from_u32(u32::from_le_bytes(b[..4].try_into().ok()?))?;
            let mut beside = [0.0; EXTRA];
            beside
                .iter_mut()
                .zip(&b[4..])
                .for_each(|(n, b)| *n = f32::from(b.cast_signed()) / 32.0);
            let ink: Vec<bool> = (0..PLACES)
                .map(|i| b[4 + EXTRA + i / 8] >> (i % 8) & 1 == 1)
                .collect();
            Some(Example::new(sign, beside, &ink))
        };
        let examples = rest.chunks(each).map(one).collect::<Option<Vec<_>>>()?;
        Some(Self { examples })
    }

    pub fn len(&self) -> usize {
        self.examples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.examples.is_empty()
    }

    /// The signs whose examples are nearest, each with the distance of its nearest one, the nearest sign first. The distance
    /// is in places of the picture: below 1 the two are nearly the same ink.
    pub fn nearest(&self, input: &[f32; INPUT], measure: Measure) -> Vec<(char, f32)> {
        let (picture, beside) = input.split_at(PLACES);
        let ink: Vec<bool> = picture.iter().map(|v| *v > INK).collect();
        let own = Example::new(' ', [0.0; EXTRA], &ink);
        let placed = beside[EXTRA - 1] > 0.5;
        let mut best: Vec<(char, f32)> = Vec::new();
        for e in &self.examples {
            let both = placed && e.beside[EXTRA - 1] > 0.5;
            let numbers = if both { 4 } else { 2 };
            let apart: f32 = beside
                .iter()
                .zip(&e.beside)
                .take(numbers)
                .map(|(a, b)| (a - b).abs())
                .sum();
            let own_best = best.iter().position(|(c, _)| *c == e.sign);
            let least = own_best.map_or(f32::INFINITY, |k| best[k].1);
            // No part of the distance is below 0: what is not nearer by one part alone is not nearer in all.
            if BESIDE * apart >= least {
                continue;
            }
            let shape = match measure {
                Measure::Map => {
                    let mean = |ink: &[usize], far: &[u8]| {
                        let all: u32 = ink.iter().map(|i| u32::from(far[*i])).sum();
                        all as f32 / (3.0 * ink.len().max(1) as f32)
                    };
                    let there = mean(&own.ink, &e.far);
                    if there + BESIDE * apart >= least {
                        continue;
                    }
                    there + mean(&e.ink, &own.far)
                }
                Measure::Zones => {
                    let grey = zones(picture);
                    4.0 * grey
                        .iter()
                        .zip(&e.zones)
                        .map(|(a, b)| (a - b) * (a - b))
                        .sum::<f32>()
                        .sqrt()
                }
            };
            let d = shape + BESIDE * apart;
            match own_best {
                Some(k) => best[k].1 = least.min(d),
                None => best.push((e.sign, d)),
            }
        }
        best.sort_by(|a, b| a.1.total_cmp(&b.1));
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(level: bool, at: usize) -> [f32; INPUT] {
        let mut input = [0.0; INPUT];
        for i in 4..20 {
            input[if level { at * SIDE + i } else { i * SIDE + at }] = 1.0;
        }
        input[PLACES..].copy_from_slice(&[1.0, 0.25, 0.0, 0.0, 1.0]);
        input
    }

    fn file(examples: &[(char, [f32; INPUT])]) -> Vec<u8> {
        let all = examples.iter().flat_map(|(c, input)| to_bytes(*c, input));
        head(examples.len()).into_iter().chain(all).collect()
    }

    #[test]
    fn the_nearest_example_names_the_sign() {
        let kept = Kept::from_bytes(&file(&[('-', bar(true, 12)), ('I', bar(false, 12))])).unwrap();
        assert_eq!(kept.len(), 2);
        for measure in [Measure::Map, Measure::Zones] {
            let near = kept.nearest(&bar(false, 13), measure);
            assert_eq!(near[0].0, 'I', "{measure:?}");
            assert!(
                near[0].1 < 2.5 && near[1].1 > 2.0 * near[0].1,
                "{measure:?} {near:?}"
            );
        }
        // one place aside is one place far, there and back
        assert_eq!(kept.nearest(&bar(false, 13), Measure::Map)[0].1, 2.0);
    }

    #[test]
    fn far_counts_steps_to_the_nearest_ink() {
        let mut ink = vec![false; PLACES];
        ink[0] = true;
        let d = far(&ink);
        assert_eq!((d[0], d[1], d[SIDE + 1], d[2 * SIDE + 1]), (0, 3, 4, 7));
        assert!(far(&vec![false; PLACES]).iter().all(|n| *n == 255));
    }

    #[test]
    fn a_broken_file_is_refused() {
        let bytes = file(&[('-', bar(true, 12))]);
        assert!(Kept::from_bytes(&bytes[..bytes.len() - 1]).is_none());
        assert!(Kept::from_bytes(b"p2E1").is_none());
        let mut bad = bytes;
        bad[8..12].copy_from_slice(&0xD800_u32.to_le_bytes());
        assert!(Kept::from_bytes(&bad).is_none());
    }
}
