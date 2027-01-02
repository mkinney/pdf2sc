//! What makes a size doubtful, each with one plain sentence for the person.
//! Provenance: the doubts are those of `web/page/read.js`, `web/page/read-words.js` and `web/page/read-beside.js`, of this
//! repository.

use super::Unit;
use super::drawn_flat::FlatRound;
use super::odd::Odd;
use super::round_or_flat::AsDiameter;
pub use super::word_behind::Word;
use std::fmt;

/// So many texts are named in one sentence.
const MOST: usize = 6;

/// What a text beside a size was taken as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    Tolerance,
    Count,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// The text gives no value: why.
    NoValue(String),
    /// The number has a unit that the drawing is not set to.
    OtherUnit(Unit),
    /// No unit stands at it, and its line fits only when it is in this one, which is not that of the sheet (#301).
    TakenIn(Unit),
    /// A fraction without a unit on a sheet in mm, taken in inches: its line does not say that.
    Fraction,
    /// Some lines of the sheet fit in mm and as many in inches.
    WhichUnit,
    /// It is written as numbers in this unit are, and no line says that it is in the one of the sheet.
    LooksLike(Unit),
    /// A size of a note that names no unit, and the others of the note do not say it for sure: a depth behind a hole whose own unit is
    /// not sure, or the one number of a note that has all others in mm and in inches.
    DepthUnit,
    /// A letter of it cannot be read.
    Strange,
    OddSign,
    /// Letters that are drawn as lines stand at it.
    DrawnText,
    /// Something is drawn before or behind it, in the place of a sign, that no rule knows (guard.rs).
    Beside,
    /// A sign in a circle that nobody has read stands beside it, and was taken as a number of an inspection (inspected.rs).
    UnreadSign,
    CrossedBar,
    /// The signs of a diameter and of a radius.
    TwoSigns,
    /// A number that no rule knows.
    Unread(String),
    /// A size with other words at it.
    Among(String),
    Word(Word),
    Fit(String),
    /// A word such as DRILL says that it is a diameter.
    ByWord(String),
    DrillNumber,
    /// Its tolerance, or the words of it that are not understood.
    Tolerance(String),
    MoreTolerances(String),
    OneLimit(String),
    /// The upper limit, which is the size, and the lower one.
    TwoLimits(String, String),
    /// Numbers close to it, which can be limits of the same size.
    MaybeLimits(Vec<String>),
    /// Two texts can be the other limit of this one.
    TwoSides(String),
    Chamfer(String),
    /// A note that can be a chamfer, or something else.
    MaybeChamfer(&'static str),
    /// It is not known whether this belongs to the hole or to its depth.
    HoleOrDepth(String),
    Count(String),
    /// 10 x 60: ten times 60, or 10 by 60.
    TimesOrBy(u32, String),
    MaybePitch(String, String),
    BehindCount(String),
    /// A thread that can also be a range.
    Range(String, String),
    /// A length or a drill stands behind a thread.
    Measured,
    Clearance,
    Bracket,
    SquareBrackets,
    /// The number beside it is not this one in the other unit.
    NotTheSame {
        own: String,
        other: String,
        /// In mm. None: it is no number that can be meant.
        apart: Option<f64>,
    },
    /// The two units say the same only when the inches are rounded.
    Rough(String),
    /// What the size in the other unit has, and this one has not.
    OtherSays(String),
    /// A number in brackets can be a count.
    MaybeCount(String),
    NotJoined,
    DoesNotFit,
    /// No line stands at the 0 of its row: the other numbers of the row say where it is.
    ZeroPlaced,
    /// It fits a zero, and another one is likelier its own: that of its row, or one nearer in it.
    OtherZero,
    /// It fits two zeros at different places, or at two pieces of its line.
    TwoZeros,
    /// It fits a zero only from where its line bends, and the line goes on from there to another place at the part.
    OnlyBend,
    /// Nothing says the scale, so nothing confirms from which zero it is measured.
    ZeroUnproved,
    /// It does not either, and a line under it says why.
    Underlined,
    /// Some lines of the page may be hidden, and nobody knows which.
    UnsureLines,
    /// A picture with more pieces of lines than are followed: the shortest were left out.
    LinesLeft,
    /// An arrow head of this size is so slim, small or blurred that only the grey of the picture shows it.
    FaintHead,
    /// A picture whose lengths agree on no scale: nothing confirms a number that was read from its letters.
    NoScale,
    /// The file names a font that it does not have.
    FontMissing,
    /// Which one, when that is known: then it has no number, and this size stands at the end of a bent line (nearest.rs).
    AsNear(Option<String>),
    OnlyFits,
    Pushed,
    /// A place beside it is just as long and has no number.
    Twin,
    /// This other number fits its place too, and it fits the place of that one.
    Swapped(String),
    /// Its line is so short that each small number fits it.
    Narrow,
    /// Two texts that touch each other are read as one number: the first one alone fits as well.
    Glued(String, String),
    /// The scale that the title block says. The lines say another one, and too few of the sizes fit that.
    OtherScale(String),
    /// Only so many of so many sizes agree on a scale, and no text says that one.
    WeakScale(usize, usize),
    NoSign,
    /// No sign stands before a number across a view, and the part can be round there (#301).
    LengthOrDiameter,
    /// The same, and what is drawn around it makes it a diameter.
    AsDiameter(AsDiameter),
    /// The letter n is read as Ø, and no circle shows that it is.
    LetterN,
    /// The file does not name this sign: only its shape tells it, and nothing on the sheet confirms it.
    ByShape(char),
    OtherCircle,
    /// Its circle is drawn a little flatter than round, and the number does not fit both ways (#598).
    DrawnFlat(FlatRound),
    /// One arrow stands for several sizes, and the circles do not show which of them has this one.
    WhichCircle,
    /// Another number of circles is drawn than the callouts of this size say.
    Circles {
        said: usize,
        found: usize,
    },
    /// It stands where a number is seldom a size.
    Where(&'static str),
    Near(String),
    /// As near to another size as to this one.
    NearBoth(String),
    Taken(String, Taken),
    /// Words in its own text that no part of the size says.
    Left(String),
    /// What else stands in its row of a table of holes.
    Row(String),
    /// A note at it is there more often than the size.
    TimesToo(String, u32),
    MoreTexts(usize),
    Crowd,
    Frame,
    Comment(String),
    /// The page is a picture: its letters and lines were recognized.
    Picture,
    /// Its letters are drawn as shapes, and were recognized.
    DrawnLetters,
    /// A sign of it that was not clear on the picture, and what else it can be.
    Sign(char, Option<char>),
    /// Two digits of it stand so far apart on the picture that a decimal point can be lost between them.
    LostPoint,
    /// Its line ends with nothing there, as an edge of the part does.
    NoArrows,
    /// The file has comments that are not looked at.
    MoreComments,
    Hidden(String),
    /// Large and small letters stand in it, which can be two texts.
    TwoHeights(String),
    /// What it can also be, or what does not go together in it (odd.rs).
    Odd(Odd),
}

/// Not more than four places, and no zeros at the end.
pub(super) fn short(n: f64) -> String {
    let out = format!("{n:.4}");
    out.trim_end_matches('0').trim_end_matches('.').into()
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoValue(why) | Self::OneLimit(why) => f.write_str(why),
            Self::OtherUnit(u) => {
                write!(f, "It says {u}, but the drawing is set to the other unit.")
            }
            Self::TakenIn(u) => write!(
                f,
                "It names no unit. It was taken in {u}, because only so it fits the length of its line. Look whether that is meant."
            ),
            Self::LooksLike(u) => write!(
                f,
                "It is written as a number in {u} is, but it was taken in the unit of the sheet. Look which one is meant."
            ),
            Self::Unread(t) => write!(f, "Not read: {t}."),
            Self::Among(t) => write!(f, "Other words stand beside it: {t}."),
            Self::Word(word) => word.fmt(f),
            Self::Odd(odd) => odd.fmt(f),
            Self::AsDiameter(its) => its.fmt(f),
            Self::Fit(t) => write!(f, "A fit stands beside it: {t}. Its limits are not read."),
            Self::ByWord(t) => {
                write!(
                    f,
                    "It is read as a diameter, because of the word beside it: {t}."
                )
            }
            Self::Tolerance(t) => write!(f, "The tolerance {t} is not read."),
            Self::MoreTolerances(t) => {
                write!(
                    f,
                    "More than one tolerance stands here. This one is not taken: {t}."
                )
            }
            Self::TwoLimits(a, b) => write!(
                f,
                "Two limits stand here, {a} and {b}. The size is {a}, and the other one is its tolerance."
            ),
            Self::MaybeLimits(all) => write!(
                f,
                "Close to it stands {}{}. It is not sure which of these numbers are the two limits of one size.",
                all[..all.len().min(MOST)].join(" and "),
                match all.len() {
                    0..=MOST => String::new(),
                    n => format!(" and {} more", n - MOST),
                }
            ),
            Self::TwoSides(t) => write!(
                f,
                "{t} stands near it too, so it is not known what its two limits are. Neither is taken."
            ),
            Self::Chamfer(t) => write!(
                f,
                "A chamfer ({t}): this is its size, and its angle is not read."
            ),
            Self::MaybeChamfer(or) => write!(f, "It can be a chamfer, or {or}."),
            Self::HoleOrDepth(t) => write!(
                f,
                "It is not known whether {t} belongs to the hole or to its depth."
            ),
            Self::Count(t) if t.is_empty() => f.write_str("How many times is not said."),
            Self::Count(t) => write!(f, "How many times is not clear: {t}."),
            Self::TimesOrBy(n, t) => write!(
                f,
                "It is read as {n} times {t}, but it can also be {n} by {t}, as of a slot."
            ),
            Self::MaybePitch(all, n) => write!(
                f,
                "How many times is not clear: {all}. {n} can also be the pitch of this thread."
            ),
            Self::BehindCount(t) => write!(f, "Other words stand behind its count: {t}."),
            Self::Range(a, b) => write!(
                f,
                "It is read as a thread, but it can also be a range from {a} to {b}."
            ),
            Self::NotTheSame { own, other, apart } => match apart {
                Some(apart) => write!(
                    f,
                    "{own} and {other} stand here for one size in two units, but they are {} mm apart. Look which one is right.",
                    short(*apart)
                ),
                None => write!(
                    f,
                    "Beside it stands {other}, which is not the same size in another unit."
                ),
            },
            Self::Rough(t) => write!(
                f,
                "{t} is the same size only when the inches are rounded. Look whether these are two sizes."
            ),
            Self::OtherSays(t) => {
                write!(f, "The same size in another unit says something else: {t}.")
            }
            Self::MaybeCount(t) => write!(
                f,
                "Beside it stands {t}. It can be a count, or the same size in another unit."
            ),
            Self::ByShape(sign) => write!(
                f,
                "The file does not name the sign {sign} here. It is read by its shape, and nothing else on the sheet confirms it: compare it with the drawing."
            ),
            Self::Circles { said, found } => write!(
                f,
                "The drawing says {said} of this size, but {found} circles of it are drawn."
            ),
            Self::DrawnFlat(round) => write!(
                f,
                "Its circle is drawn {round}, and its number does not prove that it is one. Look whether it is a circle or an oval."
            ),
            Self::Where(place) => write!(
                f,
                "It stands {place}, where a number is seldom a size of the part."
            ),
            Self::Near(t) => write!(
                f,
                "Near it stands {t}. It is not known whether that belongs to it."
            ),
            Self::Swapped(t) => write!(
                f,
                "The number {t} stands close to it and fits this line too. Look which of the two belongs here."
            ),
            Self::Glued(a, b) => write!(
                f,
                "Two texts touch each other here, {a} and {b}. Look whether they are one number or two."
            ),
            Self::OtherScale(t) => write!(
                f,
                "The sheet says the scale {t}, but this line fits only another one, and so do too few of the other sizes. Look whether the number belongs to this line."
            ),
            Self::WeakScale(fit, of) => write!(
                f,
                "Only {fit} of {of} sizes agree on a scale, and the sheet does not say that one. Look whether the number belongs to this line."
            ),
            Self::NearBoth(t) => write!(
                f,
                "{t} stands beside it, and as near to another size: nobody can tell to which one it belongs."
            ),
            Self::Taken(t, Taken::Tolerance) => write!(
                f,
                "{t} stands a little away from the number, and is taken as its tolerance."
            ),
            Self::Taken(t, Taken::Count) => write!(
                f,
                "{t} stands a little away from the number, and is taken as its number of times."
            ),
            Self::Sign(c, Some(o)) => write!(
                f,
                "Check this: on the picture its {c} is not clear, and can also be {o}."
            ),
            Self::Sign(c, None) => write!(f, "Check this: on the picture its {c} is not clear."),
            Self::AsNear(Some(t)) => write!(
                f,
                "Another dimension line is as near to this number: {t}. It has no number of its own."
            ),
            Self::Left(t) => write!(f, "In its text also stands {t}, and that is not read."),
            Self::Row(t) => write!(
                f,
                "In its row of the table of holes also stands {t}, and that is not read."
            ),
            Self::TimesToo(t, n) => {
                write!(f, "{t} stands near it. Is this size there {n} times too?")
            }
            Self::MoreTexts(n) => write!(f, "And {n} more texts stand near it."),
            Self::Comment(t) => write!(
                f,
                "A comment or a stamp of the file lies at it: {t}. It can change this size."
            ),
            Self::Hidden(t) => write!(
                f,
                "The file hides a text here. It is not sure that the drawing shows this one: {t}."
            ),
            Self::TwoHeights(t) => write!(
                f,
                "Large and small letters stand in {t}. They can be two texts that do not belong together."
            ),
            _ => f.write_str(self.plain().unwrap_or("Look at this size.")),
        }
    }
}
