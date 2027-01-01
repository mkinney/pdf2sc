//! Threads: M6, 1/4-20 UNC, #10-32, 8-32 TAP, G 1/2, each with how often it is there. What is not clear about that is said.
//! Provenance: port of `threads` and its patterns in `web/page/read-words.js`, of this repository. The numbered sizes:
//! en.wikipedia.org/wiki/Unified_Thread_Standard; the metric pitch: en.wikipedia.org/wiki/ISO_metric_screw_thread; 0BA to 22BA:
//! en.wikipedia.org/wiki/British_Association_screw_threads, all as named there.

use super::doubt::Doubt;
use super::odd::Odd;
use super::other_words::usual;
use super::pattern::{Found, patterns};
use super::pitches;
use super::value::plain;
use super::whole::of_thread;

const FRACTION: &str = r"(?:\d+[ -])?\d+[/⁄]\d+";
/// A size that is a usual fraction of an inch, with the threads for an inch.
const PITCH: &str =
    r"(?:#\d{1,2}|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64)|\d*\.\d+|\d{1,2}) ?- ?\d{1,2}(?:\.5)?";
const TAPPED: &str = r"(?:THREAD(?:S|ED)?|THDS?|THRDS?|TAP(?:PED)?)\b";
pub const NUMBERED: &str = r"(?:0-80|1-(?:64|72)|2-(?:56|64)|3-(?:48|56)|4-(?:40|48)|5-(?:40|44)|6-(?:32|40)|8-(?:32|36)|10-(?:24|32)|12-(?:24|28|32))(?: ?-? ?[123][AB])?";
const ASSOCIATION: &str = r"(?:1?\d|2[0-2]) ?B\.?A(?:\.|\b)";
/// The number at one of these words is the diameter of a hole.
pub const CUT: &str = r"(?:DRILL(?:ED)?|REAM(?:ED)?|BORED?)\b(?!-)";
const MEASURE: &str = r"\b(?:LENGTH|LG|LONG|DEPTH|DRILL)\b";

patterns! {
    THREAD = new(r"^(?:\d{{1,3}} ?[X×] ?)?(?:M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?(?: ?-? ?\d[A-Z]{{1,2}})?|(?:#?\d+|\d+/\d+|\d+[ -]\d+/\d+|\d*\.\d+) ?- ?\d+(?:\.\d+)? ?-? ?(?:UN[A-Z]*|N[CFS]|NPT[A-Z]*|ACME)\b.*|\d+/\d+ ?(?:NPT[A-Z]*|BSP[A-Z]*)\b.*|G ?\d+/\d+|TR ?\d+ ?[X×] ?\d+)(?: ?(?:TAP|THRU|LH|RH|TYP|REF).*|[ -] ?[A-Z↧].*)?$");
    /// Without the letters of its standard: 3/8-16, #10-32.
    BARE = new(r"^(?:#\d{{1,2}}|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64)) ?- ?\d{{1,2}}(?: ?-? ?[123][AB])?(?: THRU(?: ALL)?)?$");
    SHORT = new(r"^(?:{NUMBERED}|{ASSOCIATION})(?: (?:TAP|THRU|THROUGH|LH|RH|TYP|REF)\b.*)?$");
    WORDED = new(r#"^(?:(?:{PITCH}(?: ?-? ?[123][AB])?|M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?)"? ?(?:PIPE )?|(?:{FRACTION}|\d*\.\d+)"? ?PIPE (?!.*{MEASURE})){TAPPED}.{{0,40}}$"#);
    /// What stands before a thread: TAP 1/4-20, DRILL AND TAP M6, TAPPED THRU 8-32.
    LEAD = new(r"^(?:DRILL(?:ED)? ?(?:AND|&|,|\+) ?)?(?:TAP(?:PED)?|THREAD(?:ED)?|THDS?|THRDS?)\b[ .:,-]*(?:THRU(?: ALL)?\b[ ,]*)?");
    TIMES_BEFORE = new(r"^(\d{{1,3}}) ?(?:[X×] ?|(?:HOLES?|PLACES?|PLCS?\.?)[ ,:-]{{1,3}})(?=[#MGT\d.])");
    COUNTS = new(r"(?: |\(|-)(\d{{1,3}}) ?(?:[X×](?! ?[\d.])|(?:PLACES?|PLCS?|HOLES?)\b\.?)\)?");
    /// It has its pitch: a number behind a dash is no other one.
    PITCHED = new(r#"\d"? ?[-X×] ?\d+(?![\d/⁄])|^{ASSOCIATION}"#);
    METRIC = new(r"^M(\d+(?:[.,]\d+)?)");
    SPELLED = new(r"\b(?:TWO|THREE|FOUR|FIVE|SIX|SEVEN|EIGHT|NINE|TEN|ELEVEN|TWELVE)\b");
    /// Behind a thread each of these is a size of its own, but not in DRILL AND TAP.
    TOOL = new(r"\b(?:{CUT}(?! ?(?:AND|&|\+|,)? ?TAP)|(?:COUNTER|C')(?:BORED?|SINK|SUNK)\b|CSK\b)");
    MEASURED = new(r"{MEASURE}");
    /// What names the thread itself, with its class. A number that is left over behind it can be a count: x5, (5), 5 REQD.
    NAMED = new(r"^(?:M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?(?: ?-? ?\d[A-Z]{{1,2}}(?: ?\d[A-Z]{{1,2}})?)?|{ASSOCIATION}|G ?\d+/\d+|TR ?\d+ ?[X×] ?\d+|(?:#?\d+|{FRACTION}|\d*\.\d+) ?- ?\d+(?:\.\d+)?|{FRACTION})");
    CLASS = new(r"\b[1-6][ABGH]{{1,2}}\b");
    LEFT = new(r#"(?<![\d.,/⁄-])\d{{1,3}}(?![\d/⁄]|[.,]\d| ?(?:"|MM\b|DEEP|DP\b|DEPTH|LG\b|LONG|°))"#);
    /// 20 - 25 THREADED can be a range, 10-32 THREAD a thread: only # or a fraction makes that clear.
    RANGE = new(r"^(\d+(?:\.\d+)?|\.\d+)( ?)- ?(\d+(?:\.\d+)?)(?= ?-? ?(?:THREAD|THD|THRD|TAP))");
    USUAL = new(r"^{NUMBERED}");
    ALONE = new(r"^(\d+)()-(\d+)(?<=^{NUMBERED})");
    SPACED = new(r"^(\d{{1,2}}) ?- ?(?=\d{{2}}(?!\d|[.,/]))");
    REQUIRED = new(r"[ ,]*(?:\(\d{{1,3}}\)|\d{{1,3}} REQ(?:UIRE)?D\.?)$");
    TRAPEZE = new(r"^TR ?\d+ ?[X×]");
    /// 2X .50 can be two times, or a depth behind it.
    VAGUE = new(r" \d{{1,3}} ?[X×] ?[\d.]+");
    EACH = new(r"\b(?:TYP|HOLES|PLACES|PLCS)\b");
    ONLY_THROUGH = new(r"^(?:THRU(?: ALL)?)$");
}

pub struct Thread {
    pub count: u32,
    pub doubts: Vec<Doubt>,
    /// The one of the doubts that it can also be a range.
    pub range: Option<Doubt>,
}

fn first(f: &Found) -> String {
    f.group(1).unwrap_or_default()
}

/// A dash stands before a count, M6-5X, and also before a pitch: M8-1.25 is M8 x 1.25, and no pitch of a metric thread is more
/// than a quarter of its diameter. So behind a thread without its pitch, G 1/2-14 HOLES, the number can be either.
fn may_be_pitch(core: &str, count: &Found) -> bool {
    let found = count.all();
    if !(found.starts_with('-') || core.ends_with('-')) || PITCHED.is(core) {
        return false;
    }
    let Some(metric) = METRIC.find(core) else {
        return true;
    };
    let (n, wide) = (plain(&first(count)), plain(&first(&metric)));
    let small = n.zip(wide).is_some_and(|(n, wide)| 4.0 * n <= wide);
    !found.contains(['X', '×']) && small
}

fn is_thread(text: &str) -> bool {
    THREAD.is(text) || BARE.is(text) || SHORT.is(text) || WORDED.is(text)
}

/// `up`: the text in capital letters. None: it is no thread.
pub fn threads(up: &str) -> Option<Thread> {
    let up = &*usual(up);
    let before = TIMES_BEFORE.find(up);
    let own = before.as_ref().map_or_else(|| up.to_string(), Found::after);
    // 2X 4X M6
    let twice = before.as_ref().and_then(|_| TIMES_BEFORE.find(&own));
    let counted = twice.as_ref().map_or(own, Found::after);
    let lead = LEAD.find(&counted).filter(|l| !l.all().is_empty());
    let given = lead.as_ref().map_or(counted.clone(), Found::after);
    // 10 - 32 TAP: a usual pair is a thread also with spaces around its line (#27).
    let close = SPACED.replaced(&given, |f| format!("{}-", first(f)));
    let usual = USUAL.is(&close) && (lead.is_some() || RANGE.is(&given));
    let rest = if usual { close } else { given };
    // Behind the word TAP a pair such as 6-32 can only be a thread, alone it can be a range.
    let alone = || ALONE.find(&rest).filter(|_| lead.is_none());
    let range = RANGE.find(&rest).or_else(alone);
    let spaced = range.as_ref().and_then(|r| r.group(2));
    if spaced.is_some_and(|s| !s.is_empty()) {
        return None;
    }
    let behind = COUNTS.all(&rest);
    let core = behind.first().map_or(rest.clone(), |b| {
        b.before().trim_end_matches([' ', ',']).to_string()
    });
    let bare = REQUIRED.without(&rest);
    if ![core.as_str(), &rest, up, &bare].into_iter().any(is_thread) {
        return None;
    }
    let mut all: Vec<String> = [&before, &twice].into_iter().flatten().map(first).collect();
    all.extend(behind.iter().map(first));
    let vague = VAGUE.find(&TRAPEZE.without(&rest));
    all.extend(vague.iter().map(|v| v.all().trim().to_string()));
    let measured = ((WORDED.is(&core) || SHORT.is(&core)) && MEASURED.is(&core)) || TOOL.is(&core);
    let left: Vec<String> = if vague.is_some() || measured {
        Vec::new()
    } else {
        let own = NAMED.without(&COUNTS.replaced(&rest, |_| " ".into()));
        let found = LEFT.all(&CLASS.without(&own));
        found.iter().map(Found::all).collect()
    };
    all.extend(left.iter().cloned());
    all.extend(SPELLED.all(&rest).iter().map(Found::all));
    let pitch = behind.first().filter(|b| may_be_pitch(&core, b)).map(first);
    let count = match &all[..] {
        [one] if left.is_empty() && pitch.is_none() => one.parse().ok().filter(|n| *n > 0),
        _ => None,
    };
    let mut doubts = Vec::new();
    if !all.is_empty() && count.is_none() {
        let said = all.join(", ");
        doubts.push(match pitch {
            Some(n) => Doubt::MaybePitch(said, n),
            None => Doubt::Count(said),
        });
    }
    let words = behind.last().map(Found::after).unwrap_or_default();
    let words = words.trim_start_matches([' ', ',', ';', '.', '-']);
    let words = words.trim_end_matches([' ', ',', ';']);
    if !words.is_empty() && !ONLY_THROUGH.is(words) {
        doubts.push(Doubt::BehindCount(words.into()));
    }
    if let Some(said) = EACH.find(&rest).filter(|_| all.is_empty()) {
        doubts.push(Doubt::Count(said.all()));
    }
    // What no part of the thread says is never dropped (whole.rs).
    let own = NAMED.without(&REQUIRED.without(&COUNTS.replaced(&rest, |_| " ".into())));
    let said = !doubts.is_empty() || measured;
    let mut own = of_thread(up, &rest, &own, said);
    let judged = [Odd::NoPitch, Odd::NoUsualPair].map(Doubt::Odd);
    if !own.iter().any(|d| judged.contains(d)) {
        own.extend(pitches::pitch(&rest).map(Doubt::Odd));
    }
    doubts.extend(own);
    let range = range.map(|r| Doubt::Range(first(&r), r.group(3).unwrap_or_default()));
    doubts.extend(range.clone());
    if measured {
        doubts.push(Doubt::Measured);
    }
    Some(Thread {
        count: count.unwrap_or(1),
        doubts,
        range,
    })
}

#[cfg(test)]
mod tests {
    use super::threads;

    #[test]
    fn a_thread_has_its_count() {
        for (text, count) in [
            ("M6", 1),
            ("M8X1.25", 1),
            ("4X M6", 4),
            ("1/4-20 UNC 4 PLACES", 4),
            ("#10-32", 1),
            ("3/8-16 2A", 1),
            ("2 HOLES M5", 2),
            ("TAP 8-32", 1),
            ("4BA", 1),
            ("G 1/2", 1),
        ] {
            let read = threads(text).unwrap_or_else(|| panic!("{text}"));
            assert!(read.doubts.is_empty(), "{text}: {:?}", read.doubts);
            assert_eq!(read.count, count, "{text}");
        }
    }

    #[test]
    fn what_can_be_something_else_asks() {
        for text in [
            "2X 4X M6",
            "M6 TYP",
            "10-32 THREAD",
            "G 1/2-14 HOLES",
            "M6 (5)",
            "6-32",
            "M6 X 12",
            "1/4-19",
        ] {
            let read = threads(text).unwrap_or_else(|| panic!("{text}"));
            assert!(!read.doubts.is_empty(), "{text}");
        }
        for text in [
            "20 - 25 THREADED",
            "60-32",
            "1.25 THREAD LENGTH",
            "5/16 TAP DRILL",
            "50",
        ] {
            assert!(threads(text).is_none(), "{text}");
        }
    }
}
