// The sizes can always be saved (#7): what the page takes from a drawing or from a hand fits into the file, and what
// does not fit never takes the rest with it. Without a browser: the modules of the built page, a page of a PDF that is
// made here, and a stand-in for the elements. Usage: node web/tests/saves.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { content } from "./old-reader/content.js";
import { linework } from "./old-reader/linework.js";

const nothing = () => {};
const element = () => ({ classList: { toggle: nothing, add: nothing, remove: nothing }, dataset: {}, textContent: "", replaceChildren: nothing, click: nothing });
const elements = {};
globalThis.document = { getElementById: (id) => (elements[id] ??= element()), createElement: element, querySelectorAll: () => [] };

const { app, mayConfirm, PAGE, propose, put, read, sheet } = await import("./sheet.mjs");
const version = (await readFile(resolve(process.argv[2], "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
const from = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href + version).catch(() => ({}));
const { MAX_BYTES, problems, read: readFileOf, write } = await from("check.js");
const { default: schemas } = await from("schema.js");
const { savable } = await from("savable.js");
const { useFactor } = await from("filled-in.js");
const { newWork, onPoints } = await from("work.js");

let [count, failed] = [0, 0];
async function check(name, body) {
  count += 1;
  try {
    await body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 8).join("\n   ")}`);
  }
}

// A page of a PDF as pdf.js gives it. `parts`: [what is set before, paths], a path as pdf.js has it: 0 to, 1 line, 2 curve.
const NAMES = ["save", "restore", "transform", "setLineWidth", "setDash", "setGState", "constructPath", "stroke", "closeStroke", "fill", "eoFill", "fillStroke", "eoFillStroke",
  "closeFillStroke", "closeEOFillStroke", "clip", "eoClip", "beginGroup", "endGroup", "paintFormXObjectBegin", "paintFormXObjectEnd", "beginAnnotation", "endAnnotation",
  "beginMarkedContent", "beginMarkedContentProps", "endMarkedContent", "setTextRenderingMode", "showText", "paintImageXObject", "paintInlineImageXObject", "paintImageMaskXObject", "paintImageXObjectRepeat"];
const OPS = Object.fromEntries(NAMES.map((name, i) => [name, i + 1]));
const pdf = (...parts) => {
  const list = { fnArray: [], argsArray: [] };
  const add = (name, args) => { list.fnArray.push(OPS[name]); list.argsArray.push(args); };
  for (const [state, paths] of parts) {
    add("save", null);
    for (const [name, args] of state) add(name, args);
    for (const path of paths) add("constructPath", [OPS.stroke, [path], null]);
    add("restore", null);
  }
  return { getViewport: () => ({ ...PAGE, transform: [1, 0, 0, 1, 0, 0] }), getOperatorList: async () => list, getTextContent: async () => ({ items: [] }), getAnnotations: async () => [] };
};
const wide = (w) => [["setLineWidth", [w]]];
const hatch = (n) => Array.from({ length: n }, (_, i) => [0, 100 + (i % 500), 100 + (i / 500 | 0) * 5, 1, 103 + (i % 500), 103 + (i / 500 | 0) * 5]);
const R = 0.5523 * 10;
const circle = (x, y) => [0, x + 10, y, 2, x + 10, y + R, x + R, y + 10, x, y + 10, 2, x - R, y + 10, x - 10, y + R, x - 10, y, 2, x - 10, y - R, x - R, y - 10, x, y - 10, 2, x + R, y - 10, x + 10, y - R, x + 10, y];
const linesOf = (page) => linework(page, OPS, {});
const numberOf = (lines) => lines?.reduce((n, l) => n + l.lines.length + l.arcs.length, 0) ?? null;

// The work of a plate with sizes, all confirmed.
function work(lines = null) {
  const { work: w } = read(sheet("60"));
  for (const d of w.dimensions) Object.assign(d, { confirmed: true });
  w.drawing.lines = lines;
  return w;
}

for (const [name, page, n] of [
  ["4100 lines of one width", pdf([wide(0.5), hatch(4100)]), 4100],
  ["7000 lines of one width", pdf([wide(0.5), hatch(7000)]), 7000],
  ["8000 lines, the most", pdf([wide(0.5), hatch(8000)]), 8000],
  ["8001 lines", pdf([wide(0.5), hatch(8001)]), null],
  ["4100 circles of one width", pdf([wide(0.5), Array.from({ length: 4100 }, (_, i) => circle(100 + (i % 100) * 5, 100 + (i / 100 | 0) * 5))]), 4100],
  ["20 widths", pdf(...Array.from({ length: 20 }, (_, i) => [wide(1 + i), hatch(1)])), 20],
  ["21 widths", pdf(...Array.from({ length: 21 }, (_, i) => [wide(1 + i), hatch(1)])), null],
  ["a line to a place that a file cannot hold", pdf([wide(0.5), [...hatch(3), [0, 10, 10, 1, 2_000_000, 10]]]), null],
  ["a circle there", pdf([wide(0.5), [...hatch(3), circle(-2_000_000, 50)]]), null],
  ["a pen as wide as 150000", pdf([wide(0.5), hatch(3)], [wide(150_000), hatch(1)]), null],
  ["a pen that is no number", pdf([[["setLineWidth", ["x"]]], hatch(3)]), null],
]) await check(name, async () => {
  const lines = await linesOf(page);
  assert.equal(numberOf(lines), n);
  assert.deepEqual(problems(work(lines), schemas), []);
});

await check("the dashes of a graphics state count as those of the page", async () => {
  const dashed = (D) => pdf([[...wide(0.5), ["setGState", [[["D", D]]]]], hatch(1)]);
  assert.deepEqual((await linesOf(dashed([[4, 2], 0]))).map((l) => l.dash), ["dash"]);
  assert.deepEqual((await linesOf(dashed([[8, 2, 2, 2], 0]))).map((l) => l.dash), ["chain"]);
  assert.deepEqual((await linesOf(dashed([[], 0]))).map((l) => l.dash), ["none"]);
  assert.deepEqual((await content(dashed([[4, 2], 0]), OPS, {})).lines.map((l) => l[2]), [true], "and for the reader");
});

// What is read at the edge of the page, or is longer than its field.
await check("a thread beside a page that cuts off the frame of the drawing has a place on it", () => {
  const page = sheet("60", [], { more: [put("M6", -30, 300), put("M8", PAGE.width + 5, 200), put("M10", 400, -3)] });
  const [x0, y0, x1, y1] = [-60, -60, PAGE.width + 60, PAGE.height + 60];
  page.lines.push([[x0, y0], [x1, y0], false], [[x1, y0], [x1, y1], false], [[x1, y1], [x0, y1], false], [[x0, y1], [x0, y0], false]);
  const { work: w } = read(page);
  assert.equal(w.dimensions.filter((d) => d.about === "thread").length, 3);
  assert.deepEqual(problems(w, schemas), []);
});
await check("a long text that names the scale", () => {
  const { work: w } = read(sheet("60", [], { more: [put(`${"BREAK ALL SHARP EDGES, ".repeat(12)}FULL SIZE`, 20, 100, 1)] }));
  assert.ok(w.drawing.title_block.scale, "it is found");
  assert.deepEqual(problems(w, schemas), []);
});
await check("a scale that a file cannot hold is not set", () => {
  for (const by of [1e9, 1e-12]) {
    const w = work();
    w.drawing.scale = null;
    assert.equal(useFactor(w, by), false);
    assert.equal(w.drawing.scale, null);
  }
  const w = work();
  assert.equal(useFactor(w, 0.5), true);
  assert.deepEqual(problems(w, schemas), []);
});

// What a yes to the list of missing sizes puts into the work (#371): what `says` something, the depth of a drill and the angle of its
// point, is only shown. As a size of the work it has no thread, and the rules refuse the file.
await check("a yes to the list takes the sizes, and not what is only shown", async () => {
  const { takeMeasured } = await from("make-ask.js");
  const w = work();
  app.work = w;
  const before = w.dimensions.length;
  const item = { points: [[100, 100], [160, 100]], whole: "No size was read for this length.", by: "measured from the lines" };
  takeMeasured([
    { ...item, kind: "length", text: "20", value: 20 },
    { ...item, kind: "note", text: "20 DEEP", value: 20, points: [], says: "a drill, 20 mm deep" },
    { ...item, kind: "angle", text: "118", value: 118, points: [], says: "the point of a drill: 118\u00b0" },
  ]);
  assert.deepEqual(w.dimensions.slice(before).map((d) => [d.kind, d.text, d.confirmed]), [["length", "20", false]]);
  assert.deepEqual(problems(w, schemas), []);
});

// What a hand sets. 595.276 is the width of A4 as many programs write it.
await check("a point that is moved to the edge stays on the page", () => {
  const w = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { width: 595.2756, height: 841.8898, unit: "pt" });
  const moved = [];
  Object.assign(app, { work: w, task: { kind: "length", need: 2, hints: ["", ""], moved: (p) => moved.push(p), full: (p) => moved.push(p) } });
  app.stage = { points: [[10, 10], [20, 20]], onPage: () => true, tool: true, set(c) { Object.assign(this, c); } };
  onPoints.move(1, [595.2756, 841.8898]);
  assert.equal(moved.length, 1);
  for (const [x, y] of moved[0]) assert.ok(x <= w.drawing.page.width && y <= w.drawing.page.height, `${x}, ${y}`);
  // A circle is moved as a whole or not at all: at the edge of the page it does not become another one.
  const round = [[560, 100], [580, 120], [560, 140]];
  Object.assign(app.stage, { points: round, kind: "diameter", tool: false });
  onPoints.move(0, [594, 120], round);
  assert.deepEqual(app.stage.points, round, "it would stick out");
  onPoints.move(0, [570, 120], round);
  assert.deepEqual(app.stage.points, [[570, 100], [590, 120], [570, 140]]);
  Object.assign(app.stage, { kind: "length", tool: true });
  // The drawing may be up to one point larger than the page that the work was made on.
  Object.assign(app.stage, { points: [[10, 10]], tool: true });
  onPoints.tap([595.9, 20]);
  assert.deepEqual(app.stage.points, [[10, 10]], "beside the page of the work");
});

// Whatever is wrong all the same: the rest is saved, and it is said.
const saved = (w) => {
  const got = savable(w, schemas);
  assert.equal(got.wrong, undefined, got.wrong);
  const { file, problems: found } = readFileOf(new TextEncoder().encode(got.text), schemas);
  assert.equal(found, undefined, `opens again: ${found}`);
  return { ...got, file };
};
const line = (n) => [{ width: 1, dash: "none", lines: Array.from({ length: n }, () => [1, 2, 3, 4]), arcs: [] }];
await check("a work without a fault is saved as it is", () => {
  const w = work(line(3));
  assert.deepEqual([saved(w).text, saved(w).left], [write(w), []]);
});
for (const [name, lines] of [["too many", line(8001)], ["too far away", [{ ...line(1)[0], lines: [[1, 2, 3, 4e6]] }]], ["no numbers", [{ ...line(1)[0], lines: Array(30).fill([1, 2, 3, NaN]) }]]]) {
  await check(`lines that are ${name} never hold the sizes back`, () => {
    const w = work(lines);
    const { file, left } = saved(w);
    assert.deepEqual([file.drawing.lines, file.dimensions.length, left.length], [null, w.dimensions.length, 1]);
    assert.match(left[0], /without the lines/);
  });
}
await check("one broken dimension does not take the others with it, and is named", () => {
  const w = work(line(3));
  const n = w.dimensions.length;
  w.dimensions[1].points = [[1, 1], [9000, 1]];
  w.drawing.scale.distance = 0;
  const { file, left } = saved(w);
  assert.equal(file.dimensions.length, n - 1);
  assert.equal(file.drawing.lines.length, 1);
  assert.ok(left.some((t) => /dimension 2 /i.test(t)) && left.some((t) => /scale/.test(t)), left.join());
  assert.equal(w.dimensions.length, n, "the work on the screen keeps it");
});
await check("the depth of a hole that is left out belongs to nothing", () => {
  const { work: w } = read(sheet("Ø20 ↧ 30", [], { hole: true }));
  const hole = w.dimensions.find((d) => d.kind === "diameter");
  assert.ok(w.dimensions.some((d) => d.belongs_to === hole.id));
  hole.count = 0;
  assert.ok(saved(w).file.dimensions.every((d) => d.belongs_to === null));
});
await check("more dimensions than a file holds", () => {
  const w = work();
  w.dimensions = Array.from({ length: 2003 }, (_, i) => ({ ...w.dimensions[0], id: `d${i + 1}` }));
  const { file, left } = saved(w);
  assert.deepEqual([file.dimensions.length, left.length], [2000, 1]);
  assert.match(left[0], /3 /);
});
await check("2000 sizes with 8000 lines can be opened again", () => {
  const w = work(Array.from({ length: 2 }, (_, i) => ({ ...line(1)[0], width: i, lines: Array.from({ length: 4000 }, (_, k) => [100000.123 + k, 200000.456, 300000.789, 400000.123]) })));
  w.dimensions = Array.from({ length: 2000 }, (_, i) => ({ ...w.dimensions[0], id: `d${i + 1}`, name: "ä".repeat(40), other_readings: ["1", "2", "3", "4", "5"] }));
  const { text, file } = saved(w);
  assert.ok(new TextEncoder().encode(text).length <= MAX_BYTES);
  assert.equal(file.dimensions.length, 2000);
});

// A work that goes over to another drawing (web/tests/revision.mjs has the rest) still fits the format.
const { onOther } = await from("other-drawing.js");
for (const state of ["read", "failed"]) await check(`on another drawing, slightly smaller, that is ${state}`, () => {
  const { work: w, result } = read(sheet("Ø20 ↧ 30", [], { hole: true }));
  for (const d of w.dimensions) d.confirmed = true;
  w.drawing.lines = line(3);
  w.drawing.views = [{ id: "v1", kind: "front", name: "A", box: [1, 1, 9, 9], lines_up_with: [{ view: "v2", along: "x" }] }, { id: "v2", kind: "top", name: null, box: null, lines_up_with: [] }];
  w.dimensions[0].view = "v1";
  const [edge] = w.dimensions.filter((d) => d.kind === "length");
  edge.points = [[10, 10], [PAGE.width, PAGE.height]];
  const before = write(w);
  const page = { width: PAGE.width - 0.7, height: PAGE.height - 0.3, unit: "pt" };
  const now = onOther(w, { sha256: "1".repeat(64), kind: "pdf", pages: 3 }, page, state === "read" ? { ...result, lines: line(5), projection: "first" } : { state, sizes: [], others: [], scale: { state: "none" } });
  assert.equal(write(w), before, "the saved work stays as it is");
  assert.deepEqual([now.drawing.sha256, now.drawing.page.of, now.drawing.page.width], ["1".repeat(64), 3, page.width]);
  assert.ok(now.dimensions.every((d) => !d.confirmed));
  assert.deepEqual(now.drawing.views.map((v) => [v.id, v.name, v.box, v.lines_up_with]), [["v1", "A", null, []], ["v2", null, null, []]]);
  assert.equal(now.dimensions[0].view, "v1");
  assert.ok(now.dimensions.some((d) => d.belongs_to), "the depth keeps its hole");
  if (state === "failed") {
    assert.deepEqual([now.drawing.unit, now.drawing.unit_from, now.drawing.scale, now.drawing.lines, now.drawing.projection], ["mm", "default", null, null, null], "filled in, and said so (#30)");
    assert.ok(now.dimensions.every((d) => app.reading.looks.has(d.id) && !mayConfirm(d, now.drawing)));
  } else assert.deepEqual([now.drawing.lines, now.drawing.projection], [line(5), "first"]);
  assert.deepEqual(problems(now, schemas), []);
});

const { startSave } = await from("save.js");
await check("the button saves the sizes, says what is missing, and the work then counts as it should", async () => {
  const blobs = [];
  URL.createObjectURL = (blob) => { blobs.push(blob); return "blob:"; };
  startSave();
  const press = async (w, button = "save-work", file = {}) => {
    file.name ??= "plate.pdf";
    Object.assign(app, { work: w, file, saved: "", reading: null });
    elements[button].onclick();
    return { said: elements.status.textContent, file: readFileOf(new Uint8Array(await blobs.at(-1).arrayBuffer()), schemas).file };
  };
  const right = await press(work(line(3)));
  assert.match(right.said, /^Your work is saved/);
  assert.equal(app.saved, write(app.work));
  const far = await press(work(line(8001)));
  assert.match(far.said, /^Saved, but not all of it. It is saved without the lines/);
  assert.ok(far.file.dimensions.length > 0 && app.saved === write(app.work), "nothing is open any more");
  const w = work(line(3));
  w.dimensions[0].count = 0;
  const less = await press(w);
  assert.match(less.said, /Dimension 1 /);
  assert.equal(less.file.dimensions.length, w.dimensions.length - 1);
  assert.notEqual(app.saved, write(app.work), "the size that is not in the file is not lost without a question");
  // The sizes of a picture (#29), without the picture.
  w.drawing.kind = "webp";
  const picture = await press(w, "save-sizes", { pasted: true });
  assert.match(picture.said, /Dimension 1 /);
  assert.equal(picture.file.dimensions.length, w.dimensions.length - 1);
  assert.equal(app.saved, "", "the pasted picture is in no file yet");
});

if (failed) {
  console.error(`${failed} of ${count} failed`);
  process.exit(1);
}
console.log(`the sizes can always be saved: ${count} ok`);
process.exit(0); // the addresses of the files are kept for a minute
