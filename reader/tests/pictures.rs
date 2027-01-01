//! Picture files as a person has them, and as somebody makes them who wants to do harm. The drawing is tests/pictures. Original code.

use pdf2sc_reader::scan::{Format, Shot, format_of};
use pdf2sc_reader::sizes::{Doubt, Unit};
use pdf2sc_reader::{Page, Refusal};
use std::path::Path;

fn file(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/pictures");
    std::fs::read(path.join(name)).unwrap()
}

fn read(bytes: &[u8]) -> Result<Page, Refusal> {
    Shot::open(bytes)?.read()
}

fn refusal(bytes: &[u8]) -> Refusal {
    read(bytes).map(|_| ()).unwrap_err()
}

/// A picture in grey, made of these pixels.
fn grey(w: u32, h: u32, pixel: impl Fn(u32, u32) -> u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Grayscale);
    let all: Vec<u8> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&all).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn each_kind_of_file_gives_the_sizes_of_the_drawing() {
    let right = [7.0, 8.0, 15.0, 15.0, 30.0, 60.0, 70.0, 100.0];
    for (name, format, dark) in [
        ("plate.png", Format::Png, false),
        ("plate.jpg", Format::Jpeg, false),
        ("plate-dark.png", Format::Png, true),
        ("plate-smaller.webp", Format::Webp, false),
    ] {
        let bytes = file(name);
        assert_eq!(format_of(&bytes), Some(format));
        let shot = Shot::open(&bytes).unwrap();
        assert_eq!(shot.dark, dark, "{name}");
        let page = shot.read().unwrap();
        let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
        let mut values: Vec<f64> = sizes.iter().filter_map(|s| s.value).collect();
        values.sort_by(f64::total_cmp);
        // One that is not read is missing, and none is another one.
        let missed = right.len() - values.len();
        assert!(missed <= 1, "{name}: {values:?}");
        let mut left = right.to_vec();
        for v in &values {
            let at = left.iter().position(|r| r == v);
            left.remove(at.unwrap_or_else(|| panic!("{name}: {v} is not on it")));
        }
        for size in &sizes {
            assert!(size.doubts.contains(&Doubt::Picture), "{name}: {size:?}");
            assert!(!size.sure(), "{name}: {size:?}");
        }
    }
}

/// 60 on its head is a clean 09. So the sheet is not read, whichever way it is turned.
#[test]
fn a_sheet_that_is_turned_is_not_read() {
    let bytes = file("plate.png");
    let (pixels, w, h) = {
        let shot = Shot::open(&bytes).unwrap();
        let ([w, h], all) = shot.picture();
        (all.to_vec(), w as u32, h as u32)
    };
    let at = |x: u32, y: u32| pixels[(y * w + x) as usize];
    assert!(read(&grey(w, h, at)).is_ok());
    let turned = [
        grey(w, h, |x, y| at(w - 1 - x, h - 1 - y)),
        grey(h, w, |x, y| at(y, h - 1 - x)),
        grey(h, w, |x, y| at(w - 1 - y, x)),
    ];
    for bytes in &turned {
        assert_eq!(refusal(bytes), Refusal::Turned);
    }
}

#[test]
fn what_is_no_drawing_is_said() {
    let paper = grey(600, 400, |_, _| 255);
    assert_eq!(refusal(&paper), Refusal::NoNumbers);
    // Lines, and nothing that can be a number.
    let lines = grey(
        600,
        400,
        |x, y| if x % 200 == 9 || y == 99 { 0 } else { 255 },
    );
    assert_eq!(refusal(&lines), Refusal::NoNumbers);
    // Each place has another grey, as in a photo.
    let photo = grey(600, 400, |x, y| ((x * 7 + y * 13) % 251) as u8);
    assert_eq!(refusal(&photo), Refusal::Photo);
}

/// The header says how large it is, so nothing is unpacked.
#[test]
fn a_picture_with_too_many_pixels_is_refused_at_once() {
    let mut huge = grey(8, 8, |_, _| 255);
    huge[16..20].copy_from_slice(&30_000_u32.to_be_bytes());
    huge[20..24].copy_from_slice(&30_000_u32.to_be_bytes());
    let sum = crc32(&huge[12..29]);
    huge[29..33].copy_from_slice(&sum.to_be_bytes());
    assert_eq!(refusal(&huge), Refusal::LargePicture);
}

fn crc32(bytes: &[u8]) -> u32 {
    let step = |c: u32, _| {
        if c & 1 == 1 {
            0xedb8_8320 ^ (c >> 1)
        } else {
            c >> 1
        }
    };
    !bytes
        .iter()
        .fold(!0, |c, b| (0..8).fold(c ^ u32::from(*b), step))
}

/// A sheet full of digits and one full of points: each ends with an answer, and soon.
#[test]
fn a_crowded_picture_is_refused() {
    let zero = |x: u32, y: u32| {
        let (x, y) = (x % 16, y % 22);
        let on = |a: u32, b: u32| (a as f64 - 5.0).hypot((b as f64 - 7.0) * 0.7);
        if (3.5..5.2).contains(&on(x, y)) {
            0
        } else {
            255
        }
    };
    assert_eq!(refusal(&grey(2400, 1800, zero)), Refusal::FullPicture);
    let points = |x: u32, y: u32| if x % 6 < 2 && y % 6 < 2 { 0 } else { 255 };
    assert_eq!(refusal(&grey(2400, 1800, points)), Refusal::FullPicture);
}

/// Cut off anywhere, or with bytes that are changed by lot: never a panic, and a piece that is missing is said.
fn damaged(name: &str) {
    let whole = file(name);
    for k in 0..12 {
        let cut = &whole[..whole.len() * k / 12];
        let got = Shot::open(cut).map(|_| ());
        assert_eq!(got.unwrap_err(), Refusal::BadPicture, "{name} {k}");
    }
    let mut lot = 1_u64;
    for k in 0..40 {
        let mut bad = whole.clone();
        for _ in 0..4 {
            lot = lot.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let at = (lot >> 33) as usize % bad.len();
            bad[at] = (lot >> 25) as u8;
        }
        // Each is opened, and some are read as well: that takes far longer.
        let open = Shot::open(&bad);
        if k % 8 == 0 {
            let _ = open.and_then(|s| s.read());
        }
    }
}

#[test]
fn a_damaged_png_ends_with_an_answer() {
    damaged("plate.png");
}

#[test]
fn a_damaged_jpeg_ends_with_an_answer() {
    damaged("plate.jpg");
}

#[test]
fn a_damaged_webp_ends_with_an_answer() {
    damaged("plate-smaller.webp");
}
