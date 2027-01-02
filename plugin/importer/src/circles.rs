//! A circle with a number or a sign in it was taken as one of an inspection and left out (#366). When it stands inside of a view, or when
//! nobody knows that it does not, it can be a hole of the part: then the name says "CHECK: ", and a row says which circle it was and
//! where. With "Stop and tell me" it is a question. Signs that are drawn as lines have a row too, because nobody has read them.
//! Provenance: original code; where the views are, `plugin/src/sketches.rs` says.

use crate::part::Why;
use crate::tried::{BUILD, Tried};
use pdf2sc_plugin::file::File;
use pdf2sc_plugin::short;
use pdf2sc_plugin::sketches::{Hole, Sketches, can_be_hole};
use pdf2sc_reader::sizes::{Doubt, Numbered, Sizes};
use std::collections::BTreeSet;

/// The reason of the importer itself (reasons.txt).
pub const CAN_BE_A_HOLE: &str = "a circle with a number in it that can be a hole";
/// The same for a cross of chain lines (#384).
pub const NO_ROUND: &str = "a middle line where no round is";
/// So many are told one by one behind the row.
const MOST: usize = 12;
/// Letters: so long are the names of the sizes in the row about the signs. The row is cut off after 68 (points.rs).
const NAMED: usize = 18;

/// One of them.
struct InView<'a> {
    number: &'a str,
    /// None: it is in no view that was found.
    view: Option<usize>,
    /// From the left side of its view, or of the sheet, to the right one and from the lower one to the upper one, as shares.
    at: [f64; 2],
}

impl InView<'_> {
    fn what(&self) -> &str {
        if self.number.is_empty() {
            "a sign"
        } else {
            self.number
        }
    }

    fn shares(&self) -> String {
        let [x, y] = self.at.map(|n| (100.0 * n).round());
        format!("{x} % of its width from the left and {y} % of its height from below")
    }
}

/// Where each of them is: those in a view one by one, and the others in one sentence.
fn told(all: &[InView]) -> Vec<String> {
    let mut out = Vec::new();
    let mut others = Vec::new();
    for c in all {
        if let Some(n) = c.view {
            out.push(format!(
                "The circle with {} is in view {n}, {}.",
                c.what(),
                c.shares()
            ));
        } else {
            let [x, y] = c.at.map(|n| (100.0 * n).round());
            others.push(format!("{} at {x} % and {y} %", c.what()));
        }
    }
    if !others.is_empty() {
        out.push(format!(
            "In no view that was found, but between other lines, on the sheet from the left and from below: {}.",
            others.join(", ")
        ));
    }
    out
}

fn where_all(all: &[InView]) -> String {
    let views: BTreeSet<Option<usize>> = all.iter().map(|c| c.view).collect();
    match views.iter().copied().collect::<Vec<_>>()[..] {
        [Some(view)] => format!("view {view}"),
        [None] => "no known view".into(),
        _ if views.contains(&None) => "several places".into(),
        _ => format!("{} views", views.len()),
    }
}

/// The row about the circles that were left out inside of the views, and what stands behind it. `file`: with its views where they are
/// drawn.
pub fn in_views(file: &File, numbered: &[Numbered]) -> Option<[String; 2]> {
    if numbered.is_empty() {
        return None;
    }
    let views = Sketches::new(file, false);
    let page = &file.drawing.page;
    let all = numbered.iter().filter_map(|n| {
        let [x, y] = n.centre;
        let (view, at) = match can_be_hole(views.as_ref(), n.centre, n.outside)? {
            Hole::In(view, at) => (Some(view), at),
            Hole::Unknown => (None, [x / page.width, 1.0 - y / page.height]),
        };
        let number = n.number.as_str();
        Some(InView { number, view, at })
    });
    let all: Vec<InView> = all.collect();
    let place = where_all(&all);
    let row = match all.as_slice() {
        [] => return None,
        [one] => format!("The circle with {} in {place}: is it a hole?", one.what()),
        _ => {
            let unread = all.iter().filter(|c| c.number.is_empty()).count();
            let what = match unread {
                0 => "numbers",
                n if n == all.len() => "signs",
                _ => "numbers or signs",
            };
            format!(
                "{} circles with {what} in {place}: is one a hole?",
                all.len()
            )
        }
    };
    let mut more = told(&all[..all.len().min(MOST)]);
    if all.len() > MOST {
        more.push(format!("There are {} more.", all.len() - MOST));
    }
    more.push(
        "It was taken as a number that an inspector puts beside a size, so it is not in the part. If the drawing shows a hole there, cut it into the part."
            .into(),
    );
    Some([row, more.join(" ")])
}

/// Why there is no part when nothing may be guessed. `circles`: the row, and what stands behind it.
pub fn asked([row, more]: &[String; 2]) -> Why {
    Why {
        about: row.clone(),
        more: more.clone(),
        ..Why::new(CAN_BE_A_HOLE)
    }
}

/// The row about rounds without a size that are drawn a little flatter than round (#598).
pub fn flat(sizes: &Sizes) -> Option<[String; 2]> {
    let (alone, said) = sizes.flat_alone()?;
    let row = match alone.as_slice() {
        [one] => format!("Assumed: a round drawn {one} is a circle"),
        all => format!(
            "Assumed: {} rounds drawn a little flat are circles",
            all.len()
        ),
    };
    let more = format!("{said}. Look whether the drawing means an oval there.");
    Some([row, more])
}

/// The row about signs in circles whose digits are drawn as lines, with the sizes that they stand beside. Each of these sizes has a doubt of
/// its own.
pub fn unread(sizes: &Sizes) -> Option<[String; 2]> {
    let n = sizes
        .numbered
        .iter()
        .filter(|n| n.number.is_empty())
        .count();
    if n == 0 {
        return None;
    }
    let of_sizes = sizes.sizes.iter().map(|s| (&s.text, &s.doubts));
    let all = of_sizes.chain(sizes.notes.iter().map(|n| (&n.text, &n.doubts)));
    let beside = all.filter(|(_, doubts)| doubts.contains(&Doubt::UnreadSign));
    let beside: Vec<String> = beside.map(|(text, _)| short(text, 24)).collect();
    // As many as the row has room for.
    let mut named = String::new();
    let mut left = beside.len();
    for text in &beside {
        let next = if named.is_empty() {
            text.clone()
        } else {
            format!("{named}, {text}")
        };
        if next.chars().count() > NAMED {
            break;
        }
        (named, left) = (next, left - 1);
    }
    let which = match (named.is_empty(), left) {
        (true, 0) => " in circles".into(),
        (true, n) => format!(" in circles at {n} sizes"),
        (false, 0) => format!(" at {named}"),
        (false, n) => format!(" at {named} and {n} more"),
    };
    let row = format!("Unread signs{which}: inspection numbers?");
    let sizes = if beside.is_empty() {
        "They stand beside no size that was read.".to_string()
    } else {
        format!(
            "Compare these sizes with the drawing: {}.",
            beside.join(", ")
        )
    };
    let more = format!(
        "{n} signs in circles are drawn as lines, and nobody has read them. They were taken as the numbers of an inspection. A letter in a circle, such as M or L, changes what the size beside it means. {sizes}"
    );
    Some([row, more])
}

/// The part, or why there is none when a hole can be missing in it and nothing may be guessed. For each way that builds one.
pub fn with_all_holes(made: Tried) -> Result<Tried, Why> {
    let Some(its) = made.built.missing.first() else {
        return Ok(made);
    };
    Err(Why {
        about: format!(
            "On the drawing {its}. With \"{BUILD}\" you get the part, and the sizes near it are marked."
        ),
        ..Why::new(NO_ROUND)
    })
}

/// The same for "Stop and tell me" and circles in its views that were left out: each can be a hole.
pub fn has_all_circles(made: Tried) -> Result<Tried, Why> {
    match &made.guesses.circles {
        Some(circles) => Err(asked(circles)),
        None => Ok(made),
    }
}
