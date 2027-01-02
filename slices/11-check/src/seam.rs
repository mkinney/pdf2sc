//! What the check gives to the seams: it may close a doubt about a size, and only with a reason. It closes one where the
//! size has a second witness (other sizes of the sheet say the same number in another way), the part drawn from
//! it shows the sheet, and nothing is marked at it. Every other doubt is handed on as it came.
//! Provenance: original code. The right to close and the test `lost` are those of the crate `sheet` (issue #301).

use crate::given::Given;
use crate::verdict::{Finding, State, Verdict, Weight};
use pdf2sc_sheet::{Claim, Closed, Raised, Reason, Slice};

/// By what a doubt about this size may be closed. None: it stays open.
pub fn proved(given: &Given, verdict: &Verdict, size: usize) -> Option<Reason> {
    if verdict.state() == State::Asked {
        return None;
    }
    // What is marked at no size may be about any of them.
    let of_the_sheet = |f: &Finding| f.weight() >= Weight::Mark && f.size().is_none();
    if verdict.marked_at(size) || verdict.findings.iter().any(of_the_sheet) {
        return None;
    }
    let with = verdict.others_say_the_same(size)?;
    // Who is doubted itself is no witness.
    if with.iter().any(|w| verdict.marked_at(*w)) {
        return None;
    }
    let name = |i: &usize| {
        given
            .sizes
            .get(*i)
            .map_or("another size", |s| s.words.as_str())
    };
    let others: Vec<&str> = with.iter().map(name).collect();
    Reason::new(&format!(
        "the part drawn from it shows the sheet, and the sizes {} say the same in another way",
        others.join(", ")
    ))
}

/// Closes the doubts of a claim about a size that `which` names, where the size is proved. How many it closed; the others
/// stay with the claim, which goes on to the report. The witness speaks for the number alone, so `which` may name only
/// doubts about the number: not that a thread is left-hand, that a page was not read, or that a part is folded or a tube.
pub fn close<T, D>(
    claim: &mut Claim<T, D>,
    given: &Given,
    verdict: &Verdict,
    size: usize,
    which: impl Fn(&Raised<D>) -> bool,
    closed: &mut Vec<Closed<D>>,
) -> usize {
    match (Slice::Check.closer(), proved(given, verdict, size)) {
        (Some(closer), Some(reason)) => claim.close(&closer, &reason, which, closed),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::given::{Kind, Place, Size};
    use pdf2sc_sheet::{lost, open};

    fn given() -> Given {
        let size = |words: &str| Size {
            kind: Kind::Length,
            value: Some(1.0),
            step: 1.0,
            count: 1,
            view: 0,
            place: Place::Round {
                middle: [0.0, 0.0],
                radius: 1.0,
            },
            from_nothing: false,
            not_to_scale: false,
            words: words.to_string(),
        };
        Given {
            sizes: vec![size("30"), size("10"), size("20")],
            ..Given::default()
        }
    }

    /// A doubt about a size with a second witness is closed with a reason that names the witness; a doubt about a size
    /// that stands alone, or of a sheet with a question, comes out as it went in. None is lost.
    #[test]
    fn a_doubt_is_closed_by_a_witness_or_handed_on() {
        let given = given();
        let verdict = Verdict {
            findings: vec![
                Finding::Twice {
                    size: 0,
                    with: vec![1, 2],
                    same: true,
                },
                Finding::Twice {
                    size: 1,
                    with: vec![0, 2],
                    same: true,
                },
            ],
            exact: 0.0,
        };
        let mut claims = vec![
            Claim::only(30.0).with_doubt(Slice::Letters, "a 3 or an 8"),
            Claim::only(10.0).with_doubt(Slice::Letters, "a 1 or a 7"),
        ];
        let before: Vec<Raised<&str>> = open(&claims).into_iter().cloned().collect();
        let before: Vec<&Raised<&str>> = before.iter().collect();
        let mut closed = Vec::new();
        assert_eq!(
            close(&mut claims[0], &given, &verdict, 0, |_| true, &mut closed),
            1
        );
        assert!(closed[0].by_what().contains("10, 20"));
        assert_eq!(closed[0].by(), Slice::Check);
        assert!(lost(&before, &open(&claims), &closed).is_empty());

        // A mark at the size, or a question about the sheet: the doubt stays open.
        let marked = Verdict {
            findings: vec![
                verdict.findings[1].clone(),
                Finding::Off { size: 1, line: 9.0 },
            ],
            exact: 0.0,
        };
        assert_eq!(
            close(&mut claims[1], &given, &marked, 1, |_| true, &mut closed),
            0
        );
        let asked = Verdict {
            findings: vec![verdict.findings[1].clone(), Finding::Nowhere { view: 0 }],
            exact: 0.0,
        };
        assert_eq!(
            close(&mut claims[1], &given, &asked, 1, |_| true, &mut closed),
            0
        );
        // It may stand at the place of another size, whichever of the two the finding names first; or its witness may.
        for (size, other) in [(1, 2), (2, 1), (2, 3)] {
            let another = Finding::Another { size, other };
            let swapped = Verdict {
                findings: vec![verdict.findings[1].clone(), another],
                exact: 0.0,
            };
            assert_eq!(proved(&given, &swapped, 1), None);
            assert!(swapped.marked_at(size) && swapped.marked_at(other) && !swapped.marked_at(0));
        }
        // No witness for it, though it is one for another size: open too.
        let alone = Verdict {
            findings: vec![verdict.findings[0].clone()],
            exact: 0.0,
        };
        assert_eq!(
            close(&mut claims[1], &given, &alone, 1, |_| true, &mut closed),
            0
        );
        assert_eq!(open(&claims).len(), 1);
        assert!(lost(&before, &open(&claims), &closed).is_empty());
    }
}
