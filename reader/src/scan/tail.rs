//! 2X Ø7 T?U: a word that is not wholly read behind a whole size of a hole or a radius. The text ends before the sign that nobody can
//! read, so that the size is read, and the size has a doubt, as the word can be one that changes it.
//! Provenance: original code.

use super::net::NONE;
use super::text::Said;

/// How many signs the size at the start has, and how many there are before the one that nobody can read, in the word behind it.
fn size_before(text: &str) -> Option<[usize; 2]> {
    let before_word = |(k, c): &(usize, char)| {
        *c == ' ' && text[k + 1..].starts_with(|c: char| c.is_alphabetic() && !"ØRX".contains(c))
    };
    let (at, _) = text.char_indices().find(before_word)?;
    let (size, word) = (&text[..at], &text[at..]);
    let is_size = size.contains(['Ø', 'R'])
        && size.ends_with(|c: char| c.is_ascii_digit())
        && size.chars().all(|c| "0123456789.,ØRX× ".contains(c));
    let (known, _) = word.split_once(NONE)?;
    let has_digit = word.contains(|c: char| c.is_ascii_digit());
    let n = size.chars().count();
    (is_size && !has_digit).then(|| [n, n + known.trim_end().chars().count()])
}

pub fn ended(said: &mut [Said]) {
    for s in said {
        if let Some([size, known]) = size_before(&s.text) {
            s.cut(known);
            s.doubt_at(size - 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::LEVEL;

    fn read(text: &str) -> Said {
        let n = text.chars().count();
        let mut all = [Said {
            text: text.into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [100.0, 200.0],
            long: 15.0 * n as f64,
            cap: 20.0,
            ids: vec![1],
            ends: (1..=n).map(|k| 15.0 * k as f64).collect(),
        }];
        ended(&mut all);
        let [one] = all;
        one
    }

    #[test]
    fn the_text_ends_before_the_sign_and_the_size_has_a_doubt() {
        for (text, left) in [
            ("2X Ø7 T\u{fffd}U", "2X Ø7 T"),
            ("R5 TY\u{fffd}", "R5 TY"),
            ("Ø7 A B\u{fffd}", "Ø7 A B"),
        ] {
            let s = read(text);
            assert_eq!(s.text, left);
            assert_eq!(s.unsure.len(), 1, "{text}");
            assert!("75".contains(s.unsure[0].sign), "{text}");
        }
    }

    #[test]
    fn what_can_be_a_part_of_the_size_stays_with_it() {
        // A fit, a lost digit, a number behind it, no hole, and one that is read whole.
        for text in [
            "Ø7 H\u{fffd}7",
            "Ø7\u{fffd} THRU",
            "Ø7 \u{fffd}5 DEEP",
            "44 T\u{fffd}P",
            "Ø11 THRU",
        ] {
            let s = read(text);
            assert_eq!((s.text.as_str(), s.unsure.len()), (text, 0));
        }
    }
}
