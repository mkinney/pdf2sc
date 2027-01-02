//! In which unit the part is built: the one that the person chose, the one that the drawing names, or the likely one, and then each
//! number says "?? check this:". When too little on the sheet says the unit, or nothing, it is a guess, for who wants a part with
//! guesses (tried.rs). When the signs of the sheet disagree, there is no part.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md and 311-sheet-facts.md. What the sheet
//! says about its unit stands in `reader/`.

use crate::choice::Choice;
use crate::mixed;
use crate::part::Why;
use crate::thoughts::large;
use crate::tried::Doubt;
use pdf2sc_plugin::measure::tidy;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{
    Both, By, MainSign as Sign, Says, Sizes, Sure, Unit, UnitSigns, UnitWord, lean, sheet_facts,
    unit_that_fits,
};

pub struct Taken {
    pub unit: Unit,
    /// Who said it, in the words of docs/format.md.
    pub from: &'static str,
    /// Why each number of the part has to be checked.
    pub doubt: Option<String>,
    /// The row of the report for all sizes, and the reason behind it.
    pub told: Option<[String; 2]>,
    /// Too little says it, or nothing: how the first line of the report says that.
    pub guess: Option<String>,
    /// Words of the sheet name it, and nothing else on the sheet asks about it.
    pub is_said: bool,
}

pub fn word(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    }
}

pub fn other(unit: Unit) -> Unit {
    match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    }
}

/// What says the unit, as the begin of a sentence that ends with the unit.
fn sign_says(sign: Sign) -> &'static str {
    match sign {
        Sign::OneNumber => "the sizes with one number say",
        Sign::Sum => "the conversion says",
        Sign::Round => "the round numbers say",
        Sign::Note => "a note says",
        Sign::Title => "the title block says",
        Sign::Brackets => "the brackets say",
        Sign::General => "the general tolerance says",
        Sign::Limits => "the tolerances at the sizes say",
        Sign::First => "the first numbers say",
    }
}

/// Why this unit was taken, and what says the other one.
fn reason(both: &Both, unit: Unit) -> String {
    let (yes, no) = (word(unit), word(other(unit)));
    let mut out = match both.by {
        Sign::First => {
            format!("Nothing says which one counts, so the first numbers were taken: the {yes}.")
        }
        by => format!("The {yes} were taken: {} {yes}.", sign_says(by)),
    };
    for sign in &both.against {
        out += &format!(" But {} {no}.", sign_says(*sign));
    }
    if both.mixed {
        out += " Some sizes are round numbers in mm only, and others in inches only.";
    }
    out
}

/// The row when something on the sheet says the other unit.
pub fn against_row(sign: Sign, unit: Unit) -> String {
    let (yes, no) = (word(unit), word(other(unit)));
    format!("Check the unit: {yes} taken, but {} {no}", sign_says(sign))
}

/// The row for a unit that the reader took by itself.
fn guessed_row(both: &Both, unit: Unit) -> [String; 2] {
    let [row, whole] = both_row(both, unit, &reason(both, unit));
    let against = both.against.first().map(|sign| against_row(*sign, unit));
    [against.unwrap_or(row), whole]
}

/// The row for a sheet that gives its sizes in both units: the one that was taken, and how far the other one is from it.
pub fn both_row(both: &Both, unit: Unit, from: &str) -> [String; 2] {
    let (yes, no) = (word(unit), word(other(unit)));
    let apart = tidy(both.apart, 3);
    let (short, long) = if apart == "0" {
        (
            "they agree".to_string(),
            "The two numbers of each size agree.".to_string(),
        )
    } else {
        (
            format!("up to {apart} mm apart"),
            format!(
                "The largest difference is {apart} mm: {} and {} stand at one size.",
                both.inch, both.mm
            ),
        )
    };
    let row = format!("The sheet gives mm and inches: {yes} taken, {short}");
    let begin = "The sheet gives sizes in both units.";
    let end = format!("If it should be {no}, open the drawing again and choose its Unit.");
    let all = [begin, from, &long, &end];
    let all: Vec<&str> = all.into_iter().filter(|s| !s.is_empty()).collect();
    [row, all.join(" ")]
}

/// What to do next stands in reasons.txt.
fn refused(rule: &str, signs: Option<&UnitSigns>) -> Why {
    let all = [Unit::Mm, Unit::Inch].into_iter().filter_map(|unit| {
        let list = signs?.of(unit);
        (!list.is_empty()).then(|| format!("For {}: {}.", word(unit), list.join("; ")))
    });
    Why {
        about: all.collect::<Vec<_>>().join(" "),
        ..Why::new(rule)
    }
}

/// Why the signs that are listed are not enough. None: there is no sign.
fn too_few(signs: &UnitSigns) -> Option<&'static str> {
    match signs.of(Unit::Mm).len() + signs.of(Unit::Inch).len() {
        0 => None,
        1 => Some("One sign is not enough: two different kinds are needed."),
        _ => Some(
            "That is too little: two different kinds of signs are needed. A text counts as one, and numbers such as 1.375 can be mm too.",
        ),
    }
}

/// `on_doubt`: what the person wants when something is missing. The person has the last word; else the statements of the sheet
/// say the unit (`sheet_facts` of the reader), and all but a unit that the sheet names is marked.
pub fn taken(
    page: &Page,
    sizes: &Sizes,
    choice: Option<&Choice>,
    on_doubt: Doubt,
) -> Result<Taken, Why> {
    if let Some(unit) = sizes.foreign {
        return Err(Why::new(format!(
            "it is in {unit}, and only mm and inches are read"
        )));
    }
    if let Some(choice) = choice {
        let mut taken = choice.taken();
        taken.told = mixed::with(taken.told, &sizes.kinds, taken.unit);
        return Ok(taken);
    }
    let fact = sheet_facts(page, sizes).unit;
    let Some(unit) = sizes.unit else {
        return not_named(page, sizes, fact.value.map(|v| v.unit), on_doubt);
    };
    let both = sizes.both.as_ref().map(|b| guessed_row(b, unit));
    let by_words = both.is_none() && sizes.by == Some(By::Words) && !sizes.kinds.is_open;
    let mut told = mixed::with(both, &sizes.kinds, unit);
    if fact.sure == Sure::Marked && told.is_none() {
        let (yes, no) = (word(unit), word(other(unit)));
        let row = match by_words {
            true => format!("Check the unit: the sheet says {yes}, but its numbers look like {no}"),
            false => format!("Check the unit: {yes} taken, not all sizes agree"),
        };
        told = Some([row, format!("{}.", large(&fact.why))]);
    }
    if fact.sure == Sure::Asked {
        if on_doubt != Doubt::Build {
            return Err(refused("it names more than one unit", None));
        }
        let mut taken = named_both(page, sizes, unit);
        // What else is asked about the unit stays.
        if let (Some([_, all]), Some([_, more])) = (&mut taken.told, told) {
            *all += &format!(" {more}");
        }
        return Ok(taken);
    }
    Ok(Taken {
        unit,
        from: "drawing",
        doubt: None,
        told,
        guess: None,
        is_said: by_words && fact.sure == Sure::Sure,
    })
}

/// The unit of a sheet that names it in one word only, and the rest of the sheet speaks for the other one.
fn by_one_word(
    page: &Page,
    sizes: &Sizes,
    said: &UnitWord,
    likely: Option<Unit>,
    on_doubt: Doubt,
) -> Result<Taken, Why> {
    let (signs, against) = (page.unit_signs(sizes), page.against_word(sizes, said));
    let (its, no) = (word(said.unit), word(other(said.unit)));
    let Some(unit) = likely.filter(|_| on_doubt == Doubt::Build) else {
        let line = match said.is_stated {
            true => "its signs for mm and for inches do not agree",
            false => "one word on it says its unit, and the rest of it does not agree",
        };
        let mut why = refused(line, None);
        why.about = format!(
            "\"{}\" says {its}. For {no}: {}.",
            said.text,
            against.join("; ")
        );
        return Err(why);
    };
    if said.is_stated {
        let row = format!(
            "Guess: the unit is {}, but the sheet says {its}",
            word(unit)
        );
        let begin = format!("The drawing says {its}, \"{}\"", said.text);
        let guess = format!(
            "the sheet says {its}, and its scale fits only {0}: it is taken as {0}.",
            word(unit)
        );
        return Ok(guessed(unit, row, &begin, signs.of(unit), Some(guess)));
    }
    let begin = format!("The drawing names {its} only by the word \"{}\"", said.text);
    let (row, begin) = if unit == said.unit {
        let row = format!("Guess: the unit is {its}, by one word, but other signs say {no}");
        (row, format!("{begin}. For {no}: {}", against.join("; ")))
    } else {
        let row = format!("Guess: the unit is {no}, but one word on the sheet says {its}");
        (row, begin)
    };
    let guess = format!(
        "one word says {its}, and other signs say {no}: it is taken as {}.",
        word(unit)
    );
    Ok(guessed(unit, row, &begin, signs.of(unit), Some(guess)))
}

/// The unit of a sheet that does not name one, or that names two. `likely`: what its statements come to.
fn not_named(
    page: &Page,
    sizes: &Sizes,
    likely: Option<Unit>,
    on_doubt: Doubt,
) -> Result<Taken, Why> {
    if let Some(word) = &sizes.word {
        return by_one_word(page, sizes, word, likely, on_doubt);
    }
    let signs = page.unit_signs(sizes);
    let says = signs.says();
    let builds = on_doubt == Doubt::Build;
    if sizes.units.len() > 1 {
        let fits = unit_that_fits(page, sizes).filter(|_| builds);
        let Some(unit) = fits.and_then(|f| f.value).map(|v| v.unit) else {
            return Err(refused("it names more than one unit", None));
        };
        return Ok(named_both(page, sizes, unit));
    }
    let Some(unit) = likely.filter(|_| builds || matches!(says, Says::Likely(_))) else {
        if says == Says::Differ {
            let line = "its signs for mm and for inches do not agree";
            return Err(refused(line, Some(&signs)));
        }
        let line = "it does not say whether it is in mm or in inches";
        let mut why = refused(line, Some(&signs));
        if let Some(few) = too_few(&signs) {
            why.about += &format!(" {few}");
        }
        return Err(why);
    };
    let (its, no) = (word(unit), word(other(unit)));
    let mut begin = "The drawing does not name its unit".to_string();
    let row = match says {
        Says::Likely(_) => {
            let row =
                format!("Check the unit: the drawing does not name it. It was taken as {its}");
            return Ok(guessed(unit, row, &begin, signs.of(unit), None));
        }
        Says::Differ => {
            begin += &format!(", and a thread or a drill is in {no}");
            format!("Guess: the unit is {its}, but a thread or a drill is in {no}")
        }
        Says::TooFew if !signs.of(unit).is_empty() => {
            format!("Guess: the unit is {its}, and too little on the sheet says so")
        }
        Says::TooFew if unit == Unit::Mm && lean(sizes).is_none() => {
            "Guess: the unit is mm. Nothing on the drawing says it".into()
        }
        _ => format!("Guess: the unit is {its}, by the way its numbers are written"),
    };
    let guess = format!("its unit is not named: it is taken as {its}.");
    Ok(guessed(unit, row, &begin, signs.of(unit), Some(guess)))
}

/// The sheet names both units. This one is taken, and each number asks about it.
fn named_both(page: &Page, sizes: &Sizes, unit: Unit) -> Taken {
    let (yes, no) = (word(unit), word(other(unit)));
    let row = format!("Guess: the unit is {yes}, but the sheet names {no} too");
    let guess = format!("it names mm and inches: it is taken as {yes}.");
    let signs = page.unit_signs(sizes);
    let begin = "The drawing names mm and inches";
    guessed(unit, row, begin, signs.of(unit), Some(guess))
}

/// Each number of the part says it, and one row of the report. `guess`: for its first line, when less than two signs say the unit.
fn guessed(unit: Unit, row: String, begin: &str, signs: &[String], guess: Option<String>) -> Taken {
    let its = word(unit);
    let by = match signs {
        [] => String::new(),
        all => format!(": {}", all.join("; ")),
    };
    let text = format!("{begin}. It was taken as {its}{by}.");
    Taken {
        unit,
        from: "default",
        doubt: Some(text.clone()),
        told: Some([row, text]),
        guess,
        is_said: false,
    }
}
