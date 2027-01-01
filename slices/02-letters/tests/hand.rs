//! What the reader of this slice makes of real lettering by hand (#477): signs, pairs, words, rows and sizes, cut out of the old
//! plates of this repository. tests/hand/README.md says what is what.
//!
//!     cargo test -p pdf2sc-letters --test hand -- --nocapture            the score
//!     HAND_WRITE=1 cargo test -p pdf2sc-letters --test hand              writes the lists of known faults and the score
//!
//! Red: a wrong answer without a mark that known.txt (open books) or known-test-only.txt does not name, one of these lists that
//! went, and fewer right answers than score.tsv has.
//! Provenance: original code.

#[path = "hand/cuts.rs"]
mod cuts;
#[path = "hand/judge.rs"]
mod judge;

use cuts::{Cut, page, sheets, table, text};
use judge::{Answer, Verdict, answer, has_fraction, judge, nearest, steps};
use pdf2sc_letters::Reader;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const LEVELS: [&str; 8] = [
    "sign", "touch", "near", "fraction", "word", "row", "number", "size",
];
const USES: [(bool, &str, &str); 2] = [
    (true, "open", "known.txt"),
    (false, "test only", "known-test-only.txt"),
];
const THREADS: usize = 4;

struct Seen {
    cut: Cut,
    answer: Answer,
    verdict: Verdict,
}

fn look() -> Vec<Seen> {
    let cuts = table();
    let sheets = sheets(&cuts);
    let part = cuts.len().div_ceil(THREADS);
    let mut out: Vec<(Answer, Verdict)> = Vec::new();
    let work = |some: &[Cut]| -> Vec<(Answer, Verdict)> {
        let reader = Reader::new().expect("the numbers of the crate are whole");
        let one = |cut: &Cut| {
            let answer = answer(&reader, &page(cut, &sheets[&cut.book]));
            let verdict = judge(cut, &answer);
            (answer, verdict)
        };
        some.iter().map(one).collect()
    };
    std::thread::scope(|scope| {
        let work = &work;
        let all: Vec<_> = cuts
            .chunks(part)
            .map(|some| scope.spawn(move || work(some)))
            .collect();
        for one in all {
            out.extend(one.join().expect("a part of the cuts"));
        }
    });
    cuts.into_iter()
        .zip(out)
        .map(|(cut, (answer, verdict))| Seen {
            cut,
            answer,
            verdict,
        })
        .collect()
}

/// Right, right with a mark, wrong with a mark, wrong without one, nothing.
fn counts<'a>(seen: impl Iterator<Item = &'a Seen>) -> [usize; 5] {
    let mut out = [0; 5];
    for s in seen {
        out[s.verdict as usize] += 1;
    }
    out
}

fn cells(counts: [usize; 5]) -> String {
    let all: usize = counts.iter().sum();
    let counts = counts.map(|n| n.to_string()).join(" | ");
    format!("{counts} | {all}")
}

/// The score of each level, sign and book as tables of Markdown.
fn score(seen: &[Seen]) -> String {
    let mut out = String::new();
    let head = "right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n|---|---|---|---|---|---|---|";
    for (open, name, _) in USES {
        let mine = || seen.iter().filter(move |s| s.cut.open == open);
        let _ = writeln!(out, "\n{name}: | {head}");
        for level in LEVELS {
            let of = counts(mine().filter(|s| s.cut.level == level));
            let _ = writeln!(out, "| {level} | {} |", cells(of));
        }
        let _ = writeln!(out, "\n{name}, single signs by book: | {head}");
        let books: BTreeSet<&str> = mine().map(|s| s.cut.book.as_str()).collect();
        for book in books {
            let of = counts(mine().filter(|s| s.cut.level == "sign" && s.cut.book == book));
            let _ = writeln!(out, "| {book} | {} |", cells(of));
        }
        let _ = writeln!(out, "\n{name}, each sign: | {head}");
        let signs: BTreeSet<&str> = mine()
            .filter(|s| s.cut.level == "sign")
            .map(|s| s.cut.says.as_str())
            .collect();
        for sign in signs {
            let of = counts(mine().filter(|s| s.cut.level == "sign" && s.cut.says == sign));
            let _ = writeln!(out, "| `{sign}` | {} |", cells(of));
        }
        let _ = writeln!(out, "\n{name}: {}", of_words(&mine().collect::<Vec<_>>()));
        let _ = writeln!(out, "{}", of_sizes(&mine().collect::<Vec<_>>()));
    }
    out
}

/// The two scores of the words: letter by letter, and whether the right word of the list is found.
fn of_words(seen: &[&Seen]) -> String {
    let words: Vec<&&Seen> = seen.iter().filter(|s| s.cut.level == "word").collect();
    let list: BTreeSet<String> = table()
        .into_iter()
        .filter(|c| c.level == "word")
        .map(|c| c.says)
        .collect();
    let list: Vec<String> = list.into_iter().collect();
    let letters: usize = words.iter().map(|s| s.cut.says.chars().count()).sum();
    let lost: usize = words
        .iter()
        .map(|s| steps(&s.cut.says, &s.answer.letters).min(s.cut.says.chars().count()))
        .sum();
    let exact = words.iter().filter(|s| s.cut.says == s.answer.letters);
    let near = |s: &&&&Seen| nearest(&s.answer.letters, &list);
    let same = |a: &str, b: &str| a.to_uppercase() == b.to_uppercase();
    let found = words
        .iter()
        .filter(|s| near(s).is_some_and(|w| same(w, &s.cut.says)));
    let other = words
        .iter()
        .filter(|s| near(s).is_some_and(|w| !same(w, &s.cut.says)));
    format!(
        "{} words, {} right letter by letter; {} of their {letters} letters right; with a list of {} words the right word is found for {}, another one for {}",
        words.len(),
        exact.count(),
        letters - lost,
        list.len(),
        found.count(),
        other.count()
    )
}

/// Of the whole sizes: what a better reading of the letters alone can repair, and what it cannot.
fn of_sizes(seen: &[&Seen]) -> String {
    let sizes = || seen.iter().filter(|s| s.cut.level == "size");
    let right = |s: &&&Seen| matches!(s.verdict, Verdict::Right | Verdict::RightMarked);
    let plain = |s: &&&Seen| !has_fraction(&s.cut.says);
    let whole = |s: &&&Seen| s.cut.says.replace(' ', "") == s.answer.letters;
    format!(
        "{} sizes, cut out whole: {} without a fraction, {} of them right; {} with a fraction, the letters of {} right, and {} of them as one text",
        sizes().count(),
        sizes().filter(plain).count(),
        sizes().filter(|s| plain(s) && right(s)).count(),
        sizes().filter(|s| !plain(s)).count(),
        sizes().filter(|s| !plain(s) && right(s)).count(),
        sizes().filter(|s| !plain(s) && whole(s)).count()
    )
}

/// What is taken for what among the single signs of the open books. Of the others only the counts are shown: who repairs the
/// reader must not look at them.
fn mixed(seen: &[Seen]) -> String {
    let mut pairs: BTreeMap<(String, String), [usize; 2]> = BTreeMap::new();
    let wrong = |s: &&Seen| matches!(s.verdict, Verdict::Wrong | Verdict::WrongMarked);
    for s in seen
        .iter()
        .filter(|s| s.cut.open && s.cut.level == "sign")
        .filter(wrong)
    {
        let pair = (s.cut.says.clone(), s.answer.letters.clone());
        pairs.entry(pair).or_default()[usize::from(s.verdict == Verdict::Wrong)] += 1;
    }
    let mut pairs: Vec<_> = pairs.into_iter().collect();
    pairs.sort_by_key(|(_, [marked, wrong])| std::cmp::Reverse(marked + wrong));
    let mut out = String::from("\nopen: | is | read as | marked | without a mark |\n");
    for ((is, got), [marked, wrong]) in pairs {
        let _ = writeln!(out, "| `{is}` | `{got}` | {marked} | {wrong} |");
    }
    out
}

/// The wrong answers without a mark, one on each line.
fn faults(seen: &[Seen], open: bool) -> BTreeSet<String> {
    seen.iter()
        .filter(|s| s.cut.open == open && s.verdict == Verdict::Wrong)
        .map(|s| format!("{} => {}", s.cut.name(), s.answer.letters))
        .collect()
}

fn lines(name: &str) -> Vec<String> {
    let text = text(name);
    let lines = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(str::to_string).collect()
}

/// For each use and level: how many are right, and right with a mark.
fn rights(seen: &[Seen]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (open, name, _) in USES {
        for level in LEVELS {
            let [sure, marked, ..] = counts(
                seen.iter()
                    .filter(|s| s.cut.open == open && s.cut.level == level),
            );
            out.push((format!("{name}\t{level}"), sure + marked));
        }
    }
    out
}

fn write(seen: &[Seen]) {
    let put = |name: &str, text: String| {
        std::fs::write(cuts::folder().join(name), text).expect("the folder of the test");
    };
    for (open, name, file) in USES {
        let head = format!(
            "# What is read wrong without a mark today, {name} books (#477). The aim is an empty list. tests/hand.rs is red when one is new,\n# and when one went. The level, the drawing, the place, what stands there, => what was read.\n"
        );
        let all: Vec<String> = faults(seen, open).into_iter().collect();
        put(file, head + &all.join("\n") + "\n");
    }
    let rows: Vec<String> = rights(seen)
        .into_iter()
        .map(|(k, n)| format!("{k}\t{n}"))
        .collect();
    put(
        "score.tsv",
        format!(
            "# Right answers today, with or without a mark: fewer is red.\n{}\n",
            rows.join("\n")
        ),
    );
}

#[test]
fn lettering_by_hand() {
    let seen = look();
    println!("{}{}", score(&seen), mixed(&seen));
    if std::env::var_os("HAND_WRITE").is_some() {
        write(&seen);
    }
    for (open, name, file) in USES {
        let now = faults(&seen, open);
        let known: BTreeSet<String> = lines(file).into_iter().collect();
        let new: Vec<&String> = now.difference(&known).collect();
        assert!(
            new.is_empty(),
            "{name}: wrong without a mark, and not in {file}: {new:#?}"
        );
        let gone: Vec<&String> = known.difference(&now).collect();
        assert!(
            gone.is_empty(),
            "{name}: no fault any more, take them out of {file}: {gone:#?}"
        );
    }
    let was = lines("score.tsv");
    for (key, now) in rights(&seen) {
        let line = was.iter().find_map(|l| l.strip_prefix(&key));
        let was: usize = line
            .and_then(|n| n.trim().parse().ok())
            .expect("each level stands in score.tsv");
        assert!(now >= was, "{key}: {now} are right, {was} were");
    }
}

#[test]
fn the_sheets_have_what_the_table_says() {
    let cuts = table();
    let words: BTreeSet<&str> = cuts
        .iter()
        .filter(|c| c.level == "word")
        .map(|c| c.says.as_str())
        .collect();
    assert!(words.len() >= 100, "{} different words", words.len());
    let books = |open: bool| -> BTreeSet<&str> {
        let some = cuts.iter().filter(|c| c.open == open);
        some.map(|c| c.book.as_str()).collect()
    };
    assert!(
        books(true).is_disjoint(&books(false)),
        "a book is open or for the test only"
    );
    assert_eq!((books(true).len(), books(false).len()), (10, 6));
}

#[test]
fn a_word_is_found_and_a_number_never_is() {
    let list = ["DRILL", "STEEL", "BRASS"].map(str::to_string);
    assert_eq!(nearest("DRLLL", &list), Some("DRILL"));
    assert_eq!(nearest("XYZ", &list), None);
    assert_eq!((steps("7/8", "1/8"), steps("", "AB")), (1, 2));
    let digit = |c: &Cut| c.level == "word" && c.says.chars().any(|c| c.is_ascii_digit());
    assert!(!table().iter().any(digit), "no number is in the list");
}
