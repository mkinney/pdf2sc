// What the person has answered before a part is saved (#201): what each answer changes, how a question is shown, and the way back
// to the one before, where the answer that was given still stands. What to ask, only the rules say (plugin/page/src/questions.rs).
// Original code.

import { keepMeasured, MEASURED } from "./judge.js";
import { newKey } from "./mark.js";
import { ofThickness } from "./unused.js";
import { showShort, unitSign } from "./values.js";
import { nextId } from "./views.js";
import { WORDS } from "./unit.js";
import { $, app } from "./work.js";

const IN_A_ROW = 3; // questions, before the person is asked whether to go on
const SHOWN = 6; // of the missing sizes at once
export const NONE = { about: null, words: null, belongs_to: null, tolerance: null, count: 1, view: null, read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true };
const PAUSE = { state: "ask", what: "pause", text: "Something is still missing for the part. Go on with the questions? Your answers stay.", sizes: [], choices: [{ say: "Go on", more: true }] };

// What was said here about a drawing. `told`: what goes to the rules as it is; `given`: question -> its last answer; `past`: the
// work before each answer, the newest last; `after`: the work as the newest answer left it; `isBack`: the person came back to the
// question that is shown, and changed nothing since. Only then its last answer stands there: another place can have the same words.
export const nothingSaid = () => ({ told: {}, given: new Map(), past: [], after: "", row: 0, isBack: false });

export const sizeThatIsNew = (more) => ({ id: nextId("d", app.work.dimensions), key: newKey(), name: null, unit: app.work.drawing.unit, ...structuredClone(NONE), ...more });

// The sizes of the list, as the lines of the drawing show them. Nobody has looked at one of them yet. What `says` something is of the
// drill of a thread: the rules take it again by themselves, with its thread and its mark (questions.rs).
export function takeMeasured(items) {
  for (const { kind, text, value, points, whole, says } of items) {
    if (says) continue;
    const d = sizeThatIsNew({ kind, text, value, points, read_by: { who: "reader", name: MEASURED }, confirmed: false });
    keepMeasured(d, whole);
    app.work.dimensions.push(d);
  }
}

export function remember(own, question, answer) {
  const { drawing, dimensions } = app.work;
  const was = { drawing: structuredClone(drawing), dimensions: dimensions.map((d) => [d, structuredClone(d)]) };
  own.past.push({ ...was, told: { ...own.told }, notInTheMiddle: own.notInTheMiddle, before: new Map(own.before), row: own.row });
  own.given.set(question, answer);
  own.row += 1;
  own.isBack = false;
}

// Not after a change by hand: that would be lost with the answer.
export const canGoBack = (own, now) => own.past.length > 0 && own.after === now;

export function goBack(own) {
  const { drawing, dimensions, ...said } = own.past.pop();
  Object.assign(app.work.drawing, drawing);
  app.work.dimensions.splice(0, Infinity, ...dimensions.map(([d, was]) => Object.assign(d, was)));
  Object.assign(own, said, { isBack: true });
}

// At most three questions in a row. The unit is one of them.
export const orPause = (own, now) => (now.state === "ask" && own.row >= IN_A_ROW ? PAUSE : now);

const li = (text) => Object.assign(document.createElement("li"), { textContent: text });
function button(text, press, main) {
  return Object.assign(document.createElement("button"), { type: "button", textContent: text, onclick: press, className: main ? "main" : "" });
}

const NO = { plate: "No, or I do not know", lengths: "No, I give them myself", line: "No", round: "No", middle: "No", through: "No" };
// What the page has put into the field: for which question, what the rules offered then, and whether it is the person's own
// number, from before "Back".
let filled = { text: "", put: "", offer: "", typed: false };

// A number of the page goes when the rules offer another one, as after a correction. What the person has typed stays.
function fill(text, offer, given) {
  const there = $("make-value").value.trim();
  if (there && filled.text === text && (there !== filled.put || filled.typed || offer === filled.offer)) return;
  filled = { text, put: given ?? offer, offer, typed: given !== undefined && given !== offer };
  $("make-value").value = filled.put;
}

// What the person has typed into the field, and not what the page has put there.
export function typedHere() {
  const text = $("make-value").value.trim();
  return $("make-form").checkVisibility() && text !== filled.put ? text : "";
}

export function showQuestion(own, asked, { choose, no }) {
  const { what, text, choices, points, items = [], value } = asked;
  const { texts, material } = ["thickness", "plate"].includes(what) ? ofThickness(app.result) : { texts: [], material: [] };
  const quoted = (say, all) => (all.length ? ` ${say}: ${all.map((t) => `"${t}"`).join("; ")}.` : "");
  $("make-question").textContent = `${text}${quoted("On the drawing stands", texts)}${quoted("The material on the drawing", material)}`;
  const given = own.isBack ? own.given.get(text) : undefined;
  if (choices.length) fill(text, "");
  else fill(text, String(value ?? ""), given === NO[what] ? undefined : given);
  $("make-form").hidden = Boolean(choices.length);
  $("make-label").textContent = `${what === "place" ? "Distance" : "Thickness"} in ${WORDS[app.work.drawing.unit]}`;
  $("make-take").textContent = what === "plate" ? "Yes, and it is this thick" : "Take it";
  $("make-error").textContent = "";
  $("make-choices").replaceChildren(...choices.map((c) => button(c.say, () => choose(c), given === c.say)), ...(NO[what] ? [button(NO[what], () => no(NO[what]), given === NO[what])] : []));
  const names = items.map((d) => d.says ?? `${showShort({ ...NONE, ...d, unit: app.work.drawing.unit })}${unitSign(app.work.drawing.unit)}`);
  $("make-items").hidden = !names.length;
  $("make-items-list").replaceChildren(...names.slice(0, SHOWN).map(li));
  $("make-items-more").hidden = names.length <= SHOWN;
  $("make-items-count").textContent = `And ${names.length - SHOWN} more`;
  $("make-items-rest").replaceChildren(...names.slice(SHOWN).map(li));
  if (points?.length) {
    app.stage.set({ chosen: null, points, kind: "asked", tool: false });
    app.stage.reveal(points);
  }
}
