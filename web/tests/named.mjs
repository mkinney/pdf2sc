// The unit that stands at the sizes themselves (#30): 2", 50.8 mm, two units at one size, one stray mark, feet, a thread,
// a quotation; and that the reason beside the unit is true. Small pages in points, y down, without a PDF. Original code.
// Usage: node web/tests/named.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { readPage } = await load("read.js");
const { firstUnit, why } = await load("unit.js");
const PAGE = { width: 600, height: 800 };
const EM = 10;

const put = (text, x, y) => ({ text, at: [x, y], along: [1, 0], width: 0.5 * EM * text.length, height: EM });
const arrow = ([x, y], u) => [[x, y], [x - 9 * u, y - 1.5], [x - 9 * u, y + 1.5]];
// Level dimension lines below each other, each with its number (or its numbers, one below the other), and words in a
// corner. When all lines are of one length, the lengths say no scale.
function read(sizes, words = [], long = () => 200) {
  const content = { lines: [], arcs: [], fills: [], texts: [], pictures: 0, unseen: 0, comments: [] };
  sizes.forEach((text, i) => {
    const [y, x1] = [60 + 60 * i, 100 + long(i)];
    content.lines.push([[100, y], [x1, y]], [[100, y - 20], [100, y + 5]], [[x1, y - 20], [x1, y + 5]]);
    content.fills.push(arrow([100, y], -1), arrow([x1, y], 1));
    [text].flat().reverse().forEach((t, k) => content.texts.push(put(t, 120, y - 3 - 12 * k)));
  });
  words.forEach((t, i) => content.texts.push(put(t, 340, 500 + 40 * i)));
  return readPage(content, PAGE);
}
let count = 0;
const wrong = [];
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    wrong.push(`${name}: ${e.message}`);
  }
}
const filled = (result) => {
  const drawing = firstUnit(result);
  return [drawing.unit, drawing.unit_from, why(drawing, result).text];
};
const DRAWN = "From the drawing.";
const NOT = "Not on the drawing, please check.";
const BOTH = "The drawing names both units, please check.";
const strange = (unit) => `The drawing says ${unit}, which this page does not have. Please check.`;

// [name, the numbers, words on the sheet, what is filled in: unit, from, why]
for (const [name, sizes, words, want] of [
  ["inches at each size", ['2"', '3"', '4"'], [], ["inch", "drawing", DRAWN]],
  ["millimeters at each size", ["50.8 mm", "76.2 mm"], [], ["mm", "drawing", DRAWN]],
  ["one size", ['2"'], [], ["inch", "drawing", DRAWN]],
  ["the word IN", ["2.00 IN", "3.00 IN."], [], ["inch", "drawing", DRAWN]],
  ["fractions", ['1/2"', '3 7/16"', '2-1/4"'], [], ["inch", "drawing", DRAWN]],
  ["round quotes and the sign of seconds", ["2\u201d", "3\u2033", "4''"], [], ["inch", "drawing", DRAWN]],
  ["a diameter, a radius, a count and a tolerance", ['Ø2"', 'R3"', '4X Ø.5"', '2.00" ±.01"', '2.00 ±.01"'], [], ["inch", "drawing", DRAWN]],
  ["words that measure", ['2" LONG', '3/4" WIDE', 'Ø1/2" x 3/4" DEEP'], [], ["inch", "drawing", DRAWN]],
  ["feet and inches", ["2'-6\"", "5' 0\"", "3'-4 1/2\"", '8"'], [], ["inch", "drawing", DRAWN]],
  ["most sizes", ['2"', '3"', '4"', "5"], [], ["inch", "drawing", "From the drawing: 3 of 4 sizes say inches."]],
  ["fractions among whole numbers", ['Ø1/2"', 'Ø3/4"', 'Ø1"', "200", "120"], [], ["inch", "drawing", "From the drawing: 3 of 5 sizes say inches."]],
  ["the words, and most sizes", ['2"', '3"', "4"], ["DIMENSIONS IN INCHES"], ["inch", "drawing", DRAWN]],
  ["both units, as many", ['2"', "50.8 mm"], [], ["mm", "default", BOTH]],
  ["both units, one above the other", [["50.8 mm", '2.00"'], ["76.2 mm", '3.00"']], [], ["mm", "default", "The drawing gives sizes in both units, and they agree. It is set to millimeters, please check."]],
  ["both units, not quite the same", [['.39"', "10 mm"], ['3.00"', "76.2 mm"]], [], ["mm", "default", "The drawing gives sizes in both units, up to 0.094 mm apart (.39\" and 10 mm). It is set to millimeters, please check."]],
  ["two sizes, one above the other", [['1"', "40 mm"], ['3"', "90 mm"]], [], ["mm", "default", BOTH]],
  ["one of the other unit among many", ['2"', '3"', '4"', '5"', "12 mm"], [], ["inch", "drawing", "From the drawing. But 1 size says millimeters, please check."]],
  ["one stray mark", ["200", "120", "80", '1/2"'], [], ["mm", "default", "Only 1 of 4 sizes says inches, please check."]],
  ["one stray mark against the words", ["200", "120", "80", '1/2"'], ["DIMENSIONS IN MM"], ["mm", "drawing", "From the drawing. But 1 size says inches, please check."]],
  ["the sizes against the words", ['2"', '3"', '4"'], ["DIMENSIONS IN MM"], ["mm", "default", BOTH]],
  ["the sizes when the words name both", ['2"', '3"', '4"'], ["DIMENSIONS IN INCHES", "100 MILLIMETERS OF WIRE"], ["inch", "drawing", DRAWN]],
  ["the words alone, as before", ["2", "3"], ["DIMENSIONS IN INCHES"], ["inch", "drawing", DRAWN]],
  ["no unit", ["200", "120"], [], ["mm", "default", NOT]],
  // IN is a word of many notes: it is the unit only behind UNITS: and the like, or behind another IN (#135).
  ...["UNITS: IN", "UNITS = IN.", "DIMENSIONS (IN)", "DIM: IN.", "DIMENSIONS IN IN.", "ALL DIMENSIONS ARE IN IN. UNLESS NOTED", "UNITS:  IN"].map((words) => [words, ["2.00", "3.00"], [words], ["inch", "drawing", DRAWN]]),
  ...["DIMENSIONS IN", "UNITS IN", "ALL DIMENSIONS SHOWN IN VIEW A", "PRESS IN", "SEE DIMENSIONS: IN VIEW A", "BORE AS SHOWN, 2 IN IN DEPTH"].map((words) => [words, ["2.00", "3.00"], [words], ["mm", "default", NOT]]),
  // The second unit of a sheet that has both, in brackets or named as the one in brackets.
  ...["DIMENSIONS ARE IN INCHES [MM]", "DIMENSIONS ARE IN INCHES (MILLIMETERS)", "DIMENSIONS ARE IN INCHES, DIMENSIONS IN BRACKETS ARE IN MILLIMETERS", "DIMENSIONS ARE IN INCHES AND [MILLIMETERS]", "DIMENSIONS ARE IN INCHES WITH MILLIMETERS IN BRACKETS"].map((words) => [words, ["2.00", "3.00"], [words], ["inch", "drawing", DRAWN]]),
  // A unit in brackets behind the word IN is the only one, and IN behind UNITS: is the first one.
  ...["DIMENSIONS ARE IN (INCHES)", "UNITS: IN (INCHES)", "UNITS: IN [MM]", "DIMENSIONS (INCHES) [MM]"].map((words) => [words, ["2.00", "3.00"], [words], ["inch", "drawing", DRAWN]]),
  ["ALL DIMENSIONS IN [MM]", ["50.8", "76.2"], ["ALL DIMENSIONS IN [MM]"], ["mm", "drawing", DRAWN]],
  // What the same text says about brackets does not take the unit away.
  ...["DIMENSIONS ARE IN INCHES UNLESS SHOWN IN BRACKETS", "DIMENSIONS ARE IN INCHES - DIMENSIONS IN PARENTHESES ARE FOR REFERENCE", "DIMENSIONS ARE IN INCHES (DIMENSIONS IN BRACKETS ARE MILLIMETERS)", "(DIMENSIONS IN BRACKETS ARE MILLIMETERS) DIMENSIONS ARE IN INCHES"].map((words) => [words, ["2.00", "3.00"], [words], ["inch", "drawing", DRAWN]]),
  ["the other way round", ["50.8", "76.2"], ["DIMENSIONS IN MM [INCH]"], ["mm", "drawing", DRAWN]],
  ["the second unit in a note of its own", ["2.00", "3.00"], ["DIMENSIONS ARE IN INCHES", "DIMENSIONS IN [ ] ARE MILLIMETERS"], ["inch", "drawing", DRAWN]],
  ["only the second unit", ["2.00", "3.00"], ["DIMENSIONS IN BRACKETS ARE MILLIMETERS"], ["mm", "default", NOT]],
  ["a unit in brackets alone", ["2.00", "3.00"], ["DIMENSIONS [INCH]"], ["inch", "drawing", DRAWN]],
  ["the first of two units against the sizes", ["25.4 [1.00]", "50.8 [2.00]"], ["DIMENSIONS ARE IN INCHES [MM]"], ["mm", "default", BOTH]],
  // The number that stands first is the size, the one in brackets says its unit.
  ["two units without a name, millimeters first", ["25.4 [1.00]", "50.8 [2.00]"], [], ["mm", "drawing", DRAWN]],
  ["two units without a name, inches first", ["1.00 [25.4]", "2.00 [50.8]"], [], ["inch", "drawing", DRAWN]],
  ["two units in round brackets", ["1.00 (25.4)", "2.00 (50.8)"], [], ["inch", "drawing", DRAWN]],
  ["two units with names", ['50.8 mm [2.00"]', "25.4 mm [1.00 in]"], [], ["mm", "drawing", DRAWN]],
  ["two units with names, inches first", ['2.00" (50.8 mm)', '1.00" [25.4 mm]'], [], ["inch", "drawing", DRAWN]],
  ["two units above each other, millimeters first", [["25.4", "[1.00]"], ["50.8", "[2.00]"]], [], ["mm", "drawing", DRAWN]],
  ["two units above each other, inches first", [["1.00", "[25.4]"], ["2.00", "[50.8]"]], [], ["inch", "drawing", DRAWN]],
  ["two units against the words", ["25.4 [1.00]", "50.8 [2.00]"], ["DIMENSIONS IN INCHES"], ["mm", "default", BOTH]],
  // These " say nothing about the sizes.
  ["a thread", ["200", "120", '1/2"-13 UNC', '3/8" NPT'], [], ["mm", "default", NOT]],
  ["a pipe among words", ["200", '1/2" PIPE', '3/4" PIPE', '1/4"-20 UNC x 3/4" DEEP', '1/2" BOLT 3" LONG'], [], ["mm", "default", NOT]],
  ["a quotation", ["200", '"2"', 'SEE "DETAIL 2"'], [], ["mm", "default", NOT]],
  ["the seconds of an angle", ["200", "45° 30' 15\""], [], ["mm", "default", NOT]],
  // Units that the page does not have.
  ["centimeters", ["20 cm", "12 cm"], [], ["mm", "default", strange("centimeters")]],
  ["centimeters in words", ["20", "12"], ["DIMENSIONS IN CM"], ["mm", "default", strange("centimeters")]],
  ["feet", ["6'", "8'"], [], ["mm", "default", strange("feet")]],
  ["feet as FT", ["2 FT", "3 FT."], [], ["mm", "default", strange("feet")]],
  ["feet in words", ["6", "8"], ["ALL DIMENSIONS IN FEET"], ["mm", "default", strange("feet")]],
]) check(name, () => assert.deepEqual(filled(read(sizes, words)), want));

// The page can miss a unit on a scan, so it never says that there is none (#84).
check("no unit found on a scan", () => {
  const said = filled({ ...read(["200", "120"]), scan: true });
  assert.deepEqual(said, ["mm", "default", "The page found no unit on the scan, please check."]);
});

for (const [size, want] of [["25.4 [1.00]", 25.4], [["25.4", "[1.00]"], 25.4], [["1.00", "[25.4]"], 1], ['50.8 mm [2.00"]', 50.8], ['2.00" (50.8 mm)', 2], ["2\u2033", 2]]) check(`the size of ${size}`, () => {
  assert.deepEqual(read([size]).sizes.map((s) => [s.value, s.points.length]), [[want, 2]]);
});
check("two limits in brackets are no second unit", () => {
  const [got] = read([".7500 (.745)"]).sizes;
  assert.ok(got.look && got.hints.some((h) => h.includes("Other words stand beside it")), got.hints.join());
});
// A whole number in round brackets can be a count: 51 (2) is not for sure 51 mm and 2 inches.
for (const [size, value, words] of [["DIA 51 (2)", 51, "(2)"], ["76 (3)", 76, "(3)"], ["127 (5)", 127, "(5)"], ["2.00 (51)", 2, "(51)"], [["76", "(3)"], 76, "(3)"], [["(3)", "76"], 76, "(3)"]]) check(`a count in brackets: ${size}`, () => {
  const got = read([size, "100"], [value === 2 ? "DIMENSIONS IN INCHES" : "DIMENSIONS IN MM"]).sizes.find((s) => s.value === value);
  assert.ok(got?.look, "it asks for a look");
  assert.ok(got.words?.includes(words), `its words are kept: ${got.words}`);
  assert.ok(!got.hints.some((h) => h.startsWith("Beside it stands the same size")), got.hints.join());
});
for (const size of ["50.8 (2.00)", '51 (2")', "51 mm (2 in)", "51 [2]"]) check(`a second unit in brackets: ${size}`, () => {
  const [got] = read([size], ["DIMENSIONS IN MM"]).sizes;
  assert.ok(!got.look || got.points.length < 2, got.hints.join());
  assert.ok(got.hints.some((h) => h.startsWith("Beside it stands the same size in another unit")), got.hints.join());
});
// The unit at a number wins over the one of the drawing, and the other number is a check (#125).
for (const [size, words, want, look] of [
  ["0.63in [15.9mm]", "DIMENSIONS IN MM", 15.9, false], ["0.63in (15.9 mm)", "DIMENSIONS IN MM", 15.9, false], ['.625" [15.88]', "DIMENSIONS IN MM", 15.88, false],
  ["15.9mm [0.63in]", "DIMENSIONS IN INCHES", 0.63, false], ["0.63in [15.9mm]", "DIMENSIONS IN INCHES", 0.63, false],
  ["0.630in [15.8mm]", "DIMENSIONS IN MM", 15.8, true], ["0.63in [51.9mm]", "DIMENSIONS IN MM", 51.9, true],
]) check(`${size}, ${words}`, () => {
  const [got] = read([size], [words]).sizes;
  assert.deepEqual([got.value, got.look], [want, look], got.hints.join());
});
for (const [size, others, words] of [
  ["0.63in ±.01 [15.9mm]", ["100", "120", "140", "160"], "DIMENSIONS IN MM"], ["0.63 ±.01in [15.9mm]", ["100", "120", "140", "160"], "DIMENSIONS IN MM"],
  ["16 ±0.1mm [0.63in]", ["1.00", "1.20", "1.40", "1.60"], "DIMENSIONS IN INCHES"],
]) check(`a size with a tolerance and two units gets no number: ${size}`, () => {
  const got = read([...others, size], [words]).sizes.find((s) => !others.includes(s.text));
  assert.deepEqual([got.value, got.look], [null, true], `${got.text}: ${got.hints.join()}`);
});
check("the first of two units is not the unit of the drawing", () => {
  for (const size of ["2.00 (50.8)", "1.00 [25.4]"]) {
    const got = read(["100", "120", "140", "160", size], ["DIMENSIONS IN MM"]).sizes.find((s) => s.text.includes(".00"));
    assert.ok(got.look && got.hints.some((h) => h.includes("the first number is in inches, but the drawing is set to millimeters")), `${size}: ${got.hints.join()}`);
  }
});
check("a size of the other unit is not taken as a number of this one", () => {
  const got = read(['2"', '3"', '4"', '5"', "12 mm"]).sizes.find((s) => s.text.startsWith("12"));
  assert.equal(got.value, null);
  assert.ok(got.hints.some((h) => h.startsWith("This says mm, but the drawing is set to inch")), got.hints.join());
});

const say = (unit, from, result) => why({ unit, unit_from: from }, result).text;
check("the reason holds also for a unit that was filled in before", () => {
  const inch = read(['2"', '3"']);
  assert.equal(say("mm", "person", inch), "You chose it. The drawing says inches, please check.");
  assert.equal(say("mm", undefined, inch), "From your saved work. The drawing says inches, please check.");
  assert.equal(say("mm", "default", inch), "Filled in. The drawing says inches, please check.");
  assert.equal(say("mm", "last_time", inch), "As last time. The drawing says inches, please check.");
  assert.equal(say("inch", "last_time", inch), "As last time. The drawing says so too.");
  assert.equal(say("inch", "drawing", read(["2", "3"])), "From the drawing, but not from this page.");
});
check("a unit that the page does not have is told also after the choice", () => {
  for (const [sizes, words, unit] of [[["20 cm", "12 cm"], [], "centimeters"], [["20", "12"], ["DIMENSIONS IN CM"], "centimeters"], [["20", "12"], ["DIMENSIONS IN METERS"], "meters"], [["6'", "8'"], [], "feet"]]) {
    const result = read(sizes, words);
    for (const own of ["mm", "inch"]) {
      assert.equal(say(own, "person", result), `You chose it. ${strange(unit)}`);
      for (const from of ["person", "default", "last_time", "drawing", undefined]) {
        const { warning, check: look } = why({ unit: own, unit_from: from }, result);
        assert.deepEqual([warning, look], [strange(unit), true], `${own}, ${from}`);
      }
    }
  }
});
check("the scale fits in only one unit", () => {
  const result = read(["2.00", "3.00", "4.00"], ["SCALE 1:1"], (i) => 72 * (i + 2));
  assert.deepEqual(filled(result), ["inch", "drawing", "From the drawing: only with it the lengths fit the scale."]);
  assert.equal(say("mm", "person", result), "You chose it. The lengths fit the scale only in inches, please check.");
});
check("a unit that the reader took from a sheet that names both is to be checked", () => {
  const result = { ...read(["200", "120"], ["DIMENSIONS IN MM"]), units: ["mm", "inch"] };
  assert.deepEqual(firstUnit(result), { unit: "mm", unit_from: "drawing" });
  const { text, check: look } = why({ unit: "mm", unit_from: "drawing" }, result);
  assert.deepEqual([text, look], ["From the drawing. But the drawing names inches too, please check.", true]);
  assert.equal(say("inch", "person", result), "You chose it. The drawing says millimeters, please check.");
});
check("the unit of an older work stays on the next page", () => {
  const none = read(["200", "120"]);
  assert.equal(firstUnit(none, { unit: "inch" }).unit, "inch");
  assert.equal(firstUnit(none, { unit: "inch" }).unit_from, undefined);
  assert.deepEqual(firstUnit(none, { unit: null }), { unit: "mm", unit_from: "default" });
  assert.deepEqual(firstUnit(none, { unit: "inch", unit_from: "default" }), { unit: "mm", unit_from: "default" });
});
assert.equal(wrong.length, 0, `${wrong.length} of ${count} are wrong\n${wrong.join("\n")}`);
console.log(`the unit at the sizes: ${count} checks ok`);
