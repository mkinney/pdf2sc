// The page gets from the Rust reader (read-pdf.js, #303) what its reader before gave, on each page of each PDF: the same sizes,
// each with its kind, value, tolerance, count and place, and the same unit and scale. A size that the old one asked about is asked
// about still. What only asks more, or says it in other words, is printed and does not fail. sizes.mjs compares the doubts one by one.
// Where the Rust reader reads a first page otherwise on purpose, the difference stands with its reason in the list of sizes.mjs
// (reader/tests/differences.json): with --list such a difference is printed and does not fail here either. No other one passes.
// That a size asks no more, which no list can allow, passes only for a size that the truth of the sheet proves: tip.mjs.
// Usage: node web/tests/same.mjs <built page> [--list <differences.json>] <file.pdf or folder>... Original code, no packages.

import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { readList } from "./list.mjs";
import { oldReader, pageReader } from "./pdf.mjs";
import { isProven, truthOf } from "./tip.mjs";

const args = process.argv.slice(2);
const at = args.indexOf("--list");
const known = at < 0 ? { files: {} } : readList(args.splice(at, 2)[1]);
const [dir, ...given] = args;
const inFolder = (g) => readdirSync(g, { recursive: true }).filter((n) => n.endsWith(".pdf")).sort().map((n) => join(g, n));
const files = given.flatMap((g) => (statSync(g).isDirectory() ? inFolder(g) : [g]));
assert.ok(files.length, "no PDF is given");
const [old, now] = [await oldReader(dir), await pageReader(dir)];
const PAGES = 6; // of one file

const near = (a, b, by) => a === b || (typeof a === "number" && typeof b === "number" && Math.abs(a - b) <= by);
const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const own = (s) => `${s.kind} ${s.about ?? ""} ${s.text} at ${s.at.map(Math.round).join(",")}`;

// The nearest pairs first, and of two at one place the one with the same text.
function pairs(before, after) {
  const all = before.flatMap((s) => after.map((t) => ({ s, t, d: away(s.at, t.at) + (s.kind === t.kind && s.about === t.about ? 0 : 5) + (s.text === t.text ? 0 : 5) })));
  const [seen, left] = [new Map(), new Set(after)];
  for (const { s, t } of all.filter(({ d }) => d < 14).sort((x, y) => x.d - y.d)) if (!seen.has(s) && left.delete(t)) seen.set(s, t);
  return { seen, left };
}

// What is another size: this fails.
function other(s, t) {
  const out = [];
  for (const f of ["kind", "about", "count", "counted", "basic", "reference"]) if ((s[f] || null) !== (t[f] || null)) out.push(`${f} ${t[f]}, not ${s[f]}`);
  if (!near(s.value, t.value, 1e-9)) out.push(`value ${t.value}, not ${s.value}`);
  const [a, b] = [s, t].map((x) => x.tolerance ?? null);
  if (Boolean(a) !== Boolean(b) || (a && !(near(a.upper, b.upper, 1e-9) && near(a.lower, b.lower, 1e-9)))) out.push(`tolerance ${JSON.stringify(b)}, not ${JSON.stringify(a)}`);
  const asks = (x) => Boolean(x.look || x.hints.length);
  if (asks(s) && !asks(t)) out.push(`no doubt, and before: ${s.hints.join(" ")}`);
  return out;
}

const samePoints = (p, q) => p.length === q.length && p.every((x, i) => away(x, q[i]) < 0.5);
const sameLine = (s, t) => samePoints(s.points, t.points) || samePoints(s.points, [...t.points].reverse());

// The same difference in the words of the list: its rows are `{size, what}`, and a size has one space between its words.
const placeOf = (file) => file.split("\\").join("/").match(/(?:^|\/)tests\/(.+)$/)?.[1] ?? file.split(/[\\/]/).pop();
const tidy = (size) => size.replace(/ +/g, " ").replace(/^note /, "");
function listed(file, fault) {
  const rows = (known.files[placeOf(file)] ?? []).map((d) => [d.size, d.what]);
  const has = (size, is) => rows.some(([s, what]) => s === size && is(what));
  const point = /^scale (\S+) for a point, not (\S+)$/.exec(fault);
  if (point) return has("the sheet", (what) => what === `perPoint ${point[1]}, not ${point[2]}`);
  if (/^(?:unit|scale|foreign) /.test(fault)) return has("the sheet", (what) => what === fault);
  if (fault.startsWith("gone: ")) return has(tidy(fault.slice(6)), (what) => what === "only the page has it");
  const [, size, what] = /^(.* at -?\d+,-?\d+): (.*)$/.exec(fault) ?? [];
  if (!size) return false;
  if (what === "at another line") return has(tidy(size), (w) => /^(?:another line|a line, the page has none|no line, the page has one)$/.test(w));
  if (what.startsWith("tolerance ")) return has(tidy(size), (w) => w.startsWith("tolerance "));
  return has(tidy(size), (w) => w === what);
}

const sum = { pages: 0, same: 0, sizes: 0, faults: 0, told: 0, listed: 0 };
for (const file of files) {
  const bytes = readFileSync(file);
  for (let number = 1, pages = 1; number <= Math.min(pages, PAGES); number += 1) {
    const was = await old(bytes, number);
    pages = was.pages;
    const before = was.read();
    const after = await now(bytes, number);
    const [faults, told] = [[], []];
    if (after.state !== before.state) faults.push(`state ${after.state}, not ${before.state}`);
    if (!near(after.width, was.width, 0.5) || !near(after.height, was.height, 0.5)) faults.push(`a page of ${after.width} x ${after.height}, not ${was.width} x ${was.height}`);
    for (const f of ["unit", "turn", "foreign"]) if ((before[f] ?? null) !== (after[f] ?? null)) faults.push(`${f} ${after[f]}, not ${before[f]}`);
    if (before.scale.state !== after.scale.state) faults.push(`scale ${after.scale.state}, not ${before.scale.state}`);
    const [p, q] = [before.scale.perPoint, after.scale.perPoint];
    if (Boolean(p) !== Boolean(q) || (p && Math.abs(p / q - 1) > 0.002)) faults.push(`scale ${q} for a point, not ${p}`);
    const { seen, left } = pairs(before.sizes, after.sizes);
    for (const s of before.sizes) {
      const t = seen.get(s);
      if (!t) {
        faults.push(`gone: ${own(s)}`);
        continue;
      }
      const rows = number === 1 ? (known.files[placeOf(file)] ?? []).filter((d) => d.size === tidy(own(s))) : [];
      const proven = isProven(s, t, rows, truthOf(file));
      for (const what of other(s, t)) (proven && what.startsWith("no doubt, ") ? told : faults).push(`${own(s)}: ${what}`);
      // Another line is no other size, when it is asked about.
      if (!sameLine(s, t)) (t.look ? told : faults).push(`${own(s)}: at another line`);
      if ((t.words || null) !== (s.words || null)) (t.look ? told : faults).push(`${own(s)}: with the words ${t.words}, not ${s.words}`);
      if (t.look && !s.look) told.push(`${own(s)}: it asks now: ${t.hints.join(" ")}`);
    }
    for (const t of left) faults.push(`only the new one has: ${own(t)}`);
    // The list is about first pages.
    const onList = number === 1 ? faults.filter((what) => listed(file, what)) : [];
    for (const what of onList) faults.splice(faults.indexOf(what), 1);
    for (const what of onList) console.log(`listed: ${file}, page ${number}: ${what}`);
    sum.listed += onList.length;
    sum.pages += 1;
    sum.sizes += seen.size;
    sum.faults += faults.length;
    sum.told += told.length;
    if (!faults.length && !told.length && !onList.length) sum.same += 1;
    for (const what of faults) console.error(`${file}, page ${number}: ${what}`);
    for (const what of told) console.log(`told: ${file}, page ${number}: ${what}`);
  }
}
console.log(`${sum.pages} pages, ${sum.sizes} sizes, ${sum.same} pages the same; ${sum.told} only told, ${sum.listed} on the list, ${sum.faults} faults`);
process.exit(sum.faults ? 1 : 0);
