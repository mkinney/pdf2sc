//! What is not sure about a size, as one short question for the row of the report. The whole sentence stands behind it.
//! Provenance: original code; the doubts are those of `reader/`.

use crate::no_sign::{DIAMETER, EITHER};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Doubt, Taken, Word};

/// Letters of a text of the drawing in a question. All of it stands in the whole sentence.
const TEXT: usize = 24;

#[derive(Clone, Debug)]
pub struct Question {
    /// Behind the size and a colon.
    pub short: String,
    pub whole: String,
    /// Only the name of a section or a view stands near the size.
    pub mild: bool,
    /// It is about all sizes, as the unit is: the report asks it once, and not again at each of them.
    pub of_all: bool,
    /// The size comes from a picture or from drawn letters, as all of them do then: the report says that once too.
    pub pictured: bool,
    /// It is about the unit.
    pub of_unit: bool,
    /// It asks only whether the number is right. Other sizes that say the same number can answer that (again_marks.rs).
    pub of_number: bool,
}

impl Question {
    pub fn new(question: impl Into<String>, whole: impl Into<String>) -> Self {
        Question {
            short: question.into(),
            whole: whole.into(),
            mild: false,
            of_all: false,
            pictured: false,
            of_unit: false,
            of_number: false,
        }
    }

    /// Its row in the report is written elsewhere (unit.rs, guesses.rs).
    pub fn of_all(whole: impl Into<String>) -> Self {
        Question {
            of_all: true,
            ..Question::new("", whole)
        }
    }

    pub fn of_unit(whole: impl Into<String>) -> Self {
        Question {
            of_unit: true,
            ..Question::of_all(whole)
        }
    }
}

impl From<&Doubt> for Question {
    fn from(doubt: &Doubt) -> Self {
        let name = |t: &str| {
            ["SECTION ", "VIEW ", "DETAIL "]
                .iter()
                .any(|n| t.starts_with(n))
        };
        Question {
            mild: matches!(doubt, Doubt::Near(t) if name(t)),
            pictured: matches!(doubt, Doubt::Picture | Doubt::DrawnLetters),
            of_number: matches!(
                doubt,
                Doubt::DoesNotFit | Doubt::NoScale | Doubt::Narrow | Doubt::Sign(..)
            ),
            ..Question::new(ask(doubt), doubt.to_string())
        }
    }
}

fn word(word: Word) -> &'static str {
    match word {
        Word::Typical => "how many places have it? (TYP)",
        Word::AtMost => "which size is to be made? (MAX)",
        Word::AtLeast => "which size is to be made? (MIN)",
        Word::Basic => "it is an exact size: where is its tolerance?",
        Word::Spaced => "\"equally spaced\": where are the others?",
        Word::BoltCircle => "is it the circle through the holes?",
        Word::Square => "is it a square, as wide both ways?",
        Word::Ball => "is it a ball?",
    }
}

fn ask(doubt: &Doubt) -> String {
    let t = |text: &str| short(text, TEXT);
    let plain = match doubt {
        Doubt::NoValue(_) => "its number is not clear",
        Doubt::OneLimit(_) => "is 0 its other limit?",
        Doubt::Strange => "a letter of it cannot be read",
        Doubt::DrawnText => "what is drawn beside it was not read",
        Doubt::OddSign => "what sign stands before it?",
        Doubt::Beside => "what is drawn beside it?",
        Doubt::UnreadSign => "what is the sign in the circle beside it?",
        Doubt::CrossedBar => "is it a fraction?",
        Doubt::TwoSigns | Doubt::NoSign => "is it a diameter or a radius?",
        Doubt::LengthOrDiameter => EITHER,
        Doubt::AsDiameter(_) => DIAMETER,
        Doubt::DrillNumber => "is it a size, a drill number or a count?",
        Doubt::MaybeLimits(_) => "are the numbers beside it its limits?",
        Doubt::TwoSides(_) => "which number beside it is its other limit?",
        Doubt::Chamfer(_) => "it is a chamfer, and its angle is not read",
        Doubt::MaybeChamfer(_) => "is it a chamfer?",
        Doubt::Count(_) => "how many places have it?",
        Doubt::MaybePitch(..) => "is one number at it a count or a pitch?",
        Doubt::Measured => "the thread has a length or drill behind it",
        Doubt::Clearance => "how large is the hole for this screw?",
        Doubt::Bracket => "is it only for reference?",
        Doubt::SquareBrackets => "is it the same size in another unit?",
        Doubt::NotJoined => "which line does it belong to?",
        Doubt::DoesNotFit => "it does not fit the length of its line",
        Doubt::Underlined => "the sheet calls it not to scale. Is it right?",
        Doubt::UnsureLines | Doubt::LinesLeft => "does the drawing show its line?",
        Doubt::FaintHead => "does it end where the drawing shows it?",
        Doubt::NoScale => "the lines of this picture agree on no scale. Is the number right?",
        Doubt::FontMissing => "is a sign missing before it?",
        Doubt::AsNear(_) | Doubt::OnlyFits | Doubt::Swapped(_) => {
            "which of two lines does it belong to?"
        }
        Doubt::OtherScale(_) | Doubt::WeakScale(..) => "does it belong to this line?",
        Doubt::Narrow => "its line is too short to confirm it. Is the number right?",
        Doubt::Pushed => "another number stands at its line too",
        Doubt::OtherCircle => "which of two circles does it mean?",
        Doubt::DrawnFlat(_) => "it is not drawn quite round. Is it a circle?",
        Doubt::WhichUnit | Doubt::DepthUnit => "is it in mm or in inches?",
        Doubt::WhichCircle => "which circle has this size?",
        Doubt::Fraction => "a fraction, taken in inch. Is that right?",
        Doubt::Crowd => "which texts around it belong to it?",
        Doubt::Frame => "the tolerance frame at it is not read",
        Doubt::MoreComments => "a comment in the PDF may change it",
        Doubt::Hidden(_) => "does the drawing show it?",
        Doubt::TwoHeights(_) | Doubt::Glued(..) => "is it one text or two?",
        Doubt::MoreTolerances(_) => "which tolerance does it have?",
        Doubt::Word(w) => word(*w),
        Doubt::Odd(odd) => odd.asks(),
        Doubt::LostPoint => "is a decimal point lost between its digits?",
        Doubt::NoArrows => "is its line a dimension line, or an edge?",
        Doubt::ZeroPlaced | Doubt::ZeroUnproved => "is it measured from the zero of its row?",
        Doubt::OtherZero => "from which zero is it measured?",
        Doubt::TwoZeros => "from where to where is it measured?",
        Doubt::Twin => "which of two equal places has this size?",
        Doubt::LetterN => "does the letter n mean a diameter here?",
        _ => "",
    };
    if !plain.is_empty() {
        return plain.into();
    }
    match doubt {
        Doubt::OtherUnit(u) | Doubt::LooksLike(u) => format!("is it in {u}?"),
        Doubt::TakenIn(u) => format!("taken in {u}, by its line. Is that right?"),
        Doubt::Unread(s) | Doubt::BehindCount(s) | Doubt::Left(s) | Doubt::Row(s) => {
            format!("what does \"{}\" mean?", t(s))
        }
        Doubt::Among(s) => format!("does \"{}\" change it?", t(s)),
        Doubt::Fit(s) => format!("the limits of its fit {} are not read", t(s)),
        Doubt::ByWord(s) => format!("is it a diameter, by \"{}\"?", t(s)),
        Doubt::Tolerance(s) => format!("its tolerance \"{}\" is not read", t(s)),
        Doubt::TwoLimits(a, b) => format!("{} was taken, not {}", t(a), t(b)),
        Doubt::HoleOrDepth(s) => format!("is \"{}\" for the hole or its depth?", t(s)),
        Doubt::TimesOrBy(n, s) => format!("is it {n} times {0}, or {n} by {0}?", t(s)),
        Doubt::Range(a, b) => format!("is it a thread, or from {} to {}?", t(a), t(b)),
        Doubt::NotTheSame { other, apart, .. } => match apart {
            Some(apart) => format!("\"{}\" beside it is {} mm off", t(other), tidy(*apart, 3)),
            None => format!("\"{}\" beside it is another size", t(other)),
        },
        Doubt::Rough(s) => format!("is \"{}\" the same size?", t(s)),
        Doubt::OtherSays(s) => format!("the other unit says \"{}\"", t(s)),
        Doubt::MaybeCount(s) => format!("is \"{}\" how often it is there?", t(s)),
        Doubt::ByShape(sign) => format!("is the sign {sign} right?"),
        Doubt::Circles { said, found } => format!("{said} places, but {found} circles are drawn"),
        Doubt::Where(place) => format!("is it a size? It stands {place}"),
        Doubt::Near(s) => format!("does \"{}\" belong to it?", t(s)),
        Doubt::NearBoth(s) => format!("does \"{}\" belong to it?", t(s)),
        Doubt::Taken(s, Taken::Tolerance) => format!("is \"{}\" its tolerance?", t(s)),
        Doubt::Taken(s, Taken::Count) => format!("does \"{}\" count it?", t(s)),
        Doubt::TimesToo(_, n) => format!("is it there {n} times?"),
        Doubt::MoreTexts(n) => format!("do {n} more texts near it belong to it?"),
        Doubt::Sign(c, Some(o)) => format!("is its {c} right, or is it {o}?"),
        Doubt::Sign(c, None) => format!("is its {c} right?"),
        Doubt::Comment(s) => format!("does the comment \"{}\" change it?", t(s)),
        // One with no short question here says its whole sentence: "look at it" alone would not say what to look at.
        _ => doubt.to_string(),
    }
}
