//! The few steps of ZIP that a SolidCraft file needs: each part as it is, not packed, one after the other, and the list of them.
//! Provenance: original code after PKWARE's APPNOTE.TXT, 4.3.7, 4.3.12 and 4.3.16, and RFC 1952, section 8, for the sum; which
//! names, date and flags stand there is as SolidCraft v0.75.0 writes them (crates/format/src/container.rs).

use crate::png::Picture;
use serde_json::{Value, json};

/// 1980-01-01, the first day that ZIP knows: the same drawing gives the same file on every day.
const DATE: u16 = 1 << 5 | 1;
/// The names are UTF-8.
const FLAGS: u16 = 1 << 11;
const VERSION: u16 = 20;
/// Made on Unix, an ordinary file that its owner may write.
const MADE_BY: u16 = 3 << 8 | VERSION;
const RIGHTS: u32 = 0o100_644 << 16;

/// The CRC-32 of ZIP and PNG.
fn crc32(bytes: &[u8]) -> u32 {
    let bit = |c: u32, _| (c >> 1) ^ (0xedb8_8320 * (c & 1));
    let table: [u32; 256] = std::array::from_fn(|i| (0..8).fold(i as u32, bit));
    let step = |c: u32, b: &u8| table[((c ^ u32::from(*b)) & 0xff) as usize] ^ (c >> 8);
    !bytes.iter().fold(!0, step)
}

/// These files, by their names, as one ZIP file.
pub fn zip(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let four = |n: usize| u32::try_from(n).map_err(|_| "the file would be too large".to_string());
    let two = |n: usize| u16::try_from(n).map_err(|_| "the file would be too large".to_string());
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        let at = four(out.len())?;
        // What stands before the part and in the list as well. How it is packed (0: not at all) and the time are zero.
        let mut same = Vec::new();
        for n in [VERSION, FLAGS, 0, 0, DATE] {
            same.extend(n.to_le_bytes());
        }
        let long = four(bytes.len())?;
        for n in [crc32(bytes), long, long] {
            same.extend(n.to_le_bytes());
        }
        same.extend(two(name.len())?.to_le_bytes());
        same.extend([0; 2]);
        out.extend(b"PK\x03\x04");
        out.extend(&same);
        out.extend(name.as_bytes());
        out.extend(bytes);
        list.extend(b"PK\x01\x02");
        list.extend(MADE_BY.to_le_bytes());
        list.extend(&same);
        // No comment, the first disk, no word about what is in it.
        list.extend([0; 6]);
        list.extend(RIGHTS.to_le_bytes());
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, many, long) = (four(out.len())?, two(files.len())?, four(list.len())?);
    out.extend(list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(many.to_le_bytes());
    out.extend(many.to_le_bytes());
    out.extend(long.to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0; 2]);
    Ok(out)
}

/// The SolidCraft file of a design, with its picture.
pub fn packed(design: &Value, picture: Option<Picture>) -> Result<Vec<u8>, String> {
    let container = json!({
        "format": "solidcraft-container/1",
        "generator": {"name": "pdf2sc", "version": env!("CARGO_PKG_VERSION")},
    });
    let mut files = vec![
        (
            "container.json".to_string(),
            container.to_string().into_bytes(),
        ),
        ("document.json".to_string(), design.to_string().into_bytes()),
    ];
    files.extend(picture.map(|p| (p.name, p.png.to_vec())));
    zip(&files)
}

#[cfg(test)]
mod tests {
    use super::crc32;

    /// The check value that the catalogues of such sums name for CRC-32.
    #[test]
    fn the_sum_is_that_of_zip() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
    }
}
