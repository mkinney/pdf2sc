//! What can be doubtful about letters that were read by their shape. The list is this slice's own until it moves into the
//! crate `sheet` (docs/decisions/301-slices.md, "the doubt is a parameter").
//! Provenance: original code.

use pdf2sc_sheet::{Claim, What};

/// The doubts of this list that a claim has. Its narrow choices stand among `Claim::doubts` too, and `Claim::margin` tells them.
pub fn named<T>(claim: &Claim<T, Doubt>) -> impl Iterator<Item = Doubt> + '_ {
    claim.doubts().iter().filter_map(|d| match d.what {
        What::Doubt(doubt) => Some(doubt),
        What::Narrow => None,
    })
}

/// A doubt about one text. That a sign has a second candidate which is nearly as good is no doubt of this list: it is the
/// narrow margin of the claim, and the candidates are its `alts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// A sign of the text is not known: it stands as `�`, or no candidate for it is sure.
    Unknown,
    /// Only bars and rings: ink that a drawing has also where nothing is written.
    Bare,
    /// The row reads from its other end too, or only from there. The other reading is among the others of the claim.
    Turned,
    /// A picture in which a capital is lower than seven pixels.
    Coarse,
    /// A picture so coarse that a point is lost in it, and a gap in the text where one can have stood: the reading with
    /// the point is among the others of the claim. Or a number whose small marks are handed on as texts of their own.
    Point,
    /// A ring or a box is drawn around a sign of the text: the two together can be a sign of their own.
    Framed,
    /// A line runs through the row or touches it: a sign can be hidden in it.
    Crossed,
    /// Ink of the size of a sign stands at the text and could not be read: the text can go on in it.
    Beside,
    /// A sign is wider than the same sign elsewhere on the page: it can be two that hang together (`2.` or `IN`).
    Joined,
    /// A fraction with a level bar that no rule in inches has (`3/7`, `9/8`): one of its digits can be read wrong.
    Fraction,
    /// Ink stands at a fraction with a level bar that it does not say, or a small mark of its row stands near one of its numbers,
    /// which can be two sizes then. In a picture such a mark can be lost, so each fraction there has this doubt. A text beside
    /// the fraction can have it too.
    AtBar,
}

impl Doubt {
    /// One plain sentence for the person.
    pub fn says(self) -> &'static str {
        match self {
            Self::Unknown => "A sign of this text could not be read. Compare it with the drawing.",
            Self::Bare => {
                "This can be a text or lines of the drawing. Compare it with the drawing."
            }
            Self::Turned => "This text can be read from both ends. Check which way it stands.",
            Self::Coarse => {
                "The letters of this text are too small in the picture to be read surely. Compare it with the drawing."
            }
            Self::Point => "A decimal point can be lost in this text. Compare it with the drawing.",
            Self::Framed => {
                "A ring or a box is drawn around a sign of this text. Check what the two mean together."
            }
            Self::Beside => {
                "Beside this text is a sign that could not be read. Compare it with the drawing."
            }
            Self::Joined => {
                "Two signs of this text can hang together and be read as one. Compare it with the drawing."
            }
            Self::Fraction => "No rule in inches has this fraction. Compare it with the drawing.",
            Self::AtBar => {
                "A decimal point or another sign at the bar of a fraction can be lost or read wrong here. Compare it with the drawing."
            }
            Self::Crossed => {
                "A line runs through this text, and a sign can be hidden in it. Compare it with the drawing."
            }
        }
    }
}
