// What the reader assumed about the whole sheet, because no word on it says it (#303): the projection from a symbol, one of two units,
// or the one that alone fits the scale, a mark that is no hole, rows of a table without a circle, rounds that are not drawn quite round. It is in the work, so the rules, the
// plugin and the design say it too.
// Why so: docs/decisions/303-assumed-about-the-sheet.md. Original code.

function put(drawing, all) {
  if (all.length) drawing.assumed = all;
  else delete drawing.assumed;
}

// For a new work, or one that goes over to another drawing. The unit is filled in before. `doubt`: the entry that came along with a
// unit from another page (firstUnit in unit.js).
export function fillAssumed({ drawing }, result, doubt) {
  const own = (result?.assumed ?? []).filter(({ about }) => about !== "unit" || (drawing.unit_from === "drawing" && !doubt));
  put(drawing, doubt ? [doubt, ...own] : own);
}

// The entry about the unit, when there is one.
export const unitDoubt = ({ assumed }) => assumed?.find(({ about }) => about === "unit");

// The person has said it: then nothing is assumed about it any more.
export function chosen({ drawing }, about) {
  put(drawing, (drawing.assumed ?? []).filter((a) => a.about !== about));
}
