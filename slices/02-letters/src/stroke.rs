//! One straight stroke in lettering by hand: a 1 or an I, a slash, a tick or a dash? Its height tells a tick from a 1, and
//! the slant of the row tells a slash from it: in slanted lettering a 1 leans as much as the letters beside it.
//! Provenance: original code. The rule is that of issue #487.

use crate::alike::doubtful;
use crate::form::{after, bar, before, letter};
use crate::judge::{Sign, slim, spread};
use crate::net::{INPUT, NONE, SIDE};

/// So much of a capital is a stroke high that can be a 1 or an I; a tick is lower.
const HIGH: [f64; 2] = [0.62, 1.45];
/// Degrees: a 1 leans as its row does, and not more than this beside it.
const BESIDE: f32 = 10.0;
/// Degrees from upright: what leans more is no 1 in any hand.
const MOST: f32 = 40.0;
/// The slants that are tried for a row: so many, from the first on, as the part of its height by which a stem leans.
const TRIED: usize = 17;
const FIRST: f32 = -0.2;
const STEP: f32 = 0.05;

/// Degrees from upright, to the right: how a slim sign leans. None: it is not slim.
pub fn lean(input: &[f32; INPUT]) -> Option<f32> {
    let (_, _, lean) = spread(&input[..SIDE * SIDE]).filter(|_| slim(input))?;
    Some(lean)
}

/// How sharp the stems of a picture stand when it is set upright by `shear`: then their ink is in few columns.
fn sharpness(picture: &[f32], shear: f32) -> f32 {
    let all: f32 = picture.iter().sum();
    if all <= 0.0 {
        return 0.0;
    }
    let mut columns = [0.0_f32; 2 * SIDE];
    let half = SIDE as f32 / 2.0;
    for (i, v) in picture.iter().enumerate().filter(|(_, v)| **v > 0.0) {
        let down = (i / SIDE) as f32 - half;
        let x = ((i % SIDE) as f32 + shear * down + half).clamp(0.0, 2.0 * SIDE as f32 - 2.0);
        let (at, part) = (x as usize, x.fract());
        columns[at] += v * (1.0 - part);
        columns[at + 1] += v * part;
    }
    columns.iter().map(|c| (c / all) * (c / all)).sum()
}

/// Degrees from upright, to the right: how the signs of a row lean that are no strokes. None: there is none.
fn slant(inputs: &[Option<[f32; INPUT]>]) -> Option<f32> {
    let wide: Vec<_> = inputs.iter().flatten().filter(|i| !slim(i)).collect();
    if wide.is_empty() {
        return None;
    }
    let of = |k: usize| {
        let shear = FIRST + k as f32 * STEP;
        let all = wide.iter().map(|i| sharpness(&i[..SIDE * SIDE], shear));
        (shear, all.sum::<f32>())
    };
    let best = (0..TRIED).map(of).max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some(best.0.atan().to_degrees())
}

/// A stroke as high as a capital is a 1 or an I, and not the slash, tick or point that its shape alone is taken for. It is
/// not sure, and what the shape said is a candidate. `tall`: how high each sign is, in heights of a capital. `asked`: the one
/// who asks says that this is writing, so a stroke can be one where no other sign says how the row leans.
pub fn strokes(signs: &mut [Sign], inputs: &[Option<[f32; INPUT]>], tall: &[f64], asked: bool) {
    let row = slant(inputs);
    let digit: Vec<bool> = signs.iter().map(|s| s.letter.is_ascii_digit()).collect();
    for (i, sign) in signs.iter_mut().enumerate() {
        let other = sign.letter;
        // `1/2`: between two numbers a slash stays one.
        let between = i > 0 && digit[i - 1] && digit.get(i + 1) == Some(&true);
        let high = tall.get(i).is_some_and(|t| (HIGH[0]..HIGH[1]).contains(t));
        let lean = inputs.get(i).and_then(|input| lean(input.as_ref()?));
        let fits = lean.is_some_and(|lean| match row {
            Some(row) => (lean - row).abs() <= BESIDE,
            None => asked && lean.abs() <= MOST,
        });
        let taken = "/',.-".contains(other) || other == NONE;
        if !(high && fits && taken) || between {
            continue;
        }
        sign.alts.retain(|c| !"1I".contains(*c));
        sign.alts.insert(0, 'I');
        sign.alts.extend(Some(other).filter(|c| *c != NONE));
        sign.letter = '1';
        (sign.sure, sign.open) = (false, true);
        (sign.bare, sign.nothing) = (true, false);
    }
}

/// What a bar is by the signs beside it, where the word did not say it. Between two letters it is an I, also in a word with a
/// number (`6.6DRILL`), and so it is beside letters that are the same ink large and small (`IC`). Before an inch sign, and
/// before an R that ends the word (`1R.`), it is a one: a radius is written so. All stay doubtful. An X can be a count: `1X`.
pub fn bar_by_its_neighbours(word: &mut [Sign]) {
    let in_word = |c: Option<char>| c.is_some_and(|c| letter(c) && !"Xx".contains(c));
    for i in 0..word.len() {
        let open = word[i].letter == '1' && word[i].open;
        if open && in_word(before(word, i)) && in_word(after(word, i)) {
            word[i].take('I');
            doubtful(&mut word[i], '1');
        }
    }
    let letters = |some: &[Sign]| -> String { some.iter().map(|s| s.letter).collect() };
    let Some((first, rest)) = word.split_first_mut() else {
        return;
    };
    if bar(first.letter) && ["\"", "R", "R."].contains(&letters(rest).as_str()) {
        if first.letter != '1' {
            first.take('1');
            doubtful(first, 'I');
        }
        return;
    }
    let only = |s: &Sign| bar(s.letter) || "SsZzCcVvWwUuKkPpYy".contains(s.letter);
    if word.iter().all(only) && !word.iter().all(|s| bar(s.letter)) {
        for sign in word.iter_mut().filter(|s| s.letter == '1' && s.open) {
            sign.take('I');
            doubtful(sign, '1');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines from one place of the picture of a sign to another.
    fn drawn(lines: &[[f32; 4]]) -> Option<[f32; INPUT]> {
        let mut input = [0.0; INPUT];
        for [x0, y0, x1, y1] in lines {
            for k in 0..=60 {
                let t = k as f32 / 60.0;
                let (x, y) = (x0 + t * (x1 - x0), y0 + t * (y1 - y0));
                input[y.round() as usize * SIDE + x.round() as usize] = 1.0;
            }
        }
        Some(input)
    }

    /// An H and a stroke whose heads stand `lean` places to the right of their feet.
    fn h(lean: f32) -> Option<[f32; INPUT]> {
        let middle = lean / 2.0;
        drawn(&[
            [3.0, 21.0, 3.0 + lean, 2.0],
            [12.0, 21.0, 12.0 + lean, 2.0],
            [3.0 + middle, 11.0, 12.0 + middle, 11.0],
        ])
    }

    fn stroke(lean: f32) -> Option<[f32; INPUT]> {
        drawn(&[[9.0, 21.0, 9.0 + lean, 2.0]])
    }

    fn signs(text: &str, open: bool) -> Vec<Sign> {
        let sign = |letter| Sign {
            letter,
            alts: Vec::new(),
            sure: !open,
            open,
            bare: false,
            nothing: false,
        };
        text.chars().map(sign).collect()
    }

    fn read(text: &str, inputs: &[Option<[f32; INPUT]>], tall: &[f64], asked: bool) -> String {
        let mut signs = signs(text, false);
        strokes(&mut signs, inputs, tall, asked);
        signs.iter().map(|s| s.letter).collect()
    }

    #[test]
    fn a_stroke_and_a_row_lean_to_the_right() {
        let of = |input: Option<[f32; INPUT]>| input.and_then(|i| lean(&i)).unwrap_or(99.0);
        assert!(of(stroke(0.0)).abs() < 1.0 && (of(stroke(8.0)) - 22.8).abs() < 2.0);
        assert!(of(stroke(-8.0)) < -20.0 && of(h(0.0)) == 99.0);
        assert!(slant(&[h(0.0)]).is_some_and(|s| s.abs() < 3.0));
        assert!(slant(&[h(8.0), stroke(0.0)]).is_some_and(|s| (s - 22.8).abs() < 4.0));
        assert!(slant(&[stroke(0.0), None]).is_none());
    }

    #[test]
    fn a_slash_that_leans_as_its_row_is_a_one_and_one_that_leans_more_stays() {
        let high = [1.0; 3];
        assert_eq!(read("H/", &[h(8.0), stroke(8.0)], &high, false), "H1");
        assert_eq!(read("H/", &[h(0.0), stroke(8.0)], &high, false), "H/");
        let three = [h(8.0), stroke(8.0), h(8.0)];
        assert_eq!(read("3/4", &three, &high, false), "3/4", "between digits");
    }

    #[test]
    fn a_tick_is_lower_than_a_one_and_a_dash_lies() {
        let two = [h(0.0), stroke(0.0)];
        assert_eq!(read("H'", &two, &[1.0, 0.95], false), "H1");
        assert_eq!(read("H'", &two, &[1.0, 0.4], false), "H'");
        let flat = drawn(&[[2.0, 12.0, 21.0, 12.0]]);
        assert_eq!(read("-", &[flat], &[0.9], true), "-");
    }

    #[test]
    fn a_stroke_alone_is_both_and_marked_where_it_is_known_to_be_writing() {
        assert_eq!(read("/", &[stroke(8.0)], &[1.0], false), "/");
        let mut one = signs("/", false);
        strokes(&mut one, &[stroke(8.0)], &[1.0], true);
        assert_eq!((one[0].letter, one[0].sure), ('1', false));
        assert_eq!(one[0].alts, ['I', '/']);
    }

    #[test]
    fn a_bar_is_a_one_before_an_inch_sign_or_an_r_and_an_i_beside_letters() {
        let read = |text: &str, open: bool| {
            let mut word = signs(text, open);
            bar_by_its_neighbours(&mut word);
            let all_sure = word.iter().all(|s| s.sure);
            (word.iter().map(|s| s.letter).collect::<String>(), all_sure)
        };
        assert_eq!(read("I\"", false), ("1\"".to_string(), false));
        assert_eq!(read("IR.", false), ("1R.".to_string(), false));
        assert_eq!(read("1R", false), ("1R".to_string(), true));
        assert_eq!(read("S1", true), ("SI".to_string(), false));
        assert_eq!(read("6DR1LL", true), ("6DRILL".to_string(), false));
        assert_eq!(read("2X1X", true), ("2X1X".to_string(), false));
        assert_eq!(read("1X", true), ("1X".to_string(), false), "a count");
    }
}
