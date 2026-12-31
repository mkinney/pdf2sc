//! Which reading of a number is right, when it can be read in more than one way: the one that is as long as its line.
//! Provenance: original code; the rule is that of docs/decisions/168-pdf-to-part.md.

use super::value::decimal;
use super::{Kind, Size};
use crate::shapes::distance;

/// A reading that is farther off than this part of its line does not fit it.
const OFF: f64 = 0.01;

/// How long the line of a size is on the part, by the scale: what its number should be.
fn measured(size: &Size, per_point: f64) -> Option<f64> {
    let long = match (size.kind, size.points.as_slice()) {
        (Kind::Length, &[a, b]) => distance(a, b),
        (Kind::Diameter | Kind::Radius, &[a, b, c]) => {
            // The circle through three points: the product of the sides by four times the area.
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let r = distance(a, b) * distance(b, c) * distance(c, a) / (2.0 * area.abs());
            if size.kind == Kind::Radius {
                r
            } else {
                2.0 * r
            }
        }
        _ => return None,
    };
    Some(long * per_point).filter(|l| l.is_finite() && *l > 0.0)
}

impl Size {
    /// The text and the value to go by. `per_point`: the true length of a point. A size without a value of its own is still
    /// doubtful when it has got one here, and has none when no reading fits.
    pub fn likelier(&self, per_point: Option<f64>) -> Option<(String, f64)> {
        if let Some(value) = self.value {
            return Some((self.text.clone(), value));
        }
        let long = measured(self, per_point?)?;
        let sign = match self.kind {
            Kind::Diameter => "Ø",
            Kind::Radius => "R",
            _ => "",
        };
        let bare = |t: &String| t.trim_start_matches(['Ø', '⌀', 'R', ' ']).to_string();
        let all = self.others.iter().map(bare);
        let read = all.filter_map(|t| Some((decimal(&t).ok()?, t)));
        read.map(|(value, t)| ((value - long).abs() / long, value, t))
            .filter(|(off, ..)| *off < OFF)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, value, t)| (format!("{sign}{t}"), value))
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Size};

    fn size(kind: Kind, others: &[&str], points: &[[f64; 2]]) -> Size {
        Size {
            kind,
            text: "?".into(),
            value: None,
            tolerance: None,
            count: 1,
            counted: false,
            others: others.iter().map(ToString::to_string).collect(),
            words: Vec::new(),
            points: points.to_vec(),
            fits: None,
            reference: false,
            basic: false,
            doubts: Vec::new(),
            told: Vec::new(),
            by_fit: false,
            alike: Vec::new(),
            corners: [[0.0; 2]; 4],
            at: [0.0; 2],
        }
    }

    #[test]
    fn the_reading_that_fits_the_line_is_taken() {
        let line = [[0.0, 0.0], [125.0, 0.0]];
        let two = size(Kind::Length, &["1250", "1.25"], &line);
        assert_eq!(two.likelier(Some(0.01)), Some(("1.25".into(), 1.25)));
        assert_eq!(two.likelier(Some(10.0)), Some(("1250".into(), 1250.0)));
        assert_eq!(two.likelier(Some(1.0)), None, "neither fits");
        assert_eq!(two.likelier(None), None, "no scale");
        let on_circle = [[5.0, 0.0], [0.0, 5.0], [-5.0, 0.0]];
        let round = size(Kind::Diameter, &["R10", "R5"], &on_circle);
        assert_eq!(round.likelier(Some(1.0)), Some(("Ø10".into(), 10.0)));
        let sure = Size {
            value: Some(7.0),
            ..two
        };
        assert_eq!(sure.likelier(None), Some(("?".into(), 7.0)));
    }
}
