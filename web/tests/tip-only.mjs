// The exception of tip.mjs is no wider than decision 167 says. sizes.mjs and same.mjs run on a public sheet with a slanted Ø22 (#501) and on
// one whose lines end in thick slashes (#577): green as they are, and red as soon as one thing is not true. Each case has its own copy of
// the sheet, its truth and its lines of the list.
// Usage: node web/tests/tip-only.mjs <built page> <example program "sizes" of reader/>. Original code, no packages.

import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { isProven } from "./tip.mjs";

const [dir, program] = process.argv.slice(2).map((path) => resolve(path));
const root = fileURLToPath(new URL("../..", import.meta.url));
const json = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
const list = json("reader/tests/differences.json");
const scratch = mkdtempSync(join(tmpdir(), "tip-only-"));

const run = (script, args) => new Promise((done) => {
  execFile(process.execPath, [join(root, "web/tests", script), ...args], { encoding: "utf8" }, (error, out, err) => done({ code: error ? error.code : 0, said: out + err }));
});

// What makes each of the two reasons red. A case gets {rows, sizes, one}: the lines of the list for this size, the truth, and this size in it.
const RED = {
  "a wrong value": ({ one }) => { one.value += 1; },
  "another reason": ({ rows }) => rows.forEach((row) => { row.why = "thin"; }),
  "another reason in one of its lines": ({ rows }) => { rows[1].why = "thin"; },
  "another kind": ({ one }) => { one.kind = "radius"; },
  "the text at another place": ({ one }) => { one.at[0] += 5; },
  "not in the truth": ({ sizes, one }) => { sizes.splice(sizes.indexOf(one), 1); },
  "no truth beside the sheet": (given) => { given.sizes = null; },
};
// The sheets: {folder, name, size: as the list names it, said: as same.mjs names it, red: its own cases}.
const SHEETS = [
  { folder: "draftforge", name: "eyebolt-1500195-d0", text: "Ø22", size: "diameter Ø22 at 309,271", said: "Ø22 at 309,271",
    red: { ...RED, "the arrow at another round": ({ one }) => { one.tips[0][0] += 5; }, "the reason of the other exception": ({ rows }) => rows.forEach((row) => { row.why = "end"; }) } },
  { folder: "cadcraft", name: "plain-tick", text: "60", size: "length 60 at 595,507", said: "60 at 595,507",
    red: { ...RED, "a line between other points": ({ one }) => { one.line[1][0] += 5; }, "the reason of the other exception": ({ rows }) => rows.forEach((row) => { row.why = "tip"; }) } },
  { folder: "cadcraft", name: "plain-tick", text: "Ø12 THRU", size: "diameter Ø12 at 832,349", said: "Ø12 at 832,349",
    red: { "a line across another round": ({ one }) => one.line.forEach((end) => { end[0] += 5; }), "a shorter line across the round": ({ one }) => { one.line[0][0] += 5; one.line[1][0] -= 5; } } },
];

// The answers of both scripts when `change` has changed one thing.
async function both(sheet, at, change) {
  const place = `${sheet.folder}/${sheet.name}.pdf`;
  const [all, sizes] = [structuredClone(list.files[place]), structuredClone(json(`tests/${sheet.folder}/sizes.json`)[sheet.name].sizes)];
  const given = { rows: all.filter((row) => row.size === sheet.size), sizes, one: sizes.find((s) => s.text === sheet.text) };
  assert.ok(given.rows.length > 1 && given.one, `${sheet.size}: not on the list or not in the truth`);
  change(given);
  const folder = join(scratch, at, "tests", sheet.folder);
  mkdirSync(folder, { recursive: true });
  const pdf = join(folder, `${sheet.name}.pdf`);
  copyFileSync(join(root, "tests", place), pdf);
  if (given.sizes) writeFileSync(join(folder, "sizes.json"), JSON.stringify({ [sheet.name]: { sizes: given.sizes } }));
  const reasons = Object.fromEntries(all.map((row) => [row.why, list.reasons[row.why]]));
  const known = join(scratch, at, "list.json");
  writeFileSync(known, JSON.stringify({ reasons, files: { [place]: all } }));
  return Promise.all([run("sizes.mjs", [dir, program, "--list", known, pdf]), run("same.mjs", [dir, "--list", known, pdf])]);
}

// How many cases of this sheet are as they should be.
async function trySheet(sheet, number) {
  const names = Object.keys(sheet.red);
  const [green, ...red] = await Promise.all([both(sheet, `${number}`, () => {}), ...names.map((name, i) => both(sheet, `${number}-${i}`, sheet.red[name]))]);
  for (const { code, said } of green) assert.equal(code, 0, said);
  // What each script says when a size is sure that may not be.
  const never = [`the library must not say this: ${sheet.size}: Not joined`, `${sheet.said}: no doubt, and before: Not joined`];
  for (const [i, answers] of red.entries()) {
    for (const [k, { code, said }] of answers.entries()) {
      assert.equal(code, 1, `${sheet.size}, ${names[i]}: it passes\n${said}`);
      assert.ok(said.includes(never[k]), `${sheet.size}, ${names[i]}: red for another reason\n${said}`);
    }
  }
  return 2 * names.length + 2;
}

// What no change of these files can show: what the two readers say. `off`: the library's points at another place.
function tryWords(now, why, shown, off) {
  const before = { kind: now.kind, value: now.value, hints: ["Not joined to a line of the drawing."], others: [], words: null, reference: false, points: [] };
  const rows = [{ why }];
  const made = [{ kind: now.kind, value: now.value, at: now.at, ...shown }];
  const wrong = {
    "the library has another value": [before, { ...now, value: 23 }, rows, made],
    "both readers have the same wrong value": [{ ...before, value: 23 }, { ...now, value: 23 }, rows, made],
    "only the old reader has another value": [{ ...before, value: 23 }, now, rows, made],
    "the library has another kind": [before, { ...now, kind: "radius" }, rows, [{ ...made[0], kind: "radius" }]],
    "the old reader has one more doubt": [{ ...before, hints: [...before.hints, "Not read: x"] }, now, rows, made],
    "the old reader has another doubt": [{ ...before, hints: ["Not read: x"] }, now, rows, made],
    "the old reader has a line": [{ ...before, points: [[1, 1], [2, 2]] }, now, rows, made],
    "the old reader takes it for a reference": [{ ...before, reference: true }, now, rows, made],
    "the old reader offers another number": [{ ...before, others: [2.2] }, now, rows, made],
    "words that were not read": [{ ...before, words: "B.C." }, now, rows, made],
    "the library has other points": [before, { ...now, points: off }, rows, made],
    "the library has a point less": [before, { ...now, points: now.points.slice(1) }, rows, made],
    "the truth says no place of it": [before, now, rows, [{ kind: now.kind, value: now.value, at: now.at }]],
    "not on the list": [before, now, [], made],
    "two sizes at one place": [before, now, rows, [...made, ...made]],
  };
  assert.ok(isProven(before, now, rows, made), why);
  for (const [what, given] of Object.entries(wrong)) assert.ok(!isProven(...given), `${why}, ${now.kind}: ${what}`);
  return 1 + Object.keys(wrong).length;
}

try {
  const tried = await Promise.all(SHEETS.map(trySheet));
  const at = [100, 100];
  const round = [[60, 50], [50, 60], [40, 50]];
  const beside = round.map(([x, y]) => [x + 5, y]);
  tried.push(tryWords({ kind: "diameter", value: 22, at, points: round }, "tip", { circle: [50, 50, 10] }, beside)); // as in tests/drawings/truth.json
  tried.push(tryWords({ kind: "diameter", value: 22, at, points: round }, "end", { line: [[50, 40], [50, 60]] }, beside));
  tried.push(tryWords({ kind: "length", value: 22, at, points: [[80, 110], [120, 110]] }, "end", { line: [[120, 110], [80, 110]] }, [[80, 110], [125, 110]]));
  // `end` is for a length and a Ø. An R has no second point to compare.
  const radius = { kind: "radius", value: 22, at, points: round };
  const doubted = { kind: "radius", value: 22, hints: ["Not joined to a line of the drawing."], others: [], words: null, reference: false, points: [] };
  assert.ok(!isProven(doubted, radius, [{ why: "end" }], [{ kind: "radius", value: 22, at, line: [[50, 40], [50, 60]] }]), "an R with the reason end");
  tried.push(1);
  console.log(`${tried.reduce((a, b) => a + b)} cases: a size that the page's old reader doubts is sure only when its sheet proves it`);
} finally {
  rmSync(scratch, { recursive: true });
}
