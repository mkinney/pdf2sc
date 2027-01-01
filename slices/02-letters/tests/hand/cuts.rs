//! The cut-outs of hand lettering: the sheets and their tables, as pages for the reader of this slice.
//! Provenance: original code.

use pdf2sc_letters::{Page, Picture};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Points for one pixel, as on a sheet with 300 pixels to the inch.
const STEP: f64 = 72.0 / 300.0;

/// One cut-out of a table.
pub struct Cut {
    pub book: String,
    pub open: bool,
    pub level: String,
    pub says: String,
    pub drawing: String,
    /// Its box on the drawing, as it stands in the table.
    pub place: String,
    pub cap: f64,
    /// `[x, y, wide, high]` on the sheet of its book.
    pub on: [usize; 4],
}

impl Cut {
    /// How a list of known faults names it.
    pub fn name(&self) -> String {
        format!(
            "{} {} at {}: {}",
            self.level, self.drawing, self.place, self.says
        )
    }
}

pub struct Sheet {
    wide: usize,
    grey: Vec<u8>,
}

pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/hand")
}

pub fn text(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).unwrap_or_default()
}

/// The cut-outs of one line: these signs, in one or more places of the drawings of a book.
fn cuts(book: &str, line: &str) -> Vec<Cut> {
    let [use_, level, says, places] = line.split('\t').collect::<Vec<_>>()[..] else {
        panic!("four columns: {line}");
    };
    let one = |place: &str| {
        let f: Vec<&str> = place.split(' ').collect();
        let on = f[8..].iter().map(|n| n.parse().expect("pixels"));
        Cut {
            book: book.to_string(),
            open: use_ == "open",
            level: level.to_string(),
            says: says.to_string(),
            drawing: f[0].to_string(),
            place: f[1..5].join(" "),
            cap: f[6].parse().expect("the height of a capital"),
            on: on.collect::<Vec<_>>().try_into().expect("four numbers"),
        }
    };
    places.split("; ").map(one).collect()
}

pub fn table() -> Vec<Cut> {
    let files = std::fs::read_dir(folder().join("sheets")).expect("the sheets");
    let names = files.map(|f| f.expect("a file").file_name().into_string());
    let mut names: Vec<String> = names.map(|n| n.expect("a plain name")).collect();
    names.sort();
    let mut out = Vec::new();
    for book in names.iter().filter_map(|n| n.strip_suffix(".tsv")) {
        let text = text(&format!("sheets/{book}.tsv"));
        out.extend(text.lines().skip(1).flat_map(|line| cuts(book, line)));
    }
    out
}

fn sheet(book: &str) -> Sheet {
    let file = std::fs::File::open(folder().join(format!("sheets/{book}.png")));
    let file = std::io::BufReader::new(file.expect("the sheet of a book"));
    let mut reader = png::Decoder::new(file).read_info().expect("a PNG");
    let mut grey = vec![0; reader.output_buffer_size().expect("a small PNG")];
    let info = reader.next_frame(&mut grey).expect("a whole PNG");
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Grayscale, png::BitDepth::Eight)
    );
    Sheet {
        wide: info.width as usize,
        grey,
    }
}

pub fn sheets(cuts: &[Cut]) -> BTreeMap<String, Sheet> {
    let mut out = BTreeMap::new();
    for cut in cuts {
        out.entry(cut.book.clone())
            .or_insert_with(|| sheet(&cut.book));
    }
    out
}

/// The cut-out on paper of its own tone that goes on by two capitals to each side. The height of a capital is known, as it is
/// from the other texts of a whole sheet.
pub fn page(cut: &Cut, sheet: &Sheet) -> Page {
    let [x, y, w, h] = cut.on;
    let room = (2.0 * cut.cap) as usize;
    let (wide, high) = (w + 2 * room, h + 2 * room);
    let mut grey = vec![sheet.grey[y * sheet.wide + x]; wide * high];
    for j in 0..h {
        let from = (y + j) * sheet.wide + x;
        let to = (room + j) * wide + room;
        grey[to..to + w].copy_from_slice(&sheet.grey[from..from + w]);
    }
    Page {
        width: wide as f64 * STEP,
        height: high as f64 * STEP,
        pictures: vec![Picture {
            w: wide,
            h: high,
            grey,
            to_page: [STEP, 0.0, 0.0, STEP, STEP / 2.0, STEP / 2.0],
        }],
        cap: Some(cut.cap * STEP),
        ..Page::default()
    }
}
