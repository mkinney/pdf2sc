//! The words of other languages stand in one table, reader/src/sizes/languages.txt (#495). This test is red when a rule has such a word
//! of its own. Those that were there before the table are counted in own_words.txt; that list only gets shorter.
//! Provenance: original code.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const TABLE: &str = include_str!("../src/sizes/languages.txt");
const KNOWN: &str = include_str!("own_words.txt");
/// Where rules stand, from the top of the repository.
const FOLDERS: [&str; 5] = [
    "reader/src",
    "plugin/src",
    "slices/02-letters/src",
    "slices/07-ties/src",
    "slices/10-features/src",
];

fn is_eastern(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}')
}

/// The words of the table in letters that English has too, also those that are left out.
fn words() -> Vec<String> {
    let rows = TABLE
        .lines()
        .filter(|l| !l.starts_with(['#', '[']) && l.contains('|'));
    let all = rows.filter_map(|l| l.split('|').next());
    all.map(|w| w.trim().to_string())
        .filter(|w| !w.contains(is_eastern) && w != "EQS")
        .collect()
}

/// How many words of other languages the rules in this text have: neither its comments nor its tests count.
fn count(code: &str, words: &[String]) -> usize {
    let rules = code.split("#[cfg(test)]").next().unwrap_or_default();
    let lines = rules.lines().filter(|l| !l.trim_start().starts_with("//"));
    let all = lines.map(|l| {
        // `\b` before a word is no letter of it.
        let up = l.replace("\\b", " ").to_uppercase();
        let latin = up
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| words.iter().any(|own| own == w))
            .count();
        let eastern = l
            .split(|c| !is_eastern(c))
            .filter(|w| !w.is_empty())
            .count();
        latin + eastern
    });
    all.sum()
}

fn files(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_rule_has_a_word_of_its_own() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let words = words();
    let mut all = Vec::new();
    for folder in FOLDERS {
        files(&top.join(folder), &mut all);
    }
    let mut found = BTreeMap::new();
    for path in all {
        let name = path.strip_prefix(top).unwrap().to_str().unwrap();
        let name = name.replace('\\', "/");
        if name.ends_with("_tests.rs") || name.contains("/tests/") {
            continue;
        }
        let n = count(&std::fs::read_to_string(&path).unwrap(), &words);
        if n > 0 {
            found.insert(name, n);
        }
    }
    let known: BTreeMap<String, usize> = KNOWN
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (name, n) = l.rsplit_once(' ').unwrap();
            (name.to_string(), n.parse().unwrap())
        })
        .collect();
    let list = |all: &BTreeMap<String, usize>| {
        let rows = all.iter().map(|(name, n)| format!("{name} {n}\n"));
        rows.collect::<String>()
    };
    assert!(
        found == known,
        "A word of another language belongs into reader/src/sizes/languages.txt, and not into a rule. When one went, shorten \
         reader/tests/own_words.txt. Known:\n{}\nFound:\n{}",
        list(&known),
        list(&found)
    );
}

#[test]
fn a_new_word_in_a_rule_is_counted() {
    let words = words();
    for (code, n) in [
        (r#"RULE = any_case(r"\b(?:TIEF|DEEP)\b");"#, 1),
        (r#"RULE = any_case(r"\b(?:tief|Durch)\b");"#, 2),
        (r#"const A: [&str; 2] = ["深度", "孔"];"#, 2),
        (r#"RULE = any_case(r"\bGERIEBEN\b");"#, 1),
        ("// 12 TIEF is 12 DEEP.", 0),
        ("#[cfg(test)]\nmod tests { const A: &str = \"TIEF\"; }", 0),
        (r#"RULE = any_case(r"\bDEEP\b");"#, 0),
    ] {
        assert_eq!(count(code, &words), n, "{code}");
    }
}
