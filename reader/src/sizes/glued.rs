//! On a picture the space behind a word can be lost: SCALE1:2, SHEET1 OF 2, DIMENSIONSININCHES. It is put back before any rule reads the
//! text, so that a value with a glued label speaks against another one too (docs/decisions/309-letters-slice.md).
//! Provenance: original code (#309); the texts were seen on the painted title blocks of slices/02-letters.

use super::letters::readable;
use super::pattern::{Found, patterns};

patterns! {
    /// The word of a scale or of a sheet right before its number, or with a sign between them that was not read.
    LABEL = any_case(r"\b(SCALE|MA(?:SS|ß)STAB|SHEET|SHT|PAGE|BLATT)['�]?(?=\d)");
    /// Only a text about all sizes is one about the unit.
    ABOUT_ALL = any_case(r"\b(?:DIMENSION|DIMS?\b|UNITS?\b)");
    IN_BEHIND = any_case(r"(DIMENSIONS?)(?=IN ?(?:[I1]NCH|MM|MILLI))");
    UNIT_BEHIND = any_case(r"\b(IN)(?=[I1]NCH|MM\b|MILLI)");
    /// The first letter of INCHES is also read as 1. No other word is written so.
    INCHES = any_case(r"(\d) ?[I1]NCHES\b");
    ONE_NCHES = any_case(r"\b1NCHES\b");
    /// An M that was read as N1.
    TWO_M = any_case(r"\b(IN )(?:N1M|MN1|N1N1)\b");
    /// Something with a number behind the word for a scale, and no more words.
    SCALE_BEHIND = any_case(r"\b(?:SCALE|MA(?:SS|ß)STAB|[EÉ]CHELLE|SKALA|ESCALA)\b([^\p{{L}}\d]*\d[^\p{{L}}]*)$");
}

/// The text of a picture with the spaces that were lost behind its labels and before its unit.
pub fn spaced(text: &str) -> String {
    let behind = |f: &Found| format!("{} ", f.group(1).unwrap_or_default());
    let out = LABEL.replaced(text, behind);
    if !ABOUT_ALL.is(&out) && !IN_BEHIND.is(&out) {
        return out;
    }
    let out = UNIT_BEHIND.replaced(&IN_BEHIND.replaced(&out, behind), behind);
    let out = INCHES.replaced(&out, |f| behind(f) + "INCHES");
    let out = ONE_NCHES.replaced(&out, |_| "INCHES".into());
    TWO_M.replaced(&out, |f| f.group(1).unwrap_or_default() + "MM")
}

/// What stands behind the word for a scale in a text that says none, as it is shown to a person: 1?4 for 1.4.
pub fn unread_scale(text: &str) -> Option<String> {
    let behind = SCALE_BEHIND.find(text.trim())?.group(1)?;
    let behind = behind.trim_matches([' ', ':', '=']);
    let is_short = behind.chars().count() <= 12;
    is_short.then(|| readable(behind).replace('.', "?"))
}

#[cfg(test)]
mod tests {
    use super::spaced;

    #[test]
    fn a_lost_space_is_put_back() {
        for (read, is) in [
            ("SCALE1:2", "SCALE 1:2"),
            ("SCALE\u{fffd}1:2", "SCALE 1:2"),
            ("SHEET1OF 3", "SHEET 1OF 3"),
            ("3.ALL DIMENSIONSININCHES", "3.ALL DIMENSIONS IN INCHES"),
            ("3. ALL DIMENSIONSIN INCHES", "3. ALL DIMENSIONS IN INCHES"),
            ("ALL DIMENSIONS ±.004INCHES", "ALL DIMENSIONS ±.004 INCHES"),
            ("ALL DIMENSIONS ±.0041NCHES", "ALL DIMENSIONS ±.004 INCHES"),
            ("ALL DIMENSIONS IN N1M", "ALL DIMENSIONS IN MM"),
        ] {
            assert_eq!(spaced(read), is);
        }
    }

    #[test]
    fn other_texts_stay_as_they_are() {
        for text in [
            "SCALE 1:2",
            "SHEET METAL",
            "10INCHES",
            "50MM",
            "R12",
            "ALL DIMENSIONS IN MM",
        ] {
            assert_eq!(spaced(text), text);
        }
    }
}
