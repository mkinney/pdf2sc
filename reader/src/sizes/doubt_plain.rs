//! What makes a size doubtful: the sentences without a part that changes. The others stand in doubt.rs.
//! Provenance: as doubt.rs, of this repository.

use super::doubt::Doubt;

impl Doubt {
    /// The sentences without a part that changes.
    pub(super) fn plain(&self) -> Option<&'static str> {
        Some(match self {
            Self::Strange => "A letter of this text cannot be read.",
            Self::OddSign => "Something is drawn before this number that cannot be read.",
            Self::DrawnText => {
                "Letters that are drawn as lines stand beside it, and they were not read. They can change this size."
            }
            Self::Beside => {
                "Something is drawn beside this number that cannot be read. Compare it with the drawing."
            }
            Self::UnreadSign => {
                "A sign in a circle stands beside it that nobody has read, because it is drawn as lines. It was taken as a number of an inspection. A letter there, such as M or L, changes what the size means: compare it with the drawing."
            }
            Self::CrossedBar => {
                "A line of the drawing runs through the bar of this fraction. Look whether it is a fraction."
            }
            Self::TwoSigns => "The signs of a diameter and of a radius stand at the same number.",
            Self::DrillNumber => {
                "A whole number at this word can also be the number of a drill, or how many holes there are."
            }
            Self::Measured => {
                "A length, a depth or a drill stands behind this thread. It is not read as a size."
            }
            Self::Clearance => {
                "A hole for this screw to go through, by its words: its size is not said."
            }
            Self::Bracket => {
                "A bracket is drawn beside it, or a curve like one. With brackets it is only for reference."
            }
            Self::SquareBrackets => "It stands in square brackets: often the size in another unit.",
            Self::NotJoined => "Not joined to a line of the drawing.",
            Self::DoesNotFit => "The number does not fit the length of its line.",
            Self::ZeroPlaced => {
                "It is measured from the zero of its row, and no line was found there. The other numbers of the row say where it is: look whether they are measured from that place."
            }
            Self::OtherZero => {
                "It fits a zero, but not the one that is likelier its own. Look from where it is measured."
            }
            Self::TwoZeros => {
                "It fits more than one place: from two zeros, or to two parts of its line. Look from where to where it is measured."
            }
            Self::OnlyBend => {
                "It fits only the place where its line bends, and the line leads on to another place at the part. Look which one is meant."
            }
            Self::ZeroUnproved => {
                "It is measured from the zero of its row, and nothing on the sheet confirms the length. Look from where it is measured."
            }
            Self::Underlined => {
                "It is underlined: the sheet calls this size not to scale. It was taken as it is written."
            }
            Self::UnsureLines => {
                "The file may hide some lines of this page. Look whether the drawing shows the line of this size."
            }
            Self::LinesLeft => {
                "This picture has more lines than were followed, and the shortest were left out. Look whether the drawing shows the line of this size."
            }
            Self::FaintHead => {
                "An arrow head of this size is hard to see in the picture. Look whether the size ends where the drawing shows it."
            }
            Self::NoScale => {
                "The lines of the sizes of this picture agree on no scale, so one of the numbers may be read wrong. Compare this number with the drawing."
            }
            Self::FontMissing => {
                "The file names letters that it does not have, so a sign can be missing here. Compare this size with the drawing."
            }
            Self::AsNear(None) => "Another dimension line is as near to this number.",
            Self::OnlyFits => {
                "The number fits this line, but it also stands at another one, which it does not fit."
            }
            Self::Pushed => "Another number stands at this line too, and has no line now.",
            Self::Twin => {
                "On the same line stands another place that is just as long, and it has no number. Look which one this number belongs to."
            }
            Self::Narrow => {
                "Its line is hardly longer than a line is wide, so its length does not confirm the number. Compare it with the drawing."
            }
            Self::NoSign => "The line leads to a circle, but no Ø or R stands before the number.",
            Self::LengthOrDiameter => {
                "No Ø stands before this number, but the part can be round here. Look whether it is a length or a diameter."
            }
            Self::LetterN => {
                "No circle shows that the letter n is the sign Ø here. Look whether that is meant."
            }
            Self::OtherCircle => {
                "Two circles lie one inside the other here, and the arrow ends at the other one. Look which of the two has this size."
            }
            Self::Fraction => {
                "It is a fraction and names no unit, and the sheet is in mm. It was taken in inch, as fractions are written. Look whether that is meant."
            }
            Self::WhichUnit => {
                "Some lines of this sheet fit their numbers in mm, and others in inches. Look in which unit this one is."
            }
            Self::DepthUnit => {
                "It names no unit, and the other numbers of its note do not say for sure which one it has. It was taken in the unit of the sheet. Look whether that is meant."
            }
            Self::WhichCircle => {
                "One arrow stands here for more than one size, and the circles do not show which of them has this one. Look which circle it is."
            }
            Self::Crowd => "So many texts stand around it that nobody can tell which belong to it.",
            Self::Frame => "A tolerance frame stands at it, and is not read.",
            Self::Picture => "Check this: it was read from a picture.",
            Self::DrawnLetters => {
                "Check this: it was read from drawn letters, which are no text in the PDF."
            }
            Self::LostPoint => {
                "Two of its digits stand apart on the picture. Look whether there is a decimal point between them."
            }
            Self::NoArrows => {
                "Its line has no arrows at its ends. Look whether it is a dimension line."
            }
            Self::MoreComments => {
                "The file has comments that are not read: they are too many, or their place is not clear. One of them can change this size."
            }
            _ => return None,
        })
    }
}
