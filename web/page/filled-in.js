// The unit and the scale that the page fills in by itself (#30), for a new work and for one that goes over to another
// drawing (#7), and the largest size with them. Original code.

import { chosen, fillAssumed } from "./assumed.js";
import { isThickness } from "./thickness.js";
import { unitChanged } from "./general.js";
import { distance } from "./geometry.js";
import { perPage } from "./judge.js";
import { firstUnit, overall } from "./unit.js";
import { plain, showValue } from "./values.js";
import { app } from "./work.js";

const LENGTHS = ["length", "diameter", "radius"];

// A thickness that the person typed stands nowhere on the drawing: 10 mm stay 10 mm, also when the drawing turns out to be in
// inches (#206). The way back gives what was typed, and no rounded number.
const asTyped = new WeakMap(); // the size -> {is: what was typed, now: the value that it has since}
function keepThickness(d, unit) {
  const { is, now } = asTyped.get(d) ?? {};
  if (is?.unit === unit && now === d.value) return Object.assign(d, is);
  const other = (n) => Number((unit === "mm" ? n * 25.4 : n / 25.4).toPrecision(7));
  const value = other(d.value);
  asTyped.set(d, { is: { text: d.text, value: d.value, unit: d.unit, tolerance: d.tolerance }, now: value });
  return Object.assign(d, { text: String(value), value, unit, tolerance: d.tolerance && { upper: other(d.tolerance.upper), lower: other(d.tolerance.lower) } });
}
// Changes the unit of a typed thickness, and says so.
export const inUnit = (d, unit) => ` The thickness that you typed is as thick as before: ${showValue(keepThickness(d, unit))}.`;
const isTyped = (d) => isThickness(d) && d.read_by.who === "person" && d.value !== null && d.unit !== null;

// The numbers stay, only their unit is another one. A scale that was worked out from the title block (1:2) is no number
// of the drawing: it is worked out again. Returns what to tell the person about a typed thickness, or "".
export function setUnit(work, unit) {
  const { drawing } = work;
  const again = isWordsScale(drawing) && { from: drawing.scale.from, to: drawing.scale.to };
  const changed = drawing.unit !== unit;
  drawing.unit = unit;
  if (changed) unitChanged(work);
  if (again) {
    const made = wordsScale(drawing);
    drawing.scale = made && { ...made, ...again };
  }
  const kept = work.dimensions.filter((d) => isTyped(d) && d.unit !== unit).map((d) => inUnit(d, unit));
  for (const d of work.dimensions) if (LENGTHS.includes(d.kind)) d.unit = unit;
  return kept.join("");
}

// The same by a press of the person, wherever it is: then nothing is assumed about the unit any more.
export function unitByPerson(work, unit) {
  const kept = setUnit(work, unit);
  work.drawing.unit_from = "person";
  chosen(work, "unit");
  return kept;
}

// The unit that is filled in, for a new work or an old one that was saved without a unit. `other`: the drawing on the page before,
// whose reading is still in app.result; or that of this work, when its scan is read again. Returns what setUnit does.
export function giveUnit(work, result, other) {
  const { unit, unit_from, doubt } = firstUnit(result, other, other === work.drawing ? null : app.result);
  app.result = result;
  const kept = setUnit(work, unit);
  if (unit_from) work.drawing.unit_from = unit_from;
  else delete work.drawing.unit_from; // from an older file: nobody knows
  fillAssumed(work, result, doubt);
  return kept;
}

// The scale from the lines: the longest length that fits the others becomes the known length.
export function useLines(work) {
  const { differ, result: { scale: { perPoint } } } = app.reading;
  const fit = work.dimensions.filter((d) => !differ.has(d.id) && d.kind === "length" && d.points.length === 2 && d.value && Math.abs(distance(...d.points) * perPoint / d.value - 1) < 0.01);
  const long = fit.reduce((a, b) => (a && distance(...a.points) >= distance(...b.points) ? a : b), null);
  if (long) work.drawing.scale = { from: long.points[0], to: long.points[1], distance: long.value, text: long.text };
  else return useFactor(work, perPoint);
  return true;
}

// Sets this scale, when there is one.
function useMade(work, made) {
  if (made) work.drawing.scale = made;
  return Boolean(made);
}
export const useFactor = (work, perPoint) => useMade(work, factorScale(work.drawing, perPoint));
export const useWords = (work) => useMade(work, wordsScale(work.drawing));

// The scale as a number: a level line over most of the page. Its length stands nowhere on the drawing. null when that is
// more than a file may hold.
const across = ({ page: { width, height } }) => [10, 90].map((part) => [Math.round(width * part) / 100, Math.round(height * 50) / 100]);
function factorScale(drawing, perPoint) {
  const [from, to] = across(drawing);
  const text = plain(distance(from, to) * perPoint, 5);
  return Number(text) > 0 && Number(text) <= 1e6 ? { from, to, distance: Number(text), text } : null;
}

// The true length of a point of the page as the title block says it, in the unit of the drawing; null when it says none.
// app.said: what it said when the scale was set, before a scan was read again.
function perWords({ unit }) {
  const said = app.said ?? app.result?.scale.said;
  return said ? (((unit === "inch" ? 1 : 25.4) / 72) * said.to) / said.of : null;
}
function wordsScale(drawing) {
  const factor = perWords(drawing);
  return factor && factorScale(drawing, factor);
}
// Is the scale that is set another one than the title block says? Not for a picture: its points have no size on paper.
export function notAsWords(drawing) {
  const factor = drawing.page.unit === "pt" && perWords(drawing);
  return Boolean(factor && drawing.scale) && Math.abs(perPage(drawing) / factor - 1) >= 0.02;
}

// Is it a line of factorScale? Also when the person has moved one of its ends: nobody read or typed its number.
function isMade(drawing) {
  const { scale } = drawing;
  if (!scale) return false;
  const [from, to] = across(drawing);
  return distance(scale.from, from) < 0.01 || distance(scale.to, to) < 0.01;
}
const isWordsScale = (drawing) => isMade(drawing) && drawing.scale.text === wordsScale(drawing)?.text;
export const asWords = (drawing) => isWordsScale(drawing) && Math.abs(perPage(drawing) / perPage({ scale: wordsScale(drawing) }) - 1) < 1e-4;

// The largest size of the work, in both units (unit.js). The known length is one too, when there is no other; but not one that
// the page worked out itself.
export function largest({ drawing, dimensions }) {
  const { scale } = drawing;
  const known = scale && !isMade(drawing) ? [{ kind: "length", value: scale.distance, points: [scale.from, scale.to] }] : [];
  return overall(dimensions, drawing) || overall(known, drawing);
}

// The scale that is filled in, for a new work or one that goes over to another drawing. Not when title block and lengths
// say two different things: only the person knows which is right. The scale of a scan is asked (scan-page.js), but for a clean
// picture whose lengths prove it (scan.js).
export function giveScale(work, { state, sizes, scale, scan }) {
  if (state !== "read" || (scan && !scale.proven) || !sizes.length) return;
  if (["agree", "unit", "lines"].includes(scale.state)) useLines(work);
  else if (scale.state === "words") useWords(work);
}
