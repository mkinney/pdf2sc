//! The mouth of a hole across a round body, seen across both axes (#378): a sheet has the curve there, or a straight line, or nothing,
//! and all three are right. So between the outline and the deepest place of the curve any line may be there or be missing. The importer
//! compares the mouth itself with the body that SolidCraft made.
//! Provenance: original code; plane geometry.

use super::page::{Bounds, P, bounds};
use serde_json::Value;

/// Where the lines of such a mouth are, of which the importer says so (shot.rs); none for any other line of the part.
pub fn mouth(path: &[Value], place: impl Fn(P) -> P) -> Option<Bounds> {
    let end = |step: &Value, key: &str| {
        let at = step.get(key)?;
        Some(place([at.get(0)?.as_f64()?, at.get(1)?.as_f64()?]))
    };
    let is = |s: &Value| s.get("mouth").and_then(Value::as_bool) == Some(true);
    if path.is_empty() || !path.iter().all(is) {
        return None;
    }
    let ends = path.iter().flat_map(|s| [end(s, "a"), end(s, "b")]);
    Some(bounds(&ends.collect::<Option<Vec<P>>>()?))
}

#[cfg(test)]
mod tests {
    use super::super::look::NEAR;
    use super::super::sheet::Lines;
    use super::*;
    use serde_json::json;

    #[test]
    fn only_within_the_mouth_any_line_is_right() {
        let step = |a: P, b: P| json!({"type": "line", "a": a, "b": b, "mouth": true});
        let path = [
            step([10.0, 50.0], [20.0, 48.0]),
            step([20.0, 48.0], [30.0, 50.0]),
        ];
        let free = mouth(&path, |p| p).unwrap();
        assert_eq!(free, [10.0, 48.0, 30.0, 50.0]);
        let part = Lines {
            free: vec![free],
            ..Lines::default()
        };
        let line = |y: f64, to: f64| Lines {
            lines: vec![([10.0, y], [to, y])],
            ..Lines::default()
        };
        assert!(line(50.0, 30.0).all_on(&[&part]));
        assert!(!line(50.0, 40.0).all_on(&[&part]));
        assert!(!line(48.0 - 2.0 * NEAR, 30.0).all_on(&[&part]));
        let plain = json!({"type": "line", "a": [0, 0], "b": [1, 0]});
        assert!(mouth(&[plain], |p| p).is_none());
    }
}
