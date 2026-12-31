//! Which words beside a size say that it lies in the middle: CENTERED alone, or between the outer edges (#379). What follows from them,
//! and that the lines do not say something else, is worked out in follows.rs.
//! Provenance: original code.

/// `words`: all that stands beside the size and is not known otherwise.
pub fn is_centered(words: &str) -> bool {
    let said = words.to_uppercase();
    let mut all = said.split_whitespace().map(|w| w.trim_matches(['.', ',']));
    if !matches!(all.next(), Some("CENTERED" | "CENTRED")) {
        return false;
    }
    let rest: Vec<&str> = all.filter(|w| *w != "THE").collect();
    matches!(
        rest.as_slice(),
        [] | ["AS", "SHOWN" | "DRAWN"]
            | ["BETWEEN", "EDGES" | "SIDES"]
            | ["BETWEEN", "OUTER" | "OUTSIDE", "EDGES" | "SIDES"]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_that_are_about_the_outer_edges_count() {
        for words in [
            "Centered",
            "CENTRED AS SHOWN",
            "CENTERED BETWEEN EDGES",
            "centered between the outer edges.",
        ] {
            assert!(is_centered(words), "{words}");
        }
        for words in [
            "",
            "BETWEEN EDGES",
            "CENTERED BETWEEN HOLES",
            "CENTERED ON BOSS",
            "NOT CENTERED",
            "CENTERED BETWEEN EDGES OF SLOT",
        ] {
            assert!(!is_centered(words), "{words}");
        }
    }
}
