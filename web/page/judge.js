// Measures a dimension on the page and says what is open about it (#2): missing, doubtful, corrected,
// does not fit. The page shows what it finds and changes nothing by itself. Why these margins:
// docs/decisions/2-web-page.md. Original code.

import { angle, circle, distance } from "./geometry.js";
import { HARMLESS } from "./read-words.js";
import { plain, saysValue, unitSign } from "./values.js";

export const KINDS = { length: "Length", diameter: "Diameter", radius: "Radius", angle: "Angle", note: "Note" };
export const POINTS = { length: 2, diameter: 3, radius: 3, angle: 3, note: 1 };
const SHARE = 0.02; // of the value: what a print or a scan is stretched
export const HAND = 0.002; // of the page's longer side: how well a hand sets a point
// The text reader takes its points from the lines of a CAD program, which are exact (docs/decisions/6-read-cad-pdf.md).
export const READER = "pdf2sc text reader";
const SCANNED = "pdf2sc scan reader"; // its sizes are sure only when their line settles them (scan.js); all others stay below SURE
export const fromScan = ({ read_by: by }) => by?.who === "reader" && Boolean(by.name?.startsWith(SCANNED));
// A size that no text gives, as the person let the page take it (make-ask.js). The name is that of plugin/src/assume.rs.
const MEASURED = "measured from the lines";
const HALF = "half of a printed width";
export const isMeasured = ({ read_by: by }) => [MEASURED, HALF].includes(by.name);
// The sentence of the rules about such a size: what the lines measure, and what was taken for it. By the key of the size, and
// only as long as its number is that one. The file of the work has no place for it: opened again, it says only that it was measured.
const measuredAs = new Map();
export const keepMeasured = ({ key, value, unit }, whole) => measuredAs.set(key, { value, unit, whole });
export function ofMeasured({ key, value, unit, read_by: by }) {
  const said = measuredAs.get(key);
  return said && said.value === value && said.unit === unit ? said.whole : `No text gives this size, it was ${by.name === HALF ? "taken as half of a width" : "measured from the lines"}.`;
}
const inside = (sentence) => `${sentence[0].toLowerCase()}${sentence.slice(1).replace(/\.$/, "")}`;
const SURE = 0.8; // below this a reading is in doubt
const DRAWN = { share: 0.01, points: 1.2 };

// Length on the page to true length; null while the scale is not known.
export const perPage = ({ scale }) => (scale ? scale.distance / distance(scale.from, scale.to) : null);

// What the points measure, in the unit of the dimension; null when that cannot be said.
export function measure({ kind, points }, drawing) {
  if (points.length !== POINTS[kind] || kind === "note") return null;
  if (kind === "angle") return angle(...points);
  const factor = perPage(drawing);
  if (!factor) return null;
  if (kind === "length") return distance(...points) * factor;
  const c = circle(...points);
  return c && c.radius * factor * (kind === "diameter" ? 2 : 1);
}

// How far value and measure may be apart before the page says that they do not agree.
export function margin({ kind, points, value, read_by: by }, drawing) {
  if (kind !== "angle" && by?.who === "reader" && by.name?.startsWith(READER)) return Math.max(DRAWN.share * value, DRAWN.points * perPage(drawing));
  const hand = HAND * Math.max(drawing.page.width, drawing.page.height);
  if (kind === "angle") {
    const side = Math.min(distance(points[0], points[1]), distance(points[0], points[2]));
    return Math.max(1, (Math.atan2(hand, side) * 180) / Math.PI);
  }
  return Math.max(SHARE * value, hand * perPage(drawing) * (kind === "diameter" ? 2 : 1));
}

// true, false, or null when there is nothing to compare.
export function agrees(d, drawing) {
  const m = measure(d, drawing);
  if (m === null || d.value === null) return null;
  const off = Math.abs(m - d.value);
  // An angle can also be meant the long way round.
  return Math.min(off, d.kind === "angle" ? Math.abs(360 - m - d.value) : off) <= margin(d, drawing);
}

// A size that a reader of the page read when the work was made, and that nobody has confirmed: is it not found on this drawing now?
// How sure the page was then says nothing any more (#54). `reading`: what the page read now (proposals.js).
export const NOT_NOW = "the page does not read it on this drawing now";
export const isLost = (d, reading) => d.read_by.who === "reader" && Boolean(d.read_by.name?.startsWith("pdf2sc ")) && !d.confirmed && !reading?.places?.has(d.id);

// What a person has to look at: [{flag, sign, text}]. The sign and the words say it, not only a color. `lost`: isLost.
export function flags(d, drawing, lost = false) {
  const out = [];
  if (d.kind !== "note" && d.value === null) {
    out.push({ flag: "missing", sign: "!", text: d.points.length ? "No value" : "Missing on the drawing" });
  }
  if (!d.confirmed && d.kind !== "note" && !d.points.length && d.value !== null) out.push({ flag: "unjoined", sign: "!", text: "Not joined to a line of the drawing" });
  const read = d.read_by.who === "reader" && !d.confirmed && d.confidence !== null; // then its own number says how sure it is
  if (d.doubtful && !read) out.push({ flag: "doubtful", sign: "?", text: "Not sure" });
  if (!d.confirmed && !(fromScan(d) && !(d.confidence >= SURE))) out.push({ flag: "unconfirmed", sign: "i", text: read && lost ? "Read before, not confirmed" : read ? `Read by a program, ${Math.round(100 * d.confidence)} % sure, not confirmed` : d.read_by.who === "person" ? "Not confirmed" : isMeasured(d) ? `${d.read_by.name === HALF ? "Taken as half of a width" : "Measured from the lines"}, not confirmed` : `Read by ${d.read_by.name ?? "a program"}, not confirmed` });
  if (agrees(d, drawing) === false) {
    out.push({ flag: "differs", sign: "≠", text: `Does not fit: measures ${plain(measure(d, drawing), 2)}${unitSign(d.unit)}` });
  }
  // Also a text that cannot be read as a value here, such as 120 mm after the drawing was set to inches.
  if (d.value !== null && !saysValue(d)) {
    out.push({ flag: "differs", sign: "≠", text: `Does not fit: the text says ${d.text}, the value is ${plain(d.value)}${unitSign(d.unit)}` });
  }
  // One line for a scan: that it is one, and that this alone is a doubt. What does not fit stands before it.
  if (!d.confirmed && fromScan(d) && !(d.confidence >= SURE)) out.push({ flag: "unsure", sign: "?", text: "Read from a scan, not confirmed: compare it with the picture" });
  if (d.corrected_from) {
    const { text, value } = d.corrected_from;
    out.push({ flag: "corrected", sign: "✎", text: text === d.text && value === d.value ? "Corrected: its tolerance, how many times, or what stands beside it" : `Corrected, was ${text ?? "without a value"}` });
  }
  return out;
}

// The same for the text of the scale: what is wrong, or null.
export function scaleProblem({ scale, unit }) {
  if (!scale || saysValue({ text: scale.text, kind: "length", unit, value: scale.distance })) return null;
  return `The scale does not fit: its text says ${scale.text}, the value is ${plain(scale.distance)}${unitSign(unit)}. Mark a known length again.`;
}

// How many places a number in a row from a zero is for (#370): `PLACES` in reader/src/sizes/zero_edge.rs.
const PLACES = /^\d+ places from the zero(?:, |$)/;
// Can these words beside a size change what it means? The number of places before them does not.
const canChange = (words) => {
  const rest = words?.replace(PLACES, "");
  return Boolean(rest) && !HARMLESS.test(rest);
};

export const isOpen = (list) => list.some(({ flag }) => flag !== "corrected");

// Why the page is not sure about a size: {flag, sign, text}, or null (#31). This is the only place that decides it: the tags,
// the list, the line over it and "Confirm all that fit" go by it. A size that was read, is joined and fits is no doubt, also
// when nobody has confirmed it yet: that is said in words. `reading`: what the page read (proposals.js).
export function doubt(d, drawing, reading) {
  const own = flags(d, drawing).find(({ flag }) => !["unconfirmed", "corrected"].includes(flag));
  if (own && own.flag !== "unsure") return own;
  // A scan was read again, and something else stands there now: the person is asked, also about a confirmed one.
  if (reading?.asks?.has(d)) return { flag: "unsure", sign: "?", text: "Not sure: the page now reads something else here" };
  if (own || d.confirmed) return own ?? null;
  const size = d.kind !== "note";
  const why = isMeasured(d) ? inside(ofMeasured(d))
    : d.read_by.who === "person" ? "you marked it, but nobody has confirmed it on this drawing"
    : d.doubtful || !(d.confidence >= SURE) ? "it is hard to read, or something speaks against it"
    : d.other_readings.length ? "it can be read in more than one way"
    : size && [d.words, d.name].some(canChange) ? "what stands beside it can change what it means"
    : !reading?.hints.has(d.id) ? NOT_NOW
    : reading.looks.has(d.id) ? "it needs a look of its own"
    : size && agrees(d, drawing) !== true ? "it is not measured, the scale is not set" : null;
  return why && { flag: "unsure", sign: "?", text: `Not sure: ${why}` };
}

// The middles of the other circles that the count of a size means (read-count.js). None once its mark is another one: they
// were found for the circle that was read.
export function partners(d, reading) {
  const found = reading?.alike?.get(d.id);
  return found && d.points.length === found.points.length && d.points.every((p, i) => distance(p, found.points[i]) < 0.1) ? found.others : [];
}

// All that the list says about a dimension, the doubt first. A size that is not found now says so beside any other doubt; on
// another drawing its hint does (other-drawing.js).
export function told(d, drawing, reading) {
  const why = doubt(d, drawing, reading);
  const lost = isLost(d, reading);
  const all = flags(d, drawing, lost);
  const out = [...(why?.flag === "unsure" && !all.some(({ text }) => text === why.text) ? [why] : []), ...all];
  if (lost && !reading?.hints.has(d.id) && !out.some(({ text }) => text.includes(NOT_NOW))) out.push({ flag: "unsure", sign: "?", text: `Not sure: ${NOT_NOW}` });
  return out;
}

// Whether the marks say this number: as it is rounded in the text, or nearly so. What is farther off and still within the margin can
// be a slip of the hand or a wrong number, and nobody but the person can tell (#148).
const NEARLY = 0.005; // of the value
function saysTheSame({ kind, text, value }, m) {
  const digits = /[.,](\d+)/.exec(text ?? "")?.[1].length ?? 0;
  const rounded = /[/\u2044]/.test(text ?? "") ? 0 : 0.5 * 10 ** -digits; // a fraction is exact
  const off = Math.min(Math.abs(m - value), kind === "angle" ? Math.abs(360 - m - value) : Infinity);
  return off <= Math.max(rounded, NEARLY * value) + 1e-9;
}

// The sentence under the value field while the person types.
export function compare(d, drawing) {
  if (d.kind === "note") return null;
  if (d.points.length === 0) return { text: "This size has no place on the drawing." };
  const m = measure(d, drawing);
  if (m === null) return { text: "Not measured: the scale is not set (step 1)." };
  const sign = unitSign(d.kind === "angle" ? "degree" : drawing.unit);
  const measured = `Your marks measure ${plain(m, 2)}${sign}.`;
  if (d.value === null) return { text: measured };
  if (agrees(d, drawing)) return saysTheSame(d, m) ? { text: `${measured} That fits.`, good: true }
    : { text: `${measured} That is near ${plain(d.value)}${sign}, but not the same: compare the number with the drawing. If it is right, the marks are a little off, and the number counts.` };
  return {
    text: `${measured} That does not fit ${plain(d.value)}. Look again at the number, at your marks and at the scale. Some old drawings are not drawn to scale; then the number counts.`,
    bad: true,
  };
}
