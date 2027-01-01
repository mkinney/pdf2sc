//! How deep the hole of a thread is, from its note (#74): `#4-40 UNC-2B .50 DEEP, DRILL .62 DEEP`, `M6 ↧12`. A note with one depth
//! does not say how far the drill goes on behind the thread: then the hole is as deep as that, and it says "check this:". The depth
//! becomes a size of its own behind those of the file, so that it is a parameter like the depth of any other hole.
//! Provenance: original code. The rule is docs/decisions/62-tap-drill.md.

use super::deep::deep;
use super::thread_note::Note;
pub use super::thread_note::UNCLEAR;
use super::threads::{Thread, thread};
use super::{Depth, Given, Res, stop};
use crate::assume::is_measured;
use crate::fields::nothing;
use crate::file::{About, Dimension, File, Kind, New, Unit};

/// How a text of `assumed` about such a hole ends.
pub const CAN_BE_DEEPER: &str =
    "its note gives one depth, and the drill can go deeper than the thread";

/// The depth that a note gives the hole.
#[derive(Clone, Debug, PartialEq)]
pub struct Deep {
    /// As a note about a depth: `.62 DEEP`.
    pub text: String,
    /// The note has one depth for the thread and one for the drill, and this is that of the drill.
    pub of_drill: bool,
}

/// What a note says of depths, and the words without them.
#[derive(Debug, Default, PartialEq)]
pub struct Told {
    pub rest: String,
    pub deep: Option<Deep>,
    /// The drill goes through, and the depth is only that of the thread.
    pub through: bool,
}

fn is_deep(word: &str) -> bool {
    matches!(word, "DEEP" | "DP" | "DEPTH" | "↧")
}

/// Whether `M6 X 1` stands before this place: then the number can be the pitch, which is never more than a quarter of the outside.
fn can_be_pitch(words: &[String], x: usize, number: f64) -> bool {
    let before = x.checked_sub(1).and_then(|i| words[i].strip_prefix('M'));
    let wide = before.and_then(|w| w.parse::<f64>().ok());
    wide.is_some_and(|wide| 4.0 * number <= wide)
}

/// `text`: the note with a space in the place of each comma and bracket. None when it speaks of a depth and nobody can say in one way
/// what is meant.
pub fn told(text: &str, unit: Unit) -> Option<Told> {
    let text = text.replace('↧', " ↧ ");
    let own: Vec<&str> = text.split_whitespace().collect();
    let words = own.iter().map(|w| w.trim_end_matches('.').to_uppercase());
    let words: Vec<String> = words.collect();
    if !words.iter().any(|w| is_deep(w)) {
        return Some(Told {
            rest: text,
            ..Told::default()
        });
    }
    let said = |i: usize| deep(&format!("{} DEEP", own.get(i)?), unit).filter(|s| !s.other_unit);
    let mut gone = vec![false; own.len()];
    // Whether the words are about the drill, and where it was named last.
    let (mut drill, mut named) = (false, None);
    let (mut depths, mut through) = ([None, None], false);
    for (i, word) in words.iter().enumerate() {
        match word.as_str() {
            "DRILL" | "DRILLED" => (drill, named) = (true, Some(i)),
            "TAP" | "TAPPED" | "THREAD" | "THREADS" | "THREADED" => drill = false,
            w if w.starts_with('Ø') => drill = true,
            // Beside a depth it can only be about the drill.
            "THRU" | "THROUGH" if drill => (through, gone[i]) = (true, true),
            "THRU" | "THROUGH" => return None,
            "ALL" if i > 0 && gone[i - 1] && through => gone[i] = true,
            w if is_deep(w) => {
                let before = i.checked_sub(1).filter(|b| !gone[*b]);
                let before = before.and_then(|b| Some((b, said(b)?)));
                let behind = said(i + 1).map(|s| (i + 1, s));
                let (at, its) = match (w, before, behind) {
                    ("DEEP" | "DP", Some(its), _) => its,
                    ("DEPTH", Some(its), None) => its,
                    ("DEPTH", None, Some(its)) | ("↧", _, Some(its)) => its,
                    _ => return None,
                };
                (gone[i], gone[at]) = (true, true);
                let first = i.min(at);
                if let Some(x) = first.checked_sub(1).filter(|x| words[*x] == "X") {
                    if can_be_pitch(&words, x, its.value) {
                        return None;
                    }
                    gone[x] = true;
                }
                if depths[usize::from(drill)].replace(its).is_some() {
                    return None;
                }
            }
            _ => {}
        }
        // DRILL .62 DEEP and DRILL THRU name no diameter, but .089 DRILL .62 DEEP does.
        if let Some(n) = named.filter(|n| gone[i] && gone[n + 1..=i].iter().all(|g| *g)) {
            gone[n] = n
                .checked_sub(1)
                .is_none_or(|b| gone[b] || said(b).is_none());
        }
    }
    let [of_thread, of_drill] = depths;
    let deep = match (of_thread, of_drill) {
        (Some(_), None) if through => None,
        _ if through => return None,
        (Some(t), Some(d)) if d.value < t.value => return None,
        (of_thread, Some(d)) => Some((d, of_thread.is_some())),
        (Some(t), None) => Some((t, false)),
        (None, None) => return None,
    };
    let rest = own.iter().zip(&gone).filter(|(_, gone)| !**gone);
    let rest: Vec<&str> = rest.map(|(w, _)| *w).collect();
    Some(Told {
        rest: rest.join(" "),
        deep: deep.map(|(d, of_drill)| Deep {
            text: format!("{} DEEP", d.text),
            of_drill,
        }),
        through,
    })
}

impl Dimension {
    /// The number of the note about a thread whose depth this is.
    pub fn note_of(&self, file: &File) -> Option<usize> {
        let id = self.belongs_to.as_deref().filter(|_| self.of_thread)?;
        file.dimensions.iter().position(|d| d.id == id)
    }
}

/// What was measured of the hole of this note: the depth of its drill and the angle of its point.
pub fn measured_of(file: &File, note: usize) -> [Option<Depth>; 2] {
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    [(Kind::Note, factor), (Kind::Angle, 1.0)].map(|(kind, factor)| {
        let is = |d: &Dimension| d.kind == kind && is_measured(d) && d.note_of(file) == Some(note);
        let size = file.dimensions.iter().position(is)?;
        let value = file.dimensions[size].value? * factor;
        Some(Depth { size, value })
    })
}

/// Puts the depths that the notes about threads give behind the sizes of the file. What has no room there is a question (given.rs).
pub fn own_sizes(file: &mut File) {
    let Some(unit) = file.drawing.unit else {
        return;
    };
    let new = |d: &Dimension| {
        let text = d.text.as_deref().filter(|_| d.about == Some(About::Thread));
        let (Thread::Hole(tap) | Thread::NoDrill(tap)) = thread(text?, unit) else {
            return None;
        };
        Some(Dimension {
            id: format!("{}-deep", d.id),
            key: d.key.as_ref().map(|k| format!("{k}-deep")),
            kind: Kind::Note,
            about: Some(About::Depth),
            name: None,
            text: Some(tap.deep?.text),
            words: nothing(),
            belongs_to: New::says(d.id.clone()),
            value: None,
            unit: None,
            tolerance: None,
            role: None,
            count: 1.0,
            points: d.points.clone(),
            view: d.view.clone(),
            read_by: d.read_by.clone(),
            confidence: None,
            doubtful: d.doubtful,
            other_readings: Vec::new(),
            corrected_from: None,
            confirmed: d.confirmed,
            in_the_middle: false,
            of_thread: true,
        })
    };
    let all: Vec<Dimension> = file.dimensions.iter().filter_map(new).collect();
    let room = crate::MAX_ROWS.saturating_sub(file.dimensions.len());
    file.dimensions.extend(all.into_iter().take(room));
    super::bolt_circle::own_sizes(file);
}

/// The note with the depth of its hole, or with the question about it when the file had no room for one more size.
pub fn with_depth(mut note: Note, depth: Option<Depth>) -> Note {
    if let Thread::Hole(tap) | Thread::NoDrill(tap) = &note.thread
        && tap.deep.is_some()
        && depth.is_none()
    {
        note.thread = Thread::Open(UNCLEAR, format!("\"{}\"", tap.name));
    }
    note.depth = depth;
    note
}

/// What is said about a hole whose note does not name the depth of its drill.
pub fn deep_told(note: &Note, hole: &Given) -> Option<String> {
    let (Thread::Hole(tap) | Thread::NoDrill(tap)) = &note.thread else {
        return None;
    };
    let depth = hole.depth.as_ref().zip(note.depth.as_ref());
    let depth = depth.filter(|(its, own)| its.size == own.size)?.0;
    let open = note.drill.is_none() && tap.deep.as_ref().is_some_and(|d| !d.of_drill);
    let hole = hole.name();
    open.then(|| {
        format!(
            "the hole {hole} is {{{}}} deep: {CAN_BE_DEEPER}",
            depth.size
        )
    })
}

/// A thread is never deeper than its hole, when that has a size of its own, and a drill is as deep as it.
pub fn fits_in(note: &Note, hole: &Given) -> Res<()> {
    let Some(own) = &note.depth else {
        return Ok(());
    };
    let of_drill = matches!(&note.thread, Thread::Hole(t) | Thread::NoDrill(t) if t.deep.as_ref().is_some_and(|d| d.of_drill));
    let (fits, its) = match &hole.depth {
        Some(its) if of_drill => ((own.value - its.value).abs() < 1e-6, its.size),
        Some(its) => (own.value < its.value + 1e-6, its.size),
        None => (!of_drill, hole.size),
    };
    if fits {
        return Ok(());
    }
    let about = format!(
        "{{{}}}, and the hole {} is {{{its}}}",
        own.size,
        hole.name()
    );
    Err(stop(UNCLEAR, &about))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is left | how deep the hole is, and whether that is the drill's own depth.
    fn read(text: &str) -> String {
        let Some(t) = told(text, Unit::Inch) else {
            return "?".into();
        };
        let deep = t
            .deep
            .map(|d| d.text + if d.of_drill { ", drill" } else { "" });
        let through = if t.through { "through" } else { "" };
        format!("{} | {}", t.rest, deep.unwrap_or(through.into()))
    }

    #[test]
    fn a_note_says_how_deep_the_hole_is() {
        // Of one depth nobody knows whether it is that of the thread and of the drill.
        let all = "#4-40 UNC-2B .50 DEEP = #4-40 UNC-2B | .50 DEEP
            M6 ↧12 = M6 | 12 DEEP
            M6 x 12 DEEP = M6 | 12 DEEP
            M6 X 1 X 12 DP. = M6 X 1 | 12 DEEP
            4X M6 12 DEEP = 4X M6 | 12 DEEP
            M6 THREAD DEPTH 12 = M6 THREAD | 12 DEEP
            DRILL AND TAP M6 12 DEEP = DRILL AND TAP M6 | 12 DEEP
            M6 5.1 DRILL 15 DEEP = M6 5.1 DRILL | 15 DEEP
            M6 12 DEEP DRILL 15 DEEP = M6 | 15 DEEP, drill
            M6 12 DEEP DRILL DEPTH 15 = M6 | 15 DEEP, drill
            M6 12 DEEP 5.1 DRILL 15 DEEP = M6 5.1 DRILL | 15 DEEP, drill
            M6 12 DEEP DRILL 5.1 15 DEEP = M6 DRILL 5.1 | 15 DEEP, drill
            M6 ↧12 Ø5.1 ↧15 = M6 Ø5.1 | 15 DEEP, drill
            DRILL 15 DEEP TAP M6 12 DEEP = TAP M6 | 15 DEEP, drill
            M6 12 DEEP DRILL THRU = M6 | through
            DRILL THRU ALL TAP M6 12 DEEP = TAP M6 | through
            M6 12 DEEP 5.1 DRILL THRU = M6 5.1 DRILL | through";
        for line in all.lines() {
            let (text, right) = line.trim().split_once(" = ").unwrap();
            assert_eq!(read(text), right, "{text}");
        }
        assert_eq!(read("M6 THRU"), "M6 THRU | ");
    }

    #[test]
    fn a_depth_that_can_mean_two_things_is_a_question() {
        // M6 X 1: a pitch, or 1 deep. The drawing is in inches, so 12mm is another unit.
        let all = "M6 DEEP; M6 THRU 12 DEEP; TAPPED THRU M6 12 DEEP; M6 12 DEEP 15 DEEP; M6 12 DEEP DRILL 10 DEEP; \
            M6 DRILL THRU 12 DEEP; M6 X 1 DEEP; M6x12 DEEP; M6 12 MIN DEEP; M6 12 DEPTH 4 PLACES; M6 12mm DEEP; 1/4-20 1/2 DEEP";
        for text in all.split("; ") {
            assert_eq!(read(text.trim()), "?", "{text}");
        }
    }
}
