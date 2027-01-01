//! Pictures in colors whose lines all have one width (#361): the color of each line comes from the picture, the lines of the sizes are
//! known by their form, also when all is black, and a number that stands aslant is read from the right side. Each is a PNG, and a
//! JPEG of middling quality. They are made up: tests/made-pictures. Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Kind, Unit};
use std::path::Path;

/// Points: a shorter line is a stroke of a letter or a piece of a dash.
const LONG: f64 = 12.0;

const PLATE: [(Kind, f64); 3] = [
    (Kind::Length, 86.0),
    (Kind::Length, 60.0),
    (Kind::Diameter, 24.0),
];

fn bracket() -> Vec<(Kind, f64)> {
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    truth
}

fn read(name: &str) -> Page {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/made-pictures");
    let bytes = std::fs::read(path.join(name)).unwrap();
    Shot::open(&bytes).unwrap().read().unwrap()
}

/// How many of these sizes were read, and which ones are wrong without a doubt.
fn judged(page: &Page, truth: &[(Kind, f64)]) -> (usize, Vec<f64>) {
    let mut left = truth.to_vec();
    let mut wrong = Vec::new();
    for size in page.sizes_in(Some(Unit::Mm)).unwrap().sizes {
        let Some(value) = size.value else { continue };
        let same = |t: &(Kind, f64)| t.0 == size.kind && (t.1 - value).abs() < 1e-6;
        match left.iter().position(same) {
            Some(at) => drop(left.remove(at)),
            None if size.doubts.is_empty() => wrong.push(value),
            None => {}
        }
    }
    (truth.len() - left.len(), wrong)
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Hue {
    Black,
    Blue,
    Red,
    Green,
    Other,
}

struct Line {
    hue: Option<Hue>,
    /// None: an edge. Else: is it sure to belong to a size?
    of_size: Option<bool>,
}

fn hue([r, g, b]: [u8; 3]) -> Hue {
    match [r, g, b].map(|n| n > 128) {
        [false, false, false] => Hue::Black,
        [false, _, true] => Hue::Blue,
        [true, false, false] => Hue::Red,
        [false, true, false] => Hue::Green,
        _ => Hue::Other,
    }
}

/// The whole lines that are longer than a letter.
fn lines(page: &Page) -> Vec<Line> {
    let taken = page.of_sizes().lines;
    let all = page.lines.iter().enumerate();
    let all = all.filter_map(|(i, (ends, pen))| {
        let pen = pen.as_ref().filter(|p| p.dash == "none")?;
        let long = (ends[0][0] - ends[1][0]).hypot(ends[0][1] - ends[1][1]);
        (long >= LONG).then(|| Line {
            hue: pen.color.map(hue),
            of_size: taken.iter().find(|t| t.0 == i).map(|t| t.1),
        })
    });
    all.collect()
}

/// How many long lines are edges, and how many are sure to belong to a size.
fn split(all: &[Line], which: impl Fn(&Line) -> bool) -> (usize, usize) {
    let its = || all.iter().filter(|l| which(l));
    let sure = its().filter(|l| l.of_size == Some(true)).count();
    (its().filter(|l| l.of_size.is_none()).count(), sure)
}

fn has(line: &Line, hue: Hue) -> bool {
    line.hue == Some(hue)
}

/// Both files of a picture of the bracket: at least so many of its 12 sizes are right, and none is wrong without a doubt.
fn brackets(name: &str, least: [usize; 2]) -> [Vec<Line>; 2] {
    let one = |(end, least): (&str, usize)| {
        let page = read(&format!("{name}.{end}"));
        let (right, wrong) = judged(&page, &bracket());
        assert!(
            right >= least && wrong.is_empty(),
            "{name}.{end}: {right} right, wrong {wrong:?}"
        );
        lines(&page)
    };
    [("png", least[0]), ("jpg", least[1])].map(one)
}

#[test]
fn colored_sizes_on_thin_black_edges() {
    for all in brackets("bracket-coloured-sizes-1", [11, 9]) {
        // The frame and the title block are among the black ones.
        assert_eq!(split(&all, |l| has(l, Hue::Black)), (31, 0));
        assert_eq!(split(&all, |l| has(l, Hue::Green)), (0, 29));
    }
}

#[test]
fn black_sizes_on_colored_edges() {
    for all in brackets("bracket-coloured-edges-1", [10, 11]) {
        assert_eq!(split(&all, |l| has(l, Hue::Red)), (16, 0));
        assert_eq!(split(&all, |l| has(l, Hue::Black)).1, 36);
    }
}

/// The same sheet as the one with the colored sizes: the form alone finds the same lines. Its frame has a wider pen than the part.
#[test]
fn sizes_and_edges_in_one_color() {
    for all in brackets("bracket-one-colour-1", [12, 11]) {
        assert_eq!(split(&all, |l| has(l, Hue::Blue)), (16, 29));
        assert_eq!(split(&all, |l| has(l, Hue::Black)), (15, 0));
    }
}

/// The stamp crosses two edges, and one end of it looks like an arrow head on an edge. That edge is in doubt at most.
#[test]
fn a_red_stamp_over_a_view_takes_no_edge_and_is_none() {
    for all in brackets("bracket-red-stamp-1", [12, 11]) {
        assert_eq!(split(&all, |l| has(l, Hue::Blue)), (0, 36));
        let (edges, sure) = split(&all, |l| has(l, Hue::Black));
        assert!(edges >= 35 && sure == 0, "{edges} edges, {sure} went");
        assert_eq!(split(&all, |l| has(l, Hue::Red)).0, 0);
    }
}

/// `60` that stands turned is a clean `09` from the other side, and `86` is `98`.
#[test]
fn numbers_on_a_part_that_stands_aslant() {
    for name in ["plate-aslant-30", "plate-aslant-black--25"] {
        for end in ["png", "jpg"] {
            let page = read(&format!("{name}.{end}"));
            assert_eq!(judged(&page, &PLATE), (3, Vec::new()), "{name}.{end}");
            assert_eq!(split(&lines(&page), |_| true), (4, 8), "{name}.{end}");
        }
    }
}

/// A pale blue watermark is taken out of the grey of a picture and not out of its colors: the black lines over it are not blue then,
/// and none of them is cut in two where it begins.
#[test]
fn under_a_watermark_no_line_has_a_color() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/made-pictures");
    let shot = Shot::open(&std::fs::read(path.join("bracket-watermark-3.png")).unwrap()).unwrap();
    let ([w, h], grey) = shot.picture();
    let blue = |g: &u8| match 255 - u32::from(*g) {
        pale @ 0..110 => [pale * 13 / 10, pale * 9 / 10, pale / 5].map(|v| 255 - v as u8),
        _ => [*g; 3],
    };
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    let pixels: Vec<u8> = grey.iter().flat_map(blue).collect();
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    let page = Shot::open(&out).unwrap().read().unwrap();
    assert!(page.washed && !page.by_color);
    let pens = page.lines.iter().filter_map(|(_, pen)| pen.as_ref());
    assert!(pens.clone().count() > 100 && pens.clone().all(|p| p.color.is_none()));
}
