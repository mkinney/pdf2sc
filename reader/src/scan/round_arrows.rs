//! The arrows of round dimension lines.
//! Provenance: port of `web/page/scan-arrows.js`, of this repository, out of arrows.rs.

use super::arrows::{Arrow, Layers, on_line};
use super::fit::{dot, minus};
use super::lines::Bow;
use crate::shapes::distance;
use std::f64::consts::TAU;

/// The arrows at the ends of arcs: the round lines of angles. Near its end an arc is as good as straight.
pub fn arrows_on_bows(layers: Layers, bows: &mut [Bow]) -> Vec<Arrow> {
    let cap = layers.sight.cap;
    let mut out = Vec::new();
    for c in bows {
        let r = c.circle.radius;
        if c.is_whole() || r < 1.2 * cap || c.sweep * r < 1.6 * cap {
            continue;
        }
        let back = (c.sweep / 2.0).min(1.5 * cap / r);
        let (from, to) = (c.from, c.from + c.sweep);
        for (end, sign) in [(from, 1.0), (to, -1.0)] {
            let line = [c.circle.at(end), c.circle.at(end + sign * back)];
            let long = distance(line[0], line[1]);
            let away = minus(line[0], line[1]);
            let all = on_line(layers, line).into_iter();
            let mine = all.filter(|a| a.s < 0.6 * cap && dot(a.way, away) / long > 0.9);
            let Some(mut a) = mine.max_by(|p, q| p.fit.total_cmp(&q.fit)) else {
                continue;
            };
            // The arc goes exactly to its tips.
            let angle = c.circle.angle(a.tip);
            let near = angle + TAU * ((end - angle) / TAU).round();
            let last = c.from + c.sweep;
            if sign > 0.0 {
                (c.from, c.sweep) = (near, last - near);
            } else {
                c.sweep = near - c.from;
            }
            a.tip = c.circle.at(near);
            out.push(a);
        }
    }
    out
}
