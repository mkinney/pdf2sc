// What the page read by itself (#6): it goes into the list as proposals, and unit and scale are filled in and said (#30).
// Only when title block and lines say two different scales the person is asked, and for a scan always. Nothing is
// confirmed here without a press of the person. Original code.

import { write } from "./check.js";
import { beside, inFull, tidyDepths } from "./beside.js";
import { asWords, giveScale, giveUnit, notAsWords, unitByPerson, useLines, useWords } from "./filled-in.js";
import { fillGeneral } from "./general.js";
import { distance } from "./geometry.js";
import { doubt, perPage } from "./judge.js";
import { ALONE, UNFIT } from "./read.js";
import { left } from "./left.js";
import { together } from "./read-words.js";
import { keptAt, unlikeKept } from "./scan-kept.js";
import { askScan, lengthsThat, limits, quarterOf } from "./scan-page.js";
import { fillTitle } from "./title-block.js";
import { doubtFromBefore, WORDS, wordsAgainst } from "./unit.js";
import { plain } from "./values.js";
import { $, app, ask, isChanged, mayLeave, say } from "./work.js";

const REFERENCE = "for reference";
export const MOST = 2000; // dimensions in one file (docs/format.md)

// What stands beside a number and is not in its value stays with it as its words: THRU, H7, "for reference, TYP".
export function wordsOf({ reference, words }) {
  const all = together(reference && REFERENCE, words);
  return all ? short(all) : null;
}

// As long as a field of the file may be.
export const short = (text) => ([...text].length > 200 ? `${[...text].slice(0, 197).join("")}...` : text);

// app.reading: {result, hints: Map(id -> [text]), places: Map(id -> four corners), looks: Set(id) of the sizes that
// need a look of their own, counted: Set(id) of those whose count was read, also 1, differ: Set(id) of those that a saved work has in another way or alone, alike: Map(id ->
// {points, others}): the mark that was read and the other circles that its count means, noSign: Map(id -> the two ends of a length that was read as a diameter without its sign), absent: sizes that are read here
// but not in a saved work, over, before, moved, roles: Map(id -> role) for a work from before there were roles
// (general.js)}, or null. pieces: Map(id -> the piece of a scan where it stands). `fresh`: a new work. A saved one
// holds what the person kept, and gets nothing added. `moved`: a list, when the saved work was made on another drawing
// (other-drawing.js); what the page says there about a size is then of this one, and brought has the ids of that list.
// `other`: the drawing as it was on the page before. `kept`: the reading before this one, when a scan was turned by
// hand and is read again (scan-again.js): then unit, scale and all that is in the list stay, and asks has what is read
// there now: Map(size -> question). unread: no reading of this work has given anything yet.
export function propose(work, result, fresh = true, moved = null, other = undefined, kept = null) {
  const { drawing, dimensions } = work;
  const hints = new Map();
  const places = new Map();
  const before = { turn: drawing.turn };
  const [looks, counted, differ] = [new Set(), new Set(), new Set()];
  const [alike, noSign] = [new Map(), new Map()];
  const absent = [];
  const pieces = new Map();
  const asks = new Map();
  const unread = Boolean(result.none) && (kept ? kept.unread : fresh);
  const brought = kept?.brought ?? new Set(moved ? dimensions.map((d) => d.id) : []);
  const roles = kept?.roles ?? new Map();
  const older = !fresh && !moved && !drawing.general_tolerance && !dimensions.some((d) => d.role);
  // quarter: which way up a scan was read; null: it was not.
  app.reading = { result, hints, places, pieces, looks, counted, differ, alike, noSign, absent, asks, unread, brought, over: 0, before, moved: kept ? stillTold(kept.moved) : moved, roles, quarter: result.scan && result.none !== "way" ? quarterOf(result.turn) : null };
  app.said = kept ? app.said ?? app.result?.scale.said ?? null : null;
  if (kept ? kept.unread && !dimensions.length && !drawing.scale : fresh) giveUnit(work, result, kept ? drawing : other); // it needs the app.result of the page before
  app.result = result;
  if (result.state === "read" || !kept) app.places = places;
  if (result.state !== "read") return;
  // What stays from the reading before keeps its place and its hints, and is not proposed a second time.
  const stays = kept ? dimensions.map((d) => ({ d, box: kept.places.get(d.id) })) : [];
  for (const { d: { id } } of stays) {
    for (const [now, then] of [[places, kept.places], [pieces, kept.pieces], [hints, kept.hints], [alike, kept.alike]]) if (then.has(id)) now.set(id, then.get(id));
    for (const [now, then] of [[looks, kept.looks], [counted, kept.counted], [differ, kept.differ]]) if (then.has(id)) now.add(id);
  }
  const made = new Map(); // size -> its dimension
  let last = Math.max(0, ...dimensions.map((d) => Number(d.id.match(/^d(\d+)$/)?.[1] ?? 0)));
  if (fresh && !kept) {
    drawing.turn = turnOf(result);
    // From a scan only when the person takes it.
    if (!result.scan) drawing.title_block.scale ??= result.scale.said ? short(result.scale.said.text) : null;
    drawing.projection = result.projection ?? null;
    drawing.lines = result.lines ?? null;
    fillTitle(work, result);
    fillGeneral(work, result);
  }
  for (const s of result.sizes) {
    const there = keptAt(stays, s, drawing.page);
    if (there) {
      const now = unlikeKept(there, { ...s, words: s.kind === "note" ? null : wordsOf(s) });
      if (now) {
        asks.set(there, now);
        differ.add(there.id);
      } else {
        hints.set(there.id, s.hints); // it is found here
        differ.delete(there.id);
      }
      made.set(s, there);
      continue;
    }
    const old = dimensions.find((d) => d.read_by.who === "reader" && same(d, s) && !hints.has(d.id));
    if (!old && !fresh) {
      if (!dimensions.some((d) => d.read_by.who === "person" && d.kind === s.kind && d.value === s.value && (!moved || same(d, s)))) absent.push({ why: "absent", text: [s.text, s.words].filter(Boolean).join(" "), box: s.box });
      continue;
    }
    const role = s.reference ? "reference" : s.basic ? "basic" : null;
    if (older && old && role && !(result.scan && old.confirmed)) roles.set(old.id, role); // a scan can be misread
    const d = old ?? {
      id: `d${last + 1}`,
      kind: s.kind,
      about: s.about,
      name: s.name ?? null,
      text: s.text,
      words: s.kind === "note" ? null : wordsOf(s),
      belongs_to: null,
      value: s.value,
      unit: s.kind === "note" ? null : s.kind === "angle" ? "degree" : drawing.unit,
      tolerance: s.value === null ? null : s.tolerance,
      count: s.count,
      points: s.points,
      view: null,
      read_by: { who: "reader", name: result.reader },
      confidence: s.sure,
      doubtful: s.sure < 0.6,
      other_readings: s.others.slice(0, 5),
      corrected_from: null,
      confirmed: false,
      ...(role && { role }),
    };
    if (!old) {
      if (dimensions.length >= MOST) {
        app.reading.over += 1;
        continue;
      }
      app.reading.first = true;
      dimensions.push(d);
      last += 1;
      made.set(s, d);
    }
    if (moved) Object.assign(old, { ...(role && { role }), confidence: s.sure, other_readings: s.others.slice(0, 5), read_by: { who: "reader", name: result.reader } });
    const other = old && !old.confirmed ? unlike(old, s) : null;
    if (other) differ.add(d.id);
    hints.set(d.id, other ? [other, ...s.hints] : s.hints);
    places.set(d.id, s.box);
    if (s.crop) pieces.set(d.id, s.crop);
    if (s.alike?.length) alike.set(d.id, { points: s.points, others: s.alike });
    if (s.noSign) noSign.set(d.id, s.noSign);
    if (s.look || other) looks.add(d.id);
    if (s.counted) counted.add(d.id);
  }
  if (!fresh) return;
  joinDepths(made, new Set(stays.map(({ d }) => d)));
  if (!kept) giveScale(work, result);
}

// What was said about another drawing stays, but not how many sizes were not found there: that was another reading.
const stillTold = (moved) => moved && moved.filter((text) => !/not found on this drawing/.test(text));

export const turnOf = ({ turn }) => Math.round(turn * 100) / 100 || 0;

// "Ø9 x 12 DEEP" is a hole and a note at one place: the depth belongs to that hole. `stay`: those that nothing changes.
function joinDepths(made, stay) {
  for (const [s, d] of made) {
    if (s.about !== "depth" || stay.has(d)) continue;
    const holes = [...made].filter(([h]) => ["diameter", "radius"].includes(h.kind) && distance(h.at, s.at) < 0.01);
    if (holes.length === 1) d.belongs_to = holes[0][1].id;
  }
}

// What an open proposal of a saved work says and the drawing, read again now, does not; null when both say the same.
function unlike(d, s) {
  const now = { ...d, text: s.text, value: s.value, tolerance: s.value === null ? null : s.tolerance, count: s.count, name: s.name ?? null, words: d.kind === "note" ? null : wordsOf(s) };
  const [saved, read] = [d, now].map((x) => JSON.stringify([x.text, x.value, x.tolerance && [x.tolerance.upper, x.tolerance.lower], x.count, beside(x)]));
  return saved === read ? null : `Your saved work says ${inFull(d)} here, but the page now reads ${inFull(now)} on the drawing. Which one is right?`;
}

const same = (d, s) => d.kind === s.kind && d.points.length === s.points.length && (d.points.length ? d.points.every((p, i) => distance(p, s.points[i]) < 0.1) : (d.corrected_from?.text ?? d.text) === s.text);

// Are there sizes to check, which the page has read or which nobody has confirmed on this drawing? Else the person marks all
// by hand.
export const isRead = () => app.work.dimensions.some((d) => d.read_by.who === "reader" || !d.confirmed);

export const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const PLAIN = {
  scan: "This page is a scan or a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  picture: "This is a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "no text": "The letters of this PDF are drawn as lines, so there is no text that this page can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "too much": "This page holds far more lines or text than a drawing of one part, so it was not read. Mark the sizes by hand, as below.",
  failed: "This page could not be read by itself. Mark the sizes by hand, as below.",
};

const confirmed = (list) => {
  const n = list.filter((d) => d.confirmed).length;
  if (!n) return "None is confirmed: you do that in step 2.";
  if (n === 1 && list.length === 1) return "The one in your list is confirmed.";
  return n === list.length ? `All ${n} in your list are confirmed.` : `${n} of the ${list.length} in your list ${n === 1 ? "is" : "are"} confirmed: look at the others in step 2.`;
};

// The texts of the drawing that are in no size: the same number in each step, in sight without opening the list.
export const leftOut = () => (app.reading?.result.others ?? []).filter(({ why }) => why !== "line");
const leftWords = (n) => `${plural(n, "text")} of the drawing ${n === 1 ? "was" : "were"} not taken as ${n === 1 ? "a size" : "sizes"}`;

// What the person should know besides: one line for each.
function more({ result, absent, over, moved }) {
  const { number, of } = app.work.drawing.page;
  const out = [...limits(result), ...(result.tell ?? [])];
  const left = leftOut();
  const by = Object.entries(WHY).map(([why, title]) => [title.toLowerCase(), left.filter((o) => o.why === why).length]).filter(([, n]) => n);
  if (left.length) out.unshift(`${leftWords(left.length)}: ${by.map(([title, n]) => `${title} ${n}`).join(", ")}. They stand below the list in step 2.`);
  if (of > 1) out.push(`This PDF has ${of} pages. Only page ${number} was read.`);
  if (over) out.push(`${over} sizes are not in the list: a work holds at most ${MOST}.`);
  if (absent.length) out.push(`${plural(absent.length, "size or note", "sizes and notes")} of this drawing ${absent.length === 1 ? "is" : "are"} not in your saved work: ${moved ? "new, " : ""}deleted by you, or read in another way. They stand below the list in step 2.`);
  return [...(moved ?? []), ...out];
}

// The words over step 1, and the answers that the person can give: [text, unit, buttons].
export function question({ result }) {
  if (PLAIN[result.state]) return [PLAIN[result.state], []];
  const { state, said, unit, perPoint } = result.scale;
  const n = result.sizes.length;
  if (!n && !result.scan) return ["This page has text, but no size was found in it. Mark the sizes by hand, as below.", []];
  const loose = result.sizes.filter((s) => s.kind !== "note" && !s.points.length).length;
  const begin = `${plural(n, "size or note", "sizes and notes")} read from ${result.scan ? "this scan" : "the text of this PDF"}${loose ? `, ${loose} of them not joined to a line` : ""}. ${confirmed(app.work.dimensions)}`;
  const lines = lengthsThat(result.scale);
  const paper = perPoint && unit ? ` (1 ${unit} on the paper is ${plain((perPoint * 72) / (unit === "mm" ? 25.4 : 1), 3)} ${unit} of the part)` : "";
  if (result.scan) return askScan({ result }, begin, app.work.drawing.page.unit === "pt" ? paper : "");
  const { drawing } = app.work;
  if (drawing.scale) {
    // The scale in the work can be the person's own, and another one than what was read.
    const same = perPoint && Math.abs(perPage(drawing) / perPoint - 1) < 0.02;
    if (perPoint && !same) return [`${begin} The scale that is set is not the one that ${lines} of this drawing say${paper}. Look at it below.`, []];
    const wrong = "If that is wrong, mark a known length below.";
    const how = {
      agree: () => `The title block says ${said.text} and ${WORDS[unit]}, and ${lines} fit that: the scale is set.`,
      unit: () => `The title block says ${said.text}, and ${lines} fit that in ${WORDS[unit]}: the scale is set. ${wordsAgainst(unit, result)}`.trim(),
      lines: () => `No scale was found in the title block, but ${lines} agree with each other${paper}: the scale is set to fit them. ${wrong}`,
      words: () => (asWords(drawing) ? `The scale is set as the title block says: ${said.text}. No line could check it. ${wrong}`
        : notAsWords(drawing) ? `The title block says ${said.text}, but the scale that is set is another one. Look at it below.` : "The scale is set."),
    }[state];
    return [`${begin} ${how?.() ?? "The scale is set."} ${doubtFromBefore(drawing, result)}`.trim(), []];
  }
  if (state === "unit") return [`${begin} The title block says ${said.text}. ${lines} fit that only when the drawing is in ${WORDS[unit]}. Is it?`, [["lines", `Yes, it is in ${WORDS[unit]}`]]];
  if (state === "differ") return [`${begin} The title block says ${said.text}, but ${lines} say something else${paper}. Perhaps the page was printed larger or smaller. Which one is right?`, [["lines", "The lengths are right"], ["words", `The title block is right: ${said.text}`]]];
  if (state === "lines") return [`${begin} No scale was found in the title block. ${lines} agree with each other${paper}. Set the scale from them?`, [["lines", "Yes, from the lengths"]]];
  if (state === "words") return [`${begin} The title block says ${said.text}, but no line could check it. Use it?`, [["words", `Yes, use ${said.text}`]]];
  return [`${begin} No scale was found: mark a known length below.`, []];
}

export function showReading() {
  const { reading } = app;
  $("to-2").textContent = isRead() ? "Next: check the sizes" : "Next: mark the dimensions";
  $("reading").hidden = !reading;
  if (!reading) return;
  const [text, answers] = question(reading);
  $("reading-text").textContent = text;
  $("reading-more").replaceChildren(...more(reading).map((line) => {
    const li = document.createElement("li");
    li.textContent = line;
    return li;
  }));
  $("reading-more").hidden = !$("reading-more").children.length;
  $("by-hand").hidden = !app.work.dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  for (const id of ["lines", "words"]) {
    const found = answers.find(([a]) => a === id);
    $(`use-${id}`).hidden = !found;
    $(`use-${id}`).textContent = found?.[1] ?? "";
  }
}

// Sets the scale as the person chose. Returns {wrong: what is in the way} or {said}.
function use(which) {
  const { work, reading } = app;
  const { scale } = reading.result;
  // For a scan the button names the unit that is chosen, and changes nothing about it.
  const its = scale.state === "unit" && !reading.result.scan;
  const kept = its ? unitByPerson(work, scale.unit) : "";
  app.said = scale.said ?? null;
  const done = which === "lines" ? useLines(work) : useWords(work);
  if (done && reading.result.scan && which === "words") work.drawing.title_block.scale ??= short(scale.said.text);
  return done ? { said: `The scale is set.${kept}` } : { wrong: `With this scale the part is too large or too small for this page. Mark a known length below.${kept}` };
}

// The list in three parts: what needs a look, what fits, what is confirmed. null: all was marked by hand, and is confirmed.
export function parts(dimensions, drawing) {
  if (dimensions.every((d) => d.read_by.who !== "reader" && d.confirmed)) return null;
  const [look, fit, done] = [[], [], []];
  dimensions.forEach((d, i) => {
    (doubt(d, drawing, app.reading) ? look : d.confirmed ? done : fit).push([d, i]);
  });
  return [["Look at these first", look], ["These fit or are notes, and are not confirmed yet", fit], ["Confirmed", done]].filter(([, list]) => list.length);
}

// A proposal that the page is sure about (judge.js). A note is not among them: nothing measures it.
export const mayConfirm = (d, drawing) => !d.confirmed && d.read_by.who === "reader" && d.kind !== "note" && !doubt(d, drawing, app.reading);

// Why the page doubts a proposal, for its row; without what the row says already (judge.js). Of a size that stays: what is
// read there now.
export const hintsOf = (d) => (app.reading?.asks.has(d) ? [app.reading.asks.get(d)] : d.confirmed ? [] : (app.reading?.hints.get(d.id) ?? []).filter((h) => h !== ALONE && h !== UNFIT));

export function showConfirm() {
  $("left").textContent = left(app.work);
  const n = app.work.dimensions.filter((d) => mayConfirm(d, app.work.drawing)).length;
  $("confirm-all").hidden = !n;
  $("confirm-all").textContent = n === 1 ? "Confirm the one that fits" : `Confirm all ${n} that fit`;
}

async function confirmAll({ list: shown, next }) {
  if (!(await mayLeave())) return;
  const { dimensions, drawing } = app.work;
  const list = dimensions.filter((d) => mayConfirm(d, drawing));
  const values = list.map(inFull).join(", ");
  app.stage.fit();
  if (!(await ask(`Have you looked at these ${list.length} on the drawing? They fit their lines, but a number can fit and still belong to another place. ${values}`, "Yes, they are right", true))) return;
  for (const d of list) d.confirmed = true;
  shown();
  const said = `${plural(list.length, "size")} confirmed.`;
  if (!next(dimensions.some((d) => !d.confirmed) ? `${said} Now look at the others one by one.` : said)) say(`${said} ${left(app.work)}`);
}

// These are not closed away: a size can be wrong without them, and on another drawing the ones not in the list can be new.
export const isPlace = ({ why }) => ["tolerance", "line", "comment"].includes(why) || (why === "absent" && Boolean(app.reading.moved));
export const otherPlaces = () => [...(app.reading?.result.others ?? []), ...(app.reading?.absent ?? [])];

const WHY = { tolerance: "Tolerances that belong to no size yet", line: "Dimension lines without a number", comment: "Comments, stamps and form fields", absent: "Read here, but not in your list", second: "The same size in another unit", frame: "Tolerance frames", title: "Title block", scale: "Scales", letter: "Letters and item numbers", flag: "Numbers of notes, in a hexagon", finish: "Surface signs", note: "Notes and words", table: "Tables", zero: "The zero of a row of sizes", zone: "Edge of the sheet", outside: "Outside of the frame of the sheet", strange: "Text that cannot be read" };

// The texts that were not taken as sizes, by their reason; a press shows the place.
export function showOthers() {
  const others = otherPlaces();
  $("others").hidden = !others.length;
  const left = leftOut().length;
  $("left-out").hidden = !left;
  $("left-out").textContent = left ? `${leftWords(left)}. Below the list you can see which.` : "";
  $("others").open = others.some(isPlace);
  const more = others.length - left;
  $("others-title").textContent = `Not taken as sizes: ${plural(left, "text")}${more ? `, and ${plural(more, "other place")} to look at` : ""}`;
  $("take").hidden = true;
  $("others-list").replaceChildren(...Object.entries(WHY).flatMap(([why, title]) => {
    const list = others.filter((o) => o.why === why);
    if (!list.length) return [];
    const head = document.createElement("h4");
    head.textContent = title;
    const box = document.createElement("div");
    box.className = "texts";
    box.append(...list.map((o) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = o.text.length > 80 ? `${o.text.slice(0, 80)}...` : o.text;
      b.onclick = () => showOther(o, b);
      return b;
    }));
    return [head, box];
  }));
}

let chosen = null;
function showOther(other, button) {
  chosen = other;
  for (const b of $("others-list").querySelectorAll("[aria-pressed]")) b.removeAttribute("aria-pressed");
  button.setAttribute("aria-pressed", "true");
  app.stage.set({ spot: other.box });
  app.stage.reveal(other.box);
  $("take").hidden = other.why === "line" || !/\d/.test(other.text);
  button.after($("take"));
  say("This text is marked on the drawing.");
}

// Takes all proposals away that nobody has confirmed. Only from a reading that is new, that nobody has touched and
// that is in no file (app.untouched) they go without a question, with the scale and the turn that came with them.
async function byHand(shown) {
  if (!(await mayLeave())) return;
  const { work, reading } = app;
  const untouched = !isChanged() && write(work) === app.untouched;
  const n = work.dimensions.filter((d) => !d.confirmed && d.read_by.who === "reader").length;
  if (!untouched && !(await ask(`Take away the ${plural(n, "proposal")} that you have not confirmed? What you have confirmed or marked yourself stays, and so does the scale.`, "Take them away"))) return;
  work.dimensions = work.dimensions.filter((d) => d.confirmed || d.read_by.who !== "reader");
  tidyDepths(work.dimensions);
  if (untouched) {
    Object.assign(work.drawing, { ...reading.before, scale: null });
    for (const key of Object.keys(work.drawing.title_block)) work.drawing.title_block[key] = null;
    delete work.drawing.general_tolerance;
    app.saved = write(work);
    app.untouched = app.saved;
  }
  app.reading = null;
  shown();
}

// on: {scale(): step 1 has changed, list(): step 2 has changed, next(told): opens the next one that is not confirmed, hand(): begins again by hand, take(text)}.
export function startProposals(on) {
  for (const which of ["lines", "words"]) {
    $(`use-${which}`).onclick = () => {
      const { wrong, said } = use(which);
      if (wrong) {
        say(wrong, true);
        return $("set-scale").focus();
      }
      on.scale();
      say(said);
      return $("to-2").focus();
    };
  }
  $("by-hand").onclick = () => byHand(on.hand);
  $("confirm-all").onclick = () => confirmAll(on);
  $("take").onclick = () => on.take(chosen.text);
}
