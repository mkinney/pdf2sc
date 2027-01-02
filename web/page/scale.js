// Step 1 (#2): the page, its turn, the unit and the scale. The unit is filled in, with the reason and the
// size of the part beside it (#30, unit.js): millimeters read as inches make a wrong part. A scale that is set asks for no
// hand: its line and its squares are on the drawing only while the person changes it (#139). Original code.

import { chosen } from "./assumed.js";
import { distance, straighten, tidyTurn } from "./geometry.js";
import { perPage, scaleProblem } from "./judge.js";
import { parseValue, plain, showValue, unitSign } from "./values.js";
import { asWords, largest, notAsWords, unitByPerson } from "./filled-in.js";
import { BY_KEYS } from "./move.js";
import { showReading } from "./proposals.js";
import { remember, why, WORDS } from "./unit.js";
import { $, app, collect, forms, goToView, HINTS, mayLeave, say, stopTask } from "./work.js";

const units = () => [...document.querySelectorAll('input[name="unit"]')];

export const MOVED = "Your saved work is on another drawing now, and none of its sizes is confirmed for it. Look first at what has changed, and at the unit and the scale.";

// Is there nothing to do for the unit and the scale? Not when either is in doubt: a scale that only the title block says and
// no line has checked, one that not all lengths fit when no title block says it, or another one than the drawing says.
function isSettled() {
  const { drawing } = app.work;
  const read = app.result?.scale;
  if (!drawing.scale || scaleProblem(drawing) || app.reading?.moved || why(drawing, app.result).check || asWords(drawing)) return false;
  if (!read?.perPoint) return !notAsWords(drawing); // no lengths to go by: only the title block can say another one
  return Math.abs(perPage(drawing) / read.perPoint - 1) < 0.02 && (read.state !== "lines" || read.fit === read.of);
}

// What stands over the drawing when step 1 begins.
export function words() {
  const { drawing, dimensions } = app.work;
  const proposals = dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  if (proposals && app.reading?.moved) return MOVED;
  if (isSettled()) return `${proposals ? "The page has read this drawing. " : ""}Unit and scale are set. Go on to the sizes.`;
  if (proposals) return "The page has read this drawing. Look at the unit and the scale, then at each size.";
  if (drawing.scale) return "Look at the unit and the scale.";
  if (drawing.kind !== "pdf") return "The page cannot read the numbers in a picture: you mark each size and type its number, and the page measures whether it fits the drawing.";
  return "Turn the drawing upright, then set the scale.";
}

let turned = () => {}; // app.js: a scan that is turned by hand is read again

function turnTo(degrees) {
  app.work.drawing.turn = tidyTurn(degrees);
  turned();
  app.stage.fit();
  showScale();
}

function askScale() {
  $("scale-form").hidden = false;
  $("scale-error").textContent = "";
  $("distance").focus();
}

let before = null; // the scale as it was before one of its ends was moved

const scaleTask = () => ({
  kind: "length",
  need: 2,
  hints: HINTS.length,
  full: askScale,
  moved(points) {
    const { scale } = app.work.drawing;
    if (!scale || !$("scale-form").hidden) return; // not set yet, or its number is being typed
    before ??= { ...scale };
    [scale.from, scale.to] = points;
    showScale(false);
    $("undo-scale").hidden = false;
    say("The scale has changed: you have moved an end of its length.");
  },
  stopped() {
    $("scale-form").hidden = true;
  },
  stop: "scale",
  grips: true,
});

// What is typed in step 1 and not kept yet: the known length, or a turn while its field has the focus.
function typed() {
  const text = $("distance").value.trim();
  if (text && !$("scale-form").hidden) return `the known length (${text})`;
  const turn = $("turn");
  return app.work && app.step === 1 && (turn.validity.badInput || Number(turn.value) !== app.work.drawing.turn) ? "the new turn" : "";
}

export async function stopScale() {
  if (!(await mayLeave())) return;
  if (isChanging()) {
    changeScale(false);
    return;
  }
  stopTask();
  showScale();
  say(words());
}

// Are the squares at the ends of the scale there, and no new length is being marked?
const isChanging = () => app.stage.moving && !app.stage.tool && $("scale-form").hidden;

function showChange() {
  $("change-scale").hidden = !app.work.drawing.scale || app.stage.tool || !$("scale-form").hidden;
  $("change-scale").textContent = isChanging() ? "Done changing" : "Change the scale";
}

// The two ends of the scale come with this press, to be dragged or moved by the keys. `byKeys`: it was pressed with a key.
function changeScale(on, byKeys = false) {
  if (!on) {
    collect(null);
    showChange();
    say("The scale stays as it is now.");
    return $("change-scale").focus({ preventScroll: true });
  }
  const { from, to } = app.work.drawing.scale;
  stopTask();
  collect(scaleTask(), [from, to]);
  app.stage.set({ grip: 0 });
  app.stage.closeUp();
  showChange();
  goToView();
  return say(`Drag a square to move an end of the known length.${byKeys && $("view").matches(":focus-visible") ? BY_KEYS : ""}`);
}

// Shows the state of step 1. `points`: also what is on the drawing; the ends of the scale stay there while they are changed.
export function showScale(points = true) {
  const { turn, unit, scale, page } = app.work.drawing;
  if (points) {
    before = null;
    $("undo-scale").hidden = true;
  }
  showReading();
  $("turn").value = turn;
  showUnit();
  $("projection").value = app.work.drawing.projection ?? "";
  $("set-scale").textContent = scale ? "Mark another known length" : "Mark a known length";
  $("title-1").textContent = isSettled() ? "1. Unit and scale are set: nothing to do here" : "1. Straighten and set the scale";
  $("scale-title").textContent = scale ? "The scale" : "How large is the part?";
  $("scale-help").hidden = Boolean(scale);
  const wrong = scaleProblem(app.work.drawing);
  $("scale-now").classList.toggle("good", Boolean(scale) && !wrong);
  $("scale-now").classList.toggle("bad", Boolean(wrong));
  if (wrong) $("scale-now").textContent = wrong;
  else if (scale) {
    const size = [page.width, page.height].map((n) => plain(n * perPage(app.work.drawing), 0)).join(" x ");
    $("scale-now").textContent = `The scale is set: the marked length is ${showValue({ kind: "length", text: scale.text, value: scale.distance, unit })}. The whole page is then ${size}${unitSign(unit)} at the size of the part.`;
  } else $("scale-now").textContent = "The scale is not set yet. You can mark dimensions without it, but then the page cannot check your numbers.";
  if (points && app.step === 1 && !app.stage.tool && $("scale-form").hidden) {
    const { grip } = app.stage;
    if (scale && isChanging()) {
      collect(scaleTask(), [scale.from, scale.to]);
      app.stage.set({ grip });
    } else collect(null);
  }
  showChange();
}

// Which unit it is, why, and how large the part is with it.
function showUnit() {
  const { drawing } = app.work;
  for (const radio of units()) radio.checked = radio.value === drawing.unit;
  const { text, check } = why(drawing, app.result);
  $("unit-why").textContent = text;
  $("unit-why").classList.toggle("look", check);
  const size = largest(app.work);
  $("unit-size").textContent = size && `Largest size: ${size}`;
}

// Also a press on the unit that is filled in already: then the person has chosen it.
function chooseUnit({ value: unit }) {
  const changed = app.work.drawing.unit !== unit;
  const kept = unitByPerson(app.work, unit);
  remember(unit);
  $("scale-error").textContent = "";
  showScale();
  say(`The drawing is in ${WORDS[unit]}.${changed ? " Your numbers are the same as before." : ""}${kept}`);
}

function setScale(e) {
  e.preventDefault();
  const { drawing } = app.work;
  const wrong = (text, field) => {
    $("scale-error").textContent = text;
    field.focus();
  };
  const { value, error } = parseValue($("distance").value, "length", drawing.unit);
  if (error) return wrong(error, $("distance"));
  const [from, to] = app.stage.points;
  drawing.scale = { from, to, distance: value, text: $("distance").value.trim() };
  $("scale-form").hidden = true;
  collect(null);
  showScale();
  const long = distance(from, to) / Math.max(drawing.page.width, drawing.page.height);
  say(long < 0.1 ? "The scale is set. This length is short: a longer one gives a better scale." : "The scale is set.");
  return $("to-2").focus();
}

export function startScale(onTurned) {
  turned = onTurned;
  $("turn-left").onclick = () => turnTo(app.work.drawing.turn - 90);
  $("turn-right").onclick = () => turnTo(app.work.drawing.turn + 90);
  forms.push(typed);
  $("turn").onchange = () => {
    const n = $("turn").valueAsNumber;
    if (!Number.isFinite(n)) say("The turn must be a number of degrees, such as 1.2. It is as before.", true);
    turnTo(Number.isFinite(n) ? n : app.work.drawing.turn);
  };
  $("straighten").onclick = async () => {
    if (!(await mayLeave())) return;
    stopTask();
    collect({
      kind: "length",
      need: 2,
      stop: "straighten",
      hints: ["Press one end of a line that should be level or upright.", "Press the other end of this line."],
      full([p, q]) {
        const before = app.work.drawing.turn;
        collect(null);
        turnTo(straighten(p, q, before));
        say(`Straightened: the drawing is now turned by ${app.work.drawing.turn} degrees.`);
      },
    });
    showChange();
    goToView();
  };
  $("change-scale").onclick = async (e) => {
    if (isChanging() || (await mayLeave())) changeScale(!isChanging(), e.detail === 0);
  };
  $("undo-scale").onclick = async () => {
    if (!(await mayLeave())) return;
    app.work.drawing.scale = before;
    stopTask();
    showScale();
    say("The scale is as it was before.");
  };
  $("set-scale").onclick = async () => {
    if (!(await mayLeave())) return;
    stopTask();
    $("distance").value = "";
    collect(scaleTask());
    showChange();
    goToView();
  };
  $("projection").onchange = () => {
    app.work.drawing.projection = $("projection").value || null;
    chosen(app.work, "projection");
  };
  $("scale-form").onsubmit = setScale;
  for (const id of ["stop-straighten", "stop-scale", "scale-cancel"]) $(id).onclick = stopScale;
  for (const radio of units()) {
    radio.onclick = () => chooseUnit(radio);
    // The browser makes no click of a key on the unit that is chosen already.
    radio.onkeydown = (e) => {
      if (e.key === "Enter" || (e.key === " " && radio.checked)) chooseUnit(radio);
    };
  }
}
