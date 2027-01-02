//! Finds the sizes of a page in five steps, each a function of its own (#301): its texts and the sheet around the part, what
//! each text says and the unit, the places at the lines, which number stands at which place, and the sizes with their doubts.
//! `read_as` is the five one after the other. What one step hands to the next is in seams.rs. The first
//! two steps are in read_texts.rs.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::areas::{Why, way_of};
use super::assembly::signs_of;
use super::bare::bare_lines;
use super::beside::{Texts as Beside, beside};
use super::doubt::Doubt;
use super::drawn_flat::judge;
use super::drawn_words::drawn_beside;
use super::finish::{Round, Whole, count_circles, doubt_file, finish, is_stray};
use super::frames::{frames, joined};
use super::general::general_of;
use super::geometry::round;
use super::inspected;
use super::kinds::{self, Kinds};
use super::lost::{missed, only_words, outside};
use super::named::Named;
use super::note::note;
use super::note_count::hand_down;
use super::notes::in_lists;
use super::order::order;
use super::own::of_sheet;
use super::pictured::{by_words, from_picture, is_aside, note_of};
use super::places::{Placed, place};
use super::read_steps::{Joined, drawn_of, join};
use super::read_texts::{Try, statements_as, texts_of};
use super::rings;
use super::round_or_flat::round_or_flat;
use super::scale::{stands_clear, weigh};
use super::seams::{Places, Seen, Statements, Ties};
use super::sheet_signs::sheet_signs;
use super::swapped::at_one_round;
use super::synonyms::says_no_more;
use super::times::Counts;
use super::title::title_of;
use super::unclear::{doubts_of, is_of_second};
use super::unsaid::text_of;
use super::zero_edge::says_places;
use super::{By, Left, Size, Sizes, Unit};
use crate::{Page, Refusal};
use std::collections::HashSet;

/// Step 3 (slice 6): the places at which a size can stand, from the arrows and the lines.
pub fn places_of(said: Statements<'_>) -> Places<'_> {
    let Statements {
        seen,
        arrows,
        named,
        taken,
        late,
        is_of_sheet,
        is_text,
        items,
    } = said;
    let drawn = drawn_of(&seen.ground, arrows, &seen.runs, &seen.sheet);
    Places {
        seen,
        named,
        taken,
        late,
        is_of_sheet,
        is_text,
        items,
        drawn,
    }
}

/// Step 4 (slice 7): which text stands at which place, and which texts beside a size belong to it.
pub fn ties_of(places: Places<'_>) -> Ties<'_> {
    let Places {
        mut seen,
        named,
        taken,
        late,
        is_of_sheet,
        is_text,
        mut items,
        mut drawn,
    } = places;
    let unit = taken.unit;
    // The numbers of a list of notes, and those in it, are no sizes; what has a line of its own stays one.
    let listed = in_lists(&items, &seen.runs, &seen.ground, &drawn);
    items.retain(|i| !listed.contains(&i.id));
    for i in listed {
        seen.sheet.others[i] = Some(Why::Note);
    }
    let Joined {
        items,
        done,
        head,
        callouts,
        lines,
    } = join(
        items,
        &late,
        &seen.runs,
        &mut seen.sheet,
        &mut drawn,
        &seen.ground,
        unit,
    );
    let bare = bare_lines(&seen.runs, &items, &drawn, &seen.ground, &done);
    let per_point = lines.as_ref().map(|l| l.per_point);
    let Placed { mut items, mut got } = place(items, &done, &head, &mut seen.sheet);
    if let Some(scale) = per_point {
        at_one_round(&mut items, &got, &drawn, scale);
    }
    // The lines say a scale: then each size is compared with it in the last step (finish.rs).
    let times = per_point.is_none().then(|| {
        let by_words = by_words(seen.page, seen.sheet.scale.as_ref(), unit);
        rings::share(&mut items, &mut got, &drawn, by_words)
    });
    if let Some(own) = taken.own {
        let before = kinds::Before {
            unit: own,
            by_words: named.unit.is_some_and(|by| by.1 == By::Words),
            is_chosen: taken.is_chosen,
            per_point,
            per_words: by_words(seen.page, seen.sheet.scale.as_ref(), unit),
        };
        kinds::fractions(&mut items, &got, &drawn, &before);
        kinds::by_lines(&mut items, &got, &drawn, &before);
    }
    // Only now, with each size at its line, it is known which texts are left: none of them near a size is passed over.
    let stray = items.iter().zip(&got).map(|(i, got)| {
        i.main.is_size() && is_stray(&i.main, got.as_ref().map(|g| &g.place), &drawn, per_point)
    });
    let stray: Vec<bool> = stray.collect();
    let mut order_of: Vec<usize> = (0..seen.runs.len()).collect();
    order_of.sort_by_key(|i| (!is_of_sheet[*i], !is_text[*i]));
    let (own, plan) = of_sheet(&seen.runs, &seen.numbered, &seen.sheet.others, &seen.ground);
    let assembly = signs_of(&seen.runs, &seen.sheet, &seen.ground, &drawn.pairs);
    let texts = Beside {
        runs: &seen.runs,
        order: &order_of,
        comments: &seen.page.comments,
        ground: &seen.ground,
        unit,
        own: &own,
    };
    beside(&mut items, &stray, &mut seen.sheet.others, &texts);
    // Only now a count that stands as a text of its own is at its size.
    hand_down(&mut items, &callouts, unit);
    // A line through a fraction makes all that its text says doubtful, a thread too.
    for item in items.iter_mut().filter(|i| i.run.crossed) {
        let reads = std::iter::once(&mut item.main).chain(&mut item.more);
        reads.for_each(|read| read.doubt(Doubt::CrossedBar));
    }
    let strokes = drawn_beside(seen.page, &mut items);
    Ties {
        seen,
        named,
        taken,
        items,
        got,
        times,
        drawn,
        lines,
        bare,
        plan,
        assembly,
        strokes,
    }
}

/// Step 5: the sizes with their points and their doubts, the notes, the scale, and what was left out. It refuses a page whose
/// reading took too much work.
pub fn sizes_of(ties: Ties<'_>) -> Result<Sizes, Refusal> {
    let Ties {
        seen,
        named,
        taken,
        items,
        got,
        times,
        drawn,
        lines,
        bare,
        plan,
        assembly,
        strokes,
    } = ties;
    let Seen {
        page,
        budget,
        ground,
        runs,
        mut sheet,
        unknown,
        mut numbered,
    } = seen;
    let Named {
        unit: by,
        units,
        marks,
        foreign,
        both,
        word,
        dual: _,
    } = named;
    let unit = taken.unit;
    let per_point = lines.as_ref().map(|l| l.per_point);
    let counts = Counts::new(
        &ground,
        &drawn.pairs,
        per_point,
        items.iter().map(|i| &i.main),
    );
    let whole = Whole {
        drawn: &drawn,
        ground: &ground,
        sheet: &sheet,
        per_point,
        counts,
        unknown: &unknown,
    };
    let (mut sizes, mut at, mut notes) = (Vec::new(), Vec::new(), Vec::new());
    let (mut said, mut is_free) = (Kinds::default(), Vec::new());
    let mut loose = Vec::new();
    // The dimension at each size, in their order: a number that is set aside is none of them.
    let mut pairs = Vec::new();
    for (i, (item, got)) in items.iter().zip(&got).enumerate() {
        let reads = [&item.main].into_iter().chain(&item.more);
        let mut signs = doubts_of(&item.run, &runs, &ground);
        let its = reads.filter_map(|read| note(read, &item.run, &ground, &unknown));
        notes.extend(its.map(|n| note_of(page, n, &signs)));
        if !item.main.is_size() {
            (taken.own.iter()).for_each(|own| said.take_depths(item, *own));
            continue;
        }
        let (mut size, round_at) = finish(item, got.as_ref(), &whole);
        doubt_file(page, &mut size);
        let twins = item.twin.iter().flat_map(|t| &ground.texts[*t].unclear);
        let twins: Vec<_> = twins.collect();
        signs.retain(|d| !twins.contains(d));
        if is_aside(page, &mut size, &signs) {
            loose.push((item.id, size));
            continue;
        }
        let odd = |w: &&String| !says_no_more(w) && !says_places(w);
        if size.doubts.is_empty()
            && let Some(word) = size.words.iter().find(odd)
        {
            size.doubts.push(Doubt::Among(word.clone()));
        }
        said.add(item, &size, is_of_second(&item.run, &ground));
        if let Some(own) = taken.own {
            said.take(item, &size, own);
            said.take_depths(item, own);
        }
        is_free.push(item.main.unit.is_none() && item.main.other.is_none());
        sizes.push(size);
        pairs.push(got.as_ref().and_then(|g| g.place.pair));
        let times = times.as_ref().map_or(item.main.count, |t| t[i]);
        at.push(round_at.map(|(centre, radius)| Round {
            centre,
            radius,
            times,
        }));
    }
    if let Some(own) = taken.own {
        kinds::by_writing(&mut sizes, &is_free, own);
        kinds::depths_behind(&sizes, &mut notes);
    }
    said.close(unit, taken.is_both);
    (loose.iter()).for_each(|l: &(usize, Size)| sheet.others[l.0] = Some(Why::Note));
    round_or_flat(&mut sizes, &pairs, (&ground, &drawn, &runs, &notes));
    from_picture(&mut sizes, &mut notes, page, lines.as_ref());
    count_circles(&mut sizes, &at, &drawn.circles);
    let rings = judge(&mut sizes, &ground, per_point);
    order(&mut sizes);
    inspected::pair(&mut numbered, &mut sizes, &mut notes);
    inspected::set_outside(&mut numbered, &sizes, &ground);
    let general = general_of(&runs, &ground, &sheet.others, &units, &sizes, &notes);
    let title = title_of(&runs, &sheet, &ground, page.scanned);
    let used: HashSet<usize> = general.from.iter().chain(&title.from).copied().collect();
    let left = runs.iter().zip(&sheet.others).enumerate();
    let left = left.filter_map(|(i, (r, why))| {
        let why = why.filter(|w| *w != Why::Joined)?;
        let text = text_of(r);
        Some(Left {
            why,
            corners: r.corners(0.0).map(round),
            // What stands above or behind it was not looked at there.
            used: used.contains(&i) && text == r.text,
            lined: sheet.lined.contains(&i),
            text,
        })
    });
    let mut left: Vec<Left> = left.collect();
    left.extend(missed(&runs, &sheet.others, &items, &ground));
    left.extend(only_words(&items));
    left.extend(outside(page));
    if ground.work.is_too_much() || budget.is_spent() {
        return Err(Refusal::Crowded);
    }
    let arrows = drawn.arrows.before_tips();
    let (signs, symbols) = sheet_signs(page, &ground, (&runs, &sheet), (&sizes, &arrows));
    let flat = rings.outside(&symbols);
    let middle = |[low, high]: &[[f64; 2]; 2]| [0, 1].map(|k| (low[k] + high[k]) / 2.0);
    let projections = symbols.iter().map(middle).collect();
    let views = sheet.views.iter().map(|v| v.text.clone()).collect();
    let mut scale = weigh(sheet.scale.as_ref(), sheet.unsure, unit, lines.as_ref());
    scale.views = views;
    // An angle has no scale.
    let has_fit = |s: &&mut Size| s.fits == Some(true) && s.kind != super::Kind::Angle;
    let fit = sizes.iter_mut().filter(has_fit);
    let fit = fit.filter(|s| !s.reference).count();
    // A number without a line and a line without a number speak against the scale as well: at the right one they are one size.
    let alone = |s: &&Size| {
        s.kind != super::Kind::Angle && !s.reference && s.doubts.contains(&Doubt::NotJoined)
    };
    let of = scale.of + sizes.iter().filter(alone).count().min(bare.len());
    let clear = sizes
        .iter()
        .filter(|s| stands_clear(s, &drawn.pairs))
        .count();
    let doubt = match scale.hardly(&sheet.views) {
        Some(said) => Some(Doubt::OtherScale(said.into())),
        None => {
            (scale.is_weak((fit, of), clear, &sheet.views)).then_some(Doubt::WeakScale(fit, of))
        }
    };
    if let Some(doubt) = doubt {
        let fits = sizes.iter_mut().filter(has_fit);
        fits.for_each(|s| s.doubts.push(doubt.clone()));
    }
    Ok(Sizes {
        unit: by.map(|n| n.0),
        by: by.map(|n| n.1),
        units,
        marks,
        foreign,
        both,
        word,
        kinds: said,
        scale: scale.seen_on(page, unit),
        sizes,
        loose: loose.into_iter().map(|l| l.1).collect(),
        notes,
        left,
        plan,
        numbered,
        assembly,
        general,
        title,
        bare: bare.into_iter().map(|l| l.map(round)).collect(),
        arrows,
        drawn: strokes,
        signs,
        projections,
        unseen: page.unseen + ground.far,
        way: way_of(&ground),
        flat,
        ovals: rings.ovals,
        frames: frames(&ground, &runs, &sheet.others, &items),
        joined: joined(&runs, &sheet.others),
        holes: None,
    })
}

/// `chosen`: the unit that a person chose. The numbers are read in it, whatever the drawing names.
/// `tried`: what is taken when the sheet is read once more.
/// `known`: the texts of the page that something else has read.
pub fn read_as(
    page: &Page,
    chosen: Option<Unit>,
    tried: Try,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let said = statements_as(texts_of(page, known), chosen, tried);
    sizes_of(ties_of(places_of(said)))
}
