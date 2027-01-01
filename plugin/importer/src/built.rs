//! From a part that looks like its drawing to the design that SolidCraft has built once.
//! Provenance: original code; moved out of lib.rs.

use crate::compare::{Host, compare};
use crate::design::{FIRST, More};
use crate::features::written;
use crate::part::Why;
use crate::tried::Tried;

pub const ANOTHER: &str = "SolidCraft makes something else from its sizes";

/// The design of this part, once SolidCraft has built it as its sizes say. `whole`: the design with it, for that look. `name`: that
/// of the drawing.
pub fn built(
    tried: &Tried,
    name: Option<&str>,
    whole: &dyn Fn(&More) -> String,
    host: &mut dyn Host,
) -> Result<More, Why> {
    let built = &tried.built;
    let body = tried.guesses.body(built);
    let made = written(&built.features, &built.params.names, &body, FIRST);
    let params = [built.params.all.as_slice(), &made.params].concat();
    let more = More {
        params,
        unit: tried.unit.clone(),
        features: made.features,
        body: Some(body.clone()),
        from: Some(built.ends()[0][0]),
        title: tried.guesses.title(built, name),
        ..More::default()
    };
    compare(host, &whole(&more), &body, (&built.solid, built.stood)).map_err(|why| Why {
        more: format!("What it made was not kept: {why}."),
        ..Why::new(ANOTHER)
    })?;
    Ok(more)
}
