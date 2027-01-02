// The Rust library (reader/src/sizes, #167) finds the sizes, threads and depths that the page's reader before #303 (read.js, on pdf.js) finds, on the
// first page of each PDF: their kind, their value, their tolerance, their count, their line, and what is doubtful. What differs
// stands with its reason in reader/tests/differences.json. A difference that is not in it fails, and so does one that is in it
// and is gone. One thing no list can allow: the library never calls a size sure that the page doubts, does not have, or reads as
// another one, and it never refuses a page on which the page's reader finds sizes. The same holds for a note without a doubt.
// The one exception is a size that the truth of the sheet proves, at a slanted leader or at an end that the page does not know: tip.mjs.
// One thing the page cannot know: on a sheet that mixes inch and mm (#301) a size with its own unit has its value in that of the sheet.
// Original code, no packages.
// Usage: node web/tests/sizes.mjs <built page> <example program "sizes" of reader/> [--list <differences.json> [--write]] <file.pdf or folder>...
// Without a list only that last rule counts, for the many drawings that a script makes.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

import { lost } from "./doubts-of.mjs";
import { oldReader } from "./pdf.mjs";
import { compareSheets } from "./sheet-of.mjs";
import { HARMLESS, isProven, truthOf } from "./tip.mjs";

const args = process.argv.slice(2);
const write = args.includes("--write");
const at = args.indexOf("--list");
const listFile = at < 0 ? null : args.splice(at, 2)[1];
const [dir, program, ...given] = args.filter((a) => a !== "--write");
const inFolder = (g) => readdirSync(g, { recursive: true }).filter((n) => n.endsWith(".pdf")).sort().map((n) => join(g, n));
const files = given.flatMap((g) => (statSync(g).isDirectory() ? inFolder(g) : [g]));
assert.ok(files.length, "no PDF is given");

const old = await oldReader(dir);
const byPage = async (file) => (await old(readFileSync(file))).read();

function byRust(list) {
  const run = spawnSync(resolve(program), list, { encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, run.stderr);
  const lines = run.stdout.trimEnd().split("\n").map((line) => JSON.parse(line));
  assert.equal(lines.length, list.length, "one line for each file");
  return lines;
}

const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
// A size that the page has no question about.
const isSure = (s) => s.points.length > 0 && s.fits === true && s.value !== null && !s.others.length && !s.look && !s.reference
  && (s.words ?? "").split(", ").filter(Boolean).every((w) => HARMLESS.test(w));

// Are both at the same line or circle? The points on a circle can be other ones.
function sameLine(a, b) {
  if (a.points.length !== b.points.length) return false;
  if (a.points.length !== 2) return a.points.every((p, i) => away(p, b.points[i]) < 0.5) || a.fits === b.fits;
  const [[p, q], [r, s]] = [a.points, b.points];
  return Math.min(Math.max(away(p, r), away(q, s)), Math.max(away(p, s), away(q, r))) < 0.5;
}

const near = (a, b) => a === b || (a !== null && b !== null && Math.abs(a - b) < 1e-9 * Math.max(1, Math.abs(a)));
const limits = (t) => (t ? `${t[0]} ${t[1]}` : "none");

// What the library reads as another size than the page.
function other(page, rust) {
  const out = [];
  const say = (what, a, b, same = a === b) => { if (!same) out.push(`${what} ${a}, not ${b}`); };
  say("kind", rust.kind, page.kind);
  say("value", rust.value, page.value, near(rust.value, page.value));
  say("reference", rust.reference, Boolean(page.reference));
  say("basic", rust.basic, page.basic);
  say("count", rust.count, page.count);
  say("whether the count was read", rust.counted, page.counted);
  say("fits", rust.fits, page.fits);
  const [a, b] = [rust.tolerance, page.tolerance && [page.tolerance.upper, page.tolerance.lower]];
  say("tolerance", limits(a), limits(b), Boolean(a) === Boolean(b) && (!a || a.every((n, i) => near(n, b[i]))));
  if (!sameLine(page, rust)) out.push(rust.points.length ? (page.points.length ? "another line" : "a line, the page has none") : "no line, the page has one");
  return out;
}

const codesOf = (t) => t.doubts.map(([code]) => code);

// What is not the same for one size, as words; a doubt of the library is named by its code.
function unlike(page, rust) {
  const out = other(page, rust);
  const [a, b] = [[...rust.others].sort().join(" "), [...page.others].sort().join(" ")];
  if (a !== b) out.push(`others ${a || "none"}, not ${b || "none"}`);
  if ((page.alike ?? []).length !== rust.alike.length) out.push(`alike ${rust.alike.length}, not ${(page.alike ?? []).length}`);
  if (isSure(page) && !rust.sure) out.push(`asks: ${[...new Set(codesOf(rust))].join(", ") || "reference"}`);
  out.push(...lost(page.hints, codesOf(rust), rust.told));
  return out;
}

const name = (s) => `${s.kind} ${s.text ?? "?"} at ${s.at.map(Math.round).join(",")}`;

// The nearest pairs first, and of two at one place the one that is `like` it.
function pairsOf(ours, theirs, like) {
  const left = new Set(theirs);
  const seen = new Map();
  const all = ours.flatMap((s) => theirs.map((t) => ({ s, t, d: away(s.at, t.at) + (like(s, t) ? 0 : 4) })));
  for (const { s, t } of all.filter(({ d }) => d < 14).sort((x, y) => x.d - y.d)) if (!seen.has(s) && left.delete(t)) seen.set(s, t);
  return { seen, left };
}

// Threads, depths and chamfers.
function compareNotes(page, rust, add, never) {
  const { seen, left } = pairsOf(page, rust, (s, t) => s.about === t.about && s.text === t.text);
  for (const s of page) {
    const t = seen.get(s);
    const own = `${s.about} ${s.text} at ${s.at.map(Math.round).join(",")}`;
    if (!t) {
      add(own, "only the page has it");
      continue;
    }
    const differs = [];
    if (t.about !== s.about || t.text !== s.text) differs.push(`${t.about} ${t.text}`);
    if (t.count !== s.count) differs.push(`count ${t.count}, not ${s.count}`);
    for (const what of differs) {
      add(own, what);
      if (!t.doubts.length) never.push(`${own}: ${what}`);
    }
    if (!s.look && !s.hints.length && t.doubts.length) add(own, `asks: ${[...new Set(codesOf(t))].join(", ")}`);
    for (const what of lost(s.hints, codesOf(t))) add(own, what);
    if (s.look && !t.doubts.length) never.push(`${own}: ${s.hints.join(" ")}`);
  }
  for (const t of left) {
    const own = `${t.about} ${t.text} at ${t.at.map(Math.round).join(",")}`;
    add(own, "only the library has it");
    if (!t.doubts.length) never.push(`${own}: the page does not have it`);
  }
}

// The one plain number of a text such as `Ø6 mm`, `.25"` or `1/4"`, or null.
function written(text) {
  const m = /^[Ø\u2300]?\s*(?:(\d+)\/(\d+)|(\d*\.?\d+))\s*(?:mm|in\.?|["\u2033])$/i.exec(text ?? "");
  return m ? (m[3] ? Number(m[3]) : Number(m[1]) / Number(m[2])) : null;
}

// The text names the other unit than the sheet, and number and limits are those of the page, converted, and nothing else.
function isConverted(s, t, unit) {
  const own = /mm$/i.test(s.text ?? "") ? "mm" : /(?:in\.?|["\u2033])$/i.test(s.text ?? "") ? "inch" : null;
  // On a sheet that names its unit the page gives such a size no value and says so: then the number is the one of its text.
  const value = s.value ?? (s.hints.some((h) => h.includes("but the drawing is set to")) ? written(s.text) : null);
  if (!own || !unit || own === unit || !(value > 0)) return false;
  const k = own === "inch" ? 25.4 : 1 / 25.4;
  const same = (a, b) => Math.abs(a * k - b) < 1e-6;
  const limits = s.tolerance && t.tolerance ? same(s.tolerance.upper, t.tolerance[0]) && same(s.tolerance.lower, t.tolerance[1]) : !s.tolerance && !t.tolerance;
  return s.kind === t.kind && same(value, t.value) && limits;
}

// What the exception of tip.mjs lets differ: the size has a line, and so it fits the scale.
const PROVEN = ["fits true, not null", "a line, the page has none"];

// All differences on one page: {size, what}, and those that are never allowed. `rows`: its lines on the list.
function compare(page, rust, file, rows) {
  const [out, never] = [[], []];
  const add = (size, what) => out.push({ size, what });
  if (rust.refused) {
    if (page.sizes.length) never.push(`it refuses the page: ${rust.refused}`);
    return { out, never, both: 0 };
  }
  for (const [what, a, b] of [["unit", rust.unit, page.unit], ["scale", rust.scale, page.scale.state], ["foreign", rust.foreign, page.foreign ?? null]]) if (a !== b) add("the sheet", `${what} ${a}, not ${b}`);
  const [p, r] = [page.scale.perPoint, rust.perPoint];
  if (Boolean(p) !== Boolean(r) || (p && Math.abs(p / r - 1) > 0.002)) add("the sheet", `perPoint ${r}, not ${p}`);
  const plain = page.sizes.filter((s) => s.kind !== "note");
  const { seen, left } = pairsOf(plain, rust.sizes, (s, t) => near(s.value, t.value));
  for (const s of plain) {
    const t = seen.get(s);
    if (!t) add(name(s), "only the page has it");
    else for (const what of unlike(s, t)) add(name(s), what);
    if (!t?.sure || isConverted(s, t, rust.unit)) continue;
    const proven = isProven(s, t, rows.filter((row) => row.size === name(s)), truthOf(file));
    if (!isSure(s) && !proven) never.push(`${name(s)}: ${s.hints.join(" ") || `words ${s.words}`}`);
    for (const what of other(s, t)) if (!proven || !PROVEN.includes(what)) never.push(`${name(s)}: ${what}`);
  }
  for (const t of left) {
    add(name(t), "only the library has it");
    if (t.sure) never.push(`${name(t)}: the page does not have it`);
  }
  compareNotes(page.sizes.filter((s) => s.kind === "note"), rust.notes, add, never);
  if (page.state === "read") compareSheets(page, rust, add, never);
  return { out, never, both: seen.size, sure: plain.filter(isSure).length, own: rust.sizes.filter((t) => t.sure).length };
}

const started = performance.now();
const rust = byRust(files);
const spent = performance.now() - started;
const known = listFile && existsSync(listFile) ? JSON.parse(readFileSync(listFile, "utf8")) : { reasons: {}, files: {} };
// By its place under tests/: many files have the same name.
const placeOf = (file) => file.split("\\").join("/").match(/(?:^|\/)tests\/(.+)$/)?.[1] ?? basename(file);
const key = ({ size, what }) => `${size} | ${what}`;
const now = {};
const sum = { sizes: 0, sure: 0, own: 0, differences: 0 };
let failed = 0;
const fail = (text) => {
  failed += 1;
  console.error(text);
};
for (const [i, file] of files.entries()) {
  const { out, never, both, sure = 0, own = 0 } = compare(await byPage(file), rust[i], file, known.files[placeOf(file)] ?? []);
  sum.sizes += both;
  sum.sure += sure;
  sum.own += own;
  sum.differences += out.length;
  for (const text of never) fail(`${file}: the library must not say this: ${text}`);
  if (!listFile) continue;
  const old = new Map((known.files[placeOf(file)] ?? []).map((d) => [key(d), d]));
  const list = out.map((d) => ({ ...d, why: old.get(key(d))?.why ?? "?" }));
  if (list.length) now[placeOf(file)] = list;
  for (const d of list) if (d.why === "?" && !write) fail(`${file}: a new difference: ${key(d)}`);
  for (const d of list) old.delete(key(d));
  if (!write) for (const d of old.values()) fail(`${file}: this difference is gone, take it off the list: ${key(d)}`);
}
if (listFile && !write) {
  const used = new Set(Object.values(known.files).flat().map((d) => d.why));
  for (const why of used) if (!known.reasons[why]) fail(`the list gives no reason for ${why}`);
  for (const why of Object.keys(known.reasons)) if (!used.has(why)) fail(`no difference has the reason ${why}`);
}
if (write) {
  const rows = Object.entries(now).map(([file, list]) => `    ${JSON.stringify(file)}: [\n${list.map((d) => `      ${JSON.stringify(d)}`).join(",\n")}\n    ]`);
  const reasons = Object.entries(known.reasons).map(([why, text]) => `    ${JSON.stringify(why)}: ${JSON.stringify(text)}`);
  writeFileSync(listFile, `{\n  "reasons": {\n${reasons.join(",\n")}\n  },\n  "files": {\n${rows.join(",\n")}\n  }\n}\n`);
}
console.log(`${files.length} files, ${sum.sizes} sizes in both, sure: page ${sum.sure}, library ${sum.own}; ${sum.differences} differences, ${Math.round(spent)} ms for the library; ${failed} faults`);
process.exit(failed ? 1 : 0);
