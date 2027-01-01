//! Slice 11 of the way from a drawing to a part (#301, #319): the last guard before a person gets a part. It draws the part
//! again in the views of the sheet and compares it with the lines of the sheet, and it counts what the sizes fix (#323). It
//! repairs nothing: it says what differs, in plain words, and hands each doubt on.
//! Provenance: original code. Decision: docs/decisions/319-check-slice.md.

pub mod check;
pub mod compare;
pub mod count;
pub mod curves;
pub mod damage;
pub mod dash;
pub mod dashes;
pub mod draw;
pub mod exact;
pub mod few;
pub mod flat;
pub mod geo;
pub mod given;
pub mod ink;
pub mod laid;
pub mod meets;
pub mod model;
pub mod outline;
pub mod part;
pub mod ring;
pub mod same;
pub mod seam;
pub mod solid;
pub mod tally;
pub mod ties;
pub mod told;
pub mod trial;
pub mod undecided;
pub mod verdict;
