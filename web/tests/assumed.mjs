// What the reader assumed about the whole sheet reaches the rules, the file of the work and the saved design (#303): the projection from
// a symbol, one of two units, the mark of an origin; and a row of a table of holes without its circle makes no part. The sheets are made
// up here. Usage: node web/tests/assumed.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pages } from "./files.mjs";
import { pageReader } from "./pdf.mjs";
import { app, from, newWork, propose } from "./sheet.mjs";

const dir = process.argv[2];
const read = await pageReader(dir);
const { chosen } = await from("assumed.js");
const { unitByPerson } = await from("filled-in.js");
const { unitLine, why } = await from("unit.js");
const { question } = await from("proposals.js");
const { goBack, nothingSaid, remember } = await from("make-ask.js");
const { newest, problems, read: parse, write } = await from("check.js");
const { default: schemas } = await from("schema.js");
const module = await WebAssembly.compile(await readFile(join(dir, "rules.bin")));

// The rules, as rules-worker.js asks them.
async function rules(call, question) {
  const all = (await WebAssembly.instantiate(module, {})).exports;
  const bytes = new TextEncoder().encode(JSON.stringify(question));
  const at = all.room(bytes.length) >>> 0; // first: it can move the memory
  new Uint8Array(all.memory.buffer, at, bytes.length).set(bytes);
  const length = all[call](bytes.length) >>> 0;
  const said = Buffer.from(all.memory.buffer, all.said() >>> 0, length);
  return call === "save" ? said.toString("utf8") : JSON.parse(said.toString("utf8"));
}

const text = (t, x, y) => `BT /F1 10 Tf 1 0 0 1 ${x} ${y} Tm (${t}) Tj ET\n`;
const head = (x, y, way) => `${x} ${y} m ${x - 7 * way} ${y + 1.2} l ${x - 7 * way} ${y - 1.2} l f\n`;
function level(number, x, y, long, below = "") {
  const at = x + long / 2 - 2.5 * number.length;
  const posts = [x, x + long].map((p) => `${p} ${y - 30} m ${p} ${y + 4} l S\n`).join("");
  return `${x} ${y} m ${x + long} ${y} l S\n${posts}${head(x, y, -1)}${head(x + long, y, 1)}${text(number, at, y + 3)}${below && text(below, at - 5, y - 12)}`;
}
const upright = (number, x, y, long) => `q 0 1 -1 0 ${x} ${y} cm\n${level(number, 0, 0, long)}Q\n`;
function round(x, y, r) {
  const k = 0.5523 * r;
  return `${x + r} ${y} m ${x + r} ${y + k} ${x + k} ${y + r} ${x} ${y + r} c ${x - k} ${y + r} ${x - r} ${y + k} ${x - r} ${y} c ${x - r} ${y - k} ${x - k} ${y - r} ${x} ${y - r} c ${x + k} ${y - r} ${x + r} ${y - k} ${x + r} ${y} c S\n`;
}

// A plate of 120 x 80 mm, two points for a mm. Its holes have their places and sizes only in the table.
const HOLES = [["H1", -25, 25, 10], ["H2", 60, 25, 10], ["H3", 60, -25, 8], ["H4", -25, -25, 8]];
const SYMBOL = `0.5 w ${round(480, 350, 3)}${round(480, 350, 6)}492 347 m 507 344 l 507 356 l 492 353 l h S\n`;
function plate({ without = "", symbol = "" } = {}) {
  const drawn = HOLES.filter(([name]) => name !== without).map(([, x, y, d]) => round(200 + 2 * x, 160 + 2 * y, d)).join("");
  const table = [["NO", "X", "Y", "\\330"], ...HOLES.map(([n, x, y, d]) => [n, x, y, `\\330${d}`])];
  const cells = table.flatMap((row, i) => row.map((t, k) => text(t, [420, 455, 490, 530][k], 280 - 16 * i))).join("");
  const axes = "0.5 w [12 3 3 3] 0 d 112 160 m 368 160 l S 200 72 m 200 248 l S [] 0 d\n";
  const sizes = level("120", 120, 300, 240) + level("40", 120, 274, 80) + upright("80", 60, 80, 160) + upright("40", 88, 80, 80);
  return `1.6 w 120 80 240 160 re S\n1.2 w ${drawn}${axes}${sizes}${text("ALL DIMENSIONS IN MM", 400, 60)}1.2 w ${round(200, 160, 2)}0.5 w ${text("REF \\(0,0\\)", 206, 163)}${cells}${symbol}`;
}

// The work as the page has it for this sheet, with a thickness that the person has typed. `number`: its page in a PDF of three, `before`:
// the drawing on the page that was open before, as changePage (app.js) hands it over.
async function work(content, number = 1, before = undefined) {
  const font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";
  const result = await read(pages(1, Buffer.from(`10 10 m 200 10 l S\n${content}`, "latin1"), { resources: "/Font << /F1 4 0 R >>", more: [font] }));
  assert.equal(result.state, "read");
  const own = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 3 }, number, { width: 600, height: 400, unit: "pt" });
  propose(own, result, true, null, before);
  app.work = own;
  own.dimensions.push({ id: "d900", kind: "length", about: null, name: "thickness", text: "5", words: null, belongs_to: null, value: 5, unit: own.drawing.unit, tolerance: null, count: 1, points: [], view: null, read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true });
  assert.deepEqual(problems(own, schemas), []);
  return { result, own };
}
const topics = ({ drawing }) => (drawing.assumed ?? []).map(({ about }) => about);
const parameters = (file) => JSON.parse(file.slice(file.indexOf('"text_params":') + 14).match(/^\[.*?\}\]/s)[0]);
const MARK = "?? check this: ";

// The symbol, and the mark of the origin.
{
  const { own, result } = await work(plate({ symbol: SYMBOL }));
  assert.equal(result.projection, "third");
  assert.deepEqual(topics(own), ["projection", "origin"]);
  const can = await rules("look", { file: own });
  assert.equal(can.state, "can", JSON.stringify(can));
  assert.equal(can.measures, "120 x 80 x 5 mm");
  for (const words of ["If the symbol is wrong, the part is mirrored", 'The small circle at "REF (0,0)" is no hole']) assert.ok(can.assumed.some((t) => t.includes(words)), `${words}: ${JSON.stringify(can.assumed)}`);
  const all = parameters(await rules("save", { file: own }));
  assert.deepEqual(all.map(({ name }) => name), ["drawing_unit", "drawing_projection", "table_origin"]);
  for (const { name, comment } of all.slice(1)) assert.ok(comment.startsWith(MARK), `${name}: ${comment}`);
  assert.match(all[1].comment, /the part is mirrored/);
  // The person has said it: nothing is assumed about it any more.
  chosen(own, "projection");
  assert.deepEqual(topics(own), ["origin"]);
  chosen(own, "origin");
  assert.ok(!("assumed" in own.drawing));
}

// A hole that the table has and the view does not show: no part, from the page and from the file, and the row is named.
{
  const { own } = await work(plate({ without: "H3" }));
  const row = own.dimensions.findIndex((d) => d.words === "H3: X 60, Y -25, Ø8");
  assert.ok(row >= 0, JSON.stringify(own.dimensions.map((d) => d.words)));
  const cannot = await rules("look", { file: own });
  assert.deepEqual([cannot.state, cannot.rule, cannot.about, cannot.sizes], ["cannot", "a row of the table of holes that fits no circle", "H3: X 60, Y -25, Ø8", [row]]);
  const file = structuredClone(own);
  assert.equal((await rules("answer", file)).state, "open", "nobody has looked at it");
  for (const d of file.dimensions) d.confirmed = true;
  assert.equal((await rules("answer", file)).state, "cannot");
  // Who takes the row out gets the part, and the design names the row.
  own.dimensions.splice(row, 1);
  assert.equal((await rules("look", { file: own })).state, "can");
  const its = parameters(await rules("save", { file: own })).find(({ name }) => name === "table_of_holes");
  assert.ok(its?.comment.startsWith(MARK) && its.comment.includes("H3: X 60, Y -25, Ø8"), its?.comment);
}

// A hole that the file draws 3 % flatter than round (#598): no number fits both its ways, so the work and the design name it.
{
  const ring = (x, y, r) => `${Array.from({ length: 32 }, (_, i) => `${(x + r * Math.cos((i * Math.PI) / 16)).toFixed(3)} ${(y + 0.97 * r * Math.sin((i * Math.PI) / 16)).toFixed(3)} ${i ? "l" : "m"}`).join(" ")} h S\n`;
  const [, x, y, d] = HOLES[2];
  const flat = `${plate({ without: "H3" })}1.2 w ${ring(200 + 2 * x, 160 + 2 * y, d)}`;
  const { own, result } = await work(flat);
  const entry = own.drawing.assumed?.find(({ about }) => about === "rounds");
  assert.match(entry?.text ?? "", /^1 round is drawn 3 % flatter than round, and no size proves that it is a circle\./);
  assert.equal(result.lost.filter((t) => t.includes("flatter than round")).length, 1, "once beside the button of the part");
  const its = parameters(await rules("save", { file: own })).find(({ name }) => name === "flat_rounds");
  assert.ok(its?.comment.startsWith(`${MARK}1 round is drawn 3 % flatter`), its?.comment);
}

// Each size in both units: which one was taken, and how far they are apart.
{
  const { own, result } = await work(level('.39"', 60, 340, 144, "10 mm") + level('3.00"', 60, 250, 216, "76.20 mm"));
  assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], ["inch", "drawing", ["unit"]]);
  const { text: said, check } = why(own.drawing, result);
  assert.equal(said, 'From the drawing. It gives sizes in both units, up to 0.094 mm apart (.39" and 10 mm), and inches were taken. Please check.');
  assert.equal(check, true);
  assert.ok(result.lost.some((t) => t.startsWith("Assumed: The sheet gives sizes in both units, up to 0.094 mm apart")), "also beside the button of the part");
  const unit = async () => parameters(await rules("save", { file: own }))[0].comment;
  assert.match(await unit(), /^\?\? check this: The sheet gives sizes in both units, up to 0\.094 mm apart/);
  own.drawing.unit_from = "person";
  chosen(own, "unit");
  assert.match(await unit(), /^A person chose this unit\./);
}

// The words name inches, and the scale fits the lines only in mm (#421). The page says so and asks for a look, and the file and the design
// carry the sentence of the importer. First a sheet in inches with an inch drawn as a mm, then one in mm with the words of a template.
const sheet = (numbers, point, size) => numbers.map((n, i) => `q ${size} 0 0 ${size} 100 ${340 - 60 * i} cm\n${level(n, 0, 0, (n * point) / size)}Q\n`).join("") + text("ALL DIMENSIONS ARE IN INCHES", 60, 80) + text("SCALE 1:1", 60, 60);
const unitOf = async (own) => parameters(await rules("save", { file: own }))[0].comment;
const failed = [];
for (const [name, numbers, size] of [["an inch drawn as a mm", ["3.50", "2.25", "1.50"], 0.3], ["a true scale", ["90", "55", "40"], 1]]) {
  try {
    const { own, result } = await work(sheet(numbers, 72 / 25.4, size));
    assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], ["mm", "drawing", ["unit"]]);
    const says = "The sheet says inches, and its scale fits only mm: it is taken as mm.";
    assert.ok(own.drawing.assumed[0].text.startsWith(says), own.drawing.assumed[0].text);
    assert.ok(result.lost.some((t) => t.startsWith(`Assumed: ${says}`)), "also beside the button of the part");
    const { text: said, check } = why(own.drawing, result);
    assert.deepEqual([said, check], ["From the drawing: only with it the lengths fit the scale. But the words of the drawing say inches, please check.", true]);
    assert.match(question({ result })[0], /3 lengths fit that in millimeters: the scale is set\. But the words of the drawing say inches, please check\.$/);
    assert.ok((await unitOf(own)).startsWith(`${MARK}${says}`), await unitOf(own));
    // The person has said it: the entry goes, and what speaks against each of the two stays in sight.
    unitByPerson(own, own.drawing.unit);
    assert.deepEqual([own.drawing.unit_from, topics(own)], ["person", []]);
    for (const [unit, warning] of [["mm", "But the words of the drawing say inches, please check."], ["inch", "The lengths fit the scale only in millimeters, please check."]]) {
      assert.equal(why({ unit, unit_from: "person" }, result).text, `You chose it. ${warning}`);
    }
  } catch (e) {
    failed.push(`${name}: ${e.message}`);
  }
}
assert.deepEqual(failed, []);

// Where the words are right too, nothing is said.
{
  const { own, result } = await work(sheet(["3.50", "2.25", "1.50"], 72, 1));
  assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], ["inch", "drawing", []]);
  assert.deepEqual(why(own.drawing, result), { text: "From the drawing.", warning: "", check: false });
  assert.match(question({ result })[0], /The title block says 1:1 and inches, and 3 of 3 lengths fit that: the scale is set\.$/);
  assert.ok(!(await unitOf(own)).includes(MARK), await unitOf(own));
}
// A unit that goes to another page takes its doubt along (#421): in the work, at the unit, at the scale, before the save and in the design.
const INCHES = text("ALL DIMENSIONS ARE IN INCHES", 60, 80);
const MM = text("ALL DIMENSIONS ARE IN MM", 60, 80);
const only = (numbers, point, size, words = "") => sheet(numbers, point, size).replace(INCHES, words).replace(text("SCALE 1:1", 60, 60), "");
const [THREE, AS_MM] = [["3.50", "2.25", "1.50"], 72 / 25.4];
const against = sheet(THREE, AS_MM, 0.3); // the first sheet of above
const bare = only(THREE, AS_MM, 0.3);
const both = level('.39"', 60, 340, 144, "10 mm") + level('3.00"', 60, 250, 216, "76.20 mm");
async function carries({ own, result }, unit, says) {
  assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], [unit, "drawing", ["unit"]]);
  const { text: entry } = own.drawing.assumed[0];
  assert.ok(entry.startsWith(`The unit is from page 1. ${says}`), entry);
  const { text: said, warning, check } = why(own.drawing, result);
  assert.ok(check && said.startsWith("From the drawing, but not from this page. ") && said.includes(entry) && /check[^.]*\.$/i.test(said), said);
  assert.ok(unitLine(own.drawing, "", warning).includes(entry), "before the save");
  if (own.drawing.scale) assert.ok(question({ result })[0].includes(entry), question({ result })[0]);
  assert.ok((await unitOf(own)).startsWith(`${MARK}${entry}`), await unitOf(own));
}
const SAYS = "The sheet says inches, and its scale fits only mm: it is taken as mm.";
async function test(name, body) {
  try {
    await body();
  } catch (e) {
    failed.push(`${name}: ${e.message}`);
  }
}
await test("two pages, and the press of the person", async () => {
  const one = await work(against);
  const two = await work(bare, 2, one.own.drawing);
  await carries(two, "mm", SAYS);
  // A press takes it away, also on the page after it. "Back" gives the unit from before, and its doubt with it.
  const answers = { ...nothingSaid(), before: new Map(), notInTheMiddle: false };
  remember(answers, "", "");
  unitByPerson(two.own, "inch");
  assert.deepEqual(topics(two.own), []);
  goBack(answers);
  await carries(two, "mm", SAYS);
  unitByPerson(two.own, "inch");
  assert.deepEqual([two.own.drawing.unit, two.own.drawing.unit_from, topics(two.own)], ["inch", "person", []]);
  assert.match(await unitOf(two.own), /^A person chose this unit\./);
  const three = await work(bare, 3, two.own.drawing);
  assert.deepEqual([three.own.drawing.unit, three.own.drawing.unit_from, topics(three.own)], ["inch", "person", []]);
  assert.equal(why(three.own.drawing, three.result).check, false);
});
await test("three pages, and back to the first", async () => {
  const one = await work(against);
  const two = await work(bare, 2, one.own.drawing);
  const three = await work(bare, 3, two.own.drawing);
  await carries(three, "mm", SAYS);
  const again = await work(against, 1, three.own.drawing);
  assert.deepEqual(again.own.drawing.assumed, one.own.drawing.assumed, "the page with the words has its own entry, once");
});
await test("a sheet in both units, then one without a unit", async () => {
  const one = await work(both);
  await carries(await work(bare, 2, one.own.drawing), "inch", "The sheet gives sizes in both units, up to 0.094 mm apart");
});
await test("a size in the other unit on the page before", async () => {
  const one = await work(only(THREE, 72, 1, INCHES) + level("12 mm", 100, 150, 12 * AS_MM));
  assert.deepEqual([one.own.drawing.unit, topics(one.own), why(one.own.drawing, one.result).warning], ["inch", [], "But 1 size says millimeters, please check."]);
  await carries(await work(bare, 2, one.own.drawing), "inch", "But 1 size says millimeters, please check.");
});
await test("a work that is saved on the second page and opened again", async () => {
  const one = await work(against);
  const { own, result } = await work(bare, 2, one.own.drawing);
  const { file, problems: wrong } = parse(new TextEncoder().encode(write(own)), schemas);
  assert.equal(wrong, undefined, JSON.stringify(wrong));
  const opened = newest(file);
  app.result = null; // a new tab
  propose(opened, result, false);
  await carries({ own: opened, result }, "mm", SAYS);
  await carries(await work(bare, 3, opened.drawing), "mm", SAYS);
});
await test("a page that names its own unit", async () => {
  const one = await work(against);
  for (const [name, content, unit] of [["inches", only(THREE, 72, 1, INCHES), "inch"], ["mm", only(["90", "55", "40"], AS_MM, 1, MM), "mm"]]) {
    const { own, result } = await work(content, 2, one.own.drawing);
    assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], [unit, "drawing", []], name);
    assert.deepEqual(why(own.drawing, result), { text: "From the drawing.", warning: "", check: false }, name);
  }
});
await test("a unit without a doubt", async () => {
  const one = await work(only(THREE, 72, 1, INCHES));
  const { own, result } = await work(bare, 2, one.own.drawing);
  assert.deepEqual([own.drawing.unit, topics(own)], ["inch", []]);
  assert.deepEqual(why(own.drawing, result), { text: "From the drawing, but not from this page.", warning: "", check: false });
});
assert.deepEqual(failed, []);
console.log("What was assumed about the whole sheet: ok, on the page, in the file and in the design.");
