//! What the page says and asks before it saves a SolidCraft file (#189), and the file itself. When one answer of the person is
//! all that is missing, the page asks for it: one question, with what its answer changes in the file of dimensions.
//! Provenance: original code. Whether a part can be built, and what is missing, only the plugin's rules say.

use crate::here::here;
use crate::questions::{AsRound, ask, lengths, line, on_the_file, plate, round_part};
use pdf2sc_plugin::answers::{MIDDLE, missing};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::flat::is_thickness;
use pdf2sc_plugin::build::floors::TOO_DEEP;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::look_odd::Yes;
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::sane::why as probably;
use pdf2sc_plugin::build::scale::on_part;
use pdf2sc_plugin::build::true_scale::no_scale_in_two;
use pdf2sc_plugin::build::turned_reading::Round;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use pdf2sc_plugin::file::{self, File, Kind, Refused};
use pdf2sc_plugin::first::{First, Open, first};
use pdf2sc_plugin::mark;
use pdf2sc_plugin::short;
use pdf2sc_plugin::whole_sheet::is_row;
use pdf2sc_save::{Ready, Without, ready, without};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// What the page hands over: the file of dimensions, and why it is not sure about a size, by its number from 0.
#[derive(Deserialize)]
struct Asked {
    file: Value,
    #[serde(default)]
    doubts: BTreeMap<usize, Vec<String>>,
    /// The person has said that what is drawn in the middle is not meant to be there.
    #[serde(default)]
    not_in_the_middle: bool,
    /// Something on the drawing speaks against the unit of the file, also when the person chose it (web/page/unit.js).
    #[serde(default)]
    against_unit: bool,
    /// What else stands on the drawing and is in no size. What stands close to a size is in its words.
    #[serde(default)]
    texts: Vec<String>,
    /// The four corners of each of them.
    #[serde(default)]
    boxes: Vec<Vec<[f64; 2]>>,
    /// Those that are marks by their place, such as a number in a circle, by their numbers from 0.
    #[serde(default)]
    of_the_sheet: BTreeSet<usize>,
    /// The ends of the dimension lines without a number. None when the page has not read the drawing itself.
    #[serde(default)]
    unread: Option<Vec<[[f64; 2]; 2]>>,
    /// The sizes beside which the drawing says how often they are there, also once, by their numbers from 0.
    #[serde(default)]
    counted: BTreeSet<usize>,
    /// What the person has said to the questions of questions.rs. `plate`: the middle of the view that is one flat plate, on the
    /// page of the file; `despite`: the ends of the line that does not matter.
    #[serde(default)]
    plate: Option<[f64; 2]>,
    #[serde(default)]
    not_a_plate: bool,
    #[serde(default)]
    one_by_one: bool,
    #[serde(default)]
    despite: Option<[[f64; 2]; 2]>,
    #[serde(default)]
    not_despite: bool,
    #[serde(default)]
    round: Option<AsRound>,
    #[serde(default)]
    not_round: bool,
    /// The lengths that the reader took as diameters because the part is drawn round there (#301), by their numbers from 0, each with
    /// its two ends on the page of the file.
    #[serde(default)]
    no_sign: BTreeMap<usize, [[f64; 2]; 2]>,
}

impl Asked {
    /// What was taken for a round part, by the builder or by the reader. Who has confirmed each diameter of the reader has said yes.
    fn as_round(&self, file: &File, round: Option<Round>) -> Option<Round> {
        let size = |i: &usize| file.dimensions.get(*i);
        let is_round = |i: &usize| size(i).is_some_and(|d| d.kind == Kind::Diameter);
        let signs: Vec<usize> = self.no_sign.keys().copied().filter(is_round).collect();
        let is_open = signs.iter().any(|i| size(i).is_some_and(|d| !d.confirmed));
        if round.is_none() && !is_open {
            return None;
        }
        Round::and_read(round, signs)
    }

    /// What the page has read on the drawing and what is in no file.
    fn seen(&self, file: &mut File) {
        file.texts.clone_from(&self.texts);
        file.of_the_sheet.clone_from(&self.of_the_sheet);
        file.unread.clone_from(&self.unread);
        file.counted.clone_from(&self.counted);
        file.plate = self.plate;
        file.not_round = self.not_round;
        let turn = Turn::new(file.drawing.turn).ok();
        let line = self.despite.zip(turn);
        file.despite = line.map(|([a, b], turn)| Yes::To((turn.at(a), turn.at(b))));
        let boxes = self.boxes.iter().map(Vec::as_slice);
        let texts = self.texts.iter().map(String::as_str).zip(boxes);
        file.texts
            .extend(no_scale_in_two(&texts.collect::<Vec<_>>()));
    }
}

/// As the importer says it (plugin/importer/src/reasons.txt).
const OFF: &str = "a row of the table of holes that fits no circle";
const NO_NUMBER: &str = "a size without a number";

fn cannot(rule: &str, about: String, advice: String, sizes: &[usize]) -> Value {
    json!({"state": "cannot", "rule": rule, "about": about, "advice": advice, "sizes": sizes})
}

/// A file as the plugin reads it, with all sizes taken as they stand.
fn opened(file: &Value) -> Result<File, Value> {
    let mut file = file::read(file.to_string().as_bytes()).map_err(|why| {
        let (Refused::Broken(why) | Refused::NotForUs(why)) = why;
        let advice = crate::here::on_the_page(&why);
        cannot("the sizes make no file", String::new(), advice, &[])
    })?;
    for d in &mut file.dimensions {
        d.confirmed = true;
    }
    Ok(file)
}

/// The number of a size as the drawing has it, or the words there when no number was read in them.
fn called(file: &File, i: usize) -> String {
    let d = file.dimensions.get(i);
    let text = d.and_then(|d| d.text.as_deref().or(d.words.as_deref()));
    text.map_or_else(|| format!("size {}", i + 1), |t| short(t, 40))
}

/// The question for the one length that is missing, with its two ends on the page of the file.
fn how_far(file: &File, why: &Stop) -> Option<Value> {
    let gap = why.gap.as_ref()?;
    let long = (gap.to[0] - gap.from[0]).hypot(gap.to[1] - gap.from[1]);
    let paper = on_part(&format!("<{long:.2}>"), &file.drawing);
    let text = format!(
        "How far is the marked place from {}? The page found no size for it. The lines of the drawing make it {paper}.",
        gap.end
    );
    let mut out = ask("place", &text, &[], &json!([]));
    out["points"] = json!(on_the_file(file, &[gap.from, gap.to]));
    Some(out)
}

/// The question that this reason comes to, or the reason.
fn stopped(asked: &Asked, file: &mut File, why: &Stop) -> Value {
    let rule = why.rule.as_str();
    // The page has no number for the depth in the note of a thread: there the note is meant.
    let on_page = |i: usize| file.dimensions.get(i)?.note_of(file);
    let mut sizes: Vec<usize> = Vec::new();
    for i in sizes_in(&why.about).map(|i| on_page(i).unwrap_or(i)) {
        if !sizes.contains(&i) {
            sizes.push(i);
        }
    }
    if rule == NO_NUMBER {
        let is_off = |i: &usize| file.dimensions.get(*i).is_some_and(|d| is_row(file, d));
        let off: Vec<usize> = sizes.iter().copied().filter(is_off).collect();
        if let [i, ..] = off[..] {
            let row = file.dimensions[i].words.as_deref().unwrap_or_default();
            let advice = "The place or the size in the table is another one than that of the circle. In step 2, mark the circle and type its size, or delete the row when the part has no such hole.";
            return cannot(OFF, short(row, 80), advice.into(), &off);
        }
    }
    if rule == TOO_DEEP {
        // The number that the person has typed is the first one to look at.
        sizes.sort_by_key(|i| !file.dimensions.get(*i).is_some_and(is_thickness));
    }
    if rule == NO_SIZE
        && !asked.not_in_the_middle
        && let Ok(mut again) = opened(&asked.file)
        && let Ok(middle) = missing(&mut again).map(|m| m.middle)
        && !middle.is_empty()
    {
        let part = |i: &usize| {
            let what = match file.dimensions.get(*i).map(|d| d.kind) {
                Some(Kind::Diameter) => "the hole",
                Some(Kind::Radius) => "the round",
                _ => "the distance",
            };
            format!("{what} {}", called(file, *i))
        };
        let parts: Vec<String> = middle.iter().map(part).collect();
        let text = format!(
            "Is this in the middle of its view: {}? It is drawn so, but no size says it.",
            parts.join(" and ")
        );
        return ask(
            "middle",
            &text,
            &middle,
            &json!([{"say": "Yes, in the middle", "words": MIDDLE}]),
        );
    }
    let open = Open {
        plate: asked.plate.is_none() && !asked.not_a_plate,
        // Who says that a hole is not in the middle, where it is drawn, does not go by the lines.
        lines: !(asked.one_by_one || asked.not_in_the_middle),
        length: true,
        middle: !asked.not_in_the_middle,
    };
    match first(file, why, &open) {
        First::Thickness => {
            let text = "How thick is the part? The page found one view, and no size for this.";
            return ask("thickness", text, &[], &json!([]));
        }
        First::Plate(its) => return plate(file, &its),
        First::Lines(new, taken) => return lengths(&new, &taken),
        First::Length => {
            if let Some(asks) = how_far(file, why) {
                return asks;
            }
        }
        First::Reason | First::Nothing => {}
    }
    let names = |all: &[usize]| {
        let all: Vec<String> = all.iter().map(|i| called(file, *i)).collect();
        all.join(", ")
    };
    match rule {
        NO_PROJECTION => {
            let text = "How do the views stand on this drawing? The page did not find it there, and the other way makes another part.";
            let choices = json!([
                {"say": "From the right stands at the right, from above stands above (third angle, usual in the US)", "projection": "third"},
                {"say": "From the right stands at the left, from above stands below (first angle, usual in Europe)", "projection": "first"},
            ]);
            return ask("projection", text, &[], &choices);
        }
        NO_DEPTH_AT_ALL if !sizes.is_empty() => {
            let mut text = format!(
                "Does the hole {} go through? The page found no size or word that says it.",
                names(&sizes)
            );
            // What speaks against it (unseen.rs).
            if let Some((_, against)) = why.about.split_once("; ") {
                text += &format!(" But {against}.");
            }
            return ask(
                "through",
                &text,
                &sizes,
                &json!([{"say": "Yes, it goes through", "words": "THRU"}]),
            );
        }
        _ => {}
    }
    let mut about = named(&why.about, |i| called(file, i));
    // Which size is probably the wrong one: it stands first, and it is lit first.
    let probably = probably(file);
    if !probably.is_empty() {
        let said = named(&probably, |i| called(file, i));
        about = format!("{about} {said}.").trim_start().into();
        let wrong = sizes_in(&probably).filter(|i| !sizes.contains(i));
        let wrong: Vec<usize> = wrong.collect();
        sizes.splice(0..0, wrong);
    }
    cannot(&why.rule, about, here(&why.rule), &sizes)
}

/// The part, or what the page says instead.
fn made(bytes: &[u8]) -> Result<Ready, Value> {
    let nothing = |_| {
        cannot(
            "the page lost its sizes",
            String::new(),
            "Reload the page.".into(),
            &[],
        )
    };
    let asked: Asked = serde_json::from_slice(bytes).map_err(nothing)?;
    let mut file = opened(&asked.file)?;
    asked.seen(&mut file);
    let middle = !asked.not_in_the_middle;
    if file.dimensions.is_empty() {
        return Err(json!({"state": "open"}));
    }
    if let Err(why) = assume(&mut file, middle) {
        return Err(stopped(&asked, &mut file, &why));
    }
    let as_it_is = file::read(asked.file.to_string().as_bytes());
    let mut as_it_is = as_it_is.map_err(|_| json!({"state": "open"}))?;
    asked.seen(&mut as_it_is);
    let no = asked.not_despite;
    let doubts = asked.doubts.clone();
    let part = ready(as_it_is.clone(), doubts, asked.against_unit, middle);
    let part = part.map_err(|why| match why.odd {
        Some(odd) if !no => line(&file, &why.about, odd),
        _ => cannot(&why.rule, why.about, why.more, &[]),
    })?;
    match asked.as_round(&as_it_is, part.round.clone()) {
        Some(its) if asked.round != Some(AsRound::new(&file, &its)) => {
            // The reader puts the sign before what it takes as a diameter, and the sheet has none there.
            let plain = |i| called(&file, i).trim_start_matches('\u{d8}').to_string();
            Err(round_part(&file, &its, &asked.no_sign, &plain))
        }
        _ => Ok(part),
    }
}

/// What is there when there is no part, and no answer of the person would make one.
fn instead(bytes: &[u8], said: &Value) -> Option<Without> {
    if !["cannot", "open"].contains(&said["state"].as_str()?) {
        return None;
    }
    let asked: Asked = serde_json::from_slice(bytes).ok()?;
    let file = file::read(asked.file.to_string().as_bytes()).ok()?;
    without(file, asked.doubts, asked.against_unit)
}

/// `state` is one of:
/// - `can`: `measures` is the box of the part, `check` has the doubtful sizes, `open` those that nobody has confirmed.
/// - `ask`: one answer is missing (`ask`).
/// - `cannot`: `rule` says why, `about` where, `advice` what to do. `sizes`: which ones, from 0.
/// - `open`: there is no size yet.
///
/// With the last two, `instead` says what can be saved all the same: how many `views` as sketches, how many of them with a scale
/// that is not sure, how many `sizes`, and what does not move or does not agree there (`told`: a row, and what stands behind it;
/// `above`: the words over the rows).
pub fn look(bytes: &[u8]) -> Value {
    match made(bytes) {
        Ok(r) => {
            // The page has no size to show for what was measured, only what is to say about it.
            let given = r.check.iter().filter(|(i, _)| **i < r.given);
            let check: Vec<Value> = given
                .map(|(i, why)| json!({"size": i, "why": why.join(" ")}))
                .collect();
            let assumed = [r.measured, r.assumed].concat();
            json!({
                "state": "can", "mark": {"words": mark::words(true), "color": mark::COLOR},
                "measures": r.measures, "assumed": assumed, "not": r.not, "open": r.open,
                "check": check, "noted": r.noted,
            })
        }
        Err(mut said) => {
            if let Some(w) = instead(bytes, &said) {
                said["instead"] = json!({
                    "views": w.views, "unsure": w.unsure, "sizes": w.sizes, "told": w.told, "above": w.above,
                });
                said["mark"] = json!({"words": mark::words(false), "color": mark::COLOR});
            }
            said
        }
    }
}

/// The SolidCraft file, or what `look` says when there is none. `picture`: the drawing as PNG; empty: without it.
pub fn save(bytes: &[u8], picture: &[u8]) -> Vec<u8> {
    let picture = Some(picture).filter(|p| !p.is_empty());
    let file = match made(bytes) {
        Ok(part) => part.save(picture),
        Err(said) => match instead(bytes, &said) {
            Some(without) => without.save(picture),
            None => return said.to_string().into_bytes(),
        },
    };
    file.unwrap_or_else(|why| {
        cannot(&why, String::new(), String::new(), &[])
            .to_string()
            .into_bytes()
    })
}
