//! Shows for each page of a pack its pieces, its rows and how each sign of a row was read: to see why a sign was lost.
//!
//!     cargo run --release --example trace -- <file.pack> [<out.pgm>]
//!
//! `<out.pgm>`: the first picture of a page as it is read, as a grey picture: the ink of the blobs black, what was taken
//! out as a line light grey, what was put back dark grey.
//!
//! Provenance: original code.

use pdf2sc_letters::frame::LEVEL;
use pdf2sc_letters::judge::{Judge, Way};
use pdf2sc_letters::kept::Kept;
use pdf2sc_letters::net::Net;
use pdf2sc_letters::read::lead;
use pdf2sc_letters::rows::{Lead, rows};
use pdf2sc_letters::sheet::Sheet;

fn main() -> Result<(), String> {
    let pack = std::env::args()
        .nth(1)
        .ok_or("trace <file.pack> [<out.pgm>]")?;
    let shown = std::env::args().nth(2);
    let text = std::fs::read_to_string(&pack).map_err(|e| e.to_string())?;
    let pixels = std::fs::read(format!("{pack}.bin")).unwrap_or_default();
    let cases = pdf2sc_letters::pack::read(&text, &pixels).map_err(|e| format!("{e:?}"))?;
    let net = Net::from_bytes(include_bytes!("../src/letters.bin")).ok_or("letters.bin")?;
    let kept = Kept::from_bytes(include_bytes!("../src/examples.bin")).ok_or("examples.bin")?;
    let judge = Judge {
        net,
        kept,
        way: Way::Both,
    };
    for case in &cases {
        println!("case {}", case.name);
        let (sheet, large) = Sheet::of(&case.page).map_err(|e| format!("{e:?}"))?;
        println!("  {} pieces, {large} too large", sheet.count());
        for i in 0..sheet.count() {
            let s = sheet.span(&[i], &LEVEL);
            println!(
                "  piece {i}: {:.1} {:.1} {:.1} {:.1}",
                s.u0, s.v0, s.u1, s.v1
            );
        }
        if let (Some(out), Some(picture), Some(blobs)) =
            (&shown, case.page.pictures.first(), sheet.blobs().first())
        {
            let mut file = format!("P5\n{} {}\n255\n", picture.w, picture.h).into_bytes();
            file.extend(blobs.shown(picture));
            std::fs::write(out, file).map_err(|e| e.to_string())?;
        }
        let leads: Vec<Lead> = case.page.named.iter().map(lead).collect();
        let span = |which: &[usize], frame: &_| sheet.span(which, frame);
        let found = rows(sheet.count(), (&span, &|_| None), case.page.cap, &leads)
            .map_err(|e| format!("{e:?}"))?;
        for row in &found {
            println!(
                "  row turned {:.0} cap {:.1} placed {} led {} guests {:?}: {:?}",
                row.frame.turned(),
                row.lines.cap(),
                row.lines.placed,
                row.led,
                row.guests,
                row.signs
            );
            for which in &row.signs {
                match sheet.seen(which, &row.frame, &row.lines) {
                    Some((input, pixels)) => {
                        let s = judge.sign(&input);
                        println!(
                            "    {:?} alts {:?} sure {} open {} bare {} nothing {} pixels {pixels:?}",
                            s.letter, s.alts, s.sure, s.open, s.bare, s.nothing
                        );
                    }
                    None => println!("    not seen"),
                }
            }
        }
    }
    Ok(())
}
