// The Rust reader (reader/, #166) finds on the first page of each PDF what the page's reader before #303 (old-reader/content.js on pdf.js)
// finds. Then the texts and lines of both go through the page's rules (read.js): the same sizes have to come out. That
// holds until read.js goes, which scans still need. Original code, no packages.
// One thing the page's reader cannot see: a circle that is drawn a little flatter than round (#598). A size at one stands in the list of
// sizes.mjs (reader/tests/differences.json) with the reason `flat`: its difference is printed and does not fail. No other passes.
// Usage: node web/tests/readers.mjs <built page> <example program "read" of reader/> [-v] <file.pdf or folder>...

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readList } from "./list.mjs";
import { oldReader } from "./pdf.mjs";

const verbose = process.argv.includes("-v");
const [dir, program, ...given] = process.argv.slice(2).filter((a) => a !== "-v");
const known = readList(fileURLToPath(new URL("../../reader/tests/differences.json", import.meta.url)));
const inFolder = (g) => readdirSync(g, { recursive: true }).filter((n) => n.endsWith(".pdf")).sort().map((n) => join(g, n));
const files = given.flatMap((g) => (statSync(g).isDirectory() ? inFolder(g) : [g]));
assert.ok(files.length, "no PDF is given");

const { readPage } = await import(pathToFileURL(resolve(dir, "read.js")).href);
const old = await oldReader(dir);
const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);

// What the Rust reader found, in the form of content.js. What it does not give yet is taken from there.
function byRust(file, from) {
  const run = spawnSync(resolve(program), [file], { encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, `${file}: ${run.stderr}`);
  const got = JSON.parse(run.stdout);
  const dashed = (pen) => Boolean(pen && pen.dash !== "none");
  const ends = (a) => [a.from, a.from + a.sweep].map((t) => [a.centre[0] + a.radius * Math.cos(t), a.centre[1] + a.radius * Math.sin(t)]);
  return {
    ...from,
    drawn: got.drawn_letters,
    texts: got.texts,
    lines: got.lines.map((l) => [l.a, l.b, dashed(l.pen)]),
    arcs: got.arcs.map(({ pen, ...a }) => ({ ...a, off: 0, ends: ends(a), dash: dashed(pen) })),
    fills: got.fills,
  };
}

// Pairs each of `a` with a different one of `b` that is the same; gives those without a partner.
function alone(a, b, same) {
  const left = new Set(b.keys());
  const out = [];
  for (const x of a) {
    const hit = [...left].find((i) => same(x, b[i]));
    if (hit === undefined) out.push(x);
    else left.delete(hit);
  }
  return [out, [...left].map((i) => b[i])];
}

const NEAR = 0.05; // points
const plain = (s) => s.replace(/\s+/g, "");
const SAME = {
  texts: (s, t) => plain(s.text) === plain(t.text) && away(s.at, t.at) < 0.5,
  lines: (s, t) => (away(s[0], t[0]) < NEAR && away(s[1], t[1]) < NEAR) || (away(s[0], t[1]) < NEAR && away(s[1], t[0]) < NEAR),
  arcs: (s, t) => away(s.centre, t.centre) < NEAR && Math.abs(s.radius - t.radius) < NEAR && Math.abs(s.sweep - t.sweep) < 0.02,
  fills: (s, t) => s.length === t.length && s.every((p, i) => away(p, t[i]) < NEAR),
  sizes: (s, t) => s === t,
};
// All sizes that the page proposes, each as one line of text, with what makes it doubtful.
const sizesOf = (got, sheet) => readPage(got, sheet).sizes.map((s) => JSON.stringify([s.kind, s.text, s.value, s.count, s.tolerance ?? null, s.words ?? null, Boolean(s.look), s.fits ?? null, s.points.map((p) => p.map(Math.round))]));
// The sizes at flat circles of this file, as the beginnings of such lines.
const placeOf = (file) => file.split("\\").join("/").match(/(?:^|\/)tests\/(.+)$/)?.[1];
function flatOf(file) {
  const names = (known.files[placeOf(file)] ?? []).filter((d) => d.why === "flat").map((d) => /^(\S+) (.*) at -?\d+,-?\d+$/.exec(d.size));
  return new Set(names.filter(Boolean).map(([, kind, text]) => JSON.stringify([kind, text]).slice(0, -1) + ","));
}
// The letters of a page without what stands between them: a text can be cut in another place, but none may be missing.
const letters = (texts) => [...texts.map((t) => plain(t.text)).join("")].sort().join("");

const sum = Object.fromEntries(Object.keys(SAME).map((k) => [k, [0, 0, 0, 0]]));
let failed = 0;
for (const file of files) {
  const { found, width, height } = await old(readFileSync(file));
  const js = { got: found, width, height };
  const rust = byRust(file, js.got);
  // Letters that are drawn: the Rust reader makes texts of them and takes their ink off the page (#492). The page's reader never did.
  if (rust.drawn) {
    console.log(`${file}: ${rust.drawn} texts from drawn letters, not compared`);
    continue;
  }
  const both = { ...js.got, sizes: sizesOf(js.got, js) };
  const other = { ...rust, sizes: sizesOf(rust, js) };
  for (const [name, same] of Object.entries(SAME)) {
    const [x, y] = alone(both[name], other[name], same);
    // The same size on both sides, and only its line is another one.
    const pairs = name === "sizes" ? [...flatOf(file)].map((own) => [x, y].map((all) => all.filter((s) => s.startsWith(own)))) : [];
    for (const [a, b] of pairs.filter((p) => p.every((found) => found.length === 1))) {
      const [[i], [j]] = [a, b];
      const [s, t] = [i, j].map((one) => JSON.stringify(JSON.parse(one).slice(0, 7)));
      if (s !== t) continue;
      x.splice(x.indexOf(i), 1);
      y.splice(y.indexOf(j), 1);
      console.log(`listed: ${file}: ${j}`);
    }
    [both[name].length, other[name].length, x.length, y.length].forEach((n, i) => { sum[name][i] += n; });
    if (verbose || name === "sizes") for (const [who, list] of [["page", x], ["Rust", y]]) for (const one of list.slice(0, 12)) console.error(`${file}, ${name}, only ${who}: ${typeof one === "string" ? one : JSON.stringify(one)}`);
    if (name === "sizes") failed += x.length + y.length;
  }
  if (letters(both.texts) !== letters(other.texts)) {
    failed += 1;
    console.error(`${file}: not the same letters`);
  }
  if (both.texts.some((t) => t.unsure) !== other.texts.some((t) => t.unsure)) {
    failed += 1;
    console.error(`${file}: a text is unsure for one of them only`);
  }
}
console.log("| | Page | Rust | only page | only Rust |\n|---|---|---|---|---|");
for (const [name, n] of Object.entries(sum)) console.log(`| ${name} | ${n.join(" | ")} |`);
console.log(`${files.length} files, ${failed} differences in sizes, letters or doubts`);
process.exit(failed ? 1 : 0);
