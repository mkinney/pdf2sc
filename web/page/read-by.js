// The box over the form of step 2 that says what a program has read (#6): the piece of the picture of a scan, how sure the
// program was, and what else it could be. Original code.

import { fromScan, isLost, isMeasured, NOT_NOW, ofMeasured } from "./judge.js";
import { doubtOf, pieceOf } from "./scan-page.js";
import { $, app } from "./work.js";

// Our own readers are "the page" for a person (#154); a work can also come from another program.
const who = ({ read_by: { name } }) => (name.startsWith("pdf2sc ") ? "The page" : `The program ${name}`);

function words(old, lost) {
  if (fromScan(old)) return doubtOf(old);
  if (isMeasured(old)) return ofMeasured(old);
  const read = `${who(old)} read ${old.text ?? "no number"} here`;
  if (lost) return `${read} when this work was made.`;
  const sure = old.confidence >= 0.9 ? "quite sure" : old.confidence >= 0.6 ? "fairly sure" : "not sure";
  return `${read}, and is ${sure} (${Math.round(100 * old.confidence)} %).`;
}

// What a program has read, how sure it was, and what else it could be. A press on another reading
// gives it to `take`. Of a size that is not found on this drawing now it says that, and not how sure the page was before (#54).
export function showDoubt(old, take) {
  const by = old?.read_by.who === "reader" && !old.confirmed;
  $("doubt").hidden = !by;
  if (!by) return;
  const lost = isLost(old, app.reading);
  const hints = app.reading?.hints.get(old.id) ?? (lost ? [`Look at it: ${NOT_NOW}.`] : []);
  $("doubt-piece").replaceChildren(...[pieceOf(old.id, true)].filter(Boolean));
  $("doubt-text").textContent = [words(old, lost), ...hints].join(" ");
  $("doubt-others").hidden = !old.other_readings.length;
  $("doubt-buttons").replaceChildren(...old.other_readings.map((text) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.onclick = () => take(text);
    return b;
  }));
}
