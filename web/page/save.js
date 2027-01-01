// Step 3 (#2): what is still open, and the two files that the person can save. Original code.

import { beside } from "./beside.js";
import { largest } from "./filled-in.js";
import { isThickness } from "./thickness.js";
import { generalLine, isReference, notUsed } from "./general.js";
import { isOpen, scaleProblem, told } from "./judge.js";
import { left } from "./left.js";
import { newKey } from "./mark.js";
import { picture } from "./paint.js";
import { leftOut } from "./proposals.js";
import { savable } from "./savable.js";
import schemas from "./schema.js";
import { unitLine, why } from "./unit.js";
import { showTolerance, showValue } from "./values.js";
import { $, app, KINDS, say } from "./work.js";
import { pack } from "./with-picture.js";

let toSize = null; // opens a size in step 2 (app.js)
export const openSize = (id) => toSize(id);
let taken = null; // the lines that a press has just taken out of a work

export function download(blob, name) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

// The texts that are in no dimension are not in the file: said once more before it is saved.
const rest = () => {
  const n = leftOut().length;
  return n ? ` ${n} ${n === 1 ? "text" : "texts"} of the drawing ${n === 1 ? "is" : "are"} not taken as sizes and will not be in the file: they stand below the list in step 2.` : "";
};

// A confirmed size without a place on the drawing (#97): the plugin does not know where it belongs and builds no part. Only
// a round it can place itself, when a single one fits it. A size for reference is not built. The thickness has no
// place in one view, and must get none (#31, #189).
const placeless = (d) => !isThickness(d) && d.confirmed && !d.points.length && d.value !== null && ["length", "diameter", "radius"].includes(d.kind) && !isReference(d);
const lost = ({ kind }) => `It has no place on the drawing, so the part cannot be built from it${kind === "length" ? "" : `, unless a single ${kind === "radius" ? "round" : "circle"} there fits it`}`;

// The rules have looked at the sizes (for-part.js): when the part lacks something, that all are confirmed is not good news (#148).
export function lacksFor(part) {
  const all = $("summary");
  all.dataset.said ??= all.textContent;
  all.dataset.good ??= all.classList.contains("good");
  all.textContent = `${all.dataset.said}${part ? " But the part lacks something: read the line below." : ""}`;
  all.classList.toggle("good", all.dataset.good === "true" && !part);
}

function wayBack(d, i) {
  const b = document.createElement("button");
  Object.assign(b, { type: "button", textContent: `Mark the place of ${i + 1}`, onclick: () => toSize(d.id) });
  return b;
}

// A saved file is called after its drawing (#188), also when the name is not written into it: `stem` is that of a work with
// the picture in it, which was called so before. A system takes names of up to 255 bytes, and the browser needs some of them
// for itself: with a longer name it saves nothing, and does not tell the page.
const LONGEST = 120;
export function stem() {
  const name = app.file.stem || app.file.name.replace(/\.[^.]*$/, "");
  let [out, bytes] = ["", 0];
  for (const letter of name) {
    bytes += new TextEncoder().encode(letter).length;
    if (bytes > LONGEST) break;
    out += letter;
  }
  return out.trim() || "drawing";
}

// Whether the file holds the lines, as the box above it stands now (#54). `known`: the page has some that it can write.
function showLines(known) {
  $("lines-note").textContent = !known ? "This drawing has no lines that the page can write into the file (it is a picture, or holds too many, or some that are too far away or too wide), so the plugin for SolidCraft cannot build the part from it. It can still take over the sizes."
    : app.work.drawing.lines ? "The file holds the lines of your drawing: whoever gets it can see the part. The plugin for SolidCraft needs them to build it. Without them the file holds only the sizes and their places."
    : "The file does not hold the lines of your drawing, only the sizes and their places. So the plugin for SolidCraft cannot build the part from it. Tick this if it should: whoever gets the file can then see the part.";
}

export function showSave() {
  const { drawing, dimensions } = app.work;
  for (const old of ["said", "good"]) delete $("summary").dataset[old];
  const all = dimensions.map((d, i) => ({ d, i, found: told(d, drawing, app.reading), none: placeless(d) }));
  const open = all.filter(({ found }) => isOpen(found));
  const away = all.filter(({ none }) => none).length;
  const lacks = away ? ` ${away} confirmed ${away === 1 ? "size has" : "sizes have"} no place on the drawing: mark ${away === 1 ? "it" : "them"} before you build the part.` : "";
  const n = dimensions.length;
  const wrong = scaleProblem(drawing);
  const again = app.reading?.result.none === "again"; // turned, and not read yet (scan-again.js)
  $("summary").textContent = again ? `${left(app.work)}${n ? ` ${n} that you confirmed or marked ${n === 1 ? "stays" : "stay"}.` : ""}`
    : !n ? "You have not marked any dimension yet."
    : `${n} ${n === 1 ? "dimension" : "dimensions"}, ${open.length ? `${open.length} still open${away ? "." : ":"}` : away ? "all confirmed." : "none of them open."}${lacks}${drawing.scale ? "" : " The scale is not set, so the numbers are not checked against the drawing."}${wrong ? ` ${wrong}` : ""}${rest()}`;
  const { warning, check } = why(drawing, app.result);
  $("unit-saved").textContent = unitLine(drawing, largest(app.work), warning);
  $("unit-saved").classList.toggle("look", check);
  $("general-saved").textContent = `${generalLine(drawing, app.result)}${notUsed()}`;
  $("general-saved").classList.toggle("look", !["drawing", "person"].includes(drawing.general_tolerance?.from) && (Boolean(drawing.general_tolerance) || app.result?.general?.state !== "basic"));
  $("summary").classList.toggle("good", !again && n > 0 && !open.length && !away && Boolean(drawing.scale) && !wrong);
  $("open-list").replaceChildren(...all.filter(({ found, none }) => none || isOpen(found)).map(({ d, i, found, none }) => {
    const li = document.createElement("li");
    const what = [d.value === null ? "" : `${showValue(d)} ${showTolerance(d.tolerance)}`.trim(), beside(d)].filter(Boolean).join(", ");
    li.textContent = `${i + 1}. ${`${KINDS[d.kind]} ${what}`.trim()}: ${[...found.filter((f) => f.flag !== "corrected").map((f) => f.text), ...(none ? [lost(d)] : [])].join(". ")}`;
    if (none) li.append(". ", wayBack(d, i));
    return li;
  }));
  $("keep-name").checked = drawing.file_name !== null;
  const known = app.reading?.result.lines ?? drawing.lines;
  $("keep-lines").checked = drawing.lines !== null;
  $("keep-lines").disabled = !known;
  showLines(known);
  const held = drawing.kind !== "pdf"; // a picture goes into the file, a PDF stays beside it
  for (const id of ["together", "sizes"]) $(id).hidden = !held;
  $("alone").hidden = held;
}

// The work as {text, left} for a file (savable.js), or null when it cannot be saved: then the page has said why.
function ready() {
  for (const d of app.work.dimensions) d.key ??= newKey(); // from an older file, or from a program
  const { text, file, left, wrong } = savable(app.work, schemas);
  if (wrong) return void say(`Not saved, this is a mistake of the page: ${wrong}. Please report it.`, true);
  // Lines that no file can hold are of no use on the page either. A size that is not in the file stays here, and the
  // work then counts as not saved.
  if (!file.drawing.lines) app.work.drawing.lines = null;
  return { text, left };
}

const isSaved = (text) => Object.assign(app, { saved: text, untouched: null });

// What the page says after a file was saved: `all` when everything is in it.
function tell(left, all) {
  if (!left.length) return say(all);
  showSave();
  return say(`Saved, but not all of it. ${left.join(" ")} This is a mistake of the page, please report it.`, true);
}

function saveSizes() {
  const it = ready();
  if (!it) return;
  const { pasted } = app.file;
  if (!pasted || app.work.drawing.kind === "pdf") isSaved(it.text); // a pasted picture may be in no file yet; a PDF was pasted from its file
  download(new Blob([it.text], { type: "application/json" }), `${stem()}.pdf2sc.json`);
  tell(it.left, app.work.drawing.kind === "pdf" ? "Your work is saved. Keep the file together with your drawing."
    : `The sizes are saved, without the picture.${pasted ? " You pasted this picture: to go on later, save your work with the picture too." : ""}`);
}

async function saveWithPicture() {
  const { file, work } = app;
  const it = ready();
  if (!it) return;
  say("Saving...");
  try {
    download(await pack(it.text, file, work.drawing), `${stem()}.pdf2sc-work.json`);
    if (app.work !== work) return;
    isSaved(it.text);
    tell(it.left, "Your work is saved, with the picture in it. To go on later, drop this one file on the page.");
  } catch (e) {
    say(`Not saved. ${e.message} You can save only the sizes, and keep that file together with your picture.`, true);
  }
}

export function startSave(open) {
  toSize = open;
  $("keep-name").onchange = () => {
    app.work.drawing.file_name = $("keep-name").checked ? [...app.file.name].slice(0, 255).join("") : null;
  };
  $("keep-lines").onchange = () => {
    const { drawing } = app.work;
    if (drawing.lines) taken = { work: app.work, lines: drawing.lines };
    // A second press puts back what the drawing says, or else what the file held.
    drawing.lines = $("keep-lines").checked ? (app.reading?.result.lines ?? (taken?.work === app.work ? taken.lines : null)) : null;
    showLines(true); // the box can only be pressed when there are some
  };
  $("save-work").onclick = () => (app.work.drawing.kind === "pdf" ? saveSizes() : saveWithPicture());
  $("save-sizes").onclick = saveSizes;
  $("save-picture").onclick = async () => {
    say("Making the picture...");
    try {
      download(await picture(app.stage.page.bitmap, app.work, app.stage.places, app.stage.avoid, app.reading), `${stem()}-marked.png`);
      say("The picture is saved. It shows your drawing: share it only if you may.");
    } catch (e) {
      say(e.message, true);
    }
  };
}
