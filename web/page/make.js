// Save for SolidCraft (#189): the part, or the one question that is missing for it, or why there is none; and the file. What to
// ask and what can be built, only the rules of the plugin say (plugin/page/src/make.rs): here the answer of the person goes into
// the work. The steps by hand are closed below it, for who wants to look at a size or change it. Original code.

import { chosen } from "./assumed.js";
import { write } from "./check.js";
import { unitByPerson } from "./filled-in.js";
import { agrees, doubt } from "./judge.js";
import { canGoBack, goBack, nothingSaid, orPause, remember as keepAnswer, showQuestion, sizeThatIsNew, takeMeasured, typedHere } from "./make-ask.js";
import { showStep2 } from "./mark.js";
import { asLengths, withoutSign } from "./no-sign.js";
import { lookAt, makeFile } from "./rules.js";
import { savable } from "./savable.js";
import { showScale } from "./scale.js";
import { download, openSize, stem } from "./save.js";
import schemas from "./schema.js";
import { drawingOf } from "./sheet-picture.js";
import { isAgainst, remember } from "./unit.js";
import { unused } from "./unused.js";
import { parseValue, plain, showShort, unitSign } from "./values.js";
import { $, app, ask, forms, mayLeave, say, stays, stopTask } from "./work.js";

const MOST = 6; // sizes to check, or texts that are not used, that are shown at once
const FIELDS = { unit: "under Check the sizes", times: (before) => `Type only the number behind ${before}.`, limits: "These are two limits. Type one number.", tolerance: "Type only the number, without a tolerance." };
let turn = 0; // an answer to an older question changes nothing
let asked = ""; // the work as it was asked about last
let now = null; // {state, ...}: the newest answer
let waits = false; // for the person: a second press on what is answered already does not count
// What the person has said here. before: id -> the words that stood beside the size before; kept: the work as it was opened or
// saved last, with no more in it than the answers that were given here since.
let own = { work: null };

const mine = () => (own.work === app.work ? own : (own = { work: app.work, before: new Map(), notInTheMiddle: false, kept: app.saved, ...nothingSaid() }));
const isKept = () => [app.saved, mine().kept].includes(write(app.work));
const lines = () => app.work?.drawing.lines ?? app.reading?.result.lines ?? null;
const isGuess = ({ unit_from: from }) => ["last_time", "default"].includes(from);

// The two ends of each dimension line whose number was not read (read-bare.js has a box around it). null: the drawing was not read.
function withoutNumber(result) {
  if (result?.state !== "read") return null;
  const half = ([x, y], [u, v]) => [(x + u) / 2, (y + v) / 2];
  return result.others.filter((o) => o.why === "line").map(({ box: [a, b, c, d] }) => [half(a, d), half(b, c)]);
}

// The question for the rules. The lines are in it also when the person wants none in the file of the sizes.
function question() {
  const { work, reading } = app;
  const { before, notInTheMiddle, told } = mine();
  const { file, wrong } = savable({ ...work, drawing: { ...work.drawing, lines: lines(), file_name: [...app.file.name].slice(0, 255).join("") } }, schemas);
  if (wrong) return null;
  const doubts = {};
  const counted = [];
  file.dimensions.forEach(({ id }, i) => {
    const d = work.dimensions.find((x) => x.id === id);
    // What the person has just said beside a size is no doubt about it.
    const why = doubt(before.has(id) ? { ...d, words: before.get(id) } : d, work.drawing, reading);
    if (why && d.kind !== "note") doubts[i] = [`${why.text}.`];
    if (reading?.counted.has(id)) counted.push(i);
  });
  const texts = app.result?.others ?? [];
  return JSON.stringify({ ...told, file, doubts, counted, no_sign: withoutSign(file.dimensions, reading), not_in_the_middle: notInTheMiddle, against_unit: isAgainst(work.drawing, app.result), texts: texts.map((o) => o.text), boxes: texts.map((o) => o.box), of_the_sheet: texts.flatMap((o, i) => (o.own ? [i] : [])), unread: withoutNumber(app.result) });
}

function button(text, press) {
  const b = document.createElement("button");
  Object.assign(b, { type: "button", textContent: text, onclick: press });
  return b;
}

// Opens the steps below, which are closed as long as nobody needs them.
export function openSteps() {
  $("all-steps").open = true;
}

const sizeOf = (i) => app.work.dimensions[i];
function toSize(i) {
  openSteps();
  openSize(sizeOf(i).id);
}

// What is typed in the steps and not kept yet would not be in the part. true: there is nothing, or the person lets it go.
async function closeForms() {
  const open = forms.some((typed) => typed());
  if (!(await mayLeave())) return false;
  if (open) {
    stopTask();
    ({ 1: showScale, 2: showStep2 })[app.step]?.();
  }
  return true;
}

// The person has answered: the work changes, and the rules look at it again. `given`: the answer, for who comes back to it.
function answer(change, given) {
  if (!waits) return;
  waits = false;
  const kept = isKept();
  keepAnswer(mine(), now.text, given);
  change();
  mine().after = write(app.work);
  if (kept) mine().kept = write(app.work);
  if (app.step === 2) showStep2();
  $("make-value").value = "";
  look(true);
}

// Nothing on the drawing can check a thickness. One like this is a slip of the hand, or another unit.
function isStrange(value) {
  const most = Math.max(...app.work.dimensions.filter((d) => ["length", "diameter"].includes(d.kind)).map((d) => d.value ?? 0));
  return most > 0 && (value > 10 * most || value < most / 1000) ? `The largest size on the drawing is ${plain(most)}${unitSign(app.work.drawing.unit)}` : "";
}

async function typed(e) {
  e.preventDefault();
  const { work } = app;
  const { drawing, dimensions } = work;
  const text = $("make-value").value.trim();
  const { value, error } = parseValue(text, "length", drawing.unit, FIELDS);
  const plate = now.what === "plate" ? now.plate : null;
  const thick = Boolean(plate) || now.what === "thickness";
  const d = sizeThatIsNew({ kind: "length", name: thick ? "thickness" : null, text, value, points: thick ? [] : now.points });
  // The part would be refused with it anyway, and then nobody knows which number it was.
  const wrong = error ?? (agrees(d, drawing) === false ? `The lines of the drawing say something else than ${text}. Check your number.` : "");
  $("make-error").textContent = wrong;
  if (wrong) return $("make-value").focus();
  const strange = thick && isStrange(value);
  if (strange && !(await ask(`${strange}. Is the part really ${text}${/[a-z"]$/i.test(text) ? "" : unitSign(drawing.unit)} thick?`, "Yes, it is"))) return undefined;
  if (!(await closeForms()) || app.work !== work) return undefined;
  return answer(() => {
    dimensions.push(d);
    if (plate) mine().told.plate = plate;
  }, text);
}

async function choose({ say: said, words, projection, unit, plate, take, despite, round, more }) {
  const { work } = app;
  const { items } = now;
  if (more) {
    mine().row = 0;
    return look(true);
  }
  const sizes = now.sizes.map(sizeOf);
  if (!(await closeForms()) || app.work !== work) return undefined;
  return answer(() => {
    if (plate) mine().told.plate = plate;
    if (despite) mine().told.despite = despite;
    if (round) mine().told.round = round;
    if (take) takeMeasured(items);
    if (unit) {
      const kept = unitByPerson(work, unit);
      if (kept) say(kept.trim());
      remember(unit);
    }
    if (projection) {
      work.drawing.projection = projection;
      chosen(work, "projection");
    }
    if (!words) return;
    for (const d of sizes) {
      if (!mine().before.has(d.id)) mine().before.set(d.id, d.words);
      d.corrected_from ??= { text: d.text, value: d.value };
      d.words = [d.words, words].filter(Boolean).join(", ");
    }
  }, said);
}

async function no(say) {
  const { what, sizes } = now;
  const { work } = app;
  if (!(await closeForms()) || app.work !== work) return undefined;
  if (what === "through") return toSize(sizes[0]);
  return answer(() => {
    if (what === "round") asLengths(work.dimensions, app.reading);
    if (what === "middle") mine().notInTheMiddle = true;
    else mine().told[{ plate: "not_a_plate", lengths: "one_by_one", line: "not_despite", round: "not_round" }[what]] = true;
  }, say);
}

// To the question before, with what was answered there. The part is looked at again.
async function back() {
  const { work } = app;
  if (!(await closeForms()) || app.work !== work || !waits || !canGoBack(mine(), write(work))) return;
  waits = false;
  const kept = isKept();
  goBack(mine());
  mine().after = write(work);
  if (kept) mine().kept = write(work);
  if (app.step === 2) showStep2();
  $("make-value").value = "";
  look(true);
}

const list = (id, all) => $(id).replaceChildren(...all.map((x) => {
  const li = document.createElement("li");
  li.append(x);
  return li;
}));

// The first ones, and the others behind "And 3 more".
function showSome(id, all) {
  $(id).hidden = !all.length;
  list(`${id}-list`, all.slice(0, MOST));
  $(`${id}-more`).hidden = all.length <= MOST;
  $(`${id}-count`).textContent = `And ${all.length - MOST} more`;
  list(`${id}-rest`, all.slice(MOST));
}

// What stands on the drawing and is not in the part, as long as there is one or can be one. Not beside the question for the unit:
// it comes first, no part can be saved before its answer, and the unit in step 1 has to stay in sight.
function showUnused() {
  const all = now.state === "open" || now === UNIT ? [] : [...(now.not ?? []).map((text) => `Not in the part: ${text}`), ...unused(app.result, now.noted)];
  showSome("make-unused", all);
}

// What does not move or does not agree in the sketches that can be saved (#359), each with what stands behind it.
function showTold() {
  $("make-told-above").textContent = now.instead?.above ?? ""; // it knows whether a size moves anything at all
  showSome("make-told", (now.instead?.told ?? []).map(([row, more]) => {
    const [details, summary] = ["details", "summary"].map((name) => document.createElement(name));
    summary.textContent = row;
    details.append(summary, more);
    return details;
  }));
}

function showPart() {
  const { check, open, assumed } = now;
  const first = check.slice(0, MOST);
  $("make-look").hidden = !check.length;
  $("make-look-text").textContent = `${check.length === 1 ? "One size is" : `${check.length} sizes are`} not sure. Compare ${check.length === 1 ? "it" : "them"} with the drawing, now or in SolidCraft, where ${check.length === 1 ? "it is" : "they are"} marked "check this":`;
  list("make-sizes", first.map(({ size, why }) => {
    const b = button(showShort(sizeOf(size)), () => toSize(size));
    const p = document.createElement("p");
    p.append(b, ` ${why}`);
    return p;
  }));
  $("make-more").hidden = check.length <= MOST;
  $("make-more").textContent = `And ${check.length - MOST} more, in the list below.`;
  $("make-open").hidden = !open.length;
  $("make-took").hidden = !assumed.length;
  list("make-assumed", assumed);
}

// There is something to save: the part, or its views and sizes when there is none (#201).
const isThere = () => now?.state === "can" || Boolean(now?.instead);
const NO_PART = "NOT A FINISHED PART";
const many = (n, one) => (n ? [`${n === 1 ? `the ${one}` : `the ${n} ${one}s`}`] : []);
const ofInstead = ({ views, unsure, sizes }) => `You can save ${[...many(views, "view").map((v) => `${v} as ${views === 1 ? "a sketch" : "sketches"} in true size`), ...many(sizes, "size")].join(" and ")}, to draw the part in SolidCraft. It is no finished part, and its name says so.${unsure ? ` The scale of ${unsure === views ? "the sketches" : `${unsure} of the sketches`} is not sure: ${unsure === 1 ? "it is" : "they are"} marked "check this:".` : ""}`;

function show() {
  const { state } = now;
  const text = {
    can: () => `The part: ${now.measures}`,
    ask: () => "", // the question itself stands there
    cannot: () => `No part can be made from this drawing yet: ${now.rule}${now.about ? ` (${now.about})` : ""}.`,
    open: () => "The page has found no size on this drawing. Mark the sizes below.",
    unknown: () => "The page cannot make the part now: a piece of it did not load. Reload the page.",
  }[state]();
  $("make-said").textContent = text;
  $("make-said").className = `result ${{ can: "large good", cannot: "bad", unknown: "bad" }[state] ?? ""}`;
  $("make-advice").textContent = state === "cannot" ? now.advice.replace(/^./, (c) => c.toUpperCase()) : "";
  $("make-ask").hidden = state !== "ask";
  $("make-part").hidden = state !== "can";
  $("make-save").hidden = !(isThere() || state === "ask");
  $("make-save").disabled = !isThere();
  $("make-instead").textContent = now.instead ? ofInstead(now.instead) : "";
  showTold();
  $("make-to-size").hidden = !(state === "cannot" && now.sizes.length);
  $("make-done").hidden = true;
  showUnused();
  $("make-back").hidden = !canGoBack(mine(), write(app.work));
  if (state === "ask") showQuestion(mine(), now, { choose, no });
  if (state === "can") showPart();
}

const UNIT = { state: "ask", what: "unit", text: "Are the sizes in millimeters or in inches? The page did not find it on the drawing.", sizes: [], choices: [{ say: "Millimeters", unit: "mm" }, { say: "Inches", unit: "inch" }] };

// Asks the rules again when the work is another one than before. `answered`: the person has just answered here, and the next
// question gets the focus, or the line that says what the part is. Never a button, nor a field with a number in it: a key that is
// still held down would press it, or send the number, before anybody has read what it says.
async function look(answered = false) {
  if ($("make").hidden) return;
  const { work } = app;
  const { drawing } = work;
  asked = write(work);
  turn += 1;
  const newest = turn;
  const mineNow = mine();
  if (!answered) mineNow.isBack = false;
  const text = question();
  $("make-save").disabled = true;
  const answer = isGuess(drawing) && work.dimensions.length ? UNIT : await lookAt(text);
  if (newest !== turn || answer === undefined || app.work !== work) return;
  const points = now?.points && app.stage.points === now.points;
  now = orPause(mineNow, answer ?? { state: "unknown" });
  waits = true;
  if (points) app.stage.set({ points: [], kind: null });
  show();
  if (["cannot", "open"].includes(now.state)) openSteps();
  if (!answered) return;
  $(now.state !== "ask" ? "make-said" : now.choices.length || $("make-value").value ? "make-question" : "make-value").focus({ preventScroll: true });
}

async function save() {
  const { work, stage: { page } } = app;
  if (!(await closeForms()) || app.work !== work) return undefined;
  // Right after a change the page has not looked at it yet.
  if (write(work) !== asked) await look();
  if (app.work !== work || !isThere()) return undefined;
  const { instead } = now;
  const text = question();
  $("make-save").disabled = true;
  $("make-said").textContent = instead ? "Making the file..." : "Making the part...";
  try {
    const picture = await drawingOf(page.bitmap, work.drawing, now.mark);
    const answer = await makeFile(text, picture);
    if (app.work !== work) return undefined;
    if (answer?.state !== "saved") {
      now = answer ?? { state: "unknown" };
      return show();
    }
    const name = `${instead ? `${NO_PART} ` : ""}${stem()}.sc`;
    download(new Blob([answer.bytes], { type: "application/octet-stream" }), name);
    // The page cannot open this file again. What the person checked or corrected in the steps is not saved with it.
    const kept = isKept();
    Object.assign(app, { saved: kept ? write(work) : app.saved, untouched: null });
    show();
    $("make-done").hidden = false;
    $("make-keep").hidden = kept;
    $("make-hidden").hidden = Boolean(instead);
    $("make-name").textContent = name;
    return say("Saved. Open the file in SolidCraft.");
  } catch (e) {
    show();
    return say(`Not saved. ${e.message}`, true);
  }
}

// A drawing is on the screen. `fresh`: nobody has worked on it before.
export function startPart(fresh) {
  const has = Boolean(lines());
  $("make").hidden = !has;
  $("make-value").value = "";
  $("all-steps").open = !has || !fresh;
  now = null;
  if (!has) return;
  $("make-said").textContent = "Looking at the drawing...";
  $("make-said").className = "result";
  for (const id of ["make-ask", "make-back", "make-part", "make-done", "make-save", "make-to-size", "make-unused", "make-told"]) $(id).hidden = true;
  for (const id of ["make-advice", "make-instead"]) $(id).textContent = "";
  look();
}

export const isClosed = () => !$("make").hidden && !$("all-steps").open;
export const isBelow = () => !$("make").hidden && $("all-steps").open;

export function startMake() {
  stays.push(typedHere);
  $("make-back").onclick = back;
  $("make-form").onsubmit = typed;
  $("make-save").onclick = save;
  $("make-to-size").onclick = () => toSize(now.sizes[0]);
  // Whatever the person does in the steps can change the part. Some changes wait for an answer in a window of the page.
  let soon = 0;
  const changed = () => {
    clearTimeout(soon);
    soon = setTimeout(() => {
      if (app.work && now && !$("work").hidden && write(app.work) !== asked) look();
    }, 150);
  };
  for (const kind of ["click", "change", "submit", "keyup", "pointerup"]) document.addEventListener(kind, changed);
  $("ask").addEventListener("close", changed);
}
