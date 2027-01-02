// The list of the differences between the page's reader and the library, each with its reason: reader/tests/differences.json. The sheets
// whose letters are all drawn (#492) have their list beside it, differences-drawn.json: the page's rules find no text in them, so each
// size of them is a difference. Original code, no packages.

import { existsSync, readFileSync, writeFileSync } from "node:fs";

const DRAWN = "drawn-letters";
const besides = (path) => path.replace(/\.json$/, "-drawn.json");
const read = (path) => (existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : { reasons: {}, files: {} });

/** Both lists as one. */
export function readList(path) {
  const [one, drawn] = [read(path), read(besides(path))];
  return { reasons: { ...one.reasons, ...drawn.reasons }, files: { ...one.files, ...drawn.files } };
}

function writeOne(path, reasons, files) {
  const rows = files.map(([file, list]) => `    ${JSON.stringify(file)}: [\n${list.map((d) => `      ${JSON.stringify(d)}`).join(",\n")}\n    ]`);
  const why = reasons.map(([name, text]) => `    ${JSON.stringify(name)}: ${JSON.stringify(text)}`);
  writeFileSync(path, `{\n  "reasons": {\n${why.join(",\n")}\n  },\n  "files": {\n${rows.join(",\n")}\n  }\n}\n`);
}

/** Writes them, each sheet into the list where it belongs. */
export function writeList(path, { reasons, files }) {
  const isDrawn = ([, list]) => list.every((d) => d.why === DRAWN);
  const [all, why] = [Object.entries(files), Object.entries(reasons)];
  const [drawn, others] = [all.filter(isDrawn), all.filter((file) => !isDrawn(file))];
  const hasBoth = others.some(([, list]) => list.some((d) => d.why === DRAWN));
  writeOne(path, why.filter(([name]) => name !== DRAWN || hasBoth), others);
  if (drawn.length) writeOne(besides(path), why.filter(([name]) => name === DRAWN), drawn);
}
