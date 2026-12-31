//! What a note says of a countersink beside how wide it is (#379): the full angle of the cone, BOTH SIDES, and that the hole is in the
//! middle. Any other word is not known, and then nothing is built by the note.
//! Provenance: original code.

use super::centered::is_centered;

#[derive(Default, PartialEq, Debug)]
pub struct Note {
    /// In degrees.
    pub turn: Option<f64>,
    pub both: bool,
    /// The words about the middle.
    pub middle: Option<String>,
}

fn is_word(word: &str) -> bool {
    let names = [
        "COUNTERSINK",
        "COUNTERSUNK",
        "CSK",
        "CSINK",
        "C'SINK",
        "C-SINK",
    ];
    names.contains(&word.trim_end_matches(['.', ',']))
}

pub fn is_sink(words: &str) -> bool {
    words.to_uppercase().split_whitespace().any(is_word)
}

/// None when there is a word that is not known, or two angles.
pub fn note(words: &str) -> Option<Note> {
    let said = words.to_uppercase().replace('°', "° ").replace(',', " ");
    let mut all = said.split_whitespace().peekable();
    let (mut out, mut rest) = (Note::default(), Vec::new());
    while let Some(word) = all.next() {
        if word == "X" || is_word(word) {
            continue;
        }
        if let Some(turn) = word.strip_suffix('°') {
            let turn: f64 = turn.trim_start_matches('X').parse().ok()?;
            if out.turn.replace(turn).is_some() {
                return None;
            }
        } else if word == "BOTH" && all.peek().is_some_and(|w| w.trim_end_matches('.') == "SIDES") {
            all.next();
            out.both = true;
        } else {
            rest.push(word);
        }
    }
    if !rest.is_empty() {
        out.middle = Some(rest.join(" ")).filter(|w| is_centered(w));
        out.middle.as_ref()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_a_note() {
        let is = |words: &str, turn: Option<f64>, both: bool| {
            let is = note(words).unwrap();
            assert_eq!((is.turn, is.both), (turn, both), "{words}");
            is.middle
        };
        is("countersink 90°", Some(90.0), false);
        is("countersink", None, false);
        is("CSK X82.5°", Some(82.5), false);
        is("countersink X 90°BOTH SIDES", Some(90.0), true);
        let middle = is(
            "countersink X 90° CENTERED BETWEEN EDGES",
            Some(90.0),
            false,
        );
        assert_eq!(middle.as_deref(), Some("CENTERED BETWEEN EDGES"));
    }

    #[test]
    fn what_is_not_known_is_no_note() {
        for words in [
            "countersink 90° 82°",
            "CSK FAR SIDE",
            "CSK 90° BOTH",
            "CSK FOR #10 SCREW",
        ] {
            assert_eq!(note(words), None, "{words}");
        }
        assert!(!is_sink("counterbore"));
    }
}
