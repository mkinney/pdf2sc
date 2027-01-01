//! The signs in the first cell of a frame (⟂, ∥, ◎ ...). They are strokes so plain that the rows of the catalogue leave them out as
//! lines of the drawing; their cell beside the cells with writing says that they are signs.
//! Provenance: original code. That the sign stands in the first cell is ISO 1101.

use crate::boxes::{Around, Lines};
use crate::group::level;
use crate::rows::{Gap, Row, Sign};
use crate::take::Mark;
use hayro::hayro_interpret::kurbo::{Affine, BezPath, Rect, Shape};

/// The box of a row, turned so that it is read level.
pub fn place(row: &Row) -> Option<Rect> {
    let areas = row.signs.iter().map(|s| s.area);
    let own = areas.reduce(|a, b| a.union(b))?;
    // The box on the page and the one of the row have the same middle, whichever way the row is turned.
    Some(own + ((level(row.turned) * row.page.center()) - own.center()))
}

/// For each frame whose first cell has no row: that cell as a row of one sign.
pub fn cells(marks: &[Mark], rows: &[Row], lines: &Lines) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for row in rows.iter().filter(|r| !r.alone) {
        let Some(area) = place(row) else { continue };
        let Some(Around::Box(first)) = lines.around(area, row.cap, row.turned) else {
            continue;
        };
        let Some(cell) = lines.cell_before(first, row.cap, row.turned) else {
            continue;
        };
        let to = level(row.turned);
        let back = to.inverse();
        let holds = |r: &Row| cell.contains(to * r.page.center());
        if rows.iter().chain(&out).any(|r| !r.alone && holds(r)) {
            continue;
        }
        let mut path = BezPath::new();
        let mut pen = 0.0;
        for mark in marks.iter().filter(|m| !m.em && !m.filled) {
            let own = to * mark.on_page();
            let b = own.bounding_box();
            let within = cell.contains(b.origin()) && cell.contains((b.x1, b.y1));
            if within && b.width() < 0.95 * cell.width() && b.height() < 0.95 * cell.height() {
                path.extend(own);
                pen = mark.pen;
            }
        }
        if path.elements().is_empty() {
            continue;
        }
        let on_page = path.bounding_box();
        let path = Affine::translate((-on_page.x0, -on_page.y1)) * path;
        out.push(Row {
            signs: vec![Sign {
                area: path.bounding_box(),
                path,
                em: None,
                filled: false,
                pen,
                gap: Gap::No,
            }],
            turned: row.turned,
            cap: row.cap,
            page: back.transform_rect_bbox(on_page),
            alone: false,
        });
    }
    out
}
