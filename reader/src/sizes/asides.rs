//! What stands on the sheet and is in no size, in sentences for the person: an open general tolerance, loose tolerances, notes,
//! dimension lines without a number, texts that nobody sees. Who shows sizes or a part has to show these too.
//! Provenance: after `told` in `web/page/read.js` and `showOthers` in `web/page/proposals.js`, of this repository.

use super::areas::Why;
use super::idle::is_idle;
use super::inspected::told;
use super::left_out::of_picture;
use super::letters::{readable, tidy};
use super::not_read::not_read;
use super::pattern::patterns;
use super::rows::is_month;
use super::said::scale_of;
use super::size_table::tables;
use super::speaks::{shows_a_blank, speaks_of_shape};
use super::unsaid::shown;
use super::{Left, NoSizes, Sign, Sizes, Unit};
use crate::Page;
use crate::shapes::distance;

/// So many texts are named in one sentence.
const MOST: usize = 6;

patterns! {
    /// 2026-12-24 and SHEET 1 OF 2 say nothing about the shape. 1-1/16 and 2-10-32 can, so a date needs its whole year.
    OF_SHEET = any_case(r"^\d{{4}}[-./]\d{{1,2}}[-./]\d{{1,2}}$|^\d{{1,2}}[-./]\d{{1,2}}[-./]\d{{4}}$|^(?:(?:SHEET|PAGE|BLATT):? ?)?\d{{1,3}} (?:OF|VON) \d{{1,3}}$");
    SCALE = any_case(r"\d+(?:\.\d+)? ?[:/] ?\d+(?:\.\d+)?|\b(?:FULL|HALF) (?:SIZE|SCALE)\b");
    /// The words around a scale, and the size of the sheet that it is for: DRAWING SCALE, @ A3. In front, the number of the note.
    OF_SCALE = any_case(r"^\d{{1,2}}[.)] |\b(?:(?:DRAWING|PLOT|PRINT) )?(?:SCALE|SIZE)\b|(?:@|\b(?:AT|ON|FOR)\b)? ?\bA[0-4]\b");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    /// The general tolerance is a question.
    General,
    /// A tolerance for angles that stands alone was taken for all of them.
    Angles,
    /// Tolerances that belong to no size for sure.
    Tolerances,
    /// Dimension lines without a number.
    NoNumber,
    /// Words that are drawn as lines.
    Drawn,
    Unseen,
    /// Something as large as letters on a picture.
    Unread,
    /// Texts that the file may hide.
    Hidden,
    Comments,
    Scales,
    Notes,
    /// Tolerance frames, surface signs, tables and numbers in a circle or a hexagon.
    Marks,
    /// A finish, a hardness, a coat, a torque, a weight, each with what it is.
    Works,
    /// Texts of the title block that are in none of its fields.
    TitleBlock,
    Pictures,
    /// Edges over a shaded picture that were left out (on_picture.rs).
    Pictorial,
    /// Numbers in circles that were taken as those of an inspection plan.
    Plan,
    /// A picture with more pieces of lines than are followed: the shortest, and what lies outside of the frame, were left out.
    Crowded,
    /// A watermark or a pale face of a picture was taken out before it was read.
    Washed,
    /// A table of sizes: the drawing names its sizes by letters, and their numbers stand in the table.
    Tables,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    pub topic: Topic,
    pub text: String,
    /// The same one by one and all of them, for a list: the text, a length or a number, and why it is not used. Each text is whole:
    /// who judges it needs its end too, and who shows it cuts it (#469).
    pub each: Vec<[String; 2]>,
}

/// Each text once, with its reason.
fn once(all: &[&Left]) -> Vec<[String; 2]> {
    let mut out: Vec<[String; 2]> = Vec::new();
    for l in all {
        let one = [readable(&l.text), l.why.said().to_string()];
        if !out.contains(&one) {
            out.push(one);
        }
    }
    out
}

/// In quotes, each once. `why`: with the reason.
fn list(all: &[[String; 2]], why: bool) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    for [text, reason] in all {
        let text = shown(text);
        let one = if why {
            format!("\"{text}\" ({reason})")
        } else {
            format!("\"{text}\"")
        };
        if !out.contains(&one) {
            out.push(one);
        }
    }
    named(&out)
}

/// Texts without a reason.
pub fn plain(all: Vec<String>) -> Vec<[String; 2]> {
    all.into_iter().map(|t| [t, String::new()]).collect()
}

pub fn named(all: &[String]) -> Option<String> {
    let more = match all.len() {
        0 => return None,
        n if n > MOST => format!("; and {} more", n - MOST),
        _ => String::new(),
    };
    Some(all[..all.len().min(MOST)].join("; ") + &more)
}

fn general(sizes: &Sizes) -> Option<Aside> {
    let g = &sizes.general;
    if g.sure() && !g.alone.is_empty() {
        let each = plain(g.alone.iter().map(|a| readable(a)).collect());
        let all = list(&each, false)?;
        return Some(Aside {
            topic: Topic::Angles,
            text: format!(
                "Check the tolerance for angles: {all} stands alone, and was taken for all angles. It can be of one place."
            ),
            each,
        });
    }
    let asked = g.questions.iter();
    let asked: Vec<[String; 2]> = asked
        .map(|q| [readable(&q.text), q.why.to_string()])
        .collect();
    let is_asked = !asked.is_empty();
    let (each, before) = if is_asked {
        let before =
            "The general tolerance of the drawing is not clear, so it was given to no size";
        (asked, before)
    } else {
        let before = "The general tolerance for angles is not clear, and was given to none";
        (
            plain(g.angles.iter().map(|a| readable(a)).collect()),
            before,
        )
    };
    let text = list(&each, is_asked)?;
    Some(Aside {
        topic: Topic::General,
        text: format!("{before}: {text}."),
        each,
    })
}

/// How long the lines are by the scale, so that a person finds them.
fn no_number(sizes: &Sizes) -> Option<Aside> {
    let lines = &sizes.bare;
    let begin = match lines.len() {
        0 => return None,
        1 => "1 dimension line has no number that could be read".to_string(),
        n => format!("{n} dimension lines have no number that could be read"),
    };
    let scale = &sizes.scale;
    let known = scale.per_point.or(scale.per_words).zip(scale.unit);
    let one = |l: &[[f64; 2]; 2]| match known {
        None => String::new(),
        Some((by, Unit::Mm)) => format!("{:.1} mm", distance(l[0], l[1]) * by),
        Some((by, Unit::Inch)) => format!("{:.2} inch", distance(l[0], l[1]) * by),
    };
    let each: Vec<String> = lines.iter().map(one).collect();
    let long = known.and_then(|_| named(&each));
    let long = long.map_or(String::new(), |l| format!(". By the scale: about {l}"));
    Some(Aside {
        topic: Topic::NoNumber,
        text: format!("{begin}{long}. Look which size is missing."),
        each: plain(each),
    })
}

/// Does a text that names a scale say more than that and the name of a view: SCALE 1:1, ALL CHAMFERS 1 X 45°? The two numbers of a
/// scale can also be texts of their own, and those say no more.
fn is_more_than_scale(text: &str) -> bool {
    let text = tidy(text);
    let Some(m) = SCALE.find(&text) else {
        return false;
    };
    let rest = OF_SCALE.replaced(&format!("{} {}", m.before(), m.after()), |_| " ".into());
    let rest = tidy(rest.trim_matches(|c: char| !c.is_alphanumeric()));
    !rest.is_empty() && !is_idle(&rest, false)
}

/// Whether it is the date or the number of the sheet and nothing else: no size of a part.
pub fn counts_sheets(text: &str) -> bool {
    let text = tidy(text);
    OF_SHEET.is(&text) || is_month(&text)
}

/// A caption or a name says nothing about the shape. What has a number, is a whole sentence or has one of the words of `speaks.rs`
/// can. That the letters of a field or of the scale are somewhere in it does not make it one of them.
fn is_loose_in_title(sizes: &Sizes, text: &str) -> bool {
    let mut text = tidy(text);
    if counts_sheets(&text) {
        return false;
    }
    // What speaks of the shape is looked for in all of it: 1/4 THK looks like a scale too.
    if speaks_of_shape(&text) || shows_a_blank(&text) {
        return true;
    }
    let scale = &sizes.scale;
    let said = scale_of(&text).map(|s| s.text);
    let is_said = |s: String| scale.said.iter().chain(&scale.unsure).any(|o| *o == s);
    if said.is_some_and(is_said)
        && let Some(m) = SCALE.find(&text)
    {
        // What stands beside the scale is looked at alone.
        text = format!("{} {}", m.before(), m.after());
    }
    text.contains(|c: char| c.is_ascii_digit()) || text.split_whitespace().count() > 2
}

fn left(sizes: &Sizes) -> [Option<Aside>; 5] {
    let of = |is: &dyn Fn(&Left) -> bool| -> Vec<&Left> {
        // Whether a sheet ends at that frame was found out by a rule: what it left out is named, whatever it is.
        let idle = |l: &Left| l.why != Why::Outside && is_idle(&l.text, l.why == Why::Title);
        let free = |l: &&Left| is(l) && !l.used && !idle(l);
        sizes.left.iter().filter(free).collect()
    };
    let letters = |t: &str| t.chars().count();
    let tolerances = of(&|l| l.why == Why::Tolerance);
    let notes = of(&|l| match l.why {
        Why::Note | Why::Strange | Why::Outside => true,
        // 4 and B name a zone of the sheet. A longer text there is something else.
        Why::Zone => letters(l.text.trim()) > 2,
        Why::Scale => is_more_than_scale(&l.text),
        _ => false,
    });
    let marks = of(&|l| match l.why {
        Why::Frame | Why::Finish | Why::Flag | Why::Table => true,
        // A letter names a view or a section.
        Why::Letter => {
            let number: Option<usize> = l.text.trim().parse().ok();
            number.is_some_and(|n| sizes.plan.is_none_or(|most| n > most))
        }
        _ => false,
    });
    let works = once(&of(&|l| matches!(l.why, Why::Work(_))));
    let block = of(&|l| l.why == Why::Title && is_loose_in_title(sizes, &l.text));
    let one = |topic, all: Vec<&Left>, why, before: &str| {
        let each = once(&all);
        Some(Aside {
            topic,
            text: format!("{before}: {}.", list(&each, why)?),
            each,
        })
    };
    [
        one(
            Topic::Tolerances,
            tolerances,
            false,
            "These tolerances stand at no size for sure. No size has them, and one may need them",
        ),
        one(
            Topic::Notes,
            notes,
            false,
            "They stand on the drawing, and nothing was made from them",
        ),
        one(
            Topic::Marks,
            marks,
            true,
            "They stand on the drawing, and are not read",
        ),
        named(
            &works
                .iter()
                .map(|[text, what]| format!("{what} {}", shown(text)))
                .collect::<Vec<_>>(),
        )
        .map(|all| Aside {
            topic: Topic::Works,
            text: format!("They say how the part is made, and are no sizes: {all}."),
            each: works,
        }),
        one(
            Topic::TitleBlock,
            block,
            false,
            "They stand in the title block, and are not used",
        ),
    ]
}

/// What the file has besides its drawing.
fn file(page: &Page, sizes: &Sizes) -> [Option<Aside>; 6] {
    let some = |topic, n: usize, text: String| {
        let each = plain(vec![n.to_string()]);
        (n > 0).then_some(Aside { topic, text, each })
    };
    let comments = page.comments.len() + page.comments_left;
    let hidden = page.texts.iter().filter(|t| t.unsure);
    let hidden = plain(hidden.map(|t| readable(&t.text)).collect());
    // When that is why no size was found, it is said there.
    let is_told = !sizes.drawn.is_empty() && page.no_sizes(sizes) == Some(NoSizes::Drawn);
    let drawn = if is_told { 0 } else { sizes.drawn.len() };
    [
        some(
            Topic::Drawn,
            drawn,
            format!(
                "Letters that are drawn as lines are not read ({drawn} words or numbers). Compare the drawing with the sizes."
            ),
        ),
        some(
            Topic::Unseen,
            sizes.unseen,
            format!(
                "Texts that are invisible, very small, very large, cut away or far outside of the page are not read ({}). Compare the drawing with the sizes.",
                sizes.unseen
            ),
        ),
        list(&hidden, false).map(|t| Aside {
            topic: Topic::Hidden,
            text: format!(
                "The file also has hidden texts, and it is not sure whether the drawing shows these: {t}."
            ),
            each: hidden,
        }),
        some(
            Topic::Comments,
            comments,
            format!("Comments, stamps and form fields are not read as sizes ({comments})."),
        ),
        some(
            Topic::Pictures,
            page.images,
            format!("What stands in a picture on the page is not read ({}).", page.images),
        ),
        some(
            Topic::Pictorial,
            page.drawn_over,
            format!(
                "The edges that are drawn over a shaded picture of the part were left out ({}). They show it aslant and are no view.",
                page.drawn_over
            ),
        ),
    ]
}

/// The most important ones first.
pub fn asides(page: &Page, sizes: &Sizes) -> Vec<Aside> {
    let [tolerances, notes, marks, works, block] = left(sizes);
    let [drawn, unseen, hidden, comments, pictures, pictorial] = file(page, sizes);
    let [crowded, washed] = of_picture(page);
    let scales = &sizes.scale.unsure;
    let several = (scales.len() > 1).then(|| named(scales)).flatten();
    let scales = several.map(|t| Aside {
        topic: Topic::Scales,
        text: format!("The sheet names more than one scale, and none was taken: {t}."),
        each: plain(scales.clone()),
    });
    // Numbers that point into the views are no inspection plan.
    let points = |s: &Sign| matches!(s, Sign::Circles(_));
    let plan = sizes.plan.filter(|_| !sizes.assembly.iter().any(points));
    let plan = told(plan, &sizes.numbered).map(|[text, short]| Aside {
        topic: Topic::Plan,
        text,
        each: plain(vec![short]),
    });
    let (general, bare) = (general(sizes), no_number(sizes));
    let all = [
        crowded,
        washed,
        drawn,
        general,
        tolerances,
        bare,
        not_read(page),
        tables(sizes),
        unseen,
        hidden,
        comments,
        scales,
        notes,
        marks,
        works,
        block,
        pictures,
        pictorial,
        plan,
    ];
    all.into_iter().flatten().collect()
}
