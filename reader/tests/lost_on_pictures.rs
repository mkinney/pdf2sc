//! What the reader of pictures takes out of a picture before it reads it can be a part of the drawing (#163): the 1 of a number, or a
//! pale line at a watermark. Then the size or the page says so. The sheets are tests/made-pictures, changed here. Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Size, Topic, Unit};
use std::path::Path;

/// A made-up sheet in grey, to be changed.
struct Sheet {
    w: usize,
    h: usize,
    grey: Vec<u8>,
}

impl Sheet {
    fn of(name: &str) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/made-pictures");
        let shot = Shot::open(&std::fs::read(path.join(name)).unwrap()).unwrap();
        let ([w, h], grey) = shot.picture();
        let grey = grey.to_vec();
        Self { w, h, grey }
    }

    /// Copies a box, [left, top, right, bottom], so that its left side stands at `to`, in the same rows.
    fn copy(&mut self, [x0, y0, x1, y1]: [usize; 4], to: usize) {
        for y in y0..=y1 {
            let row = y * self.w;
            self.grey.copy_within(row + x0..=row + x1, row + to);
        }
    }

    /// A line that is two pixels heavy, level or upright.
    fn line(&mut self, [x0, y0, x1, y1]: [usize; 4], grey: u8) {
        for y in y0..=y1.max(y0 + 1) {
            let row = y * self.w;
            self.grey[row + x0..=row + x1.max(x0 + 1)].fill(grey);
        }
    }

    /// The same box once more, so many times as large, over what stands at `to`: black stays black, and paper lets all through.
    fn larger(&mut self, [x0, y0, x1, y1]: [usize; 4], times: usize, to: [usize; 2]) {
        let from = self.grey.clone();
        for v in 0..(y1 - y0) * times {
            for u in 0..(x1 - x0) * times {
                let own = from[(y0 + v / times) * self.w + x0 + u / times];
                let place = &mut self.grey[(to[1] + v) * self.w + to[0] + u];
                *place = own.min(*place);
            }
        }
    }

    fn read(&self) -> Page {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&self.grey).unwrap();
        writer.finish().unwrap();
        Shot::open(&out).unwrap().read().unwrap()
    }
}

/// The 2 of 1.250 stands over the first 1 of 1.125 in the same row: 2.125, on a sheet that takes each 1 of a size for a line. What is
/// left of it is 2. and 25, or 2.25 where a plain 1 stands closer. None of it is a size without a
/// doubt at that place.
#[test]
fn a_one_that_is_lost_behind_the_point_leaves_a_doubt() {
    for close in [false, true] {
        let mut sheet = Sheet::of("shaft-watermark-2.png");
        sheet.copy([683, 722, 701, 750], 895);
        if close {
            sheet.copy([928, 722, 932, 750], 922);
            sheet.copy([938, 722, 980, 750], 926);
        }
        let page = sheet.read();
        let sizes = page.sizes_in(Some(Unit::Inch)).unwrap().sizes;
        let right = [0.875, 1.25, 2.125, 1.125, 4.5, 1.5, 0.75];
        let is_right = |s: &&Size| s.value.is_some_and(|v| right.contains(&v));
        for size in sizes.iter().filter(|s| !is_right(s)) {
            let own = size.doubts.iter().filter(|d| **d != Doubt::Picture);
            assert!(own.count() > 0, "{size:?}");
        }
        // The other marks of these come from their neighbours. This one is at the sign beside the gap.
        let part = if close { "2.25" } else { "2." };
        let size = sizes.iter().find(|s| s.text == part).expect(part);
        let is_sign = |d: &Doubt| matches!(d, Doubt::Sign('.' | '2', None));
        assert!(size.doubts.iter().any(is_sign), "{size:?}");
    }
}

/// A watermark is taken out before the lines are looked for, and thin lines of the same pale grey that touch it go with it. The page
/// says so, in one row. A sheet without a watermark says nothing.
#[test]
fn what_goes_with_a_watermark_is_said() {
    let said = |page: &Page| {
        let sizes = page.sizes_in(Some(Unit::Inch)).unwrap();
        let all = page.asides(&sizes);
        all.into_iter().find(|a| a.topic == Topic::Washed)
    };
    let mut sheet = Sheet::of("shaft-watermark-2.png");
    let pale = sheet.grey[1000 * sheet.w + 950];
    assert!((150..200).contains(&pale), "{pale}");
    // It begins in the T, at [950, 1000] and right below, and goes on over free paper.
    let (from, to) = (930, 1900);
    sheet.line([from, 1000, to, 1000], pale);
    let page = sheet.read();
    let k = page.width / sheet.w as f64;
    let is_there = page.lines.iter().any(|([a, b], _)| {
        let on = |p: &[f64; 2]| (p[1] / k - 1000.0).abs() < 4.0;
        on(a) && on(b) && (a[0] - b[0]).abs() / k > 500.0
    });
    assert!(!is_there, "it is read now: then the row has to say less");
    let row = said(&page).expect("it is said");
    assert!(row.text.contains("compare the drawing"), "{}", row.text);
    assert!(said(&Sheet::of("bracket-dots-2.png").read()).is_none());
}

/// A number across the edge of a watermark that only the second reader sees (scan/second.rs): it gets the picture without the watermark
/// too. With it, .875 was read as 5.
#[test]
fn the_second_reader_sees_no_watermark() {
    let mut sheet = Sheet::of("shaft-watermark-2.png");
    let before = sheet.read();
    sheet.larger([455, 722, 516, 753], 2, [930, 960]);
    let page = sheet.read();
    assert!(page.washed);
    let count = |p: &Page| p.texts.iter().filter(|t| t.text == ".875").count();
    assert_eq!(count(&page), count(&before) + 1);
}
