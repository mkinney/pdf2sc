//! What `examples/signs` needs to teach the net: a painted sign as the net will see it.
//! Provenance: original code.

use super::grey::Grey;
pub use super::net::{INPUT, NONE, Net, SIDE, SIGNS, shape};
use super::signs::{Frame, LEVEL, Sheet};
use super::{CAP, REACH};

/// All ink of a picture as one sign. `head` and `foot`: the rows of pixels where a capital letter ends and stands. The picture is
/// enlarged as a drawing would be.
pub fn seen([w, h]: [usize; 2], g: Vec<u8>, [head, foot]: [f64; 2]) -> Option<[f32; INPUT]> {
    let mut pic = Grey { w, h, g };
    let k = (CAP / (foot - head)).clamp(1.0, 3.0);
    let mut reach = REACH;
    if k > 1.05 {
        pic = pic.enlarged(k);
        reach = (REACH as f64 * k).round() as usize;
    }
    let paper = pic.paper()?;
    let all = pic.ink(paper, reach).pieces()?;
    let frame = Frame {
        way: LEVEL,
        x: 0,
        y: 0,
    };
    let own = || all.list.iter().filter(|p| p.n > 3);
    let ids: Vec<u16> = own().map(|p| p.id).collect();
    let span = own().map(|p| frame.span(p)).reduce(|a, b| a.and(&b))?;
    let sheet = Sheet {
        pic: &pic,
        id: &all.id,
        paper,
        known: None,
        specked: false,
    };
    Some(sheet.input(frame, span, &ids, [head * k, foot * k]))
}
