//! Which size is probably the wrong one, and a chain that adds up only as after rounding (#301). Hundreds of wrong sizes by rule are
//! in importer/src/sane. Provenance: original code.

mod common;

use common::stepped::{chains, rounded, stepped};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::build::sane::{odd, why};
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};

const LAST: usize = 2;
const TOTAL: usize = 3;
const DEEP: usize = 5;

/// Three steps with a total, seen from the front and from above, 3 points for a mm.
fn steps(wide: [f64; 3], total: f64) -> Value {
    drawn(wide, wide, total)
}

/// The same with other lengths on the paper than the numbers say, in mm. The last one goes to the end.
fn drawn(wide: [f64; 3], lines: [f64; 3], total: f64) -> Value {
    stepped(wide, lines, [12.0, 26.0, 45.0], total)
}

fn file(mut from: Value) -> File {
    for size in from["dimensions"].as_array_mut().unwrap() {
        size["confirmed"] = json!(true);
    }
    let Ok(file) = read(from.to_string().as_bytes()) else {
        panic!("the file is refused")
    };
    file
}

fn with(i: usize, value: f64) -> Value {
    let mut out = steps([20.0, 30.0, 50.0], 100.0);
    out["dimensions"][i]["value"] = json!(value);
    out["dimensions"][i]["text"] = json!(value.to_string());
    out
}

#[test]
fn the_size_that_does_not_fit_is_named_with_what_its_line_says() {
    assert_eq!(why(&file(steps([20.0, 30.0, 50.0], 100.0))), "");
    let chain = why(&file(with(LAST, 80.0)));
    let says = "{2} does not fit: its line and the chain of the others say 50 mm";
    assert_eq!(chain, says);
    let point = why(&file(with(DEEP, 160.0)));
    assert!(point.starts_with("{5} does not fit: by the scale of the others its line says 16 mm"));
    assert!(
        point.contains("the decimal point may be missing"),
        "{point}"
    );
    let unit = why(&file(with(DEEP, 0.63)));
    assert!(unit.contains("in another unit"), "{unit}");
}

#[test]
fn a_sheet_that_is_not_to_scale_blames_nobody() {
    let mut drawing = with(LAST, 80.0);
    drawing["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
    assert!(odd(&file(drawing)).is_empty());
}

#[test]
fn two_sizes_with_a_scale_of_their_own_are_a_detail() {
    let mut drawing = with(DEEP, 16.0 / 4.0);
    drawing["dimensions"][4]["value"] = json!(12.0 / 4.0);
    drawing["dimensions"][4]["text"] = json!("3");
    assert!(odd(&file(drawing)).is_empty());
}

/// The marks of a part, by the number of the size.
fn marks(from: Value) -> Vec<(usize, String)> {
    let made = plan(&file(from)).unwrap_or_else(|w| panic!("{}: {}", w.rule, w.about));
    let mut out = made.rounded;
    out.sort();
    out
}

/// The total has a mark, and so has the size that takes up the difference, with both of its lengths (#431).
#[test]
fn a_rounded_chain_gives_a_part_that_goes_by_its_total() {
    let from = steps([33.33, 33.33, 33.33], 100.0);
    let made = plan(&file(from.clone())).expect("a part");
    let [(LAST, member), (TOTAL, total)] = &marks(from)[..] else {
        panic!("{:?}", made.rounded)
    };
    assert!(total.contains("differ by 0.01 mm, as after rounding: the part goes by {3}"));
    assert!(made.assumed.contains(total) && !made.assumed.contains(member));
    assert!(
        member.contains("the sheet says {2}, and it is 33.34 mm on the part"),
        "{member}"
    );
}

#[test]
fn the_member_that_takes_up_the_difference_says_how_long_it_is() {
    for (unit, sign) in [("mm", "mm"), ("inch", "in")] {
        for uneven in [false, true] {
            let all = marks(rounded(unit, uneven));
            let sizes: Vec<usize> = all.iter().map(|m| m.0).collect();
            assert_eq!(sizes, [LAST, TOTAL], "{unit} {uneven}: {all:?}");
            let says = format!("the sheet says {{2}}, and it is 1.8 {sign} on the part");
            assert!(all[0].1.contains(&says), "{unit} {uneven}: {}", all[0].1);
        }
    }
}

/// Eight chains are the most that are set right, and each has both of its marks. With one more there is no part (#431).
#[test]
fn each_of_eight_rounded_chains_has_its_marks() {
    for many in [1, 7, 8] {
        let all = marks(chains(many));
        let sizes: Vec<usize> = all.iter().map(|m| m.0).collect();
        let members = (0..many).map(|k| 3 * k + LAST);
        let both: Vec<usize> = members.chain(3 * many..4 * many).collect();
        assert_eq!(sizes, both, "{many} chains");
        for (i, text) in &all[..many] {
            let says = format!("the sheet says {{{i}}}, and it is 1.8 mm on the part");
            assert!(text.contains(&says), "{many} chains: {text}");
        }
    }
}

#[test]
fn more_than_eight_rounded_chains_are_a_question() {
    for many in [9, 10] {
        is_question(chains(many), "more than eight chains");
    }
}

/// 20.1 + 30.1 = 50.4, and that total follows from 49.8 on 100: it is 50.2 in the end, so 30.1 is built as the sheet says it.
#[test]
fn a_chain_in_a_chain_says_what_is_built_in_the_end() {
    let wide = [20.1, 30.1, 49.8];
    let mut from = stepped(wide, wide, [12.0, 26.0, 45.0], 100.0);
    let ends = [[100.0, 490.0], [250.6, 490.0]];
    let both = common::size(&mut from, "length", 50.4, &ends, None);
    let all = marks(from);
    assert!(all.iter().all(|m| m.0 != 1), "{all:#?}");
    let says = format!("the sheet says {{{both}}}, and it is 50.2 mm on the part");
    let is = |m: &(usize, String)| m.0 == both && m.1.contains(&says);
    assert!(all.iter().any(is), "{all:#?}");
}

/// 10.2 and 4.9 overlap by 0.1 on 14.9: the sum says nothing about the one that follows. It has its mark, and no wrong number.
#[test]
fn of_sizes_that_overlap_no_wrong_length_is_named() {
    let by = 300.0 / 14.9;
    let long = [(10.2, 0.0, 10.1), (4.9, 10.0, 14.9), (0.1, 10.0, 10.1)];
    for order in [[0, 1, 2], [0, 2, 1]] {
        let mut from = stepped([10.0, 0.1, 4.8], [10.0, 0.1, 4.8], [2.0, 3.0, 4.5], 14.9);
        for (k, i) in order.into_iter().enumerate() {
            let (value, a, b) = long[i];
            let ends = [a, b].map(|mm| [100.0 + by * mm, 480.0]);
            let new = json!({"value": value, "text": value.to_string(), "points": ends});
            common::set(&mut from["dimensions"][k], new);
        }
        let all = marks(from);
        let [(LAST, member), (TOTAL, _)] = &all[..] else {
            panic!("{all:?}")
        };
        let says = "the sheet says {2}, and on the part it is as long as the others leave it";
        assert!(member.contains(says), "{member}");
    }
}

/// The limit follows the decimals that stand there, up to it and not beyond.
#[test]
fn one_of_the_last_decimal_for_each_member_is_rounding() {
    for (wide, by) in [
        ([33.4, 33.4, 33.4], "0.2"),
        ([33.5, 33.4, 33.4], "0.3"),
        ([33.34, 33.34, 33.35], "0.03"),
        ([50.0, 30.0, 20.1], "0.1"),
    ] {
        let made =
            plan(&file(steps(wide, 100.0))).unwrap_or_else(|w| panic!("{wide:?}: {}", w.about));
        assert_eq!(made.rounded.len(), 2, "{wide:?}");
        let text = &made.rounded[0].1;
        assert!(
            text.contains(&format!("differ by {by} mm, as after rounding")),
            "{text}"
        );
    }
}

#[test]
fn what_no_rounding_explains_is_still_a_question() {
    // More than one of the last decimal for each member is no rounding.
    for wide in [
        [33.5, 33.5, 33.4],
        [33.31, 33.32, 33.33],
        [50.0, 30.0, 20.4],
    ] {
        let why = plan(&file(steps(wide, 100.0))).err().expect("no part");
        assert!(why.rule.starts_with("sizes that"), "{}", why.rule);
    }
}

const THIRD: f64 = 100.0 / 3.0;

fn is_question(from: Value, what: &str) {
    let why = plan(&file(from)).err().expect(what);
    assert!(why.rule.starts_with("sizes that"), "{what}: {}", why.rule);
}

/// 3 x 33 = 100, drawn evenly: the total counts, and each size of the chain has a mark.
#[test]
fn whole_numbers_share_what_lacks() {
    for (wide, total) in [([33.0; 3], 100.0), ([33.0, 33.0, 33.4], 100.0)] {
        let lines = if wide[2] == 33.0 {
            [THIRD; 3]
        } else {
            [33.29, 33.29, 33.42]
        };
        let made = plan(&file(drawn(wide, lines, total)));
        let made = made.unwrap_or_else(|w| panic!("{wide:?}: {}", w.about));
        let mut marked: Vec<usize> = made.rounded.iter().map(|r| r.0).collect();
        marked.sort_unstable();
        assert_eq!(marked, [0, 1, LAST, TOTAL]);
        let text = &made.rounded[0].1;
        assert!(
            text.ends_with("the part goes by {3}, and the others share what lacks"),
            "{text}"
        );
        let told = made.assumed.iter().filter(|a| *a == text).count();
        assert_eq!(told, 1);
    }
}

#[test]
fn whole_numbers_that_the_lines_contradict_are_a_question() {
    is_question(steps([33.0; 3], 100.0), "one is drawn as 34");
    let longer = drawn([33.0; 3], [31.0, 31.0, 38.0], 100.0);
    is_question(longer, "one is drawn clearly longer");
    let misread = drawn([33.0, 38.0, 33.0], [THIRD; 3], 100.0);
    is_question(misread, "38 for 33");
    is_question(drawn([33.0; 3], [34.0; 3], 102.0), "102");
    // 99 is right, and the heights say so too.
    let mut total = steps([33.0; 3], 99.0);
    (
        total["dimensions"][TOTAL]["value"],
        total["dimensions"][TOTAL]["text"],
    ) = (json!(100.0), json!("100"));
    is_question(total, "100 for 99");
}

#[test]
fn whole_numbers_without_lines_that_can_say_so_are_a_question() {
    let mut picture = drawn([33.0; 3], [THIRD; 3], 100.0);
    picture["drawing"]["lines"] = Value::Null;
    assert!(plan(&file(picture)).is_err());
}

/// Marks of a length that are not quite level are still those of a length across (#301).
#[test]
fn marks_a_little_off_do_not_hide_the_outlines() {
    let mut drawing = steps([20.0, 30.0, 50.0], 100.0);
    for size in drawing["dimensions"].as_array_mut().unwrap() {
        for (k, by) in [(0, 0.09), (1, -0.1)] {
            let at = size["points"][1][k].as_f64().unwrap();
            size["points"][1][k] = json!(at + by);
        }
    }
    assert!(plan(&file(drawing)).is_ok());
}
