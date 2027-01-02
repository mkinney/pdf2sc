//! What the program of today answers for a small case, one slice at a time. Each answer is a line of plain words, as tools/score/README.md
//! lists them; `marked` and `asked` say that it is not sure. Nothing here judges.
//! Provenance: original code on the public interfaces of reader/, plugin/ and plugin/importer.

use crate::case::Case;
use pdf2sc_importer::Want;
use pdf2sc_importer::score::{End, Made, REFUSED, from_file, from_page, settled};
use pdf2sc_plugin::build::broken::close_up;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::{Projection, Unit};
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::sizes::{Kind, places_of, statements_of, texts_of};
use pdf2sc_reader::{Drawing, sizes};
use pdf2sc_sheet::{Shows, Slice};
use std::collections::HashSet;

/// What one slice says.
pub type Said = Result<Vec<String>, String>;

fn n(value: f64) -> String {
    let short = (value * 100.0).round() / 100.0 + 0.0;
    short.to_string()
}

fn all(values: &[f64]) -> String {
    let all: Vec<String> = values.iter().map(|v| n(*v)).collect();
    all.join(" ")
}

pub fn look(slice: &str, case: &Case) -> Said {
    match slice {
        "1" if !case.which.is_empty() => crate::kinds::kinds(case),
        "1" => page(case),
        "3" => texts(case),
        "4" => statements(case),
        "5" => views(case),
        "6" => places(case),
        "7" => ties(case),
        "8" => settle(case),
        "9" => built(case, &outline),
        "10" => built(case, &features),
        "10b" => built(case, &depth),
        "11" => check(case),
        "12" => report(case),
        _ => {
            let known = Slice::ALL.iter().any(|s| s.number() == slice);
            let why = if known {
                "has no small cases here"
            } else {
                "is none"
            };
            Err(format!("slice {slice} {why}"))
        }
    }
}

/// Slice 1: what is drawn.
fn page(case: &Case) -> Said {
    let drawing = Drawing::open(case.bytes()).map_err(|why| why.to_string())?;
    let page = match drawing.read(0) {
        Ok(page) => page,
        Err(why) => return Ok(vec![format!("asked {why}")]),
    };
    let mut out = Vec::new();
    for ([a, b], pen) in &page.lines {
        let how = pen.as_ref().map_or("none", |p| p.dash);
        let wide = pen.as_ref().map_or("-".into(), |p| n(p.width));
        out.push(format!(
            "line {} {} {how}",
            all(&[a[0], a[1], b[0], b[1]]),
            wide
        ));
    }
    for (arc, pen) in &page.arcs {
        let turn = arc.sweep.to_degrees().round();
        let at = all(&[arc.centre[0], arc.centre[1], arc.radius]);
        out.push(format!("round {at} {turn} {}", pen.dash));
    }
    for text in &page.texts {
        out.push(format!("text {} {}", all(&text.at), text.text));
    }
    out.push(format!("filled {}", page.fills.len()));
    if page.unseen + page.unsure > 0 || page.font_missing {
        out.push("marked something may be hidden".into());
    }
    Ok(out)
}

/// Slice 3: which pieces are one text, and of what kind.
fn texts(case: &Case) -> Said {
    let runs = statements_of(texts_of(&case.page, &HashSet::new()), None).runs();
    let one = |r: &pdf2sc_sheet::Run| {
        let kind = format!("{:?}", r.kind).to_lowercase();
        format!("text {kind} {}", r.words)
    };
    let found = case.page.sizes_in(None).map_err(|why| why.to_string())?;
    let sizes = found.sizes.iter().chain(&found.loose).map(with);
    let notes = found.notes.iter().map(|n| format!("note {}", n.text));
    Ok(runs.iter().map(one).chain(sizes).chain(notes).collect())
}

/// A size with all that was put to it from other texts. The reader joins these only when it knows the places.
fn with(size: &sizes::Size) -> String {
    let mut out = vec!["with".to_string()];
    if size.counted {
        out.push(format!("{}X", size.count));
    }
    out.push(size.text.replace(' ', ""));
    if let Some(t) = size.tolerance {
        out.push(format!("tolerance {} {}", n(t.upper), n(t.lower)));
    }
    out.extend(size.words.iter().cloned());
    out.join(" ")
}

/// Slice 4: what each text says by itself.
fn statements(case: &Case) -> Said {
    let said = statements_of(texts_of(&case.page, &HashSet::new()), None);
    let mut out = Vec::new();
    for claim in said.readings() {
        let read = claim.value();
        let value = read.value.map_or("?".into(), n);
        let sort = format!("{:?}", read.sort).to_lowercase();
        out.push(format!("says {sort} {value} x{}", read.count));
        if !claim.is_sure() {
            out.push(format!("marked {sort} {value}"));
        }
    }
    Ok(out)
}

/// Slice 5: which lines are which view, and seen from where.
fn views(case: &Case) -> Said {
    let file = case.file()?;
    let Some(views) = Sketches::new(&file, false) else {
        return Ok(vec!["asked no views".into()]);
    };
    let (features, _) = views.features(1);
    let mut out = Vec::new();
    for (view, feature) in views.outlines().iter().zip(&features) {
        let name = feature["name"].as_str().unwrap_or_default();
        let from = ["front", "above", "below", "right", "left", "behind"];
        let words: Vec<&str> = name.split([' ', ',', '(', ')']).collect();
        let from = from.iter().find(|w| words.contains(w)).unwrap_or(&"-");
        out.push(format!("view {} {from}", all(&view.bounds)));
    }
    let rows = views.of_views();
    if let Some([row, _]) = rows.first() {
        let parts = if views.is_one() {
            "one"
        } else if row.contains("not sure") || row.contains("Whose") {
            out.push(format!("marked {row}"));
            "unsure"
        } else {
            "several"
        };
        out.push(format!("parts {parts}"));
    }
    out.extend(rows.iter().skip(1).map(|[row, _]| format!("marked {row}")));
    Ok(out)
}

/// Slice 6: the places that arrows and thin lines mark. The program of today has every circle in this list, and finds which one an arrow
/// points at only with the number: the cases of slice 7 ask for that.
fn places(case: &Case) -> Said {
    let said = statements_of(texts_of(&case.page, &HashSet::new()), None);
    let one = |s: &pdf2sc_sheet::Span| match s.shows {
        Shows::Length => format!("length {} {}", all(&s.from), all(&s.to)),
        Shows::Round { middle, radius } => format!("round {} {}", all(&middle), n(radius)),
        Shows::Angle { corner } => format!("angle {}", all(&corner)),
    };
    Ok(places_of(said).spans().iter().map(one).collect())
}

/// The middle and the radius of the round through three places.
fn round(points: &[[f64; 2]]) -> Option<[f64; 3]> {
    let (middle, radius) = pdf2sc_plugin::build::page::circle(points)?;
    Some([middle[0], middle[1], radius])
}

/// Slice 7: which number stands at which place.
fn ties(case: &Case) -> Said {
    let found = case.page.sizes_in(None).map_err(|why| why.to_string())?;
    let mut out = Vec::new();
    for size in found.sizes.iter().chain(&found.loose) {
        let text = size.text.replace(' ', "");
        let at = match (size.kind, size.points.as_slice()) {
            (_, []) => {
                out.push(format!("asked where {text} belongs"));
                continue;
            }
            (Kind::Diameter | Kind::Radius, points @ [_, _, _]) => {
                round(points).map_or("?".into(), |r| format!("round {}", all(&r)))
            }
            (_, points) => all(&points.concat()),
        };
        out.push(format!("tie {text} {at}"));
        if !size.doubts.is_empty() {
            out.push(format!("marked {text}: {:?}", size.doubts));
        }
    }
    Ok(out)
}

fn name_of(projection: Projection) -> &'static str {
    match projection {
        Projection::First => "first",
        Projection::Third => "third",
    }
}

/// Slice 8: one unit, one scale and one projection. With sizes in the case, the projection is the one in which the part fits its lines.
fn settle(case: &Case) -> Said {
    if !case.sizes.is_empty() {
        return settled_by_lines(case);
    }
    let mut page = case.page.clone();
    let word = sizes::sheet_facts(&page, &page.sizes_in(None).map_err(|w| w.to_string())?);
    page.scanned = false;
    let found = match settled(page) {
        Ok(found) => found,
        Err(why) => return Ok(vec![format!("asked {}", why.rule)]),
    };
    let mut out = Vec::new();
    match found.unit {
        Some(Unit::Inch) => out.push("unit inch".into()),
        Some(_) => out.push("unit mm".into()),
        None => out.push("unit ?".into()),
    }
    if !found.is_said {
        out.push("marked the unit is a guess".into());
    }
    out.push(format!("scale {}", found.scale.map_or("?".into(), n)));
    if found.scale_is_open {
        out.push("marked the scale".into());
    }
    match found.projection {
        Some(which) => out.push(format!("projection {}", name_of(which))),
        None => out.push("projection ?".into()),
    }
    if word.parts.value.is_some_and(|p| p.several) {
        out.push("marked several parts".into());
    }
    Ok(out)
}

fn settled_by_lines(case: &Case) -> Said {
    Ok(match from_file(case.file()?) {
        Ok(made) => {
            // What was assumed stands before the colon; what would be so in the other projection stands behind it.
            let name = |w: &str| format!("{w}-angle projection, which the");
            let its = |w: &str| {
                let said = |t: &&String| t.split(':').next().is_some_and(|t| t.contains(&name(w)));
                made.assumed.iter().find(said)
            };
            let said = case.projection.as_deref();
            let by_lines = ["third", "first"].into_iter().find(|w| its(w).is_some());
            match said.or(by_lines) {
                Some(which) => {
                    let mut out = vec![format!("projection {which}")];
                    // Nothing on the sheet says it, and no line does: a guess (usual_way.rs).
                    let guess = its(which).filter(|t| t.starts_with(&name(which)));
                    out.extend(guess.map(|t| format!("marked {t}")));
                    out
                }
                None => vec!["projection either".into()],
            }
        }
        Err(why) if why.rule == NO_PROJECTION => vec!["asked the projection".into()],
        Err(why) => vec![format!("asked {}: {}", why.rule, why.about)],
    })
}

/// Marks that each part from such a sheet gets, whatever its sizes are, and the help that stands behind a mark. They belong to slice 12, and
/// slices 9 to 11 are not judged by them.
const OF_THE_SHEET: [&str; 4] = [
    "shows no hidden lines",
    "one width of line",
    "The comment of each doubtful size",
    "In Parameters it is",
];

fn marks(made: &Made) -> Option<String> {
    let all = made.asked.iter().chain(&made.assumed);
    let all = all.chain(made.told.iter().skip(1)).cloned();
    let why: Vec<String> = all
        .filter(|w| !OF_THE_SHEET.iter().any(|one| w.contains(one)))
        .collect();
    (made.check && !why.is_empty()).then(|| format!("marked {}", why.join(" | ")))
}

fn built(case: &Case, tell: &dyn Fn(&Made) -> Vec<String>) -> Said {
    let mut file = case.file()?;
    // The importer does this before it builds, and a view that it closed is a guess (as_drawn.rs).
    let closed = close_up(&mut file);
    Ok(match from_file(file) {
        Ok(made) => {
            let mut out = tell(&made);
            out.extend(marks(&made));
            out.extend(closed.iter().map(|row| format!("marked {row}")));
            out
        }
        Err(why) => vec![format!("asked {}: {}", why.rule, why.about)],
    })
}

/// Slice 9: what kind of part, and how large outside.
fn outline(made: &Made) -> Vec<String> {
    let mut long = made.long;
    long.sort_by(|a, b| b.total_cmp(a));
    vec![format!("kind {}", made.kind), format!("box {}", all(&long))]
}

/// Slice 10: which holes, and where. Each by the axis that it runs along, and its place in the two others from the lowest corner.
/// Behind them how long the part is along x, y and z: a mark can name a place from the far edge.
fn features(made: &Made) -> Vec<String> {
    let one = |h: &pdf2sc_importer::score::Hole| {
        let axis = ["x", "y", "z"][h.axis];
        format!("hole {} {axis} {}", n(h.wide), all(&h.at))
    };
    let volume = format!("volume {}", made.volume.round());
    let limits = made.sizes.iter().filter_map(limits);
    let holes = made.holes.iter().map(one);
    let long = format!("long {}", all(&made.long));
    holes.chain([volume, long]).chain(limits).collect()
}

/// The size and its limits, when its comment in the design has some.
fn limits([size, comment]: &[String; 2]) -> Option<String> {
    let (_, its) = comment.split_once(", tolerance ")?;
    let is_number = |w: &&str| w.contains(|c: char| c.is_ascii_digit());
    let its: Vec<&str> = its.split_whitespace().take_while(is_number).collect();
    let size = size.split(' ').next()?;
    Some(format!("limits {size} {}", its.join(" ")))
}

/// Slice 10b: how deep each hole is.
fn depth(made: &Made) -> Vec<String> {
    let one = |h: &pdf2sc_importer::score::Hole| {
        let [from, to] = h.reach;
        let is_through = from < 1e-6 && to > made.long[h.axis] - 1e-6;
        let deep = if is_through {
            "through".into()
        } else {
            n(to - from)
        };
        format!("deep {} {deep}", n(h.wide))
    };
    let volume = format!("volume {}", made.volume.round());
    made.holes.iter().map(one).chain([volume]).collect()
}

/// Slice 11: whether the part that these sizes make shows the sheet.
fn check(case: &Case) -> Said {
    Ok(match from_file(case.file()?) {
        Ok(made) => ["check fits".into()]
            .into_iter()
            .chain(marks(&made))
            .collect(),
        Err(why) if REFUSED.contains(&why.rule.as_str()) => {
            vec!["check differs".into(), format!("because {}", why.about)]
        }
        Err(why) => vec![format!("asked {}: {}", why.rule, why.about)],
    })
}

/// Slice 12: what the person hears.
fn report(case: &Case) -> Said {
    let end: End = if case.sizes.is_empty() {
        from_page(case.page.clone(), Want::default())
    } else {
        from_file(case.file()?)
    };
    Ok(match end {
        Ok(made) => {
            let name = if made.check { "check" } else { "plain" };
            let rows = made.told.iter().chain(&made.asked);
            let rows = rows.map(|row| format!("row {row}"));
            [format!("name {name}")].into_iter().chain(rows).collect()
        }
        Err(why) => vec![
            "name none".into(),
            format!("row {} {}", why.rule, why.about),
        ],
    })
}
