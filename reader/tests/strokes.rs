//! Dashed lines and centre lines that a file holds as single strokes (#581): which are put together, and what has to stay. Each row is
//! tried level and upright. The traps are all in the thin pen, for only that pen is asked. Original code.

mod common;

use common::drawn::{length, round};
use common::strokes::{path, thin};
use common::text;
use pdf2sc_reader::Drawing;

/// The same content, turned by a quarter.
fn upright(content: &str) -> String {
    format!("q 0 1 -1 0 420 20 cm {content} Q\n")
}

/// How many thin lines stay, and the kinds of those that were put together: the same, level and upright.
fn kinds(content: &str) -> (usize, Vec<&'static str>) {
    let both = [content.into(), upright(content)].map(|content| {
        let (whole, rows) = thin(&content);
        (
            whole,
            rows.iter().map(|(dash, _)| *dash).collect::<Vec<_>>(),
        )
    });
    assert_eq!(both[0], both[1], "{content}");
    both.into_iter().next().unwrap()
}

/// All of it stays as it is drawn.
fn stays(content: &str) {
    let (whole, rows) = kinds(content);
    assert!(rows.is_empty() && whole > 2, "{whole} {rows:?}");
}

/// Strokes along a line, and the gap behind each.
fn strokes(x: f64, y: f64, long: &[f64], gap: f64) -> String {
    let mut at = x;
    let one = |long: &f64| {
        let from = at;
        at += long + gap;
        path(&[[from, y], [from + long, y]])
    };
    long.iter().map(one).collect()
}

/// Six times the same, each so far beside the one before.
fn six(step: f64, one: impl Fn(f64) -> String) -> String {
    (0..6).map(|i| one(100.0 + step * f64::from(i))).collect()
}

const FUSION: [f64; 5] = [5.8, 6.8, 6.8, 6.8, 5.8];

/// As Autodesk Fusion writes a hidden line: five strokes from edge to edge, the first and the last one shorter.
#[test]
fn strokes_from_edge_to_edge_are_one_hidden_line() {
    let edges = "1.02 w 100 190 45.6 30 re S 0.72 w\n";
    let (whole, rows) = thin(&format!("{edges}{}", strokes(100.0, 200.0, &FUSION, 3.4)));
    assert_eq!(whole, 0);
    let [("dash", [a, y, b, v])] = rows[..] else {
        panic!("{rows:?}");
    };
    let (low, high) = (a.min(b), a.max(b));
    assert!(
        (low - 100.0).abs() < 0.01 && (high - 145.6).abs() < 0.01 && y == v,
        "{rows:?}"
    );
}

#[test]
fn one_hidden_line_is_found_upright_and_aslant() {
    let row = strokes(100.0, 200.0, &FUSION, 3.4);
    assert_eq!(kinds(&row), (0, vec!["dash"]));
    let (whole, rows) = thin(&format!("q 0.8 0.6 -0.6 0.8 150 -50 cm {row} Q\n"));
    assert_eq!((whole, rows.len()), (0, 1));
}

/// A pattern can run out in a gap: the line ends at the outline behind it, as in a file with a dash pattern.
#[test]
fn a_pattern_that_runs_out_in_a_gap_ends_at_the_edge() {
    let edges = "1.02 w 97 190 60 30 re S 0.72 w\n";
    let row = strokes(100.0, 200.0, &[6.0; 6], 3.0);
    let (_, rows) = thin(&format!("{edges}{row}"));
    let [(_, [a, _, b, _])] = rows[..] else {
        panic!("{rows:?}");
    };
    assert!(
        (a.min(b) - 97.0).abs() < 0.01 && (a.max(b) - 151.0).abs() < 0.01,
        "{rows:?}"
    );
}

/// The hidden bore of a part with a collar: the edge of the collar stands in the second gap. Free gaps prove the line, and it goes on
/// in the same rhythm. With an edge in each gap nothing is proven.
#[test]
fn a_proven_line_goes_on_where_an_edge_crosses_it() {
    let row = strokes(100.0, 200.0, &[6.0; 8], 3.0);
    let edge = |x: f64| path(&[[x, 185.0], [x, 215.0]]);
    assert_eq!(kinds(&(row.clone() + &edge(117.0))), (1, vec!["dash"]));
    stays(
        &(row
            + &(0..7)
                .map(|i| edge(109.0 + 9.0 * f64::from(i)))
                .collect::<String>()),
    );
}

#[test]
fn long_and_short_strokes_are_a_centre_line() {
    assert_eq!(
        kinds(&strokes(100.0, 200.0, &[27.4, 6.3, 27.4], 6.3)),
        (0, vec!["chain"])
    );
}

/// A small cross in a circle, and a line on each of its four sides.
#[test]
fn a_centre_mark_is_two_centre_lines() {
    let one = [[170.0, 196.0], [203.0, 207.0], [214.0, 240.0]];
    let level = one.map(|[a, b]| path(&[[a, 200.0], [b, 200.0]])).concat();
    let cross = one
        .map(|[a, b]| path(&[[205.0, a - 5.0], [205.0, b - 5.0]]))
        .concat();
    let hole = format!("1.02 w {}0.72 w\n", round(205.0, 200.0, 25.0));
    assert_eq!(
        kinds(&format!("{hole}{level}{cross}")),
        (0, vec!["chain"; 2])
    );
}

/// Two centre lines on each other, one a little further on: between the strokes of one stand those of the other.
#[test]
fn what_has_a_line_in_its_gaps_is_no_hidden_line() {
    let two = strokes(100.0, 200.0, &[8.0; 5], 4.0) + &strokes(109.0, 200.0, &[2.0; 4], 10.0);
    let (_, rows) = kinds(&two);
    assert!(!rows.contains(&"dash"), "{rows:?}");
    // Another line lies along the row, from one dash to the next.
    let along = strokes(113.0, 200.0, &[7.0], 0.0);
    stays(&(strokes(100.0, 200.0, &[6.0; 4], 3.0) + &along));
}

/// The heavy pen draws outline, whatever it looks like.
#[test]
fn strokes_in_the_heavy_pen_stay() {
    let row = strokes(100.0, 200.0, &FUSION, 3.4);
    assert_eq!(kinds(&format!("1.02 w {row}")), (0, vec![]));
}

#[test]
fn uneven_strokes_or_gaps_and_two_strokes_stay() {
    stays(&strokes(100.0, 200.0, &[6.0, 9.0, 4.0, 7.5, 6.0], 3.0));
    stays(&(strokes(100.0, 200.0, &[6.0, 6.0], 3.0) + &strokes(122.0, 200.0, &[6.0, 6.0], 5.0)));
    stays(&(strokes(100.0, 200.0, &[6.0, 6.0], 3.0) + &strokes(100.0, 220.0, &[6.0, 6.0], 3.0)));
}

/// A hidden line can be too short to be proven. Half of the hidden lines would make another part: then all of them stay as they are.
#[test]
fn hidden_lines_stay_when_one_like_them_is_not_proven() {
    let proven = strokes(100.0, 200.0, &[6.0; 6], 3.0);
    let short = |y: f64| strokes(100.0, y, &[6.0, 2.2], 3.0);
    stays(&(proven.clone() + &short(215.0)));
    // Two strokes of another length say nothing about it, and a repeated length with a stub is proven too.
    let other = strokes(100.0, 215.0, &[11.0, 11.0], 3.0);
    assert_eq!(kinds(&(proven.clone() + &other)), (2, vec!["dash"]));
    let stub = strokes(100.0, 215.0, &[6.0, 6.0, 0.7], 3.0);
    assert_eq!(kinds(&(proven + &stub)), (0, vec!["dash"; 2]));
}

/// Teeth with upright sides: their tops are strokes of one length with even gaps.
#[test]
fn a_comb_stays() {
    stays(&six(10.0, |x| {
        path(&[
            [x, 200.0],
            [x, 215.0],
            [x + 6.0, 215.0],
            [x + 6.0, 200.0],
            [x + 10.0, 200.0],
        ])
    }));
    // Each side as a line of its own, and nothing at the bottom.
    stays(&six(10.0, |x| {
        let top = path(&[[x, 215.0], [x + 6.0, 215.0]]);
        top + &path(&[[x, 200.0], [x, 215.0]]) + &path(&[[x + 6.0, 200.0], [x + 6.0, 215.0]])
    }));
}

#[test]
fn a_rack_stays() {
    stays(&six(12.0, |x| {
        path(&[
            [x, 206.0],
            [x + 2.0, 212.0],
            [x + 7.0, 212.0],
            [x + 9.0, 206.0],
            [x + 12.0, 206.0],
        ])
    }));
}

/// The lands between slots that are upright, V-shaped or only as deep as a line is wide.
#[test]
fn lands_between_slots_stay() {
    for (deep, aslant) in [(8.0, 0.0), (4.0, 2.0), (1.0, 0.0), (1.0, 1.0)] {
        stays(&six(10.0, |x| {
            let (from, to) = (x + 6.0 + aslant, x + 10.0 - aslant);
            let bottom = 200.0 - deep;
            path(&[
                [x, 200.0],
                [x + 6.0, 200.0],
                [from, bottom],
                [to, bottom],
                [x + 10.0, 200.0],
            ])
        }));
    }
}

/// A section through a row of holes: what is left between them, with the sides of the holes.
#[test]
fn a_row_of_cut_holes_stays() {
    let plate = |x: f64| format!("{x} 200 7 14 re S\n");
    stays(&six(11.0, plate));
    // The edge of each hole behind the cut too.
    stays(&six(11.0, |x| {
        let behind = [200.0, 214.0].map(|y| path(&[[x + 7.0, y], [x + 11.0, y]]));
        plate(x) + &behind.concat()
    }));
}

#[test]
fn a_thread_drawn_in_detail_stays() {
    stays(&six(5.0, |x| {
        let low = path(&[
            [x, 200.0],
            [x + 2.5, 200.0],
            [x + 3.2, 197.0],
            [x + 4.3, 197.0],
            [x + 5.0, 200.0],
        ]);
        low + &path(&[[x + 2.5, 200.0], [x + 5.0, 230.0]])
    }));
}

/// Hatching, and hatching that a row of slots parts: its lines end at the slots.
#[test]
fn hatching_stays() {
    stays(
        &(0..30)
            .map(|i| f64::from(i) * 4.0 + 100.0)
            .map(|x| path(&[[x, 200.0], [x + 20.0, 220.0]]))
            .collect::<String>(),
    );
    let slots = six(9.0, |x| format!("{x} 190 6 40 re S\n"));
    let lines = (0..8).map(|i| {
        six(9.0, |x| {
            path(&[
                [x, 195.0 + 4.0 * f64::from(i)],
                [x + 6.0, 195.0 + 4.0 * f64::from(i)],
            ])
        })
    });
    stays(&(slots + &lines.collect::<String>()));
}

/// Sizes one behind the other: dimension lines with a space between them, those that their numbers part, and the extension lines that
/// leave a gap at each dimension line.
#[test]
fn a_chain_of_equal_sizes_stays() {
    stays(
        &(0..5)
            .map(|i| length("18", 60.0 + 40.0 * f64::from(i), 250.0, 36.0))
            .collect::<String>(),
    );
    let parted = |x: f64| {
        let halves =
            path(&[[x, 200.0], [x + 15.0, 200.0]]) + &path(&[[x + 30.0, 200.0], [x + 45.0, 200.0]]);
        halves + &text("18", x + 17.0, 196.5)
    };
    stays(
        &(0..5)
            .map(|i| parted(60.0 + 45.0 * f64::from(i)))
            .collect::<String>(),
    );
    let small = (0..4).map(|i| text("8", 115.2 + 22.0 * f64::from(i), 196.5));
    stays(&(strokes(100.0, 200.0, &[14.0; 5], 8.0) + &small.collect::<String>()));
    let extension = strokes(100.0, 200.0, &[14.0; 5], 3.0);
    let crossing = (0..4).map(|i| 115.5 + 17.0 * f64::from(i));
    let crossing = crossing.map(|x| path(&[[x, 150.0], [x, 240.0]]));
    stays(&(extension + &crossing.collect::<String>()));
    let arrow = |x: f64| format!("{x} 200 m {} 201 l {} 199 l f\n", x + 5.0, x + 5.0);
    stays(&(strokes(100.0, 200.0, &[14.0; 5], 3.0) + &six(17.0, arrow)));
}

/// Words whose letters are strokes: their bars lie on one line, as even as dashes. All of them stay. Only of the 7s it is not asked how
/// many: a row of digits can be read as a number, and its strokes are then no lines of the drawing (#492).
#[test]
fn letters_of_strokes_stay() {
    let letters: [&[&[[f64; 2]]]; 6] = [
        &[
            &[[0.0, 0.0], [0.0, 7.0]],
            &[[0.0, 7.0], [5.0, 7.0]],
            &[[0.0, 3.5], [5.0, 3.5]],
            &[[0.0, 0.0], [5.0, 0.0]],
        ],
        &[&[[0.0, 7.0], [5.0, 7.0]], &[[2.5, 7.0], [2.5, 0.0]]],
        &[
            &[[0.0, 0.0], [0.0, 7.0]],
            &[[0.0, 3.5], [5.0, 3.5]],
            &[[5.0, 0.0], [5.0, 7.0]],
        ],
        &[&[[0.0, 7.0], [5.0, 7.0], [0.0, 0.0], [5.0, 0.0]]],
        &[&[[0.0, 7.0], [0.0, 0.0], [5.0, 0.0]]],
        &[&[[0.0, 7.0], [5.0, 7.0], [2.0, 0.0]]],
    ];
    for (n, letter) in letters.iter().enumerate() {
        let at = |x: f64| {
            let moved = |line: &&[[f64; 2]]| {
                path(
                    &line
                        .iter()
                        .map(|[u, v]| [x + u, 200.0 + v])
                        .collect::<Vec<_>>(),
                )
            };
            letter.iter().map(moved).collect()
        };
        let word = six(7.5, at);
        if n < 5 {
            stays(&word);
        }
        for content in [upright(&word), word] {
            let (_, rows) = thin(&content);
            assert!(rows.is_empty(), "{content} {rows:?}");
        }
    }
}

/// Each hidden line of the plate by CADCraft, and its centre lines. Only the lines of the sizes stay.
#[test]
fn the_plate_by_cadcraft_has_hidden_lines() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/cadcraft/plain-usual.pdf"
    );
    let page = Drawing::open(std::fs::read(file).unwrap())
        .unwrap()
        .read(0)
        .unwrap();
    let kinds = page.linework(None).unwrap();
    let many = |dash: &str| {
        kinds
            .iter()
            .filter(|k| k.dash == dash)
            .map(|k| k.lines.len())
            .sum::<usize>()
    };
    assert!(
        many("dash") >= 2 && many("chain") >= 2,
        "{} {}",
        many("dash"),
        many("chain")
    );
}

/// Nearly as many strokes as a page may have, crowded and with some room: neither takes long.
#[test]
fn a_page_full_of_strokes_ends() {
    for (many, step, gap) in [(38, 5.0, 0.9), (8, 24.0, 2.5)] {
        let rows = (0..many).map(|i| strokes(21.0, 125.0 + step * f64::from(i), &[1.0; 110], gap));
        let begin = std::time::Instant::now();
        thin(&rows.collect::<String>());
        assert!(begin.elapsed().as_secs() < 20, "{:?}", begin.elapsed());
    }
}
