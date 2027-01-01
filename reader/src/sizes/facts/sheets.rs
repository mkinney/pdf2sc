//! How many sheets belong together, and which one this is: SHEET 1 OF 2 in the title block, or a note that points to another
//! sheet. A part can go on, on a sheet that nobody has read. The only rule for it: the importer makes its row from this fact.
//! Provenance: original code (#301, #311); that a title block names its sheet and how many there are is common practice.

use super::{Fact, SheetsSaid, Sure};
use crate::sizes::letters::{readable, tidy};
use crate::sizes::pattern::{Found, patterns};
use crate::sizes::{Sizes, Why};

patterns! {
    /// Also inside of a longer text: DWG 4711 SHEET 1 OF 2 REV B.
    SAID = any_case(r"\b(?:SHEET|SHT|SH|PAGE|PG|BLATT|BL|SEITE)\b[.:]? ?(?:(?:NO|NR)\b[.:]? ?)?(\d{{1,3}}) ?(?:OF|VON) ?(\d{{1,3}})(?!\d|[.,/]\d)");
    /// With a slash only when nothing else is there: SHEET 1/4 THK is a plate.
    SLASH = any_case(r"^(?:SHEET|SHT|SH|PAGE|PG|BLATT|BL|SEITE)\b[.:]? ?(?:(?:NO|NR)\b[.:]? ?)?(\d{{1,3}}) ?/ ?(\d{{1,3}})$");
    /// Its label is another text. Without one it is most often the sheet, but it can count something else.
    BARE = any_case(r"^(\d{{1,3}}) ?(?:OF|VON) ?(\d{{1,3}})(?: SHEETS?)?$");
    LABEL = any_case(r"^(?:SHEET|SHT|PAGE|PG|BLATT|SEITE)\b[.:]?(?: ?(?:NO|NR)\b[.:]?)?$");
    /// On a picture: a count of the sheets with a sign too many, or one that was not read.
    UNREAD = any_case(r"\b(?:SHEET|SHT|PAGE|PG|BLATT|SEITE)\b([^\p{{L}}]*(?:OF|O|F|VON)[^\p{{L}}]*)$");
    /// CONTINUED ON SHEET 2, SEE SHEET 2 FOR DETAIL A: there is such a sheet.
    POINTS = any_case(r"\b(?:CONT(?:INUED|'?D)?\b\.?|SEE|REFER TO|SIEHE|FORTSETZUNG|WEITER)(?: ON| AUF)? (?:SHEET|SHT|SH|PAGE|BLATT)\b\.? ?(\d{{1,3}})\b");
}

/// This sheet, and how many there are.
fn pair(found: &Found) -> Option<[u32; 2]> {
    let number = |i: usize| found.group(i)?.parse().ok();
    Some([number(1)?, number(2)?])
}

/// What a text says with the word for a sheet. SEE SHEET 2 OF 3 is about another one.
fn numbered(text: &str) -> Option<[u32; 2]> {
    let found = SAID.find(text).or_else(|| SLASH.find(text))?;
    let is_other = POINTS
        .find(text)
        .is_some_and(|p| p.start() < found.start() && found.start() < p.end());
    pair(&found).filter(|_| !is_other)
}

fn pointed(text: &str) -> Option<u32> {
    let number: u32 = POINTS.find(text)?.group(1)?.parse().ok()?;
    Some(number.max(2))
}

/// Does a text count the sheets, and perhaps not as this pair does? Its signs were not all read.
fn is_against(text: &str, [this, of]: [u32; 2]) -> bool {
    let digits = |t: &str| t.replace(|c: char| !c.is_ascii_digit(), "");
    let behind = UNREAD.find(text).and_then(|m| m.group(1));
    let said = behind.map(|t| digits(&t)).unwrap_or_default();
    numbered(text).is_none() && !said.is_empty() && said != format!("{this}{of}")
}

/// `is_picture`: the page is a picture that was read.
pub fn sheets(sizes: &Sizes, is_picture: bool) -> Fact<SheetsSaid> {
    let texts = || sizes.left.iter().map(|l| (tidy(&l.text), l.why));
    let has_label = texts().any(|(text, _)| LABEL.is(&text));
    let (mut counted, mut bare, mut far) = (Vec::new(), Vec::new(), None);
    let (mut by, mut by_bare) = (Vec::new(), Vec::new());
    for (text, why) in texts() {
        let alone = BARE.find(&text).and_then(|f| pair(&f));
        let is_sheet = has_label || why == Why::Title;
        let own = numbered(&text).or(alone.filter(|_| is_sheet));
        let other = pointed(&text);
        far = far.max(other);
        if let Some(both) = own.filter(|both| !counted.contains(both)) {
            counted.push(both);
        } else if let Some(both) = alone.filter(|both| own.is_none() && !bare.contains(both)) {
            bare.push(both);
            by_bare.push(text.clone());
        }
        if own.is_some() || other.is_some() {
            by.push(text);
        }
    }
    let against: Vec<String> = match counted[..] {
        [one] if is_picture => texts()
            .map(|t| t.0)
            .filter(|t| is_against(t, one))
            .collect(),
        _ => Vec::new(),
    };
    let is_alone = against.is_empty();
    by.extend(against.iter().map(|t| readable(t)));
    let said = |this: Option<u32>, of: u32| {
        Some(SheetsSaid {
            this,
            of,
            at_least: this.is_none(),
        })
    };
    match (&counted[..], &bare[..], far) {
        ([[this, of]], _, far) if is_alone && this <= of && far.is_none_or(|n| n <= *of) => {
            Fact::new(
                said(Some(*this), *of),
                Sure::Sure,
                by,
                "the sheet counts itself",
            )
        }
        ([], [[this, of]], None) if this <= of => Fact::new(
            said(Some(*this), *of),
            Sure::Marked,
            by_bare,
            "two numbers without the word for a sheet: they can count something else",
        ),
        ([], _, Some(n)) => Fact::new(
            said(None, n),
            Sure::Sure,
            by,
            "a note points to another sheet",
        ),
        ([], [], None) => Fact::unsaid("no text counts the sheets"),
        _ => Fact::new(
            None,
            Sure::Asked,
            [by, by_bare].concat(),
            "the sheet counts its sheets in more than one way",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{BARE, LABEL, numbered, pointed};

    #[test]
    fn a_text_says_which_sheet_it_is() {
        for (text, is) in [
            ("SHEET 1 OF 2", Some([1, 2])),
            ("Sheet: 2 of 12", Some([2, 12])),
            ("SHT. 1 OF 3", Some([1, 3])),
            ("SH 1 OF 4", Some([1, 4])),
            ("SHEET NO. 1 OF 2", Some([1, 2])),
            ("PAGE 2 OF 2", Some([2, 2])),
            ("BLATT 1 VON 4", Some([1, 4])),
            ("DWG 4711 SHEET 1 OF 2 REV B", Some([1, 2])),
            ("SHEET 1 OF 2, CONT. ON SHEET 2", Some([1, 2])),
            ("SHEET 1/2", Some([1, 2])),
            ("SHEET 1 OF 1", Some([1, 1])),
            ("SEE SHEET 2 OF 3", None),
            ("STEEL SHEET 1/4 THK", None),
            ("SHEET 1/4 THK", None),
            ("SHEET METAL 1/2", None),
            ("PART 1 OF 2", None),
            ("SHEET 2", None),
            ("1 OF 2 HOLES", None),
            ("1 OF 2", None),
            ("1/2", None),
        ] {
            assert_eq!(numbered(text), is, "{text}");
        }
    }

    #[test]
    fn a_number_alone_has_its_label_beside_it() {
        assert!(BARE.is("1 OF 2") && BARE.is("1 OF 2 SHEETS") && !BARE.is("1 OF 2 HOLES"));
        for text in ["SHEET", "SHEET:", "SHEET NO.", "Blatt"] {
            assert!(LABEL.is(text), "{text}");
        }
        assert!(!LABEL.is("SHEET METAL"));
    }

    #[test]
    fn a_note_points_to_another_sheet() {
        for text in [
            "SEE SHEET 2 FOR DETAIL A",
            "CONTINUED ON SHEET 2",
            "SEE SHEET 2 OF 3",
        ] {
            assert_eq!(pointed(text), Some(2), "{text}");
        }
        assert!(pointed("SEE NOTE 2").is_none() && pointed("SHEET 2").is_none());
    }
}
