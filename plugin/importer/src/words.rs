//! Why there is no part, for a person in a shop who sees it for the first time: each reason of the builder in plain words, and
//! the one thing to do next. A test looks through the builder's source for a reason that is missing here.
//! Provenance: original code; the reasons are those of `plugin/src/build` and of this importer.

/// The web page, where a person can correct what was read. The file that it saves opens here too (saved.rs).
pub const PAGE: &str = "https://labs.craftydevs.org/pdf2sc/";

/// What the person does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// On the web page: what to do there.
    There(&'static str),
    /// The builder cannot make this part, but the sizes are there.
    Yourself,
    Other(&'static str),
}

use Next::{Other, There, Yourself};

impl Next {
    pub fn said(self) -> String {
        match self {
            There(what) => format!("open this drawing on {PAGE} and {what}."),
            Yourself => "open this file again with \"Review first\": you get its sizes, and draw the part yourself.".into(),
            Other(what) => format!("{what}."),
        }
    }

    /// What a person has to know behind that.
    pub fn more(self) -> &'static str {
        match self {
            There(_) => {
                "The web page saves a file. Open it here: Plugins menu, \"Open sizes from the web page\"."
            }
            _ => "",
        }
    }
}

const REASONS: &str = include_str!("reasons.txt");

/// Each reason, how the person reads it, and what to do next.
fn all() -> impl Iterator<Item = (&'static str, &'static str, Next)> {
    let rows = REASONS.lines().filter(|l| !l.starts_with('#'));
    rows.filter_map(|row| {
        let mut parts = row.split(" | ");
        let (rule, said, next) = (parts.next()?, parts.next()?, parts.next()?);
        let next = match next.split_once(": ") {
            Some(("there", what)) => There(what),
            Some(("other", what)) => Other(what),
            _ => Yourself,
        };
        Some((rule, said, next))
    })
}

/// The reason in plain words, and the next step. One that is not known here is shown as it is.
pub fn plain(rule: &str) -> (String, Next) {
    if let Some((_, said, next)) = all().find(|r| r.0 == rule) {
        return (said.into(), next);
    }
    let foreign = rule.starts_with("it is in ") && rule.ends_with("only mm and inches are read");
    let next = if foreign {
        Other("open a drawing in mm or in inches")
    } else {
        There("check each size")
    };
    (rule.into(), next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::points::ROW;
    use std::collections::BTreeSet;

    #[test]
    fn each_reason_fits_into_a_row() {
        let rows = REASONS.lines().filter(|l| !l.starts_with('#'));
        assert_eq!(all().count(), rows.clone().count());
        for row in rows {
            let next = row.rsplit(" | ").next().expect("a next step");
            let known = ["there: ", "other: "].iter().any(|k| next.starts_with(k));
            assert!(known || next == "yourself", "{row}");
        }
        for (rule, said, next) in all() {
            let long = format!("No part: {said}.").chars().count();
            assert!(long <= ROW, "{long}: {said}");
            assert!(next.said().chars().count() < 150, "{rule}");
        }
        let once: BTreeSet<&str> = all().map(|r| r.0).collect();
        assert_eq!(once.len(), all().count(), "each once");
    }

    /// Texts of the builder that begin as a reason does and are none.
    const OTHERS: [&str; 14] = [
        pdf2sc_plugin::build::heard::HEARD,
        pdf2sc_plugin::build::fine_sides::STRAIGHT,
        pdf2sc_plugin::build::bolt_circle::AS_IT_IS_DRAWN,
        pdf2sc_plugin::build::unseen::ONLY_END,
        pdf2sc_plugin::build::pictures::MARK,
        pdf2sc_plugin::build::pictures::PICTURE,
        "a table or a symbol",
        "a view is larger or smaller than on the drawing",
        "only for reference",
        "views of two parts can line up too",
        "a drawing",
        "a hole that is THRU is seen from both sides",
        "no view shows how deep it is",
        "something else stands on the far side too",
    ];

    /// The texts in quotes of the builder's source that can be a reason. It has some more, which are parts of sentences.
    fn reasons() -> BTreeSet<String> {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/build");
        let begin = [
            "a ",
            "an ",
            "two ",
            "no ",
            "only ",
            "views ",
            "lines ",
            "sizes ",
            "dashed ",
            "more ",
            "something ",
            "THRU ",
        ];
        let mut out = BTreeSet::new();
        let files = [folder.into(), format!("{folder}/levels")]
            .into_iter()
            .flat_map(|f| std::fs::read_dir(f).expect("the builder"))
            .map(|file| file.expect("a file").path());
        for file in files.filter(|f| f.is_file()) {
            let text = std::fs::read_to_string(file).expect("its text");
            let code = text.split("mod tests {").next().unwrap_or_default();
            for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
                let line = line.replace("'\"'", "").replace("\\\"", "'");
                for said in line.split('"').skip(1).step_by(2) {
                    let can_be = said.len() > 10 && !said.contains('{') && !said.ends_with('.');
                    if can_be && begin.iter().any(|b| said.starts_with(b)) {
                        out.insert(said.to_string());
                    }
                }
            }
        }
        out
    }

    #[test]
    fn each_reason_of_the_builder_has_plain_words() {
        let reasons = reasons();
        assert!(reasons.len() > 80, "{}", reasons.len());
        let missing: Vec<&String> = reasons
            .iter()
            .filter(|r| !OTHERS.contains(&r.as_str()) && all().all(|k| k.0 != *r))
            .collect();
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn another_reason_is_shown_as_it_is() {
        let (said, next) = plain("it is in cm, and only mm and inches are read");
        assert!(said.contains("cm"));
        assert_eq!(next.said(), "open a drawing in mm or in inches.");
        assert_eq!(plain("something new").0, "something new");
    }
}
