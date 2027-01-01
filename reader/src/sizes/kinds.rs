//! What kind of sheet it is: in inches, in mm, with both at each size, or mixed, where some sizes were made in mm and others in
//! inches. A size with a unit of its own has that one. A size without one is in the unit of the sheet, and takes the other one only
//! when its line says so, or when it is a fraction on a sheet in mm, and then with a mark.
//! Provenance: original code; the rules are in docs/decisions/301-unit-kinds.md. That one inch is 25.4 mm is all it knows.

use super::assign::Got;
use super::convert::INCH;
use super::doubt::{Doubt, short};
use super::join::{Drawn, Item};
use super::pattern::patterns;
use super::reading::{About, Reading, Sort};
use super::run::over;
use super::scale::is_off;
use super::unit::is_bought;
use super::words::read_drawn;
use super::{Kind, Note, Size, Unit};

patterns! {
    /// What is bought or cut from: its inches say nothing about the unit of a sheet.
    STOCK = any_case(r"\b(?:DRILL|REAM(?:ER)?|STOCK|BAR|ROD|SHEET|DOWEL|PIN|KEY|BEARING|O-?RING)S?\b");
    /// .250 and 3/8. Of .5 nobody can tell.
    AS_INCH = new(r"^[ØR]? ?(?:\.\d{{2,}}|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64))$");
    /// Nobody writes a fraction of a mm.
    FRACTION = new(r"^[ØR]? ?(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64)$");
    /// 22 and 12,5.
    AS_MM = new(r"^[ØR]? ?(?:\d{{2,}}|\d+,\d{{1,2}})$");
    /// A depth with its unit: X .375" DEEP, ↧ 9 mm.
    OWN_DEPTH = any_case(
        r#"^(?:[X×↧] ?|DEPTH ?|DEEP ?)*(?<size>(?:(?:\d+[ -])?\d+[/⁄]\d+|\d*[.,]?\d+) ?(?:(?<mm>MM)|"|”|″|IN(?:CH(?:ES)?)?)\.?(?: ?(?:DEEP|DP|DEPTH)\.?)?)$"#
    );
    IN_THOUSANDTHS = new(r"^[ØR]? ?\d*\.\d{{3}}$");
}

/// So many sizes without a unit have to fit their lines, before the lines say the unit of the sheet.
const LINES: usize = 2;
/// So many times as many sizes have to fit in one way as in the other one.
const CLEAR: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetKind {
    Inch,
    Mm,
    /// The same size in both units, at most sizes.
    Both,
    /// Each size once, some in mm and some in inches.
    Mixed,
}

/// What says that a size is in the other unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// It stands at the number.
    OwnSign,
    /// Its line has this length only in that unit. Such a size has a mark.
    Line,
    /// It is a fraction on a sheet in mm, and its line does not say that it is in mm. Such a size has a mark too.
    Written,
}

/// A size that was taken in the other unit than that of the sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    pub text: String,
    pub unit: Unit,
    pub by: Proof,
}

/// A text of the sheet that speaks for a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Witness {
    pub text: String,
    pub speaks_for: Unit,
}

/// How many sizes fit their lines and how many do not.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fit {
    yes: usize,
    no: usize,
}

impl Fit {
    fn is_clear(self, fewest: usize) -> bool {
        self.yes >= fewest && self.yes >= CLEAR * self.no
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kinds {
    /// None: the unit of the sheet is open.
    pub kind: Option<SheetKind>,
    /// The sizes that name a unit themselves.
    pub witnesses: Vec<Witness>,
    pub others: Vec<Other>,
    /// Some lines fit their numbers in mm and others in inches, and nothing says which unit counts: all these numbers ask.
    pub is_open: bool,
    /// The sizes with a unit of their own, and those without one.
    signed: Fit,
    nameless: Fit,
}

fn factor(own: Unit) -> f64 {
    match own {
        Unit::Inch => INCH,
        Unit::Mm => 1.0 / INCH,
    }
}

fn other(unit: Unit) -> Unit {
    super::main_unit::other(unit)
}

const TAKEN: &str = " was taken in ";

/// Whether this sentence about a size says what it is in the other unit.
pub fn is_conversion(told: &str) -> bool {
    told.contains(TAKEN)
}

/// Its number and its limits, from its own unit into that of the sheet.
fn convert(main: &mut Reading, own: Unit) {
    // Far below what anybody can measure: 101.6 mm is 4 in, and not 3.9999999999999996.
    let into = |v: f64| (v * factor(own) * 1e9).round() / 1e9;
    main.value = main.value.map(into);
    main.written = main.tolerance;
    if let Some(t) = &mut main.tolerance {
        (t.upper, t.lower) = (into(t.upper), into(t.lower));
    }
    if let Some(v) = main.value {
        let (text, unit) = (&main.text, other(own));
        let said = format!("{text}{TAKEN}{own}: that is {} {unit}.", short(v));
        main.told.push(said);
    }
}

/// A depth that names its unit, and which one.
fn own_depth(read: &Reading) -> Option<(String, Unit)> {
    let found = OWN_DEPTH
        .find(&read.text)
        .filter(|_| read.sort == Sort::Note(About::Depth))?;
    let unit = found.named("mm").map_or(Unit::Inch, |_| Unit::Mm);
    Some((found.named("size")?, unit))
}

/// The sizes that name the other unit get their value, in the unit of the sheet.
pub fn own_signs(items: &mut [Item], unit: Unit) {
    for item in items {
        let Some(own) = item.main.unit.filter(|own| *own != unit) else {
            continue;
        };
        // Behind it a depth that names no unit, or a thread: nobody knows here whether that is in this unit too.
        let is_open =
            item.main.value.is_none() && item.main.doubts.contains(&Doubt::OtherUnit(own));
        let is_named = item.more.iter().all(|m| own_depth(m).is_some());
        if !is_open || !is_named || !item.main.is_plain() {
            continue;
        }
        let mut reads = read_drawn(&item.run, Some(own)).into_iter();
        let Some(mut main) = reads.next().filter(|_| reads.len() == item.more.len()) else {
            continue;
        };
        if main.value.is_some() {
            convert(&mut main, own);
            main.other = Some(Proof::OwnSign);
            item.main = main;
        }
    }
}

/// Do two sizes stand above each other, one in mm and one in inches? They look like one size in two units, and do not agree: nobody
/// knows which of the two counts.
pub fn is_torn(items: &[Item]) -> bool {
    let of = |u: Unit| items.iter().filter(move |i| i.main.unit == Some(u));
    of(Unit::Mm).any(|a| {
        of(Unit::Inch).any(|b| {
            let (r, q) = (&a.run, &b.run);
            (r.y - q.y).abs() < 2.0 * r.size && r.same_way(q) && over(r, q) > 0.0
        })
    })
}

/// What the sheet says before its lines are asked.
pub struct Before {
    pub unit: Unit,
    /// Its words name this unit.
    pub by_words: bool,
    /// A person chose it, and has the last word about the sizes without a unit.
    pub is_chosen: bool,
    /// The true length of a point, by most lines and by the title block.
    pub per_point: Option<f64>,
    pub per_words: Option<f64>,
}

/// Does its line have the length of its number times `k`?
fn fits(item: &Item, got: &Option<Got>, drawn: &Drawn, k: f64, per_point: f64) -> bool {
    let Some(place) = got.as_ref().map(|g| &g.place).filter(|p| p.turn.is_none()) else {
        return false;
    };
    let long = drawn.length_of(item.main.sort, place);
    let value = item.main.value.filter(|v| *v > 0.0);
    value.is_some_and(|v| !is_off(v * k, long, per_point))
}

/// A size that names no unit and is a fraction.
fn is_fraction(main: &Reading) -> bool {
    let is_open = main.unit.is_none() && main.other.is_none() && main.value.is_some();
    is_open && main.is_plain() && !main.is_unread() && FRACTION.is(&main.text)
}

/// A fraction without a unit on a sheet in mm is in inches, unless its line fits in mm. It has a mark, and has no vote in `by_lines`.
pub fn fractions(items: &mut [Item], got: &[Option<Got>], drawn: &Drawn, before: &Before) {
    if before.unit != Unit::Mm {
        return;
    }
    let scale = before.per_point.or(before.per_words);
    for (item, got) in items.iter_mut().zip(got) {
        let is = |k: f64| scale.is_some_and(|s| fits(item, got, drawn, k, s));
        if !is_fraction(&item.main) || is(1.0) {
            continue;
        }
        let (by, doubt) = match is(INCH) {
            true => (Proof::Line, Doubt::TakenIn(Unit::Inch)),
            false => (Proof::Written, Doubt::Fraction),
        };
        convert(&mut item.main, Unit::Inch);
        item.main.other = Some(by);
        item.main.doubt(doubt);
    }
}

/// A size without a unit whose line fits only in the other one.
pub fn by_lines(items: &mut [Item], got: &[Option<Got>], drawn: &Drawn, before: &Before) {
    let Some(per_point) = before.per_point else {
        return;
    };
    let its = other(before.unit);
    let k = factor(its);
    let fits = |item: &Item, got: &Option<Got>, k: f64| fits(item, got, drawn, k, per_point);
    let (mut own, mut others, mut signed) = (Vec::new(), Vec::new(), 0);
    // Numbers that are right only when most lines have their scale in the other unit: then that of the sheet is in doubt.
    let mut turned = Vec::new();
    for (i, (item, got)) in items.iter().zip(got).enumerate() {
        let is_done = item.main.unit.is_none() && item.main.other.is_some();
        if !item.main.is_plain() || item.main.is_unread() || is_done {
            continue;
        }
        match item.main.unit {
            Some(_) => signed += usize::from(fits(item, got, 1.0)),
            None if fits(item, got, 1.0) => own.push(i),
            None if fits(item, got, k) => others.push(i),
            None if fits(item, got, 1.0 / k) => turned.push(i),
            None => {}
        }
    }
    let near = |a: f64, b: f64| (a / b - 1.0).abs() < 0.02;
    let of_title = |k: f64| before.per_words.is_some_and(|w| near(w, per_point * k));
    let is_most = own.len() + signed > others.len();
    let is_sure = of_title(1.0)
        || signed > 0
        || own.len() >= 2 * others.len()
        || (before.by_words && own.len() > others.len() + 1);
    // The title block says a scale that the lines have only when all numbers are in the other unit.
    let is_turned = of_title(k) && !before.is_chosen;
    if !others.is_empty() && is_most && is_sure && !is_turned && turned.is_empty() {
        for i in others {
            let main = &mut items[i].main;
            convert(main, its);
            main.other = Some(Proof::Line);
            main.doubt(Doubt::TakenIn(its));
        }
    } else if is_turned || !others.is_empty() || !turned.is_empty() {
        for i in own.into_iter().chain(others).chain(turned) {
            items[i].main.doubt(Doubt::WhichUnit);
        }
    } else if before.unit == Unit::Mm && signed == 0 && !of_title(1.0) {
        // Fractions alone agree with each other in any unit.
        let only = own.iter().all(|i| is_fraction(&items[*i].main));
        for i in own.into_iter().filter(|_| only) {
            items[i].main.doubt(Doubt::LooksLike(Unit::Inch));
        }
    }
}

/// Numbers that are written as the other unit is, where no line says that they are in the unit of the sheet. `is_free`: it names no
/// unit and was not taken in the other one.
pub fn by_writing(sizes: &mut [Size], is_free: &[bool], unit: Unit) {
    let own = |s: &Size| s.kind != Kind::Angle && s.value.is_some() && !s.points.is_empty();
    let as_inch = sizes
        .iter()
        .filter(|s| own(s) && IN_THOUSANDTHS.is(&s.text));
    let has_inches = as_inch.count() >= LINES;
    for (size, _) in sizes.iter_mut().zip(is_free).filter(|(_, free)| **free) {
        let is_other = match unit {
            Unit::Mm => size.fits != Some(true) && AS_INCH.is(&size.text),
            // A large part in whole inches is written so too: only beside numbers such as .250 it says something.
            Unit::Inch => size.fits.is_none() && has_inches && AS_MM.is(&size.text),
        };
        if own(size) && is_other {
            size.doubts.push(Doubt::LooksLike(other(unit)));
        }
    }
}

/// The unit of a hole is not sure, whatever put it in doubt: then that of a depth in the same text that names none is not either. It
/// keeps the unit of the sheet, and asks.
pub fn depths_behind(sizes: &[Size], notes: &mut [Note]) {
    let is_of_unit = |d: &Doubt| {
        use Doubt::{Fraction, LooksLike, TakenIn, WhichUnit};
        matches!(d, TakenIn(_) | Fraction | WhichUnit | LooksLike(_))
    };
    let open = sizes.iter().filter(|s| s.doubts.iter().any(is_of_unit));
    let open: Vec<_> = open.map(|s| s.at).collect();
    let is_bare = |n: &&mut Note| n.about == About::Depth && !OWN_DEPTH.is(&n.text);
    for note in notes.iter_mut().filter(is_bare) {
        if open.contains(&note.at) {
            note.doubts.push(Doubt::DepthUnit);
        }
    }
}

impl Kinds {
    /// One size of the sheet, as it was finished. `is_mute`: a unit that stands at it says nothing of the others (pictured.rs).
    pub fn add(&mut self, item: &Item, size: &Size, is_mute: bool) {
        let main = &item.main;
        self.is_open |= main.doubts.contains(&Doubt::WhichUnit);
        if size.kind == Kind::Angle || (is_mute && main.unit.is_some()) {
            return;
        }
        let by_look = matches!(main.other, Some(Proof::Line | Proof::Written));
        let list = match main.unit {
            Some(_) => &mut self.signed,
            None => &mut self.nameless,
        };
        match size.fits.filter(|_| !by_look) {
            Some(true) => list.yes += 1,
            // Nobody knows the length of its line.
            None if main.other.is_none() => {}
            _ => list.no += usize::from(size.fits.is_some()),
        }
        if let Some(speaks_for) = main.unit {
            let text = size.text.clone();
            self.witnesses.push(Witness { text, speaks_for });
        }
    }

    /// `is_in`: the size counts as one of the part, and not as something that is bought.
    pub fn take(&mut self, item: &Item, size: &Size, unit: Unit) {
        let is_bought = is_bought(&item.run.text.to_uppercase()) || STOCK.is(&item.run.text);
        if let Some(by) = item.main.other.filter(|_| !item.main.loose && !is_bought) {
            self.others.push(Other {
                text: size.text.clone(),
                unit: other(unit),
                by,
            });
        }
    }

    /// The depths of a text that name the other unit: the builder takes them in it.
    pub fn take_depths(&mut self, item: &Item, unit: Unit) {
        let all = [&item.main].into_iter().chain(&item.more);
        let its = all.filter_map(own_depth).filter(|(_, own)| *own != unit);
        self.others.extend(its.map(|(text, unit)| Other {
            text,
            unit,
            by: Proof::OwnSign,
        }));
    }

    pub fn close(&mut self, unit: Option<Unit>, is_both: bool) {
        self.kind = unit.filter(|_| !self.is_open).map(|unit| match unit {
            _ if is_both => SheetKind::Both,
            _ if !self.others.is_empty() => SheetKind::Mixed,
            Unit::Mm => SheetKind::Mm,
            Unit::Inch => SheetKind::Inch,
        });
    }

    /// Some sizes name a unit and others do not: their lines can say in which one these are.
    pub fn can_say(&self) -> bool {
        !self.witnesses.is_empty()
    }

    /// Do the sizes without a unit have the scale of those with one?
    pub fn fits(&self) -> bool {
        self.signed.is_clear(1) && self.nameless.is_clear(LINES)
    }
}
