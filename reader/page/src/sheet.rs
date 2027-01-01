//! What the page says about the whole sheet: the general tolerance, the title block, the texts that are no sizes, the lines.
//! Provenance: the form is that of `readPage` in `web/page/read.js` and of `web/page/linework.js`, of this repository.

use crate::assumed;
use pdf2sc_reader::sizes::{
    Aside, Common, Field, For, General, Holes, Open, Scale, Sizes, State, Title, Topic, Why,
    are_several,
};
use pdf2sc_reader::{LineKind, Page};
use serde_json::{Value, json};

/// Half of the width of the box around a line without a number, in points.
const BESIDE: f64 = 4.0;
/// Numbers without a line, when no line of the sheet is one.
const LOST: usize = 3;
/// Of the page: a smaller picture is a logo, and nothing is said about it.
pub const PICTURE: f64 = 0.1;

fn common(c: &Common) -> Value {
    let rules = c.rules.iter().map(|r| {
        let (of, places) = match r.of {
            For::All => ("all", None),
            For::Decimals(places) => ("decimals", places),
            For::Fractions => ("fraction", None),
            For::Angles => ("angle", None),
        };
        json!({"for": of, "places": places, "upper": r.tolerance.upper, "lower": r.tolerance.lower})
    });
    json!({"rules": rules.collect::<Vec<_>>(), "standard": c.standard})
}

fn why_open(why: Open) -> &'static str {
    match why {
        Open::Words => "words",
        Open::Changes => "changes",
        Open::Alone => "alone",
        Open::Empty => "empty",
        Open::Beside => "beside",
        Open::Two => "two",
        Open::Limited => "limited",
        Open::Unit => "unit",
        Open::Unclear => "unclear",
    }
}

pub fn general(g: &General) -> Value {
    let state = match g.questions.is_empty() {
        true if g.basic.is_some() => "basic",
        true if g.sure() => "read",
        true => "none",
        false => "doubt",
    };
    let own = common(&Common {
        rules: g.rules.clone(),
        standard: g.standard.clone(),
    });
    let place = if g.in_title {
        "in the title block"
    } else {
        "on the drawing"
    };
    let doubts = g.questions.iter().map(
        |q| json!({"text": q.text, "why": why_open(q.why), "use": q.says.as_ref().map(common)}),
    );
    json!({
        "state": state, "text": g.text, "rules": own["rules"], "standard": g.standard, "unit": g.unit.map(|u| u.to_string()),
        "place": (!g.text.is_empty()).then_some(place), "left": g.in_part.then_some(&g.text),
        "angles": g.angles, "doubts": doubts.collect::<Vec<_>>(), "basic": g.basic,
    })
}

pub fn title(t: &Title) -> Value {
    let field = |f: &Field| json!({"text": f.text, "others": f.others, "says": f.says});
    json!({
        "part_name": field(&t.part_name), "drawing_number": field(&t.drawing_number), "revision": field(&t.revision),
        "material": field(&t.material),
    })
}

pub fn scale(sizes: &Sizes) -> Value {
    let s: &Scale = &sizes.scale;
    let state = match s.state {
        State::None => "none",
        State::Lines => "lines",
        State::Words => "words",
        State::Agree => "agree",
        State::Differ => "differ",
        State::Unit => "unit",
    };
    let said = s.said.as_ref().zip(s.ratio);
    let said = said.map(|(text, [of, to])| json!({"of": of, "to": to, "text": text}));
    json!({
        "state": state, "unit": s.unit.map(|u| u.to_string()), "perPoint": s.per_point, "perWords": s.per_words, "said": said,
        "fit": s.fit, "of": s.of, "not": s.not,
    })
}

fn why(why: Why) -> &'static str {
    match why {
        Why::Title => "title",
        Why::Table => "table",
        Why::Zone => "zone",
        Why::Outside => "outside",
        Why::Frame => "frame",
        Why::Scale => "scale",
        Why::Letter => "letter",
        Why::Flag => "flag",
        Why::Finish => "finish",
        // A finish or a hardness by its words (works.rs): the page knows it as a note.
        Why::Note | Why::Work(_) => "note",
        Why::Strange => "strange",
        Why::Nil => "zero",
        Why::Second => "second",
        Why::Joined => "joined",
        Why::Tolerance => "tolerance",
    }
}

/// A thin box around a line without a number.
fn bare([p, q]: [[f64; 2]; 2]) -> Value {
    let [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    let long = dx.hypot(dy);
    let [u, v] = [dx, dy].map(|d| if long > 0.0 { d / long } else { 0.0 });
    let across =
        |[x, y]: [f64; 2], s: f64| [x - s * v, y + s * u].map(|n| (n * 100.0).round() / 100.0);
    let corners = [
        across(p, -BESIDE),
        across(q, -BESIDE),
        across(q, BESIDE),
        across(p, BESIDE),
    ];
    json!({"why": "line", "text": format!("a line of {long:.0} points"), "box": corners, "own": true})
}

pub fn comments(page: &Page) -> Vec<Value> {
    let all = page.comments.iter();
    all.map(|c| json!({"why": "comment", "text": c.text, "box": c.corners}))
        .collect()
}

/// Does this place lie in the box, whichever way that is turned?
fn holds([a, b, _, d]: &[[f64; 2]; 4], p: [f64; 2]) -> bool {
    [b, d].into_iter().all(|to| {
        let [x, y] = [to[0] - a[0], to[1] - a[1]];
        let along = (p[0] - a[0]) * x + (p[1] - a[1]) * y;
        along > 0.0 && along < x * x + y * y
    })
}

/// A text whose last letter can stand in its frame as another sign: .010 M.
fn ends_as_sign(text: &str) -> bool {
    text.ends_with(|c: char| c.is_ascii_uppercase())
}

/// Everything on the sheet that is no size, with its reason and its place.
pub fn others(page: &Page, sizes: &Sizes) -> Vec<Value> {
    let mut out: Vec<Value> = sizes.bare.iter().map(|l| bare(*l)).collect();
    // The texts of a frame stand in its words; one that is in none of its cells stands there by itself.
    let in_frame = |text: &str| sizes.frames.iter().any(|f| f.text.contains(text));
    // A letter in a circle there is one of its signs: Ⓜ.
    let is_sign = |c: &[[f64; 2]; 4]| {
        let at = [0, 1].map(|i| (c[0][i] + c[2][i]) / 2.0);
        sizes.frames.iter().any(|f| holds(&f.corners, at))
    };
    for l in &sizes.left {
        let its = match l.why {
            Why::Frame if in_frame(&l.text) || ends_as_sign(&l.text) && is_sign(&l.corners) => {
                continue;
            }
            Why::Letter if is_sign(&l.corners) => continue,
            Why::Frame => Why::Note,
            other => other,
        };
        out.push(
            json!({"why": why(its), "text": l.text, "box": l.corners, "own": l.is_of_the_sheet()}),
        );
    }
    let frames = sizes.frames.iter();
    out.extend(frames.map(|f| json!({"why": "frame", "text": f.text, "box": f.corners})));
    out.extend(comments(page));
    out
}

/// What the file itself makes doubtful, whatever its page shows.
fn of_file(page: &Page) -> Vec<String> {
    let all = [
        (
            page.font_missing,
            "A font of this PDF could not be read, so some signs may be missing. Compare the numbers with the drawing.",
        ),
        (
            page.damaged,
            "This PDF is damaged at one place, or a piece of it is missing. Lines or numbers may be missing: compare the sizes with the drawing.",
        ),
        (
            page.unsure > 0,
            "This PDF may hide some lines, or gives them no place on the sheet. Look whether the drawing shows them all.",
        ),
    ];
    let all = all.into_iter().filter(|a| a.0);
    all.map(|a| a.1.to_string()).collect()
}

/// The rows of a table of holes that fit no circle (docs/decisions/201-hole-table.md). Each is a size without a number too (size.rs).
fn off(h: &Holes) -> impl Iterator<Item = String> {
    h.off.iter().map(|row| {
        format!("A row of the table of holes fits no circle: {}. The place or the size in the table is another one than that of the circle.", row.text)
    })
}

/// One sentence for each sign that the sheet shows several parts (#293): their sizes are all in one list here.
fn several(sizes: &Sizes) -> impl Iterator<Item = String> {
    let how = match are_several(&sizes.assembly) {
        true => "shows several parts, not one",
        false => "may show several parts",
    };
    let signs = sizes.assembly.iter();
    signs.map(move |sign| format!("The sheet {how}: {sign}."))
}

/// What was not read, or is not sure, and is in no list of the page. `picture`: the page is read as a picture too.
pub fn lost(page: &Page, sizes: &Sizes, picture: bool) -> Vec<String> {
    let mut out = of_file(page);
    out.extend(several(sizes));
    let is_told = |a: &Aside| match a.topic {
        Topic::NoNumber
        | Topic::Unseen
        | Topic::Unread
        | Topic::Hidden
        | Topic::Comments
        | Topic::Scales
        | Topic::Crowded
        | Topic::Washed
        | Topic::Tables
        | Topic::Drawn => true,
        Topic::Pictures => page.pictured > PICTURE && !picture,
        _ => false,
    };
    let asides = page.asides(sizes).into_iter().filter(is_told);
    out.extend(asides.map(|a| match a.topic {
        Topic::NoNumber => format!("{} Below the list in step 2 you can see where.", a.text),
        _ => a.text,
    }));
    let is_placed = |s: &&pdf2sc_reader::sizes::Size| !s.points.is_empty();
    let alone = sizes.sizes.len();
    if alone >= LOST && sizes.bare.is_empty() && !sizes.sizes.iter().any(|s| is_placed(&s)) {
        out.push(format!(
            "The page found no dimension line on this sheet, so none of its {alone} numbers is joined to one. If the drawing has such lines, their arrows have a form that the page does not know, and you mark the sizes by hand."
        ));
    }
    out.extend(sizes.holes.iter().flat_map(off));
    out.extend(assumed::told(page, sizes));
    out
}

/// What a person should know about the page and does not see in the list: first about the tolerances for many sizes.
pub fn tell(page: &Page, sizes: &Sizes, lost: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    if sizes.general.sure() {
        out.push(format!(
            "The general tolerance of the drawing is read: {}. It holds for the sizes that have none of their own: step 2 says it at each.",
            sizes.general.text
        ));
    }
    if let Some(note) = &sizes.general.basic {
        out.push(format!(
            "The drawing calls each size without a tolerance basic, so none gets a general one: {note}"
        ));
    }
    let asides = page.asides(sizes);
    let of = |topics: &[Topic]| -> Vec<String> {
        let all = asides.iter().filter(|a| topics.contains(&a.topic));
        all.map(|a| a.text.clone()).collect()
    };
    out.extend(of(&[Topic::General, Topic::Angles, Topic::Tolerances]));
    out.extend(lost.iter().cloned());
    out.extend(of(&[Topic::Plan]));
    out
}

pub fn lines(all: &[LineKind]) -> Value {
    let one =
        |k: &LineKind| json!({"width": k.width, "dash": k.dash, "lines": k.lines, "arcs": k.arcs});
    all.iter().map(one).collect()
}
