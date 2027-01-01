//! The SolidCraft plugin of pdf2sc (#7): it reads the file of dimensions that the web page saves, shows
//! the sizes in a table, makes the ticked ones named parameters of the open design, and builds the part.
//! Provenance: original code; the file is docs/format.md, the interface is SolidCraft's (wit/plugin.wit).

#[cfg(all(target_arch = "wasm32", feature = "solidcraft"))]
mod assemble;
#[cfg(all(target_arch = "wasm32", feature = "solidcraft"))]
mod component;

pub mod answers;
pub mod assume;
pub mod build;
pub mod comment;
pub mod design;
pub mod doubts;
pub mod fields;
pub mod file;
mod file_unit;
mod file_views;
pub mod first;
pub mod found;
pub mod general;
pub mod holds;
pub mod iso;
pub mod kept;
pub mod manifest;
pub mod mark;
pub mod measure;
pub mod measured;
pub mod names;
pub mod neat;
pub mod number;
pub mod older;
pub mod panel;
pub mod part;
pub mod plate;
pub mod row;
pub mod rules;
pub mod size_lines;
pub mod sketches;
pub mod table;
pub mod tolerated;
pub mod unit;
pub mod unit_named;
pub mod unusable;
pub mod whole_sheet;
pub mod with_picture;

/// The most entries of a file that the table takes. With it a run stays within SolidCraft's 256 calls
/// (one for each parameter) and within the 64 KiB that a plugin may keep.
pub const MAX_ROWS: usize = 200;

/// How the note of a size begins that a person has to look at, and the name of a sketch whose scale is not sure. In SolidCraft's
/// list of parameters only some four letters of a note are in sight, so its signs come first; its Filter finds the word.
pub const CHECK: &str = "?? check this: ";
/// Letters of all that a person is asked about one size, behind `CHECK`.
pub const ASKED: usize = 600;

/// Characters that nobody sees, but that can hide a letter or turn the text behind them around.
fn is_hidden(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

/// `text` on one line and at most `max` characters long. A hidden character becomes a visible sign.
pub fn short(text: &str, max: usize) -> String {
    let clean: String = text
        .chars()
        .map(|c| match c {
            c if c.is_control() => ' ',
            c if is_hidden(c) => '\u{fffd}',
            c => c,
        })
        .collect();
    let words = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= max {
        return words;
    }
    let cut: String = words.chars().take(max.saturating_sub(3)).collect();
    format!("{cut}...")
}
