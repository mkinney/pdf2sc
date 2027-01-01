//! The colors of a picture, beside its grey (#361): how far each place is from grey, at half the size.
//! Provenance: original code; the two values of a color without its light are those of JPEG (ITU-T T.871).

/// Pixels of the grey picture on each side of a cell.
pub const CELL: usize = 2;
/// A cell is colored from so far off the paper on, and a picture with fewer such cells, in 10 000, has no colors.
const COLORED: i32 = 12;
const FEW: usize = 2;

/// How far the places of a picture are from grey: to blue and to red.
pub struct Tint {
    pub w: usize,
    pub h: usize,
    pub of: Vec<[i8; 2]>,
}

/// Collects the rows of a picture while it is unpacked.
pub struct Cells {
    w: usize,
    /// Pixels of the picture as it comes: it need not be a whole number.
    side: f64,
    sums: Vec<[i32; 2]>,
    /// The rows that came, and the first one of the cells that are being filled.
    seen: usize,
    from: usize,
    of: Vec<[i8; 2]>,
}

impl Cells {
    /// `wide` and `high`: of the picture as it comes; `by`: so many of its pixels become one.
    pub fn new([wide, high]: [usize; 2], by: f64) -> Self {
        let side = CELL as f64 * by;
        let [w, h] = [wide, high].map(|n| (n as f64 / side).ceil() as usize);
        Self {
            w,
            side,
            sums: vec![[0; 2]; w],
            seen: 0,
            from: 0,
            // A list that grows takes up to twice its room.
            of: Vec::with_capacity(w * h),
        }
    }

    pub fn row(&mut self, pixels: impl Iterator<Item = [u8; 4]>) {
        for (x, [r, g, b, a]) in pixels.enumerate() {
            if r == g && g == b {
                continue;
            }
            let [r, g, b, a] = [r, g, b, a].map(i32::from);
            let sum = &mut self.sums[(x as f64 / self.side) as usize];
            sum[0] += (128 * b - 43 * r - 85 * g) * a / 65280;
            sum[1] += (128 * r - 107 * g - 21 * b) * a / 65280;
        }
        self.seen += 1;
        // The next row of the file begins in other cells.
        if (self.seen as f64 / self.side) as usize > self.of.len() / self.w {
            self.close(self.side);
        }
    }

    /// Each cell is shared by its own size, also when it has a pixel more: so the sum across a line stays what it was.
    fn close(&mut self, rows: f64) {
        let n = self.side * rows;
        let mean = |v: i32| (f64::from(v) / n).clamp(-127.0, 127.0) as i8;
        self.of.extend(self.sums.iter().map(|s| s.map(mean)));
        self.sums.fill([0; 2]);
        self.from = self.seen;
    }

    /// None: the picture has no colors.
    pub fn finish(mut self) -> Option<Tint> {
        if self.seen > self.from {
            self.close((self.seen - self.from) as f64);
        }
        // White paper can be yellow on a photo of it, and all that is on it is as yellow.
        let paper = [0, 1].map(|k| {
            let mut seen = [0_usize; 256];
            for cell in &self.of {
                seen[(i32::from(cell[k]) + 128) as usize] += 1;
            }
            let most = (0..256).max_by_key(|v| seen[*v]).unwrap_or(128);
            most as i32 - 128
        });
        for cell in &mut self.of {
            for k in 0..2 {
                cell[k] = (i32::from(cell[k]) - paper[k]).clamp(-127, 127) as i8;
            }
        }
        let is_colored = |c: &&[i8; 2]| c.iter().any(|v| i32::from(*v).abs() >= COLORED);
        let colored = self.of.iter().filter(is_colored).count();
        (colored * 10_000 > FEW * self.of.len()).then_some(Tint {
            w: self.w,
            h: self.of.len() / self.w.max(1),
            of: self.of,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A large picture is made smaller by 1.3: its cells have to lie over the small one, and not over the file.
    #[test]
    fn the_cells_lie_over_the_picture_that_is_made_smaller() {
        let (w, h, by) = (1300, 1300, 1.3);
        let mut cells = Cells::new([w, h], by);
        for y in 0..h {
            // A green line 4 pixels thick, which is 900 pixels down and to the right in the small picture.
            let is = |v: usize| (1170..1174).contains(&v);
            let of = |x: usize| {
                if is(x) || is(y) {
                    [0, 180, 0, 255]
                } else {
                    [255; 4]
                }
            };
            cells.row((0..w).map(of));
        }
        let tint = cells.finish().expect("colors");
        assert_eq!([tint.w, tint.h], [500; 2]);
        let most = |at: &dyn Fn(usize) -> usize| (0..500).min_by_key(|n| tint.of[at(*n)][0]);
        let (across, down) = (most(&|n| 100 * 500 + n), most(&|n| n * 500 + 100));
        assert!(
            across.is_some_and(|n| (450..452).contains(&n)),
            "{across:?}"
        );
        assert_eq!(across, down);
        // What is summed up across the line is its color times its width, in cells.
        let row = |y: usize| (440..460).map(move |n| y * 500 + n);
        let sum: i32 = (100..105)
            .flat_map(row)
            .map(|i| i32::from(tint.of[i][0]))
            .sum();
        assert!((-91..=-87).contains(&(sum / 5)), "{sum}");
    }
}
