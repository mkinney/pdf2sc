//! Is all of a text said (#310)? What stands in a thread or a chamfer and is no part that is known is a doubt, never dropped:
//! one rule for both. And a thread says its hand, and a pitch that it cannot have.
//! Provenance: original code. That no pitch of a metric thread is more than a quarter of its diameter:
//! en.wikipedia.org/wiki/ISO_metric_screw_thread, as threads.rs has it. The usual pairs of the inch threads are those of the
//! builder's table, plugin/src/build/thread_table.rs, which names its charts; the numbered ones are those of threads.rs.

use super::doubt::{Doubt, Word};
use super::measure::NUMBER;
use super::odd::Odd;
use super::pattern::patterns;
use super::reading::{About, Reading, Sort};
use super::threads::{NUMBERED, Thread};
use super::value::plain;

/// Threads for an inch that a size from 1/4 to 7/8 usually has. A size that is not here is not judged.
const USUAL: [(&str, [u32; 2]); 9] = [
    ("1/4", [20, 28]),
    ("5/16", [18, 24]),
    ("3/8", [16, 24]),
    ("7/16", [14, 20]),
    ("1/2", [13, 20]),
    ("9/16", [12, 18]),
    ("5/8", [11, 18]),
    ("3/4", [10, 16]),
    ("7/8", [9, 9]),
];

patterns! {
    LEFT_HAND = new(r"(?<![A-Z])(?:L\.?H\.?|LEFT[ -]?HAND(?:ED)?)(?![A-Z])");
    /// The words of a thread that are understood: its series, its class (NC-2 is an old one), through, how it is made, its hand,
    /// and what counts it.
    OF_THREAD = new(r"(?<![A-Z\d.,/])(?:UN[A-Z]*|(?:N[CFS]|NEF)(?: ?-? ?[1-5](?![A-Z\d.,/]))?|NPT[A-Z]*|BSP[A-Z]*|ACME|PIPE|(?:[1-6][ABGH]){{1,2}}|THRU(?: ALL)?|THROUGH(?: ALL)?|TAP(?:PED)?|THREAD(?:S|ED)?|THDS?|THRDS?|DRILL(?:ED)?|AND|R\.?H\.?|L\.?H\.?|(?:LEFT|RIGHT)[ -]?HAND(?:ED)?|TYP|REF|HOLES?|PLACES?|PLCS?)(?![A-Z\d])\.?");
    /// A depth is read from the note by who builds the hole.
    DEEP = new(r#"↧ ?{NUMBER}|[X×]? ?{NUMBER} ?(?:MM|")? ?(?:DEEP|DP\b\.?|DEPTH)|(?<![A-Z])(?:DEEP|DP|DEPTH)(?![A-Z])\.?"#);
    /// A metric thread and the number behind its X, when no word says that this is a depth.
    METRIC = new(r#"^M(\d+(?:[.,]\d+)?) ?[X×] ?(\d+(?:[.,]\d+)?)(?![\d.,]| ?(?:MM|")? ?(?:DEEP|DP\b|DEPTH|LG\b|LONG))"#);
    /// A thread without the letters of its series: nothing but its two numbers says that it is one.
    PAIR = new(r"^(#?)((?:\d+[ -])?\d+[/⁄]\d+|\d{{1,2}}) ?- ?(\d{{1,2}})(?: ?-? ?[123][AB])?(?: THRU(?: ALL)?)?$");
    NUMBERED_ALONE = new(r"^{NUMBERED}$");
    SOME_ANGLES = new(r"^\d{{1,3}} ?[X×] ?[\d.,]+ ?°$");
    TYPICAL = new(r"(?<![A-Z])TYP(?![A-Z])");
    /// CHAM 45°
    ONLY_ANGLE = new(r"^[^\d]*{NUMBER} ?°[^\d]*$");
    TWO_SIZES = new(r"{NUMBER} ?[X×] ?{NUMBER}");
    /// The words of a chamfer that are understood, and then its numbers.
    OF_CHAMFER = new(r"(?<![A-Z\d.,/])(?:CHAM(?:FER)?S?|CHFR|TYP|\d{{1,3}} ?(?:[X×](?! ?[\d.,])|PLACES?|PLCS?))(?![A-Z\d])\.?");
    SIZES = new(r"{NUMBER} ?°?|[X×]");
    BLANKS = new(r"\s+");
    /// The fit of a shaft is written with a small letter, a thread with a large one.
    SMALL_M = new(r"^m\d+$");
}

/// What is left of a text when all that is understood is taken out of it.
fn left_over(text: &str) -> Option<String> {
    let left = BLANKS.replaced(text, |_| " ".into());
    let left = left.trim_matches([' ', ',', ';', '.', ':', '(', ')', '-', '"', '/']);
    (!left.is_empty()).then(|| left.to_string())
}

fn is_usual(rest: &str) -> bool {
    let Some(m) = PAIR.find(rest) else {
        return true;
    };
    let part = |i: usize| m.group(i).unwrap_or_default();
    let (size, threads) = (part(2).replace('⁄', "/"), part(3));
    if part(1) == "#" {
        return NUMBERED_ALONE.is(&format!("{size}-{threads}"));
    }
    let usual = USUAL.iter().find(|u| u.0 == size);
    usual.is_none_or(|u| threads.parse().is_ok_and(|n: u32| u.1.contains(&n)))
}

/// `up`: the whole note in capital letters; `rest`: without what stands before the thread; `own`: without its counts and its
/// name too. `said`: a doubt names the words behind it already.
pub fn of_thread(up: &str, rest: &str, own: &str, said: bool) -> Vec<Doubt> {
    let mut out = Vec::new();
    if LEFT_HAND.is(up) {
        out.push(Odd::LeftHand);
    }
    let number = |i: usize| METRIC.find(rest)?.group(i).and_then(|n| plain(&n));
    if number(1)
        .zip(number(2))
        .is_some_and(|(wide, pitch)| 4.0 * pitch > wide)
    {
        out.push(Odd::NoPitch);
    }
    if !is_usual(rest) {
        out.push(Odd::NoUsualPair);
    }
    let mut out: Vec<Doubt> = out.into_iter().map(Doubt::Odd).collect();
    let left = DEEP.replaced(own, |_| " ".into());
    let left = left_over(&OF_THREAD.replaced(&left, |_| " ".into()));
    out.extend(left.filter(|_| !said).map(Doubt::Left));
    out
}

/// The note of a thread, as the drawing has it.
pub fn of_note(text: &str, thread: Thread) -> Reading {
    let mut read = Reading::new(Sort::Note(About::Thread), text);
    read.count = thread.count;
    read.range = thread.range.is_some();
    read.doubts = thread.doubts;
    if SMALL_M.is(text) {
        read.doubt(Doubt::Odd(Odd::FitOrThread));
    }
    read
}

/// A chamfer, with what its note leaves open.
pub fn chamfer(up: &str, text: String) -> Reading {
    let mut read = Reading::new(Sort::Note(About::Other), text);
    if SOME_ANGLES.is(up) {
        read.doubt(Doubt::MaybeChamfer("an angle that is there several times"));
    } else if !up.contains('°') && !up.contains("CHAM") {
        read.doubt(Doubt::MaybeChamfer("two sizes"));
    } else if !up.contains('°') && !TWO_SIZES.is(up) {
        read.doubt(Doubt::Odd(Odd::NoAngle));
    } else if ONLY_ANGLE.is(up) {
        read.doubt(Doubt::Odd(Odd::NoLength));
    }
    if TYPICAL.is(up) {
        read.doubt(Doubt::Word(Word::Typical));
    }
    let left = OF_CHAMFER.replaced(up, |_| " ".into());
    if let Some(left) = left_over(&SIZES.replaced(&left, |_| " ".into())) {
        read.doubt(Doubt::Left(left));
    }
    read
}

#[cfg(test)]
mod tests {
    use super::{Doubt, Odd, chamfer, of_thread};

    fn thread(rest: &str, own: &str) -> Vec<Doubt> {
        of_thread(rest, rest, own, false)
    }

    #[test]
    fn a_thread_says_its_hand_also_among_other_words() {
        for (text, own) in [
            ("M12 LH", " LH"),
            ("M12 L.H.", " L.H."),
            ("1/4-20 UNC-2B LEFT HAND", " UNC-2B LEFT HAND"),
            ("3/8-16 UNC-2A-LH", " UNC-2A-LH"),
            ("LH M12 THRU", " THRU"),
        ] {
            assert_eq!(thread(text, own), [Doubt::Odd(Odd::LeftHand)], "{text}");
        }
        // The same letters in another word, and the other hand, say nothing.
        for (text, own) in [("M12 RH", " RH"), ("M12 THRU", " THRU"), ("M12", "")] {
            assert_eq!(thread(text, own), [], "{text}");
        }
    }

    #[test]
    fn what_is_left_over_behind_a_thread_is_named() {
        let left = |t: &str| vec![Doubt::Left(t.into())];
        assert_eq!(thread("1/2-13 UNC TOE", " UNC TOE"), left("TOE"));
        assert_eq!(thread("M8 BOTH ENDS", " BOTH ENDS"), left("BOTH ENDS"));
        assert_eq!(
            thread("M8 6H X .90 MIN THD", " 6H X .90 MIN THD"),
            left("X .90 MIN")
        );
        // What is understood leaves nothing, and a doubt that names the words is enough.
        assert_eq!(thread("1/4-20 UNC-2B THRU", " UNC-2B THRU"), []);
        assert_eq!(thread("M8 6H ↧12", " 6H ↧12"), []);
        assert_eq!(thread("M8 X 12 DEEP", " X 12 DEEP"), []);
        // The name of the thread has taken the number already.
        assert_eq!(thread("M8 X 12 DEEP", " DEEP"), []);
        assert_eq!(thread("5/16-18 NC-2", " NC-2"), []);
        assert_eq!(thread("5/16-18 NC-2 X", " NC-2 X"), left("X"));
        assert_eq!(of_thread("M8 TOE", "M8 TOE", " TOE", true), []);
    }

    #[test]
    fn a_pitch_that_no_thread_has_asks() {
        for text in ["M6 X 12", "M6X20", "M10 × 22", "M12 X 3.5"] {
            assert_eq!(thread(text, ""), [Doubt::Odd(Odd::NoPitch)], "{text}");
        }
        for text in ["M6 X 1", "M8X1.25", "M12 X 3", "M1.6 X 0,35", "M6"] {
            assert_eq!(thread(text, ""), [], "{text}");
        }
        for text in ["1/4-19", "#6-19", "3/8 - 17", "3/4-11-2B"] {
            assert_eq!(thread(text, ""), [Doubt::Odd(Odd::NoUsualPair)], "{text}");
        }
        // A size that the table does not have is not judged, and neither is a thread with the letters of its series.
        for text in ["1/4-20", "#6-32", "3/8-24-2B", "1 1/8-7", "1/4-19 UNS"] {
            assert_eq!(thread(text, ""), [], "{text}");
        }
    }

    #[test]
    fn a_chamfer_says_what_it_leaves_open() {
        let doubts = |t: &str| chamfer(t, t.into()).doubts;
        let typical = Doubt::Word(super::Word::Typical);
        assert_eq!(doubts(".06 X 45°"), []);
        assert_eq!(doubts("2X 1.5 X 45°"), []);
        assert_eq!(doubts(".06 X .06 CHAM"), []);
        assert_eq!(doubts("1/16 X 45° CHFR"), []);
        assert_eq!(doubts("CHAMFER .06 X 45° 4 PLACES"), []);
        assert_eq!(doubts(".06 X 45° TYP."), std::slice::from_ref(&typical));
        assert_eq!(doubts("1 X 45° (TYP)"), [typical]);
        assert_eq!(doubts(".06 CHAM"), [Doubt::Odd(Odd::NoAngle)]);
        assert_eq!(doubts("CHAM 45°"), [Doubt::Odd(Odd::NoLength)]);
        assert_eq!(
            doubts(".05 X 45° EACH END"),
            [Doubt::Left("EACH END".into())]
        );
        assert_eq!(
            doubts("1 X 45° BOTH ENDS"),
            [Doubt::Left("BOTH ENDS".into())]
        );
        assert_eq!(doubts("1 X 45° ±0.2"), [Doubt::Left("±".into())]);
    }
}
