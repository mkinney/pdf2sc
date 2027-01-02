//! Slice 2 of the way from a drawing to a part (#301, #309): which letter or sign is it, where the PDF does not name it?
//! One reader for the three forms in which a letter can come: strokes of a pen, filled shapes, and pixels of a picture.
//! Provenance: original code. Decision: docs/decisions/309-letters-slice.md.

pub mod alike;
pub mod alone;
mod apart;
pub mod arcs;
pub mod blobs;
mod both;
pub mod claim;
pub mod decimal;
pub mod doubt;
pub mod draft;
pub mod flat;
pub mod form;
pub mod fraction;
pub mod frame;
pub mod heads;
pub mod hidden;
pub mod ink;
pub mod joined;
pub mod judge;
pub mod kept;
pub mod line;
pub mod lines;
pub mod look;
pub mod mend;
pub mod net;
pub mod oneway;
pub mod pack;
pub mod paint;
pub mod paper;
pub mod pieces;
pub mod read;
pub mod rings;
pub mod row;
pub mod rows;
mod same_ink;
pub mod settle;
pub mod sheet;
pub mod short;
pub mod short_ink;
pub mod signs;
pub mod stacked;
pub mod stroke;
pub mod stubs;
pub mod through;
pub mod turn;
mod whole_page;

pub use doubt::Doubt;
pub use ink::{Fill, Named, Page, Picture, Refusal, Stroke};
pub use read::{Found, Read, Reader};
