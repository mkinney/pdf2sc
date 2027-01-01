//! A made-up part of three steps with the size over all of them, for the chains that add up only nearly (#301, #431).
//! Provenance: original code.

use super::sheet::{Drawing, across, box_of, down};
use serde_json::{Value, json};

/// Three steps with a total, seen from the front and from above, 300 points long. `lines`: how long they are on the paper; the last
/// one goes to the end. The sizes are the three steps, the total, the first height, the depth and the other two heights.
pub fn stepped(wide: [f64; 3], lines: [f64; 3], high: [f64; 3], total: f64) -> Value {
    groups(wide, lines, &high, total)
}

/// Groups of three such steps in a row, all alike, each with its own total; a height for each step. The sizes are all steps, the
/// totals, the first height, the depth and the other heights.
fn groups(wide: [f64; 3], lines: [f64; 3], high: &[f64], total: f64) -> Value {
    let (x, y) = (100.0, 450.0);
    let long = 300.0 / (high.len() / 3) as f64;
    let by = long / total;
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, 200.0, x + 300.0, 248.0));
    let mut outline = vec![[x, y]];
    let mut totals = Vec::new();
    let mut from = x;
    for (i, mm) in high.iter().enumerate() {
        let start = x + long * (i / 3) as f64;
        let to = if i % 3 == 2 {
            totals.push(across(total, start, start + long, 500.0));
            start + long
        } else {
            from + by * lines[i % 3]
        };
        let up = y - by * mm;
        outline.extend([[from, up], [to, up]]);
        d.sizes.push(across(wide[i % 3], from, to, 480.0));
        if i > 0 {
            d.solid.push([from, 200.0, from, 248.0]);
        }
        from = to;
    }
    outline.push([from, y]);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    d.sizes.extend(totals);
    d.sizes.push(down(high[0], y - by * high[0], y, 440.0));
    d.sizes.push(down(48.0 / by, 200.0, 248.0, 440.0));
    for (i, mm) in high.iter().enumerate().skip(1) {
        let side = 440.0 + 20.0 * i as f64;
        d.sizes.push(down(*mm, y - by * mm, y, side));
    }
    d.file()
}

/// So many chains in a row, each of three steps of 1.5 with a total of 4.8.
pub fn chains(many: usize) -> Value {
    let high: Vec<f64> = (1..=3 * many).map(|i| i as f64).collect();
    groups([1.5; 3], [1.5, 1.5, 1.8], &high, 4.8)
}

/// Three steps of 1.5 with a total of 4.8, in the unit of the file: the last one is 1.8 long when the part goes by the total.
/// `uneven`: drawn in other lengths, and the sheet calls itself not to scale.
pub fn rounded(unit: &str, uneven: bool) -> Value {
    let lines = if uneven {
        [2.2, 1.0, 1.6]
    } else {
        [1.5, 1.5, 1.8]
    };
    let mut file = stepped([1.5; 3], lines, [0.5, 1.25, 2.25], 4.8);
    file["drawing"]["unit"] = json!(unit);
    for size in file["dimensions"].as_array_mut().unwrap() {
        size["unit"] = json!(unit);
        size["confirmed"] = json!(true);
    }
    if uneven {
        file["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
    }
    file
}
