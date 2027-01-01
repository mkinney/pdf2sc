//! The check of slice 11 runs in the importer, and not here yet (docs/decisions/319-check-slice.md): it has nothing to say.
//! Provenance: original code.

use crate::model::Feature;
use crate::solid::Solid;
use pdf2sc_plugin::build::looked::Looked;
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::file::File;
use pdf2sc_plugin::row::Row;
use std::collections::BTreeSet;

pub struct Again;

#[derive(Clone, Copy)]
pub struct Unchecked;

pub fn again(
    _: &File,
    _: &Plan,
    _: (&[Feature], &Solid, &Looked),
    _: &BTreeSet<usize>,
    _: (&[f64], &[Row]),
) -> Result<Again, Unchecked> {
    Err(Unchecked)
}
