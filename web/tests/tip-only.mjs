// The exception of tip.mjs is no wider than decision 167 says (#501). sizes.mjs and same.mjs run on a public sheet with a slanted Ø22:
// green as it is, and red as soon as one thing is not true. Each case has its own copy of the sheet, its truth and its lines of the list.
// Usage: node web/tests/tip-only.mjs <built page> <example program "sizes" of reader/>. Original code, no packages.

import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { isByTip } from "./tip.mjs";

const [dir, program] = process.argv.slice(2).map((path) => resolve(path));
const root = fileURLToPath(new URL("../..", import.meta.url));
const NAME = "eyebolt-1500195-d0";
const PLACE = `draftforge/${NAME}.pdf`;
const json = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
const list = json("reader/tests/differences.json");
const truth = json("tests/draftforge/sizes.json")[NAME];
const scratch = mkdtempSync(join(tmpdir(), "tip-only-"));

const run = (script, args) => new Promise((done) => {
  execFile(process.execPath, [join(root, "web/tests", script), ...args], { encoding: "utf8" }, (error, out, err) => done({ code: error ? error.code : 0, said: out + err }));
});

// `change`: what is not as it was, in {rows, sizes, hole}: the lines of the list, the truth, and the Ø22 in it.
async function both(name, change) {
  const [rows, sizes] = [structuredClone(list.files[PLACE]), structuredClone(truth.sizes)];
  const given = { rows, sizes, hole: sizes.find((s) => s.text === "Ø22") };
  change(given);
  const folder = join(scratch, name, "tests/draftforge");
  mkdirSync(folder, { recursive: true });
  const pdf = join(folder, `${NAME}.pdf`);
  copyFileSync(join(root, "tests", PLACE), pdf);
  if (given.sizes) writeFileSync(join(folder, "sizes.json"), JSON.stringify({ [NAME]: { sizes: given.sizes } }));
  const reasons = Object.fromEntries(given.rows.map((row) => [row.why, list.reasons[row.why]]));
  const known = join(scratch, name, "list.json");
  writeFileSync(known, JSON.stringify({ reasons, files: { [PLACE]: given.rows } }));
  return Promise.all([run("sizes.mjs", [dir, program, "--list", known, pdf]), run("same.mjs", [dir, "--list", known, pdf])]);
}

const RED = {
  "a wrong value with the reason tip": ({ hole }) => { hole.value = 23; },
  "another reason": ({ rows }) => rows.forEach((row) => { row.why = "thin"; }),
  "another reason in one of its lines": ({ rows }) => { rows[1].why = "thin"; },
  "another kind": ({ hole }) => { hole.kind = "radius"; },
  "the text at another place": ({ hole }) => { hole.at[0] += 5; },
  "the arrow at another round": ({ hole }) => { hole.tips[0][0] += 5; },
  "not in the truth": ({ sizes, hole }) => { sizes.splice(sizes.indexOf(hole), 1); },
  "no truth beside the sheet": (given) => { given.sizes = null; },
};
// What each script says when a size is sure that may not be.
const NEVER = ["the library must not say this: diameter Ø22", "Ø22 at 309,271: no doubt, and before: Not joined"];

try {
  const names = Object.keys(RED);
  const [green, ...red] = await Promise.all([both("as it is", () => {}), ...names.map((name) => both(name, RED[name]))]);
  for (const { code, said } of green) assert.equal(code, 0, said);
  for (const [i, answers] of red.entries()) {
    for (const [k, { code, said }] of answers.entries()) {
      assert.equal(code, 1, `${names[i]}: it passes\n${said}`);
      assert.ok(said.includes(NEVER[k]), `${names[i]}: red for another reason\n${said}`);
    }
  }

  // What no change of these files can show: what the two readers say.
  const before = { kind: "diameter", value: 22, hints: ["Not joined to a line of the drawing."], others: [], words: null, reference: false, points: [] };
  const now = { kind: "diameter", value: 22, at: [100, 100], points: [[60, 50], [50, 60], [40, 50]] };
  const rows = [{ why: "tip" }];
  const made = [{ kind: "diameter", value: 22, at: [100, 100], circle: [50, 50, 10] }]; // as in tests/drawings/truth.json
  const wrong = {
    "the library has another value": [before, { ...now, value: 23 }, rows, made],
    "both readers have the same wrong value": [{ ...before, value: 23 }, { ...now, value: 23 }, rows, made],
    "the old reader has one more doubt": [{ ...before, hints: [...before.hints, "Not read: x"] }, now, rows, made],
    "the old reader has another doubt": [{ ...before, hints: ["Not read: x"] }, now, rows, made],
    "the old reader offers another number": [{ ...before, others: [2.2] }, now, rows, made],
    "words that were not read": [{ ...before, words: "B.C." }, now, rows, made],
    "the library has another round": [before, { ...now, points: now.points.map(([x, y]) => [x + 5, y]) }, rows, made],
    "the library has a line": [before, { ...now, points: now.points.slice(1) }, rows, made],
    "not on the list": [before, now, [], made],
    "two sizes at one place": [before, now, rows, [...made, ...made]],
  };
  assert.ok(isByTip(before, now, rows, made));
  for (const [what, given] of Object.entries(wrong)) assert.ok(!isByTip(...given), what);
  console.log(`${2 * names.length + 2 + 1 + Object.keys(wrong).length} cases: a size on a slanted leader is sure only when its sheet proves it`);
} finally {
  rmSync(scratch, { recursive: true });
}
