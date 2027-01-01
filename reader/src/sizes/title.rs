//! The title block: name, number, revision and material of the part. Only what stands at a label of its own is taken; what has no
//! label, or two answers, is offered and never chosen (title_values.rs).
//! Provenance: port of `web/page/read-title.js`, of this repository; the usual fields: GTRI Machine Services, Drafting Standards
//! (2011), section 2.3, page 2.

use super::areas::{Sheet, Why};
use super::geometry::{Area, box_of};
use super::ground::Ground;
use super::letters::tidy;
use super::pattern::{Found, Pattern, patterns};
use super::rows::Changes;
use super::run::Run;
use super::speaks::{shows_a_blank, speaks_of_shape};
use super::statement::statement;
use super::title_values::{Found as How, LONG, MATERIALS, NAMES, NUMBERS, REVISIONS, Values, fits};
use super::unclear::{has_clear_numbers, is_of_second};
use crate::shapes::Point;

const NO: &str = r"(?:(?:NO|NR|NUMBER|NUMMER)\b\.?|#)";
/// Texts of a title block that are looked at.
const MOST: usize = 600;

patterns! {
    DRAWING = any_case(r"^(?:(?:DRAWING|DWG|DRG)\.?[ -]?{NO}|ZEICHNUNGS?[- ]?{NO})");
    PART = any_case(r"^(?:PART[ -]?{NO}|P/N\b|TEILE?[- ]?{NO}|SACH[- ]?{NO})");
    TITLE = any_case(r"^(?:(?:DRAWING |PART )?TITLE|PART NAME|BENENNUNG|BEZEICHNUNG|TITEL)\b");
    NAME = any_case(r"^(?:NAME|DESCRIPTION)\b");
    REVISION = any_case(r"^(?:REV(?:ISION)?\b\.?(?: ?(?:NO|LEVEL)\b\.?)?|REVISIONSSTAND\b)");
    MATERIAL = any_case(r"^(?:MATERIAL|MAT'?L|WERKSTOFF)(?![A-Z])\.?");
    OTHER = any_case(r"^(?:DWG|DRAWING|SCALE|SHEET|DRAWN|CHECKED|CHK|APPROVED|APPR|APPD|ENG\b|MFG|Q\.?A\b|DATE|FINISH|SIZE|TOL|GENERAL TOL|UNLESS|WEIGHT|PROJECTION|THIRD ANGLE|FIRST ANGLE|DESIGNED|DIM|ALL DIM|QTY|QUANTITY|COMPANY|SCHOOL|CAGE|NEXT ASS|USED ON|APPLICATION|DO NOT SCALE|INTERPRET|HEAT TREAT|TREATMENT|COMMENTS|SIGNATURE|PROPRIETARY|REMOVE|BREAK|DEBUR|MA(?:SS|ß)STAB|BLATT|DATUM|GEZ|GEPR|BEARB|NORM\b|GEWICHT|OBERFL|FORMAT|ALLGEMEINTOL|FREIMA|MA(?:SS|ß)E)");
    /// A second field in the same text.
    MORE = any_case(r"\b(?:REV|SCALE|DWG|DATE|SHEET|FINISH|SIZE|MATERIAL|TITLE)\b");
    NOTE = any_case(r"(?:NOTES?|HINWEIS|ANMERKUNG)(?: NO\.?)? ?(\d{{1,2}})$");
    A_NOTE = new(r"^(\d{{1,2}})[.)] ?(\S.*)$");
    NOTE_NUMBER = new(r"^\d{{1,2}}[.)] ");
    BETWEEN = new(r"^ ?[:.-]? ?");
    COLON = new(r"^ ?:");
    BEHIND_COLON = new(r"^ ?: ?(.+)$");
    COLON_AT_END = new(r":$");
    A_WORD = any_case(r"[A-ZÄÖÜ]{{3}}");
}

/// One field of the title block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    /// The one value that stands at its label.
    pub text: Option<String>,
    /// What it can be, for a person to choose.
    pub others: Vec<String>,
    /// It only points to another place: SEE NOTE 1.
    pub says: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Title {
    pub part_name: Field,
    pub drawing_number: Field,
    pub revision: Field,
    pub material: Field,
    /// The texts of the block that the values were taken from, by their number on the page.
    pub(super) from: Vec<usize>,
}

struct Label {
    field: usize,
    /// NAME alone is also the head of a list of people, and the number of a part need not be that of the drawing.
    is_sure: bool,
    m: Found,
}

fn label_of(text: &str) -> Option<Label> {
    let all: [(&Pattern, usize, bool); 6] = [
        (&DRAWING, NUMBERS, true),
        (&PART, NUMBERS, false),
        (&TITLE, NAMES, true),
        (&NAME, NAMES, false),
        (&REVISION, REVISIONS, true),
        (&MATERIAL, MATERIALS, true),
    ];
    all.into_iter().find_map(|(p, field, is_sure)| {
        let m = p.find(text)?;
        Some(Label { field, is_sure, m })
    })
}

/// Can a value speak about the shape too? One of one or two words does so only with certain words, and 6061-T6 ALUMINUM has none.
fn says_more(text: &str) -> bool {
    let digit = text.contains(|c: char| c.is_ascii_digit());
    text.contains(['°', 'Ø'])
        || (digit && text.split(' ').count() > 2)
        || speaks_of_shape(text)
        || shows_a_blank(text)
}

/// The label of a field, or a note that is usual in a title block.
pub fn is_label(text: &str) -> bool {
    label_of(text).is_some() || OTHER.is(text)
}

struct Text<'a> {
    r: &'a Run,
    id: usize,
    text: String,
    at: Point,
    /// Only the second reader of a picture saw it: it takes no place from a text that both could see.
    is_second: bool,
}

impl Text<'_> {
    fn is_level(&self, o: &Self) -> bool {
        (self.r.y - o.r.y).abs() < 0.3 * o.r.size
    }
}

/// The long lines of the sheet, as boxes.
struct Grid {
    level: Vec<Area>,
    upright: Vec<Area>,
}

impl Grid {
    /// The lines around a place, as a box; nothing when one side is open.
    fn cell_at(&self, [x, y]: Point) -> Option<Area> {
        let mut cell = [
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ];
        for b in self.level.iter().filter(|b| b[0] <= x && b[2] >= x) {
            if b[1] < y {
                cell[1] = cell[1].max(b[1]);
            } else {
                cell[3] = cell[3].min(b[1]);
            }
        }
        for b in self.upright.iter().filter(|b| b[1] <= y && b[3] >= y) {
            if b[0] < x {
                cell[0] = cell[0].max(b[0]);
            } else {
                cell[2] = cell[2].min(b[0]);
            }
        }
        cell.iter().all(|v| v.is_finite()).then_some(cell)
    }
}

fn is_inside([x, y]: Point, c: Area) -> bool {
    x > c[0] && x < c[2] && y > c[1] && y < c[3]
}

/// A value in the text of its label: MATERIAL: STEEL and REV 3 are clear, MATERIAL HANDLING CART and TITLE: LEVER SCALE: 1:1 are
/// not.
fn behind(label: &Label) -> Option<(String, bool)> {
    let rest = label.m.after();
    let value = BETWEEN.without(&rest);
    let plain = matches!(label.field, REVISIONS | NUMBERS);
    let is_sure = (COLON.is(&rest) || plain) && !MORE.is(&value);
    (!value.is_empty()).then_some((value, is_sure))
}

/// The values that a label without one can have, from its own cell, the cell on its right, or its row; each with whether it is sure.
fn around(one: usize, block: &[Text], grid: &Grid) -> Vec<(usize, bool)> {
    let label = &block[one];
    let rest = |i: &usize| *i != one;
    let all = || (0..block.len()).filter(rest);
    let Some(cell) = grid.cell_at(label.at) else {
        let next = |is_second: bool| {
            let row = all().filter(|i| {
                let v = &block[*i];
                v.is_second == is_second
                    && v.is_level(label)
                    && v.r.x0 > label.r.x1 - 1.0
                    && v.r.x0 - label.r.x1 < 10.0 * label.r.size
            });
            row.min_by(|a, b| block[*a].r.x0.total_cmp(&block[*b].r.x0))
        };
        // One that only the second reader saw is offered beside the other one, when it stands before it.
        let first = next(false);
        let second = next(true).filter(|s| first.is_none_or(|f| block[*s].r.x0 < block[f].r.x0));
        let both = first.into_iter().chain(second);
        return both
            .filter(|i| !is_label(&block[*i].text))
            .map(|i| (i, COLON_AT_END.is(&label.text)))
            .collect();
    };
    let own: Vec<usize> = all().filter(|i| is_inside(block[*i].at, cell)).collect();
    if !own.is_empty() {
        let is_one = own.len() == 1;
        let values = own.into_iter().filter(|i| !is_label(&block[*i].text));
        return values.map(|i| (i, is_one)).collect();
    }
    let next = grid.cell_at([cell[2] + 1.0, label.at[1]]);
    let inside = |i: &usize| next.is_some_and(|c| is_inside(block[*i].at, c));
    let right: Vec<usize> = (0..block.len()).filter(inside).collect();
    let (second, first): (Vec<usize>, Vec<usize>) =
        right.into_iter().partition(|i| block[*i].is_second);
    let (o, second) = match (&first[..], &second[..]) {
        ([o], more) => (*o, more),
        ([], [o]) => (*o, &[][..]),
        _ => return Vec::new(),
    };
    let value = &block[o];
    if is_label(&value.text) || !value.is_level(label) {
        return Vec::new();
    }
    // Labels in one column and values in the next: only when another row says so too. An empty cell beside another text is no pair.
    let same = |a: &Text, b: &Text| (a.r.x0 - b.r.x0).abs() < 1.0;
    let rows = all().map(|i| &block[i]).any(|l| {
        same(l, label)
            && is_label(&l.text)
            && block
                .iter()
                .any(|v| same(v, value) && v.is_level(l) && !is_label(&v.text))
    });
    // What only the second reader saw in this cell is offered with it.
    let is_one = second.is_empty();
    let more = second.iter().filter(|i| !is_label(&block[**i].text));
    let more = more.map(|i| (*i, false));
    [(o, rows && is_one)].into_iter().chain(more).collect()
}

/// `is_picture`: the page is a picture that was read.
pub fn title_of(runs: &[Run], sheet: &Sheet, ground: &Ground, is_picture: bool) -> Title {
    let is = |i: &usize, why| sheet.others[*i] == Some(why);
    let ids = (0..runs.len()).filter(|i| is(i, Why::Title)).take(MOST);
    let block: Vec<Text> = ids
        .map(|id| Text {
            r: &runs[id],
            id,
            text: tidy(&runs[id].text),
            at: sheet.up(runs[id].middle()),
            is_second: is_of_second(&runs[id], ground),
        })
        .collect();
    let lines = ground.lines.iter().filter(|_| !block.is_empty());
    let boxes: Vec<Area> = lines
        .map(|l| box_of(&l.ends.map(|p| sheet.up(p))))
        .collect();
    // i: along which axis it is long.
    let long = |i: usize| {
        let all = boxes.iter().copied();
        all.filter(|b| b[3 - i] - b[1 - i] < 0.5 && b[2 + i] - b[i] > 6.0)
            .collect()
    };
    let grid = Grid {
        level: long(0),
        upright: long(1),
    };
    let changes = Changes::of(runs);
    // A value of a picture with a number that was not clear is offered, and not taken.
    let how = |i: usize, is_sure: bool| How {
        is_sure,
        is_clear: has_clear_numbers(&runs[i], runs, ground),
    };
    let (mut values, mut taken) = (Values::default(), Vec::new());
    // Each text of the block that gave a value, with its field.
    let mut of: Vec<(usize, usize, String)> = Vec::new();
    for (i, one) in block.iter().enumerate() {
        let Some(label) = label_of(&one.text).filter(|_| !changes.has(runs, one.id)) else {
            continue;
        };
        if let Some((text, is_sure)) = behind(&label) {
            let how = how(one.id, is_sure && label.is_sure);
            values.add(label.field, &text, how, is_picture);
            of.push((one.id, label.field, text));
            continue;
        }
        for (o, is_sure) in around(i, &block, &grid) {
            if !changes.has(runs, block[o].id) {
                let how = how(block[o].id, is_sure && label.is_sure);
                values.add(label.field, &block[o].text, how, is_picture);
                let text = block[o].text.clone();
                of.push((block[o].id, label.field, text));
                taken.push(o);
            }
        }
    }
    let short = |i: &usize| runs[*i].text.chars().count() <= LONG;
    // In a note only with a colon: MATERIAL: S235.
    // On a picture also one with a sign that was not read.
    let is_note = |i: &usize| is(i, Why::Note) || (is_picture && is(i, Why::Strange));
    for i in (0..runs.len()).filter(|i| is_note(i) && short(i)) {
        let text = NOTE_NUMBER.without(&tidy(&runs[i].text));
        let label = label_of(&text).filter(|l| l.is_sure);
        let value = label.and_then(|l| {
            let value = BEHIND_COLON.find(&l.m.after())?.group(1)?;
            Some((l.field, value))
        });
        if let Some((field, value)) = value.filter(|_| !changes.has(runs, i)) {
            values.add(field, &value, how(i, !MORE.is(&value)), is_picture);
        }
    }
    // The note that SEE NOTE 1 names is offered: it can say more than this one thing.
    for field in [NAMES, NUMBERS, REVISIONS, MATERIALS] {
        let number = |m: Option<Found>| m?.group(1)?.parse::<u32>().ok();
        let Some(n) = values.says[field]
            .as_ref()
            .and_then(|t| number(NOTE.find(t)))
        else {
            continue;
        };
        for i in (0..runs.len()).filter(|i| sheet.others[*i].is_some() && short(i)) {
            let note = A_NOTE.find(&tidy(&runs[i].text));
            let text = note.as_ref().and_then(|m| m.group(2)).unwrap_or_default();
            if number(note) == Some(n) && label_of(&text).is_none() {
                values.add(field, &text, how(i, false), is_picture);
            }
        }
    }
    let mut bare: Vec<&Text> = block
        .iter()
        .enumerate()
        .filter(|(i, o)| {
            !taken.contains(i)
                && !is_label(&o.text)
                && A_WORD.is(&o.text)
                && o.text.chars().count() <= 60
                && fits(NAMES, &o.text)
                && statement(&o.text).standard.is_none()
        })
        .map(|(_, o)| o)
        .collect();
    bare.sort_by(|a, b| {
        let larger = b.r.size.total_cmp(&a.r.size);
        larger.then(a.at[1].total_cmp(&b.at[1]))
    });
    let bare = bare.into_iter().map(|o| o.text.clone()).collect();
    let mut out = Title {
        part_name: values.field(NAMES, bare),
        drawing_number: values.field(NUMBERS, Vec::new()),
        revision: values.field(REVISIONS, Vec::new()),
        material: values.field(MATERIALS, Vec::new()),
        from: Vec::new(),
    };
    let fields = [
        &out.part_name,
        &out.drawing_number,
        &out.revision,
        &out.material,
    ];
    let is_taken = |(_, field, text): &&(usize, usize, String)| {
        // A value can also be a whole sentence: STEEL, 12 THICK. That one is still told.
        fields[*field].text.as_ref() == Some(text) && !says_more(text)
    };
    out.from = of.iter().filter(is_taken).map(|o| o.0).collect();
    out
}
