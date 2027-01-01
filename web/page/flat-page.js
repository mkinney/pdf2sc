// The steps Check and Get the part for a flat outline that the page has read (#31): one question at a time with its piece of
// the picture, one list of all sizes, the thickness, and one button that saves the file. Original code.

import { write } from "./check.js";
import { isTouched, takeOver } from "./flat-by-hand.js";
import { drawFlat, SIGNS } from "./flat-draw.js";
import { fileOf, nameFor, spanOf } from "./flat-file.js";
import { inUnit, unitByPerson } from "./filled-in.js";
import { nextOf } from "./flat-next.js";
import { saidOf } from "./flat-said.js";
import { agree, answer, begin, forget, inOneLine, leaveOut, setCount, setWords, settle } from "./flat-state.js";
import { typedSize, typedThickness } from "./flat-typed.js";
import { BLIND, called, HOW, inFull, keeps, lacks, summary, withUnit, wordsOf } from "./flat-ask.js";
import { generalLine } from "./general.js";
import { newKey } from "./mark.js";
import { askRules, inWords } from "./rules.js";
import { savable } from "./savable.js";
import { download } from "./save.js";
import schemas from "./schema.js";
import { canvasOf, quarterOf } from "./scan-page.js";
import { remember, why } from "./unit.js";
import { $, app, ask, forms, say, stays, stopTask } from "./work.js";

let it = null; // {work, state, now, chosen, keys, touched, apart, saved: {text, name}, drawn, typed}: the outline on the screen, and the work that it is of; drawn, typed: the thickness that was taken from the drawing, or that the unit was changed under; apart: the steps by hand hold something that this list does not
const READY = "Compare the list with the drawing. Then say how thick the part is and press Get the part.";
let hand = null; // what "Mark by hand" does
let left = null; // {it, thick, dimensions, places}: the outline that the person has left to mark by hand; the sizes by hand, and where their numbers stand, as they were then

export const isFlat = () => it !== null;

function element(tag, className, text) {
  const e = document.createElement(tag);
  e.className = className;
  e.textContent = text;
  return e;
}

// Which step the page is in: "open", "check", "part", or null when the person marks by hand.
export function showWay(step) {
  $("path-steps").hidden = !step;
  $("by-hand-steps").hidden = Boolean(step);
  for (const li of $("path-steps").children) {
    if (li.dataset.way === step) li.setAttribute("aria-current", "step");
    else li.removeAttribute("aria-current");
  }
}

const thick = () => typedThickness($("flat-thick").value, it.state.unit);
// The outline goes over to this unit. A typed thickness is as thick as before (#215), and one that was taken from the drawing keeps
// its number, as each size does. Returns what to tell the person, or "".
function toUnit(unit) {
  const [old, text, { value }] = [it.state.unit, $("flat-thick").value.trim(), thick()];
  it.state = { ...it.state, unit };
  if (unit === old || !value || it.drawn) return "";
  if (it.typed?.text !== text || it.typed.unit !== old) it.typed = { kind: "length", text, value, unit: old, tolerance: null };
  const told = inUnit(it.typed, unit);
  $("flat-thick").value = it.typed.text;
  return told;
}

// What stands in the field for a size and is not taken yet, or "".
const waiting = () => (it && !$("flat-ask").hidden && !$("flat-form").hidden ? $("flat-value").value.trim() : "");

// Nothing goes on over a number that the person has typed: it is taken, or the person empties the field.
function held() {
  const text = waiting();
  if (!text) return false;
  $("flat-error").textContent = `"${text}" stands here and is not taken yet. Press "Take this size", or empty the field.`;
  $("flat-value").focus();
  return true;
}

// The question that is open, or the row that the person has pressed.
function open() {
  const { state, now, chosen } = it;
  const row = chosen && now.list.find((r) => r.id === chosen);
  if (!row || row === now.question?.row) return { words: wordsOf(state, now), row: now.question?.row, q: now.question };
  const more = row.how === "read" ? "Is it right?" : "Is another size right?";
  const text = row.text ? `The ${called(state, row)} is ${inFull(row, state.unit)}${row.reason ? ` = ${row.reason}` : ""}. ${more}` : `The ${called(state, row)}: how large is it?`;
  const back = { say: row.size?.readings.length ? "Take back what I said" : "Take this size away", do: "forget" };
  const choices = row.how === "read" ? [{ say: "Yes, this is right", do: "agree" }] : ["person", "right"].includes(row.how) ? [back] : [];
  const pieces = row.size?.crop ? [row.size.crop] : [];
  return { words: { text, pieces, choices, field: true }, row, q: null };
}

function rowOf(row) {
  const { state, chosen } = it;
  const button = element("button", row.how, "");
  button.type = "button";
  button.dataset.id = row.id;
  button.setAttribute("aria-pressed", String(chosen === row.id));
  button.append(element("span", "v", row.text ? inFull(row, state.unit) : "?"), element("span", "", called(state, row)), element("span", "h", `${SIGNS[row.how]} ${HOW[row.how]}`.trim()));
  if (row.how === "worked") button.append(element("span", "why", `= ${row.reason}`));
  button.onclick = () => {
    if (held()) return;
    it.chosen = chosen === row.id ? null : row.id;
    show();
    const now = it.now.list.find((r) => r.id === it.chosen);
    if (now?.size?.box) app.stage.reveal([[0, 1], [2, 3]].map((p) => p.map((i) => now.size.box[i])));
  };
  const li = document.createElement("li");
  li.append(button);
  return li;
}

function show() {
  const { state } = it;
  it.now = settle(state);
  it.now.question = nextOf(state, it.now);
  const { now } = it;
  const { words, row, q } = open();
  $("flat-sum").textContent = summary(now, state.out.length);
  $("flat-ask").hidden = !words;
  if (words) {
    $("flat-question").textContent = words.text;
    $("flat-piece").replaceChildren(...words.pieces.map((piece) => canvasOf(piece, true)));
    $("flat-choices").replaceChildren(...words.choices.map((choice) => {
      const b = element("button", choice === words.choices[0] && q ? "main" : "", choice.say);
      b.type = "button";
      b.onclick = () => act(choice, row, q);
      return b;
    }));
    $("flat-form").hidden = !words.field;
    $("flat-keeps").textContent = words.field ? keeps(row) : "";
    $("flat-value").value = "";
    $("flat-error").textContent = "";
    $("flat-back").hidden = Boolean(q);
  }
  $("flat-list").replaceChildren(...now.list.map(rowOf));
  const said = saidOf(state);
  $("flat-more").hidden = !said.length;
  $("flat-said").replaceChildren(...said.map(({ text, undo }) => {
    const b = element("button", "", "Take back");
    b.type = "button";
    b.setAttribute("aria-label", `Take back: ${text}`);
    b.onclick = () => held() || next(undo(it.state));
    const li = document.createElement("li");
    li.append(element("span", "", text), b);
    return li;
  }));
  tell();
  const lit = row ? [...(q?.uses ?? row.uses)] : [];
  const spots = q?.loose?.map(({ box }) => box) ?? [];
  // One button for the next step: with a question open it is the first answer.
  $("flat-ok").hidden = Boolean(now.question);
  showUnit();
  app.stage.flat = (c, m) => drawFlat(c, m, { state, now, chosen: row?.id ?? null, lit: [...lit, ...(q?.rows ?? []).map(({ id }) => id)], pairs: q?.pairs, spots, lines: q?.lines });
  app.stage.draw();
}

function showUnit() {
  const { drawing } = app.work;
  document.querySelector(`[name="flat-unit"][value="${drawing.unit}"]`).checked = true;
  const { text, check } = why(drawing, app.result);
  $("flat-unit-why").textContent = text;
  $("flat-unit-why").classList.toggle("look", check);
  $("flat-told").textContent = [generalLine(drawing, app.result), ...(app.result?.tell ?? [])].join(" ");
}

// The work with the part in it, as it is saved: {file, wrong}.
function partOf(thickness) {
  const { state, now, keys } = it;
  const keyOf = (id) => {
    if (!keys.has(id)) keys.set(id, newKey());
    return keys.get(id);
  };
  const { work, wrong } = fileOf(it.work, state, now, thickness, keyOf);
  return wrong ? { wrong } : { file: savable(work, schemas) };
}

let turn = 0; // an answer to an older question changes nothing

// What the plugin will say to this part (#152), as soon as nothing is missing.
async function askPlugin(value) {
  turn += 1;
  const mine = turn;
  $("flat-answer").textContent = "";
  const { file } = !it.now.question && value ? partOf({ value, text: $("flat-thick").value.trim() }) : {};
  if (!file) return;
  const answer = await askRules(file.text);
  if (mine !== turn || answer === undefined) return;
  const { text, good } = inWords(answer);
  $("flat-answer").textContent = text;
  $("flat-answer").classList.toggle("good", Boolean(good));
}

function tell() {
  const { value } = thick();
  askPlugin(value);
  $("flat-lacks").textContent = lacks(it.now, value !== undefined && value !== null) || `The part will be ${spanOf(it.now.corners.slice(0, it.state.shape.n), value, it.state.unit)}.`;
}

// One more answer: everything is worked out again, and the next question comes by itself.
function next(state) {
  Object.assign(it, { state, chosen: null, touched: true });
  show();
  const { question } = it.now;
  say(question ? "Look at the question beside the drawing." : READY);
  // The pressed button is gone: the keys and a screen reader go on at what is new.
  $(question ? "flat-question" : "flat-sum").focus({ preventScroll: true });
  if (question) $("flat-question").scrollIntoView({ block: "nearest" });
}

function act(choice, row, q) {
  const { state } = it;
  if (held()) return undefined;
  switch (choice.do) {
    case "hand": return hand();
    case "blind": return say(BLIND, true);
    case "agree": return next(agree(state, row));
    case "answer": return next(answer(state, row, choice.value, choice.text));
    case "out": return next(leaveOut(state, row));
    case "thick":
      $("flat-thick").value = it.drawn = choice.text;
      return next(leaveOut(state, row, "thickness"));
    case "count": return next(setCount(state, choice.id ?? row.id, choice.value));
    case "words": return next(setWords(state, row.id, null));
    case "same":
    case "apart": return next(inOneLine(state, q.pairs, choice.do === "same"));
    case "forget": return next(forget(state, row.id));
    case "through": return next({ ...state, through: true });
    case "lines": return next({ ...state, linesSeen: true });
    case "loose": return next({ ...state, looseSeen: true });
    default: return next({ ...state, odd: true });
  }
}

// Takes the size in the field: true, or false when it cannot be read.
function take() {
  const { row } = open();
  const text = $("flat-value").value.trim();
  const { value, text: number, error, ...more } = typedSize(text, row.kind, it.state.unit);
  if (error) {
    $("flat-error").textContent = error;
    $("flat-value").focus();
    return false;
  }
  next(answer(it.state, row, value, number, more));
  return true;
}

function save() {
  download(new Blob([it.saved.text], { type: "application/json" }), it.saved.name);
}

function allRight() {
  // A size that is typed but not taken is the person's answer. What follows from it is looked at before it is saved.
  if (waiting()) {
    if (take() && !it.now.question) say("Your size is taken. Look at the list, then press Get the part again.");
    return undefined;
  }
  const { state, now } = it;
  if (now.question) {
    it.chosen = null;
    show();
    $("flat-ask").scrollIntoView({ block: "nearest" });
    return say("First answer the question beside the drawing.", true);
  }
  const text = $("flat-thick").value.trim();
  const { value, error } = thick();
  if (error || !value) {
    $("flat-thick-error").textContent = text ? error : "Say how thick the part is. A drawing with one view cannot say it.";
    return $("flat-thick").focus();
  }
  const { file, wrong } = partOf({ value, text });
  if (wrong) return say(`Not saved. ${wrong}`, true);
  // Half of a flat outline is no part: what does not fit into the file as a whole is not saved.
  if (file.wrong || file.left.length) return say(`Not saved, this is a mistake of the page: ${file.wrong ?? file.left.join(" ")} Please report it.`, true);
  Object.assign(it, { saved: { text: file.text, name: nameFor(file.text) }, touched: false });
  save();
  if (!it.apart) app.saved = write(app.work); // else the work by hand has more than this file
  $("flat-check").hidden = true;
  $("flat-part").hidden = false;
  $("flat-name").textContent = it.saved.name;
  const holes = state.shape.holes.length;
  $("flat-saved").textContent = `The file ${it.saved.name} is saved. The part is ${spanOf(now.corners.slice(0, state.shape.n), value, state.unit)}, with ${state.shape.n} corners${holes ? ` and ${holes} ${holes === 1 ? "hole" : "holes"}` : ""}.${state.out.length ? ` Left out, as you said: ${state.out.map(({ size }) => (size.said ? `"${size.said}"` : "a line without a number")).join(", ")}.` : ""}`;
  showWay("part");
  say("The file is saved. Now open it in SolidCraft, as it stands beside the drawing.");
  $("flat-part-title").focus({ preventScroll: true });
  return scrollTo(0, 0);
}

function back() {
  $("flat-part").hidden = true;
  $("flat-check").hidden = false;
  showWay("check");
  show();
  say("Change what you want, and press Get the part again.");
  $("flat-title").focus({ preventScroll: true });
}

// Shows the outline that was read.
export function showFlat(flat) {
  enter({ work: app.work, state: begin(flat, app.work.drawing.unit), now: null, chosen: null, keys: new Map(), touched: false, apart: false, saved: null }, "");
}

// Only for the drawing on the screen, and as it lay when it was read: turned by hand, it is another reading.
const asRead = () => quarterOf(app.work.drawing.turn) === 0;
const readHere = () => (asRead() && app.result?.flat?.state === "outline" ? app.result.flat : null);

// Whether the answers of the person in the list are still there.
export const isKept = () => left?.it.work === app.work && asRead();
export const canReturn = () => isKept() || Boolean(readHere());

// Whether the list has answers that are in no file. They stay while the person marks by hand, and a file of that work does not hold them.
export const isAnswered = () => Boolean(it ? it.touched : left?.it.touched && left.it.work === app.work);

// From the way by hand back to the list, with the answers that were given there. What was said by hand since then goes into the
// list; the person is asked before anything of it is left behind.
export async function returnFlat() {
  const { dimensions } = app.work;
  const kept = isKept() ? left : null;
  const found = kept && takeOver(kept.it.state, kept.dimensions, dimensions, kept.places, app.places);
  const lost = found ? found.left.length > 0 : dimensions.some(isTouched);
  const text = found ? `The list cannot take over all that you did by hand. Only there: ${inShort(found.left)}. The part is made from the list, without this.`
    : "The list starts again from the picture. Sizes that you confirmed or corrected and the thickness are not taken over from your work by hand: you look at each size again. A file that you saved stays as it is.";
  if (lost && !(await ask(text, found ? "Go to the list" : "Start a new list"))) return;
  stopTask();
  if (!found) {
    showFlat(readHere());
    it.apart = lost;
    return;
  }
  const { state, taken, again } = found;
  Object.assign(kept.it, { state, chosen: null, apart: kept.it.apart || lost, touched: kept.it.touched || taken.length + again.length > 0 });
  const turned = enter(kept.it, kept.thick);
  const told = [taken.length ? `Taken over from your work by hand: ${inShort(taken)}.` : "", again.length ? `Asked again, because the list had another answer: ${inShort(again)}.` : "", turned.trim()].filter(Boolean);
  if (told.length) say(told.join(" "));
}
const inShort = (all) => [...all.slice(0, 6), ...(all.length > 6 ? [`${all.length - 6} more`] : [])].join("; ");

// Everything of the way by hand is put away.
function enter(outline, thickness) {
  it = outline;
  $("flat-thick").value = thickness;
  $("flat-thick-error").textContent = "";
  const told = toUnit(app.work.drawing.unit);
  for (const i of [1, 2, 3]) $(`step-${i}`).hidden = true;
  $("flat-part").hidden = true;
  $("flat-check").hidden = false;
  app.step = "flat";
  showWay("check");
  show();
  say(it.now.question ? "The page has read this drawing. A picture can be misread: compare each size." : READY);
  $("flat-title").focus({ preventScroll: true });
  scrollTo(0, 0);
  return told;
}

// `isPutAway`: the drawing itself is left, and the list with it.
export function leaveFlat(isPutAway = false) {
  turn += 1;
  if (isPutAway) left = null;
  else if (it) left = { it, thick: $("flat-thick").value, dimensions: structuredClone(it.work.dimensions), places: app.places };
  it = null;
  if (app.stage) app.stage.flat = null;
  for (const id of ["flat-check", "flat-part"]) $(id).hidden = true;
  showWay(null);
}

// A press on a size in the drawing, or beside all (null).
export function chooseFlat(id) {
  if ($("flat-check").hidden || held()) return;
  it.chosen = id;
  show();
  $("flat-list").querySelector(`[data-id="${id}"]`)?.scrollIntoView({ block: "nearest" });
}

// `byHand()`: goes on in the steps for marking by hand.
export function startFlat(byHand) {
  hand = byHand;
  forms.push(() => (waiting() ? `a size in the list (${waiting()})` : ""));
  stays.push(() => (isAnswered() ? "your answers about the sizes" : ""));
  $("flat-form").onsubmit = (e) => {
    e.preventDefault();
    take();
  };
  $("flat-back").onclick = () => chooseFlat(null);
  $("flat-ok").onclick = allRight;
  $("flat-hand").onclick = byHand;
  $("flat-again").onclick = save;
  $("flat-return").onclick = back;
  $("flat-thick").oninput = () => {
    Object.assign(it, { touched: true, drawn: null });
    $("flat-thick-error").textContent = "";
    tell();
  };
  $("flat-thick").onkeydown = (e) => { if (e.key === "Enter") allRight(); };
  for (const radio of document.querySelectorAll('[name="flat-unit"]')) radio.onchange = () => {
    const kept = [...new Set([unitByPerson(app.work, radio.value), toUnit(radio.value)])].join("");
    if (kept) say(kept.trim());
    remember(radio.value);
    it.touched = true;
    const text = waiting();
    show();
    $("flat-value").value = text; // what is typed there stays
  };
}
