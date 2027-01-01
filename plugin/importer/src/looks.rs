//! How often a sheet is looked at, and which look counts: the first one, unless it gives no part and a later one does.
//! Provenance: original code; moved out of lib.rs.

use crate::compare::Host;
use crate::opened::{Again, by_one_pen, seen};
use crate::second::{End, Look};
use crate::{Opened, Want, one_pen, one_way, sha256};
use pdf2sc_plugin::build::known::Open;
use pdf2sc_reader::Refusal;

/// `name`: that of the file.
pub fn open(
    bytes: Vec<u8>,
    name: &str,
    want: Want,
    host: &mut dyn Host,
) -> Result<Opened, Refusal> {
    let _known = Open::new();
    let sha256 = sha256::sha256(&bytes);
    let (seen, drawing) = seen(bytes, name)?;
    let again = Again::of(&seen).filter(|_| one_pen::may(&want));
    let first = one_way(seen, &sha256, Look::default(), name, want, host)?;
    let end = first.end;
    // The colors of a picture gave no part: it is looked at once more without them, and a part from that is marked.
    let colorless = again
        .as_ref()
        .filter(|_| end != End::Part && first.by_color);
    if let Some(colorless) = colorless.and_then(Again::without_colors) {
        let second = one_way(colorless, &sha256, Look::default(), name, want, host).ok();
        if let Some(second) = second.filter(|way| way.end == End::Part) {
            return Ok(second.opened);
        }
    }
    // A picture without a part: once more with its views alone. Only a part of the same views counts (second.rs).
    let again = again.filter(|_| end == End::NoPart && first.sketches.is_some());
    if let Some((again, taken)) = again.and_then(Again::alone) {
        let before = first.sketches.as_ref();
        let second = one_way(again, &sha256, Look { taken, before }, name, want, host).ok();
        if let Some(second) = second.filter(|way| way.end == End::Part) {
            return Ok(second.opened);
        }
    }
    // No part from a PDF: are the lines of the sizes as thick as the edges? Then they are told apart by their arrows, and the part
    // is marked. When the second look fails, the report of the first one stands.
    let Some(drawing) = drawing.filter(|_| end != End::Part && one_pen::may(&want)) else {
        return Ok(first.opened);
    };
    let Ok(Some((again, taken))) = by_one_pen(&drawing) else {
        return Ok(first.opened);
    };
    let look = Look {
        taken,
        before: None,
    };
    let second = one_way(again, &sha256, look, name, want, host).ok();
    let second = second.filter(|way| way.end == End::Part);
    Ok(second.unwrap_or(first).opened)
}
