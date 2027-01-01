// The unit of the drawing (#30): which one is filled in at first, why, and how large the part is with it, in both
// units, because a wrong one makes a part 25.4 times too large or too small. plugin/src/unit.rs says the same size.
// Why so: docs/decisions/30-unit.md. Original code.

import { unitDoubt } from "./assumed.js";
import { plain } from "./values.js";

export const WORDS = { mm: "millimeters", inch: "inches" };
const KEY = "pdf2sc.unit"; // all that the page keeps in the browser

// A browser can refuse to keep anything: then nothing is known from last time.
export function remember(unit) {
  try {
    localStorage.setItem(KEY, unit);
  } catch { /* the page works without it */ }
}

function lastTime() {
  try {
    const unit = localStorage.getItem(KEY);
    return Object.hasOwn(WORDS, unit) ? unit : null;
  } catch {
    return null;
  }
}

// The unit that a page says: by name, or because title block and lengths agree in this one only (read.js, weigh), or, on a
// scan that names none, because its sizes are fractions (scan-fraction.js).
const byFractions = (result) => Boolean(result?.fractions && !result.unit && result.scale.state !== "unit");
export const ownOf = (result) => result?.unit ?? (result?.scale.state === "unit" ? result.scale.unit : byFractions(result) ? "inch" : null);

const FROM_PAGE = "The unit is from page ";

// A unit never goes to another page without its doubt (#421): the entry about it (assumed.js), or undefined when nothing is in doubt.
// `was`: what was read on the page that it leaves; whatever asked for a look there asks for one on each page after it. null: it stays on its page.
function doubtOn(before, was) {
  const entry = unitDoubt(before);
  if (!was || entry?.text.startsWith(FROM_PAGE)) return entry;
  const { text, warning, check } = why(before, was);
  const said = entry?.text ?? (check ? warning || text : "");
  return said ? { about: "unit", text: [...`${FROM_PAGE}${before.page.number}. ${said}`].slice(0, 500).join("") } : undefined;
}
// {unit, unit_from} for a page (docs/format.md), and the `doubt` that comes along with it. `result`: what was read on it. `before`:
// the drawing as it was on another page of the same file, `was`: what was read there. What the person chose there counts here too, and
// what stood there is no guess. Without `unit_from` it is from an older file, where only a person could choose it.
export function firstUnit(result, before = {}, was = null) {
  const same = { unit: before.unit, unit_from: before.unit_from };
  if (same.unit && (!same.unit_from || same.unit_from === "person")) return same;
  const own = ownOf(result);
  if (own) return { unit: own, unit_from: "drawing" };
  if (same.unit_from === "drawing") {
    const doubt = doubtOn(before, was);
    return doubt ? { ...same, doubt } : same;
  }
  const last = lastTime();
  return last ? { unit: last, unit_from: "last_time" } : { unit: "mm", unit_from: "default" };
}

const strange = (foreign) => `The drawing says ${foreign}, which this page does not have. Please check.`;
const sizesSay = (n, unit) => `${n === 1 ? "size says" : "sizes say"} ${WORDS[unit]}`;

function apartBy({ apart, inch, mm }) {
  const most = plain(apart, 3);
  return most === "0" ? "and they agree" : `up to ${most} mm apart (${inch} and ${mm})`;
}

// Why the drawing itself does not give the unit.
function missing({ state, none, units, foreign, marks, both, scan }, filled) {
  if (state !== "read" || none) return "The page cannot read it here, please check.";
  if (both) {
    return `The drawing gives sizes in both units, ${apartBy(both)}. It is set to ${WORDS[filled]}, please check.`;
  }
  if (units.length > 1) return "The drawing names both units, please check.";
  if (foreign) return strange(foreign);
  const unit = marks.mm ? "mm" : "inch";
  const n = marks[unit];
  return n ? `Only ${n} of ${n + marks.none} sizes ${n === 1 ? "says" : "say"} ${WORDS[unit]}, please check.` : `${scan ? "The page found no unit on the scan" : "Not on the drawing"}, please check.`;
}

// The words of the drawing name one unit, and its scale fits the lengths only in the other one (#421): `stated` is that of the words.
export const wordsAgainst = (unit, result) => (result?.stated && result.stated !== unit ? `But the words of the drawing say ${WORDS[result.stated]}, please check.` : "");

// The doubt of a unit that is not from this page, as it came along with it; "" when there is none.
export function doubtFromBefore(drawing, result) {
  const entry = drawing.unit_from === "drawing" && ownOf(result) !== drawing.unit && unitDoubt(drawing);
  return entry ? `${entry.text}${/check[^.]*\.$/i.test(entry.text) ? "" : " Please check."}` : "";
}

// What speaks against this unit on the drawing; "" when nothing does.
const against = (drawing, result) => [onPage(drawing.unit, result), doubtFromBefore(drawing, result)].filter(Boolean).join(" ");
function onPage(unit, result) {
  // Neither of the two units is right then, so no choice takes this away.
  if (result?.foreign) return strange(result.foreign);
  const own = ownOf(result);
  if (own && own !== unit && byFractions(result)) return "The sizes are fractions, as on a drawing in inches, please check.";
  if (own && own !== unit) return result.unit ? `The drawing says ${WORDS[own]}, please check.` : `The lengths fit the scale only in ${WORDS[own]}, please check.`;
  const words = wordsAgainst(unit, result);
  if (words) return words;
  const other = unit === "mm" ? "inch" : "mm";
  // The reader took this one, and the sheet names both (reader/src/sizes/unit_rule.rs).
  if (result?.unit && result.units?.length > 1) return `But the drawing names ${WORDS[other]} too, please check.`;
  const n = result?.marks?.[other];
  return n ? `But ${n} ${sizesSay(n, other)}, please check.` : "";
}

// For the sketches (plugin/src/sketches.rs): does the drawing speak against its unit? As in the importer, also when it names both.
export const isAgainst = (drawing, result) => Boolean(against(drawing, result)) || result?.units?.length > 1;

// The drawing names the unit only at its sizes: how many of them say it, when some say nothing.
function fromDrawing({ unit, by, marks, both }) {
  if (both) return `From the drawing. It gives sizes in both units, ${apartBy(both)}, and ${WORDS[unit]} were taken. Please check.`;
  const all = marks.mm + marks.inch + marks.none;
  return by === "sizes" && marks.none ? `From the drawing: ${marks[unit]} of ${all} sizes say ${WORDS[unit]}.` : "From the drawing.";
}

// Why it is this unit: {text, warning, check}. `check`: the person should look at it; `warning`: what speaks against it.
// `result`: what was read on this page.
export function why(drawing, result) {
  const { unit, unit_from: from } = drawing;
  const own = ownOf(result);
  const filled = ["last_time", "default"].includes(from);
  if (filled && !own) return { text: [from === "last_time" && "As last time.", result ? missing(result, unit) : "Please check."].filter(Boolean).join(" "), warning: result?.foreign ? against(drawing, result) : "", check: true };
  const warning = against(drawing, result);
  let read = "From the drawing.";
  if (result?.scan && own !== unit) {
    // Read from the scan before it was turned, or in a saved work. A new reading does not change it (scan-kept.js).
    if (from === "drawing" && own) return { text: `As the page read it from the scan before, but now it reads ${WORDS[own]}. Which one is right? ${doubtFromBefore(drawing, result)}`.trim(), warning, check: true };
    read = "As the page read it from the scan before, please check.";
  } else if (own && own !== unit) read = "From the drawing, as it was read before.";
  else if (byFractions(result)) read = "The sizes are fractions, so it is in inches. Please check.";
  else if (own && !result.unit) read = "From the drawing: only with it the lengths fit the scale.";
  else if (own) read = result.scan ? "As the page read it from the scan, please check." : fromDrawing(result);
  else if (result) read = "From the drawing, but not from this page.";
  const first = { person: "You chose it.", drawing: read, last_time: "As last time.", default: "Filled in." }[from] ?? "From your saved work.";
  return { text: [first, filled && own === unit && "The drawing says so too.", warning].filter(Boolean).join(" "), warning, check: Boolean(warning) || (from === "drawing" && Boolean(result?.scan || result?.both)) };
}

// The largest size that is known, in both units: "50 mm wide (1.97 in)"; "" when there is none. Numbers that
// a program joined to no line, and radii, count only when there is nothing else. A length that lies level on the drawing is a width; of others nobody knows.
export function overall(dimensions, { unit, turn }) {
  const known = dimensions.filter((d) => ["length", "diameter", "radius"].includes(d.kind) && d.value);
  const across = known.filter((d) => d.kind !== "radius");
  const list = [across.filter((d) => d.points.length || d.read_by.who === "person"), across, known].find((l) => l.length);
  if (!list) return "";
  const big = list.reduce((a, b) => (b.value > a.value ? b : a));
  const [p, q] = big.points;
  const level = big.points.length === 2 && Math.abs(Math.sin(Math.atan2(q[1] - p[1], q[0] - p[0]) + (turn * Math.PI) / 180)) < 0.1;
  const way = { diameter: "across", radius: "in radius" }[big.kind] ?? (level ? "wide" : "long");
  const other = unit === "mm" ? big.value / 25.4 : big.value * 25.4;
  const [own, second] = unit === "mm" ? ["mm", "in"] : ["in", "mm"];
  return `${plain(big.value)} ${own} ${way} (${plain(other, other < 0.1 ? 4 : 2)} ${second})`;
}

const FROM = { person: ", chosen by you", drawing: ", from the drawing", last_time: ", filled in as last time: please check", default: ", filled in: please check" };

// The line before the work is saved, with the text of `overall` and the warning of `why`. The plugin says the
// same before it makes anything, but without the warning: that is not in the file.
export function unitLine(drawing, size, warning) {
  return `The drawing is in ${WORDS[drawing.unit]}${FROM[drawing.unit_from] ?? ""}.${warning ? ` ${warning}` : ""}${size ? ` Largest size: ${size}.` : ""}`;
}
