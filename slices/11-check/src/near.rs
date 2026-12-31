//! What a number can be when it was read wrong: one digit is another one, one is lost, the point is lost or moved, a fraction or its
//! whole number is read wrong, inch and mm are exchanged. For the trial of #319 (own_line.rs).
//! Provenance: original code. The list is that of the comment on #319 that asks for the trial; how fractions of an inch are written
//! (halves to sixty-fourths) is common practice.

const INCH: f64 = 25.4;
const SAME: f64 = 1e-6;

/// Each number that comes from these digits with one of them changed or lost.
fn digits(whole: u64) -> Vec<u64> {
    let text = whole.to_string();
    let mut out = Vec::new();
    for at in 0..text.len() {
        let (before, behind) = (&text[..at], &text[at + 1..]);
        out.extend(format!("{before}{behind}").parse::<u64>());
        out.extend((0..10).filter_map(|d| format!("{before}{d}{behind}").parse::<u64>().ok()));
    }
    out
}

/// How many of the last digit a number has, when it is a whole number of them.
fn whole(value: f64, step: f64) -> Option<u64> {
    let n = (value / step).round();
    ((value / step - n).abs() < 1e-4 && (0.0..1e9).contains(&n)).then_some(n as u64)
}

/// A number written with halves, quarters and so on: so many of them, and how many make a whole.
fn fraction(value: f64, step: f64) -> Option<(u64, u64)> {
    let of = (1.0 / step).round();
    let is = (of * step - 1.0).abs() < SAME && of >= 2.0 && (of as u64).is_power_of_two();
    is.then(|| whole(value, step).map(|n| (n, of as u64)))?
}

/// The near readings of a number of which the last digit is `step`. None: nobody can say how it is written.
pub fn near(value: f64, step: f64) -> Option<Vec<f64>> {
    let mut out = vec![value + step, value - step, value * INCH, value / INCH];
    if let Some((n, of)) = fraction(value, step) {
        let (whole, over) = (n / of, n % of);
        let unders = [2, 4, 8, 16, 32, 64];
        for w in digits(whole).into_iter().chain([0, whole]) {
            for under in unders {
                out.push(w as f64 + over as f64 / under as f64);
            }
            out.extend(
                digits(over)
                    .iter()
                    .map(|o| w as f64 + *o as f64 / of as f64),
            );
        }
        // The space of 2 1/2 is lost: 21/2. And the bar: 2 12.
        let joined = format!("{whole}{over}").parse::<f64>().ok()?;
        out.extend([joined / of as f64, joined, whole as f64]);
    } else {
        let places = -step.log10();
        if step > 1.0 + SAME || (places - places.round()).abs() > SAME {
            return None;
        }
        let n = self::whole(value, step)?;
        out.extend(digits(n).iter().map(|d| *d as f64 * step));
        out.extend((1..=4).flat_map(|k| [value * 10f64.powi(k), value / 10f64.powi(k)]));
    }
    out.retain(|o| (o - value).abs() > SAME * value.max(step) && *o >= 0.0);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(value: f64, step: f64, other: f64) -> bool {
        let all = near(value, step).unwrap();
        all.iter().any(|o| (o - other).abs() < 1e-9)
    }

    #[test]
    fn a_decimal_can_be_read_with_another_digit_or_point_or_unit() {
        for other in [35.0, 88.0, 3.0, 8.0, 3.8, 380.0, 0.038, 38.0 * 25.4, 37.0] {
            assert!(has(38.0, 1.0, other), "{other}");
        }
        for other in [0.376, 0.875, 0.075, 0.325, 3.75, 375.0, 0.035] {
            assert!(has(0.375, 0.001, other), "{other}");
        }
        assert!(!has(38.0, 1.0, 38.0) && !has(38.0, 1.0, 44.0));
    }

    #[test]
    fn a_fraction_can_lose_its_whole_number_its_space_or_a_digit() {
        for other in [0.375, 13.0 / 8.0, 1.0, 1.75, 1.875, 7.375, 1.0 + 3.0 / 16.0] {
            assert!(has(1.375, 0.125, other), "{other}");
        }
        assert!(near(1.0, 0.3).is_none());
    }
}
