//! Made-up pictures with the troubles that keep the lines of real pictures from being found (#163): arrow heads that are slim and
//! soft on a heavy line, dots in place of arrow heads, heads as wide as a right angle, a watermark, worn heads, and a sheet with far more strokes than a drawing has. The sheets are tests/made-pictures and
//! tests/pictures. Original code.

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Topic, Unit, Why};
use pdf2sc_reader::{Page, Refusal};
use std::path::Path;

fn file(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    std::fs::read(path.join(name)).unwrap()
}

fn read(bytes: &[u8]) -> Page {
    Shot::open(bytes).unwrap().read().unwrap()
}

/// How many of these sizes are among those that were read, each once; and how many read sizes are none of them.
fn judged(sizes: &[Size], truth: &[(Kind, f64)]) -> (usize, usize) {
    let mut left = truth.to_vec();
    let mut wrong = 0;
    for size in sizes {
        let Some(value) = size.value else {
            continue;
        };
        let same = |t: &(Kind, f64)| t.0 == size.kind && (t.1 - value).abs() < 1e-6;
        match left.iter().position(same) {
            Some(at) => {
                left.remove(at);
            }
            None => wrong += 1,
        }
    }
    (truth.len() - left.len(), wrong)
}

/// `python3 -I tests/sheets/make.py bracket slim-heads --seed 3`: a small, soft picture of the screen, whose dimension lines are
/// nearly as heavy as the edges and whose arrow heads are short and slim. In black and white such a head is a flat bump on its
/// line. The grey of the picture shows it, and each size that ends at such a head says so.
#[test]
fn slim_soft_arrow_heads_are_found_and_said() {
    let page = read(&file("made-pictures/bracket-slim-heads-3.png"));
    // The heads that touch a line and are only blurred at their tip are found in the ink (scan/blunt.rs) and are not among these.
    assert!(page.faint_heads.len() >= 4, "{}", page.faint_heads.len());
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    // Without the heads that only the grey shows: 9 of the 12.
    assert!(right >= 12 && wrong == 0, "{right} right, {wrong} wrong");
    let said = |s: &&Size| s.doubts.contains(&Doubt::FaintHead);
    assert!(sizes.iter().filter(said).count() >= 4);
    // The sizes that the ink alone gives say nothing of it.
    assert!(sizes.iter().any(|s| !said(&s)));
}

/// `python3 -I tests/sheets/make.py bracket dots --seed 2`: a clean picture of the screen whose dimension lines end in small
/// filled rounds. The rules for the sizes know such a dot from a PDF; the picture gave none, so no size found its line (1 of the 12
/// was right, a diameter by its sign).
#[test]
fn dots_at_the_ends_of_dimension_lines_are_found() {
    let page = read(&file("made-pictures/bracket-dots-2.png"));
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right >= 10 && wrong == 0, "{right} right, {wrong} wrong");
    // Each length has its two ends.
    let lengths = sizes.iter().filter(|s| s.kind == Kind::Length);
    assert!(lengths.filter(|s| s.points.len() == 2).count() >= 9);
}

/// `python3 -I tests/sheets/make.py bracket wide-heads --seed 5`: short, filled arrow heads of nearly 90 degrees. They were taken for
/// the corners where two lines meet, and no length found its line (2 of the 12 were right, both by their sign Ø). What the thinning
/// makes of such a head before the number 8 looks like an Ø: that is no line.
#[test]
fn heads_of_ninety_degrees_are_found() {
    let page = read(&file("made-pictures/bracket-wide-heads-5.png"));
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right == 12 && wrong == 0, "{right} right, {wrong} wrong");
}

/// `python3 -I tests/sheets/make.py bracket watermark --seed 3`: large, pale words lie under the whole drawing. Lines and numbers
/// over them hung together with them (1 of the 12 sizes was right, and two were wrong with a mark).
#[test]
fn a_drawing_over_a_watermark_is_read_as_without_it() {
    let page = read(&file("made-pictures/bracket-watermark-3.png"));
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right == 12 && wrong == 0, "{right} right, {wrong} wrong");
}

/// `python3 -I tests/sheets/make.py bracket worn-heads --seed 4`: one of the two heads of each size is worn to a lump. No length found
/// its line (2 of the 12 were right, both by their sign Ø). The clear head shows what the other one was, and the size says so.
#[test]
fn a_worn_head_is_found_by_the_clear_one_and_said() {
    let page = read(&file("made-pictures/bracket-worn-heads-4.png"));
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right >= 10 && wrong == 0, "{right} right, {wrong} wrong");
    for size in sizes.iter().filter(|s| s.kind == Kind::Length) {
        assert!(size.doubts.contains(&Doubt::FaintHead), "{size:?}");
    }
}

/// `python3 -I tests/sheets/make.py shaft watermark --seed 2`: the sizes are twice as high as the letters of the title block, so each 1
/// of them is as long as a line and is lost before the letters are read. Ø1.500 was Ø.500 without a word.
#[test]
fn a_one_that_was_taken_for_a_line_leaves_a_doubt() {
    let page = read(&file("made-pictures/shaft-watermark-2.png"));
    let sizes = page.sizes_in(Some(Unit::Inch)).unwrap().sizes;
    let right = [0.875, 1.25, 1.125, 4.5, 1.5, 0.75];
    let is_right = |s: &&Size| s.value.is_some_and(|v| right.contains(&v));
    let wrong: Vec<&Size> = sizes.iter().filter(|s| !is_right(s)).collect();
    for size in &wrong {
        let own = size.doubts.iter().filter(|d| **d != Doubt::Picture);
        assert!(own.count() > 0, "{size:?}");
    }
    assert!(sizes.len() - wrong.len() >= 3, "{sizes:?}");
}

/// A picture in grey of these pixels.
fn png(w: usize, h: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

/// The made-up plate in the middle of a larger sheet that is full of slanted strokes, longer than a letter: as many pieces of lines as
/// a sheet has that is full of notes nobody reads, or of dust.
fn crowded() -> Vec<u8> {
    crowded_with(2500, None)
}

/// The same on a sheet of this height. With `outline`, the plate stands at the lower edge, and above it is a rectangle of heavy
/// lines, as wide and as high as more than half of the sheet: the outline of another, large part, [left, top, right, bottom].
fn crowded_with(h: usize, outline: Option<[usize; 4]>) -> Vec<u8> {
    let plate = Shot::open(&file("pictures/plate.png")).unwrap();
    let ([pw, ph], grey) = plate.picture();
    let w = 3200;
    let (x0, y0) = match outline {
        Some(_) => ((w - pw) / 2, h - ph - 20),
        None => ((w - pw) / 2, (h - ph) / 2),
    };
    let mut all = vec![255_u8; w * h];
    for y in 0..ph {
        let row = &grey[y * pw..(y + 1) * pw];
        all[(y0 + y) * w + x0..(y0 + y) * w + x0 + pw].copy_from_slice(row);
    }
    let [left, top, right, bottom] = outline.unwrap_or([0; 4]);
    for k in 0..3 * usize::from(outline.is_some()) {
        for x in left..=right {
            all[(top + k) * w + x] = 0;
            all[(bottom - k) * w + x] = 0;
        }
        for y in top..=bottom {
            all[y * w + left + k] = 0;
            all[y * w + right - k] = 0;
        }
    }
    // No stroke touches the outline.
    let at_outline = |x: usize, y: usize, long: usize| {
        let near = |v: usize, side: usize| v + long + 12 > side && v < side + 12;
        let across = x + long + 12 > left && x < right + 12 && (near(y, top) || near(y, bottom));
        let along = y + long + 12 > top && y < bottom + 12 && (near(x, left) || near(x, right));
        outline.is_some() && (across || along)
    };
    let long = 28;
    let (mut strokes, mut y) = (0, 20);
    while y < h - 20 - long {
        let mut x = 20;
        while x < w - 20 - long {
            let beside = x + long + 40 > x0 && x < x0 + pw + 40;
            if !(beside && y + long + 40 > y0 && y < y0 + ph + 40) && !at_outline(x, y, long) {
                let up = (x / 36 + y / 24) % 2 == 1;
                for k in 0..=long {
                    let row = if up { y + long - k } else { y + k };
                    all[row * w + x + k] = 0;
                    all[row * w + x + k + 1] = 0;
                }
                strokes += 1;
            }
            x += 36;
        }
        y += 24;
    }
    assert!(strokes > 6000, "{strokes}");
    png(w, h, &all)
}

/// The made-up plate inside of the frame of a sheet, and around the frame the edge of a film: level streaks, each longer than the
/// short lines of the drawing, and more of them than are followed. Among them stands a number, the 100 of the plate once more.
fn in_a_dirty_margin() -> Vec<u8> {
    let plate = Shot::open(&file("pictures/plate.png")).unwrap();
    let ([pw, ph], grey) = plate.picture();
    let (w, h) = (3600, 2800);
    let (x0, y0) = ((w - pw) / 2, (h - ph) / 2);
    let mut all = vec![255_u8; w * h];
    for y in 0..ph {
        let row = &grey[y * pw..(y + 1) * pw];
        all[(y0 + y) * w + x0..(y0 + y) * w + x0 + pw].copy_from_slice(row);
    }
    // The frame, three pixels heavy.
    let (left, top, right, bottom) = (x0 - 170, y0 - 190, x0 + pw + 170, y0 + ph + 190);
    for k in 0..3 {
        for x in left..=right {
            all[(top + k) * w + x] = 0;
            all[(bottom - k) * w + x] = 0;
        }
        for y in top..=bottom {
            all[y * w + left + k] = 0;
            all[y * w + right - k] = 0;
        }
    }
    let long = 100;
    let (mut streaks, mut y) = (0, 12);
    while y < h - 12 {
        let mut x = 12 + (y / 8 % 3) * 40;
        while x + long < w - 12 {
            let beside = x + long + 30 > left && x < right + 30;
            let at_number = x + long > 360 && x < 600 && y > 360 && y < 500;
            if !(beside && y + 30 > top && y < bottom + 30) && !at_number {
                for k in 0..long {
                    all[y * w + x + k] = 0;
                    all[(y + 1) * w + x + k] = 0;
                }
                streaks += 1;
            }
            x += long + 10;
        }
        y += 8;
    }
    assert!(streaks > 6000, "{streaks}");
    let page = plate.read().unwrap();
    let number = page.texts.iter().find(|t| t.text == "100").unwrap();
    let k = pw as f64 / page.width;
    let [x, y, wide, high] =
        [number.at[0], number.at[1], number.width, number.height].map(|v| (v * k) as usize);
    for j in 0..high + 4 {
        let from = (y + 2 - high + j) * pw + x - 3;
        let to = (400 + j) * w + 400;
        all[to..to + wide + 6].copy_from_slice(&grey[from..from + wide + 6]);
    }
    png(w, h, &all)
}

/// What lies outside of the frame of a sheet is no drawing. Of too many pieces it goes first, however long it is: the longest alone
/// were the streaks, and the short lines of the drawing went (3 of the 7 lengths were found). Now the sheet gives what it gives
/// without the streaks: 6, as the letters of so large a picture are small and one number is not read. The page says that pieces
/// were left out.
#[test]
fn the_margin_outside_of_the_frame_goes_before_the_drawing() {
    let page = read(&in_a_dirty_margin());
    assert!(page.lines_left > 6000, "{}", page.lines_left);
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [8.0, 60.0, 30.0, 15.0, 15.0, 70.0, 100.0];
    let truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right >= 6 && wrong == 0, "{right} right, {wrong} wrong");
    for size in &sizes {
        assert!(size.doubts.contains(&Doubt::LinesLeft), "{size:?}");
    }
    // A text out there is in no size, and the person hears of it.
    let got = page.sizes_in(Some(Unit::Mm)).unwrap();
    let said = page.asides(&got);
    let notes = said.iter().find(|a| a.topic == Topic::Notes);
    let each = &notes.expect("it is said").each;
    let number = ["100".to_string(), Why::Outside.said().to_string()];
    assert!(each.contains(&number), "{each:?}");
}

/// With far more strokes, which cross each other, it would take longer than the plugin has: there the picture is refused, and before
/// its letters are looked at.
#[test]
fn a_picture_with_far_too_many_strokes_is_refused() {
    let plate = Shot::open(&file("pictures/plate.png")).unwrap();
    let ([w, h], grey) = plate.picture();
    let (wide, high) = (3 * w, 3 * h);
    let mut all = vec![255_u8; wide * high];
    for (y, row) in grey.chunks(w).enumerate() {
        all[y * wide..y * wide + w].copy_from_slice(row);
    }
    // Slanted strokes beside the plate, each at a place of its own: a row of numbers that repeats only after a long time.
    let (mut n, long) = (339_usize, 60);
    let mut next = |most: usize| {
        n = (n * 1_103_515_245 + 12_345) % (1 << 31);
        (n >> 8) % most
    };
    for _ in 0..wide * high / 1_000 {
        let (x, y) = (next(wide - long - 2), next(high - long - 2));
        if x < w + 20 && y < h + 20 {
            continue;
        }
        let up = next(2) == 1;
        for k in 0..long {
            let row = if up { y + long - k } else { y + k };
            all[row * wide + x + k] = 0;
            all[row * wide + x + k + 1] = 0;
        }
    }
    let refused = Shot::open(&png(wide, high, &all)).unwrap().read();
    assert_eq!(refused.err(), Some(Refusal::FullPicture));
}

/// A large rectangle on a crowded sheet is not its frame when the texts stand outside of it: it was taken for the frame, and the
/// drawing below it went with the margin (no size was read).
#[test]
fn a_large_outline_with_the_texts_outside_is_no_frame() {
    let page = read(&crowded_with(2800, Some([20, 20, 1820, 1570])));
    assert!(page.lines_left > 300, "{}", page.lines_left);
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [8.0, 60.0, 30.0, 15.0, 15.0, 70.0, 100.0];
    let truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right >= 6 && wrong == 0, "{right} right, {wrong} wrong");
}

/// Such a sheet was refused as a whole. Now its longest lines are taken, which are the drawing, and each size says that the
/// shortest were left out.
#[test]
fn of_too_many_strokes_the_longest_are_read_and_the_rest_is_said() {
    let plain = read(&file("pictures/plate.png"));
    assert_eq!(plain.lines_left, 0);
    let page = read(&crowded());
    assert!(page.lines_left > 300, "{}", page.lines_left);
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [8.0, 60.0, 30.0, 15.0, 15.0, 70.0, 100.0];
    let truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right == 7 && wrong == 0, "{right} right, {wrong} wrong");
    for size in &sizes {
        assert!(size.doubts.contains(&Doubt::LinesLeft), "{size:?}");
    }
    // The page says it once for all of it: a number that was not read at all has no size that could say it.
    let got = page.sizes_in(Some(Unit::Mm)).unwrap();
    let said = page.asides(&got);
    let crowded = said.iter().find(|a| a.topic == Topic::Crowded);
    let text = &crowded.expect("the page says it").text;
    assert!(
        text.contains("were left out") && text.ends_with("compare the sizes with the drawing."),
        "{text}"
    );
    assert_eq!(said[0].topic, Topic::Crowded, "it comes first");
    let got = plain.sizes_in(Some(Unit::Mm)).unwrap();
    let said = plain.asides(&got);
    assert!(said.iter().all(|a| a.topic != Topic::Crowded));
    let on_plain = plain.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    assert!(
        on_plain
            .iter()
            .all(|s| !s.doubts.contains(&Doubt::LinesLeft))
    );
}
