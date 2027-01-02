//! The way to a part that the scoreboard goes (plugin/importer/src/score.rs) ends as the one that SolidCraft goes: it gives a part exactly
//! where that one hands a design to SolidCraft to look at. SolidCraft itself is not here, so what it says to the design is left out.
//! Provenance: original code.

use pdf2sc_importer::compare::Host;
use pdf2sc_importer::score::{Nothing, from_pdf};
use pdf2sc_importer::{Want, open};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Counts the designs that it gets, and can say nothing about them.
#[derive(Default)]
struct Counting {
    designs: usize,
}

impl Host for Counting {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        self.designs += 1;
        Ok(())
    }

    fn run(&mut self, command: &str, _: &Value) -> Result<Value, String> {
        Err(format!("{command} is not here"))
    }
}

fn sheets() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests");
    let folders = ["made", "bars/sheets", "public"].map(|f| root.join(f));
    let files = folders
        .iter()
        .flat_map(|f| std::fs::read_dir(f).expect("a folder"));
    let files = files.map(|f| f.expect("a file").path());
    files
        .filter(|f| f.extension().is_some_and(|end| end == "pdf"))
        .collect()
}

#[test]
fn a_part_comes_out_of_both_ways_or_of_none() {
    let (mut parts, mut none) = (0, 0);
    for path in sheets() {
        let bytes = std::fs::read(&path).expect("its bytes");
        let mine = from_pdf(bytes.clone(), Want::default(), &Nothing);
        let mut host = Counting::default();
        open(bytes, "x.pdf", Want::default(), &mut host).expect("a PDF");
        let name = path.file_name();
        assert_eq!(mine.is_ok(), host.designs > 0, "{name:?}: {:?}", mine.err());
        *(if host.designs > 0 {
            &mut parts
        } else {
            &mut none
        }) += 1;
    }
    assert!(
        parts >= 20 && none >= 4,
        "{parts} with a part, {none} without"
    );
}
