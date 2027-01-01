//! Which number of a note is which (#418): whole numbers with their place, so that what is known of one is said at its own size, and not
//! at another one that has the same digits in it, as Ø.625 has the 6 of ↧6.
//! Provenance: original code.

use super::measure::{NUMBER, UNIT, ZERO};
use super::pattern::{Found, patterns};
use super::reading::Reading;

const DEEP: &str = r"(?:DEEP|DEPTH|DP)\b";

patterns! {
    /// Each whole number of a note, but for limits.
    NUMBERS = any_case(r"(?<![\d.,/⁄#]|[±+-] ?){NUMBER}(?![\d/⁄]|[.,]\d)");
    /// What has a number and is no size: how many, an angle, a thread with its pitch and its class, a fit, a 0 as a limit.
    NO_SIZE = any_case(r"{}|{}|{}|{}", counts(), threads(), r"(?<![A-Z])(?!X|S?R|DP)[A-HJ-NP-Z]{1,2}\d{1,2}(?![\d.,])", format!(r"{NUMBER} ?(?:°|DEG\b)|{ZERO} ?[+-]"));
    SLASH = new(r" ?[/⁄] ?");
}

/// 4X, (4), 4 PLCS, but not the 9 of 9 X 12 DEEP.
fn counts() -> String {
    format!(
        r"^\d{{1,3}} ?[X×](?! ?{NUMBER} ?(?:{UNIT} ?)?{DEEP})|\( ?\d{{1,3}} ?\)|(?<![\d.,/⁄])\d{{1,3}} ?(?:[X×](?! ?[\d.,])|(?:THRU )?(?:PLACES?|PLCS?|PL|HOLES?|TIMES)\b)"
    )
}

/// M6X1, but not the 12 of M6 X 12 DEEP; 1/4-20 and #10-32, TR 20X4, G 1/2, 1/8 NPT, and a class such as 2B.
fn threads() -> String {
    format!(
        r"(?<![A-Z])M ?{NUMBER}(?: ?[X×] ?{NUMBER}(?![\d.,]| ?(?:{UNIT} ?)?{DEEP}))?|(?<![A-Z])(?:TR|G) ?{NUMBER}(?: ?[X×] ?\d+)?|#?{NUMBER} ?- ?\d+(?![\d/⁄])|{NUMBER} ?(?:NPT|BSP|PIPE)|(?<![\d.,/⁄])\d[ABGH]\b"
    )
}

/// A number of the note, by its digits and by how many with the same digits stand before it.
#[derive(Debug)]
pub struct Place {
    pub number: String,
    nth: usize,
    /// So many numbers of the note have these digits.
    of: usize,
    /// No size of the note stands before it.
    pub is_first: bool,
}

/// The digits of a number in one way of writing: 1-1/2 and 1 1 / 2 are the same.
fn digits_of(number: &str) -> String {
    let one = SLASH.replaced(number, |_| "/".into()).replace('-', " ");
    one.trim_end_matches('.').to_string()
}

/// The sizes of a text, each with the letter where it begins.
fn numbers(text: &str) -> Vec<(usize, String)> {
    let others = NO_SIZE.all(text);
    let is_size = |f: &Found| {
        let is_apart = |o: &Found| f.end() <= o.start() || o.end() <= f.start();
        others.iter().all(is_apart)
    };
    let all = NUMBERS.all(text).into_iter().filter(is_size);
    all.map(|f| (f.start(), digits_of(&f.all()))).collect()
}

/// The places of the numbers that are known already, each with the letter where it begins, and those of all others.
pub fn places(text: &str, known: &[(usize, &str)]) -> (Vec<Place>, Vec<Place>) {
    let is_known = |at: usize| known.iter().any(|k| k.0 == at);
    let known_ones = known.iter().map(|(at, n)| (*at, digits_of(n)));
    let mut all: Vec<_> = known_ones.collect();
    all.extend(numbers(text).into_iter().filter(|(at, _)| !is_known(*at)));
    all.sort();
    let place = |i: usize| {
        let same = |some: &[(usize, String)]| some.iter().filter(|n| n.1 == all[i].1).count();
        Place {
            number: all[i].1.clone(),
            nth: same(&all[..i]),
            of: same(&all),
            is_first: i == 0,
        }
    };
    let (own, others): (Vec<usize>, _) = (0..all.len()).partition(|i| is_known(all[*i].0));
    let of = |some: Vec<usize>| some.into_iter().map(place).collect();
    (of(own), of(others))
}

impl Place {
    /// At which of the readings of the note does it stand? At all with its digits, when they are not as many as in the note. None: at
    /// no one.
    pub fn among(&self, reads: &[Reading]) -> Option<Vec<usize>> {
        let has = |text: &str| {
            let all = numbers(text).into_iter();
            all.filter(|(_, n)| *n == self.number).count()
        };
        let find = |of: &dyn Fn(&Reading) -> usize| -> Vec<usize> {
            let each = reads.iter().enumerate();
            each.flat_map(|(i, r)| vec![i; of(r)]).collect()
        };
        let mut found = find(&|r| has(&r.text));
        if found.is_empty() {
            found = find(&|r| r.words.iter().map(|w| has(w)).sum());
        }
        if found.len() == self.of {
            return Some(vec![found[self.nth]]);
        }
        found.dedup();
        (!found.is_empty()).then_some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::places;

    fn sizes(text: &str) -> Vec<String> {
        let all = places(text, &[]).1;
        all.into_iter().map(|p| p.number).collect()
    }

    #[test]
    fn each_size_of_a_note_is_a_number_and_nothing_else() {
        for (text, want) in [
            ("4X Ø9 ↧12", &["9", "12"][..]),
            ("9 X 12 DEEP", &["9", "12"]),
            ("⌴14 X 6 DEEP (4 PLCS)", &["14", "6"]),
            ("(4) Ø9 THRU 2 HOLES", &["9"]),
            ("CSK 90° X Ø18", &["18"]),
            ("M6X1 ↧12", &["12"]),
            ("M6 X 12 DEEP", &["12"]),
            ("M12X1.75 X 20 DEEP", &["20"]),
            ("1/4-20 UNC-2B ↧.5", &[".5"]),
            ("#10-32 ↧1/2", &["1/2"]),
            ("Ø1-1/2 X 1 1 / 2 DEEP", &["1 1/2", "1 1/2"]),
            ("Ø9 H7 ±0.1 ↧12.", &["9", "12"]),
            ("Ø1, 1/2", &["1", "1/2"]),
        ] {
            assert_eq!(sizes(text), want, "{text}");
        }
    }

    #[test]
    fn the_same_digits_twice_are_two_places() {
        let (own, others) = places("⌴Ø6 ↧6", &[(2, "6")]);
        assert_eq!((own[0].nth, own[0].of, own[0].is_first), (0, 2, true));
        assert_eq!(
            (others[0].nth, others[0].of, others[0].is_first),
            (1, 2, false)
        );
    }
}
