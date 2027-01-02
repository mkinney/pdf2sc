// Tests of the format (#3): the examples are right, and each broken copy gets the message that says
// what is wrong. Usage: node format/test.mjs. Original code, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { MAX_BYTES, newest, problems, read, write } from "./check.js";

const here = (name) => new URL(name, import.meta.url);
const schemas = {};
for (const n of [1, 2]) schemas[n] = JSON.parse(await readFile(here(`pdf2sc-${n}.schema.json`), "utf8"));
const names = (await readdir(here("examples/"))).sort();
assert.equal(names.length, 7);
const examples = {};
for (const name of names) {
  const bytes = await readFile(here(`examples/${name}`));
  const { file, problems: found } = read(bytes, schemas);
  assert.equal(found, undefined, `${name}: ${found}`);
  assert.deepEqual(read(new TextEncoder().encode(write(file)), schemas).file, file, "written and read again: the same");
  examples[name.split(".")[0]] = file;
}
const { plate, "plate-with-lines": lined, "pin-from-a-reader": pin, "bracket-not-finished": bracket } = examples;

// Changes a copy of an example and gives the problems of it.
const broken = (file, change) => {
  const copy = structuredClone(file);
  change(copy, copy.dimensions, copy.drawing);
  return problems(copy, schemas);
};
const RULE = { for: "decimals", places: 2, upper: 0.1, lower: -0.1 };
const GENERAL = { from: "drawing", text: ".XX ±.1", standard: null, rules: [RULE] };
const general = (change) => (f, d, w) => { w.general_tolerance = { ...structuredClone(GENERAL), ...change }; };
const cases = [
  [plate, general({ from: "somebody" }), /^drawing\.general_tolerance\.from: must be one of/],
  [plate, general({ text: "" }), /general_tolerance\.text: must not be empty/],
  [plate, general({ rules: [] }), /needs either rules or a standard/],
  [plate, general({ standard: "ISO 2768-m" }), /needs either rules or a standard/],
  [plate, general({ rules: [RULE, { ...RULE, upper: 0.2 }] }), /rules\[1\]: is there twice/],
  [plate, general({ rules: [{ ...RULE, upper: -1 }] }), /rules\[0\]: the lower limit is above/],
  [plate, general({ rules: [{ ...RULE, for: "angle" }] }), /rules\[0\]\.places: is only for decimals/],
  [plate, general({ rules: [{ ...RULE, places: 7 }] }), /places: must be 6 or less/],
  [plate, general({ rules: Array(13).fill(RULE) }), /too many entries \(13, at most 12\)/],
  [plate, (f, d, w) => { w.general_tolerance = null; }, /^drawing\.general_tolerance: must be object/],
  [plate, (f, d) => { d[0].role = "other"; }, /^dimensions\[0\]\.role: must be one of/],
  [plate, (f, d) => { d[3].role = "basic"; }, /^dimensions\[3\]\.role: is not for a note/],
  [plate, (f) => { f.version = 3; }, /^version: this is version 3 of the format, and only versions 1 and 2/],
  [plate, (f) => { f.format = "other"; }, /^format: must be "pdf2sc-dimensions"/],
  [plate, (f) => { delete f.drawing; }, /^drawing: is missing/],
  [plate, (f) => { f.picture = "data"; }, /^picture: is not part of this format/],
  [plate, (f, d, w) => { w.sha256 = "A".repeat(64); }, /^drawing\.sha256: has a form that is not allowed/],
  [plate, (f, d, w) => { w.kind = "tiff"; }, /^drawing\.kind: must be one of "pdf", "png", "jpeg", "webp"/],
  [plate, (f, d, w) => { w.page.number = 2; }, /no page 2 of 1/],
  [plate, (f, d, w) => { w.page.width = 1e999; }, /^drawing\.page\.width: is too large a number/],
  [plate, (f, d, w) => { w.turn = -180; }, /^drawing\.turn: must be more than -180/],
  [plate, (f, d, w) => { w.unit = null; }, /^drawing\.unit: is needed: a scale without a unit is a guess/],
  [plate, (f, d, w) => { w.unit_from = "somebody"; }, /^drawing\.unit_from: must be one of/],
  [plate, (f, d, w) => { w.unit_from = null; }, /^drawing\.unit_from: must be one of/],
  [plate, (f, d, w) => { w.unit = null; }, /^drawing\.unit_from: needs a unit/],
  [plate, (f, d, w) => { w.scale.to = w.scale.from; }, /two points are the same/],
  [plate, (f, d, w) => { w.views[0].lines_up_with[0].view = "v9"; }, /there is no view "v9"/],
  [plate, (f, d, w) => { w.views[1].id = "v1"; }, /"v1" is used twice/],
  [plate, (f, d) => { d[1].id = "d1"; }, /^dimensions\[1\]\.id: "d1" is used twice/],
  [plate, (f, d) => { d[1].key = d[0].key; }, /^dimensions\[1\]\.key: "[0-9a-f]{16}" is used twice/],
  [plate, (f, d) => { d[0].key = "D1"; }, /^dimensions\[0\]\.key: has a form that is not allowed/],
  [plate, (f, d) => { d[0].key = null; }, /^dimensions\[0\]\.key: must be string/],
  [plate, (f, d) => { d[0].points.pop(); }, /a length needs 2, and has 1/],
  [plate, (f, d) => { d[0].points[1] = [900, 400]; }, /^dimensions\[0\]\.points\[1\]: is not on the page/],
  [plate, (f, d) => { d[0].points[1] = d[0].points[0]; }, /two of them are the same/],
  [plate, (f, d) => { d[0].value = 0; }, /must be more than 0/],
  [plate, (f, d) => { d[0].value = "120"; }, /^dimensions\[0\]\.value: must be number or null, not "120"/],
  [plate, (f, d) => { d[0].text = null; }, /a value without the text that it was read from is a guess/],
  [plate, (f, d) => { d[0].unit = null; }, /a value without a unit is a guess/],
  [plate, (f, d) => { d[0].unit = "inch"; }, /is "inch", and the drawing is in "mm"/],
  [plate, (f, d) => { d[0].unit = "degree"; }, /does not fit a length/],
  [plate, (f, d) => { d[0].tolerance = { upper: -1, lower: 1 }; }, /lower limit is above/],
  [plate, (f, d) => { d[0].view = "v7"; }, /there is no view "v7"/],
  [plate, (f, d) => { d[0].read_by.name = "A Person"; }, /no names of people/],
  [plate, (f, d) => { d[0].confidence = 0.5; }, /only for a reader/],
  [plate, (f, d) => { d[1].count = 1.5; }, /^dimensions\[1\]\.count: must be integer, not 1.5/],
  [plate, (f, d) => { d[3].about = null; }, /is needed for a note/],
  [plate, (f, d) => { d[3].value = 1; }, /must be null for a note/],
  [plate, (f, d) => { d[3].text = null; }, /^dimensions\[3\]\.text: is needed for a note/],
  [plate, (f, d) => { d[3].text = "x".repeat(501); }, /too long \(501 characters, at most 500\)/],
  [pin, (f, d) => { d[0].read_by.name = null; }, /which reader was it/],
  [pin, (f, d) => { d[0].confidence = 1.1; }, /must be 1 or less/],
  [pin, (f, d) => { d[0].other_readings = Array(6).fill("1"); }, /too many entries \(6, at most 5\)/],
  [bracket, (f, d) => { d[1].value = 361; }, /360 degrees or less/],
  [bracket, (f, d) => { d[2].name = null; }, /nobody can tell which size is missing/],
  [bracket, (f, d) => { f.dimensions = Array(2001).fill(d[0]); }, /too many entries \(2001, at most 2000\)/],
];
for (const [file, change, message] of cases) {
  const found = broken(file, change);
  assert.ok(found.some((p) => message.test(p)), `${message} is not in ${JSON.stringify(found)}`);
}

// Version 2: the lines, the words beside a number, and whose depth a note says.
const hole = lined.dimensions.findIndex((d) => d.kind === "diameter");
const deep = lined.dimensions.findIndex((d) => d.about === "depth");
for (const kind of ["lines", "arcs"]) {
  const full = (n) => broken(lined, (f, d, w) => { w.lines = [{ width: 1, dash: "none", lines: [], arcs: [], [kind]: Array(n).fill(kind === "lines" ? [1, 2, 3, 4] : [1, 2, 3, 4, 5]) }]; });
  assert.deepEqual(full(8000), [], `8000 ${kind} of one kind`);
  assert.match(full(8001)[0], /too many entries \(8001, at most 8000\)/);
}
for (const [change, message] of [
  [(f, d, w) => { delete w.lines; }, /^drawing\.lines: is missing/],
  [(f, d, w) => { w.unit_from = "somebody"; }, /^drawing\.unit_from: must be one of/],
  [(f, d, w) => { w.unit_from = null; }, /^drawing\.unit_from: must be one of/],
  [(f, d, w) => { w.unit = null; }, /^drawing\.unit_from: needs a unit/],
  [(f, d, w) => { w.projection = "second"; }, /^drawing\.projection: must be one of/],
  [(f, d, w) => { w.lines[0].dash = "dots"; }, /^drawing\.lines\[0\]\.dash: must be one of/],
  [(f, d, w) => { w.lines[0].lines[0].pop(); }, /^drawing\.lines\[0\]\.lines\[0\]: needs 4 entries, and has 3/],
  [(f, d, w) => { w.lines[0].lines[0][0] = 1e999; }, /is too large a number/],
  [(f, d, w) => { w.lines = [0, 1, 2].map(() => ({ ...w.lines[0], lines: Array(3000).fill([1, 2, 3, 4]) })); }, /^drawing\.lines: holds \d+ lines, at most 8000/],
  [(f, d) => { delete d[0].words; }, /^dimensions\[0\]\.words: is missing/],
  [(f, d) => { d[deep].words = "THRU"; }, /must be null for a note/],
  [(f, d) => { d[deep].belongs_to = "d99"; }, /there is no diameter or radius "d99"/],
  [(f, d) => { d[0].belongs_to = d[hole].id; }, /is only for a note about a depth/],
]) {
  const found = broken(lined, change);
  assert.ok(found.some((p) => message.test(p)), `${message} is not in ${JSON.stringify(found)}`);
}
assert.ok(broken(plate, (f, d, w) => { w.lines = null; }).some((p) => /^drawing\.lines: is not part of this format/.test(p)), "version 1 stays as it was");
// The older file as the page goes on with it: right, and nothing is said that nobody has said.
for (const file of [plate, pin, bracket]) {
  const now = newest(file);
  assert.deepEqual(problems(now, schemas), []);
  assert.deepEqual([now.version, now.drawing.lines, now.drawing.projection, now.dimensions[0].words], [2, null, null, null]);
}
assert.equal(newest(lined), lined);
// A text that looks like the place of the lines does not move them.
const trap = structuredClone(lined);
trap.drawing.file_name = '"lines": "@"';
assert.deepEqual(read(new TextEncoder().encode(write(trap)), schemas).file, trap);

// A file from before the key was added has none, and is right.
assert.deepEqual(broken(plate, (f, d) => { for (const x of d) delete x.key; }), []);

// One from before #30 does not say who chose the unit.
for (const file of [plate, lined]) assert.deepEqual(broken(file, (f, d, w) => { delete w.unit_from; }), []);
assert.deepEqual([plate, pin].map((file) => newest(file).drawing.unit_from), ["person", undefined], "version 2 says what version 1 said");

// So is what was assumed about the whole sheet (#303).
for (const file of [plate, lined]) {
  const assumed = (list) => broken(file, (f, d, w) => { w.assumed = list; });
  const one = { about: "projection", text: "From the symbol." };
  assert.deepEqual([assumed([]), assumed([one]), assumed([{ ...one, about: "rounds" }])], [[], [], []]);
  assert.match(assumed([{ ...one, about: "name" }])[0], /^drawing\.assumed\[0\]\.about: must be one of/);
  assert.match(assumed([{ ...one, text: "" }])[0], /^drawing\.assumed\[0\]\.text: must not be empty/);
  assert.match(assumed(Array(11).fill(one))[0], /^drawing\.assumed: has too many entries/);
}

// The general tolerance and the role are optional in both versions (#56), and version 2 says what version 1 said.
for (const file of [plate, lined]) {
  assert.deepEqual(broken(file, general({})), []);
  assert.deepEqual(broken(file, general({ from: "assumed", text: "ISO 2768-m", standard: "ISO 2768-m", rules: [] })), []);
  assert.deepEqual(broken(file, (f, d) => { [d[0].role, d[1].role] = ["basic", "reference"]; }), []);
}
{
  const old = structuredClone(plate);
  old.drawing.general_tolerance = GENERAL;
  old.dimensions[0].role = "basic";
  const { drawing, dimensions } = newest(old);
  assert.deepEqual([drawing.general_tolerance, dimensions[0].role], [GENERAL, "basic"]);
}

// Hostile files: an answer, short and soon.
const bytes = (s) => new TextEncoder().encode(s);
assert.match(read(new Uint8Array(MAX_BYTES + 1), schemas).problems[0], /too large/);
for (const s of ["", "{", "[".repeat(1_000_000), "\u0000", "%PDF-1.4"]) assert.match(read(bytes(s), schemas).problems[0], /is not JSON text/);
assert.match(read(new Uint8Array([0x7b, 0xff, 0x7d]), schemas).problems[0], /is not JSON text/);
for (const s of ["null", "[]", "7", '"x"']) assert.match(read(bytes(s), schemas).problems[0], /^the file: must be object/);
assert.ok(broken(plate, (f) => { Object.defineProperty(f, "__proto__", { value: { x: 1 }, enumerable: true }); }).some((p) => /__proto__: is not part/.test(p)));
const many = broken(plate, (f, d) => { f.dimensions = Array(1000).fill({ [`<b>${"x".repeat(900)}`]: d }); });
assert.equal(many.length, 21);
assert.match(many[20], /^and \d+ more$/);
assert.ok(many.every((p) => p.length < 200), "messages stay short");
console.log(`format: ${names.length} examples and ${cases.length} broken copies: ok`);
