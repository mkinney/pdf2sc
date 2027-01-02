//! How large the views are: what the sizes and the title block say about the scale.
//! Provenance: original code; moved out of sketches.rs.

use super::{NEAR, POINT, SLIP};
use crate::build::Given;
use crate::build::page::{circle, dist};
use crate::file::{Drawing, File, Kind};

/// What one unit of the page is on the part, by each size that has a line or a round.
pub fn says(file: &File, sizes: &[Given]) -> Vec<(usize, f64, f64)> {
    let unit = file.drawing.unit.map_or(1.0, |u| u.factor());
    let one = |s: &Given| {
        let value = file.dimensions[s.size].value.filter(|v| *v > 0.0)? * unit;
        let long = match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => dist(p, q),
            (Kind::Diameter, all) => 2.0 * circle(all)?.1,
            (Kind::Radius, all) => circle(all)?.1,
            _ => return None,
        };
        (long > 1.0).then_some((s.size, value / long, long))
    };
    sizes.iter().filter_map(one).collect()
}

pub fn fits(by: f64, (_, ratio, long): &(usize, f64, f64)) -> bool {
    (ratio / by - 1.0).abs() < NEAR + SLIP / long
}

/// The scale that most sizes say, when two or more do. A longer line says it more exactly.
pub fn by_sizes(all: &[(usize, f64, f64)]) -> Option<f64> {
    let group = |by: f64| all.iter().filter(move |s| fits(by, s));
    let best = all.iter().map(|s| s.1);
    let best = best.max_by_key(|by| group(*by).count())?;
    let n = group(best).count();
    let long: f64 = group(best).map(|s| s.2).sum();
    let mean = group(best).map(|s| s.1 * s.2).sum::<f64>() / long;
    (n >= 2 && 2 * n > all.len()).then_some(mean)
}

/// `1:2` and `1/2` of the title block, for one unit of the page.
pub fn by_title(drawing: &Drawing) -> Option<f64> {
    let said = drawing.title_block.scale.as_deref()?;
    let (paper, part) = said.split_once([':', '/'])?;
    let number = |t: &str| t.trim().replace(',', ".").parse::<f64>().ok();
    let (paper, part) = (number(paper)?, number(part)?);
    let by = POINT * part / paper;
    (!drawing.is_picture() && paper > 0.0 && (1e-4..1e4).contains(&by)).then_some(by)
}
