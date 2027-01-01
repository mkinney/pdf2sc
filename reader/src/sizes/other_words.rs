//! Other ways to write a thread, put into the usual one before its patterns see it (#372): UNC2B is UNC-2B, (H3 TAP) says only which tap
//! cuts it, and THRU (X2) is THRU (2X). No number changes, and the text of the note stays as the drawing has it.
//! Provenance: original code; the series and the classes 1 to 3, A outside and B inside:
//! en.wikipedia.org/wiki/Unified_Thread_Standard.

use super::pattern::patterns;
use super::pitches::has_pitch;

patterns! {
    /// Only a class of a hole that exists: UNC9B stays as it is, and is no thread. So does UNC2A, which is a screw.
    GLUED = new(r"(?<![A-Z])(?<series>UN(?:C|F|EF|S)?|N[CF])(?<class>[1-3]B)(?![A-Z\d])");
    /// The limit number of a tap changes no shape.
    LIMIT = new(r" ?\( ?H\d{{1,2}} TAP ?\)");
    /// How many, in brackets at the end.
    TIMES_BEHIND = new(r"^(?<note>.*[^ ]) ?\( ?[X×] ?(?<count>\d{{1,3}}) ?\)$");
    /// No pitch follows one of these words.
    ENDS = new(r"\b(?:THRU|THROUGH|ALL|DEEP|DP|HOLES?)\.?$");
}

/// `up`: a text in capital letters.
pub fn usual(up: &str) -> String {
    let named = |f: &super::pattern::Found, name: &str| f.named(name).unwrap_or_default();
    let apart = GLUED.replaced(up, |f| {
        format!("{}-{}", named(f, "series"), named(f, "class"))
    });
    let own = LIMIT.replaced(&apart, |_| String::new());
    let turned = TIMES_BEHIND.replaced(own.trim(), |f| {
        // The 2 of M12 (X2), M12 TAP (X2) and M12-6H (X2) can be the pitch. It is a count only behind a word that no pitch follows, or
        // when a pitch that a thread of this size has stands there already. 6H is a class.
        let note = named(f, "note");
        if ENDS.is(&note) || has_pitch(&note) {
            format!("{note} ({}X)", named(f, "count"))
        } else {
            f.all()
        }
    });
    turned.to_string()
}

#[cfg(test)]
mod tests {
    use super::super::threads::threads;
    use super::usual;

    #[test]
    fn it_says_the_same_as_the_usual_note() {
        for (other, same) in [
            ("1/4-20 UNC2B THRU", "1/4-20 UNC-2B THRU"),
            ("1/4-28 UNF3B", "1/4-28 UNF-3B"),
            ("M6 (H3 TAP) THRU", "M6 THRU"),
            ("1/4-20 UNC2B (H3 TAP)", "1/4-20 UNC-2B"),
            // No class, no limit, and a word of its own.
            ("1/4-20 UNC9B THRU", "1/4-20 UNC9B THRU"),
            ("1/4-20 UNC2C", "1/4-20 UNC2C"),
            ("1/4-20 UNC2A", "1/4-20 UNC2A"),
            ("M6 (H3 PIN)", "M6 (H3 PIN)"),
            ("H3 TAP", "H3 TAP"),
            ("M6 TAP THRU (X2)", "M6 TAP THRU (2X)"),
            ("M12 ↧14 DEEP (×4)", "M12 ↧14 DEEP (4X)"),
            ("M6X1 (X2)", "M6X1 (2X)"),
            ("1/4-20 UNC2B (H3 TAP) (X2)", "1/4-20 UNC-2B (2X)"),
            // It can be the pitch, it is not all in brackets, or more stands behind it.
            ("M12 (X2)", "M12 (X2)"),
            ("M12 TAP (X2)", "M12 TAP (X2)"),
            // A class, a depth, a length and a grade are no pitch.
            ("M10X1.5-6H (X2)", "M10X1.5-6H (2X)"),
            ("M10X1,5-6H (X2)", "M10X1,5-6H (2X)"),
            ("M10-6H (X1)", "M10-6H (X1)"),
            ("M14-6H (X2)", "M14-6H (X2)"),
            ("M10-6G (X1)", "M10-6G (X1)"),
            ("M10-4H5H LH (X1)", "M10-4H5H LH (X1)"),
            ("M10X20 (X1)", "M10X20 (X1)"),
            ("M10X12,5 (X1)", "M10X12,5 (X1)"),
            ("M14X2 LG (X1)", "M14X2 LG (X1)"),
            ("M10-8.8 (X1)", "M10-8.8 (X1)"),
            ("M12 THRU (X1.5)", "M12 THRU (X1.5)"),
            ("M6 THRU X2", "M6 THRU X2"),
            ("M6 THRU (X2) B", "M6 THRU (X2) B"),
        ] {
            assert_eq!(usual(other), same);
        }
    }

    #[test]
    fn a_thread_in_other_words_is_one_without_a_doubt() {
        for text in [
            "1/4-20 THRU",
            "2X 3/8-16 THRU",
            "#10-32 THRU ALL",
            "1/4-20 UNC2B THRU",
            "1/4-20 UNC-2B (H3 TAP) THRU",
            "M10X1.5 (H3 TAP) THRU",
            "2X 1/4-20 TAPPED HOLE THRU",
            "M10X1.5 TAPPED HOLE",
        ] {
            let read = threads(text).unwrap_or_else(|| panic!("{text}"));
            assert!(read.doubts.is_empty(), "{text}: {:?}", read.doubts);
        }
        // How many stands behind the note, and TAP and THRU stand in either order.
        for (text, count) in [
            ("TAP THRU M6 (2 PLACES)", 2),
            ("M6 TAP THRU (2 PLACES)", 2),
            ("M6 TAP THRU (X2)", 2),
            ("TAP THRU M6 (3X)", 3),
            ("1/4-20 TAP THRU (X4)", 4),
        ] {
            let read = threads(text).unwrap_or_else(|| panic!("{text}"));
            assert!(read.doubts.is_empty(), "{text}: {:?}", read.doubts);
            assert_eq!(read.count, count, "{text}");
        }
        // Two numbers, one that can be the pitch, and a blind hole whose depth nobody says.
        for text in [
            "4X M6 TAP THRU (X2)",
            "M12 TAP (X2)",
            "M10-6H (X1)",
            "M14-6H (X2)",
            "M10X20 (X1)",
            "M6 THRU X2",
            "M6 BOTTOM TAP",
        ] {
            let read = threads(text);
            assert!(read.is_none_or(|r| !r.doubts.is_empty()), "{text}");
        }
        // The drill behind it is no size of its own here, and that is said as at an inch thread.
        assert!(threads("M10X1.5 ↧14, DRILL ↧20").is_some());
        // A pitch that no table has, and a class that does not exist.
        let odd = threads("1/4-22 THRU").expect("a thread");
        assert!(!odd.doubts.is_empty());
        assert!(threads("1/4-20 UNC9B THRU").is_none());
    }
}
