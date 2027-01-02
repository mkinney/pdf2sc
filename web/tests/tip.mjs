// The one exception of decision 167 (#501): a Ø or R on a slanted leader may be sure where the page's reader before #303, which cannot
// follow such a leader, doubts it. Only when all of this is true: each of its lines in reader/tests/differences.json has the reason
// `tip`; "Not joined" is all that the old reader doubts; and what was made with the drawing, and by no reader, has this kind and value at
// this place, with the arrow at the round that the library took. sizes.mjs and same.mjs ask here. Original code, no packages.

import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";

const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const near = (a, b) => typeof a === "number" && typeof b === "number" && Math.abs(a - b) < 1e-9 * Math.max(1, Math.abs(a));
export const HARMLESS = /^(?:THRU(?: ALL)?|counterbore|countersink)$/i;
const TEXT = 2; // points between the middle of the text and the place in the truth
const ROUND = 1; // points between the round and the arrow in the truth

// The sizes that were written down when the drawing was made, in a file beside it: {kind, value, at, and `tips` or `circle`}. tests/draftforge
// has them from its data set (tools/draftforge/places.py), tests/drawings from its generator. Without such a file there are none.
export function truthOf(file) {
  for (const name of ["sizes.json", "truth.json"]) {
    const path = join(dirname(file), name);
    const sizes = existsSync(path) && JSON.parse(readFileSync(path, "utf8"))[basename(file, ".pdf")]?.sizes;
    if (sizes) return sizes;
  }
  return [];
}

// The circle through three points, or null.
function roundOf(points) {
  if (points.length !== 3) return null;
  const [[ax, ay], [bx, by], [cx, cy]] = points;
  const d = 2 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
  if (Math.abs(d) < 1e-6) return null;
  const [a, b, c] = points.map(([x, y]) => x * x + y * y);
  const centre = [(a * (by - cy) + b * (cy - ay) + c * (ay - by)) / d, (a * (cx - bx) + b * (ax - cx) + c * (bx - ax)) / d];
  return { centre, radius: away(centre, points[0]) };
}

// `before`: the size of the old reader; `now`: that of the library; `rows`: the lines of the list for this size; `truth`: of truthOf.
export function isByTip(before, now, rows, truth) {
  if (!rows.length || !rows.every((row) => row.why === "tip")) return false;
  const words = (before.words ?? "").split(", ").filter(Boolean);
  const only = before.hints.length === 1 && before.hints[0] === "Not joined to a line of the drawing." && !before.points.length
    && !before.others.length && !before.reference && words.every((w) => HARMLESS.test(w));
  const round = roundOf(now.points);
  if (!only || !round || !["diameter", "radius"].includes(now.kind) || now.kind !== before.kind || !near(now.value, before.value)) return false;
  const here = truth.filter((t) => t.at && away(t.at, now.at) < TEXT);
  if (here.length !== 1 || here[0].kind !== now.kind || !near(here[0].value, now.value)) return false;
  const { tips, circle } = here[0];
  if (circle) return away(circle, round.centre) < ROUND && Math.abs(circle[2] - round.radius) < ROUND;
  return tips?.length === 1 && Math.abs(away(tips[0], round.centre) - round.radius) < ROUND;
}
