// What stands on the sheet and is in no size, for beside the button of the part (#189): who gets a part without a word about it
// thinks that the drawing says no more. Captions, names and zones are left away. The same rule as in asides.rs, idle.rs and speaks.rs of reader/src/sizes,
// which reads PDFs for the page too (#303); it stays here for scans, and until those rules hand over their list (#167). Original code.

import { WHY } from "./general.js";
import { isMonth } from "./read-unit.js";
import { readable, tidy } from "./read-words.js";

const LONG = 120; // letters of one text
const NAME = String.raw`(?:[A-Z]\. ?){1,3}[A-Z]+`;
const YEAR = String.raw`(?:[A-Z.]+ ){1,4}(?:19|20)\d\d`;
// They say nothing about the shape. What has another word or number stays: better one text too many than a lost one.
const IDLE = [
  /^(?:SECTION|VIEW|DETAIL|SCHNITT|ANSICHT|EINZELHEIT) [A-Z]{1,2}(?: ?- ?[A-Z]{1,2})?$/i,
  new RegExp(String.raw`^(?:DRAWN|DRN|CHECKED|CHKD|APPROVED|DESIGNED) BY:?(?: ${NAME})?$`, "i"),
  new RegExp(String.raw`^(?:DRAWN|DRN|DESIGNED) BY:? ${YEAR}$`, "i"),
  /^(?:NOTES? ?:?|REVISIONS?|REVISION HISTORY|REV\.?|DESCRIPTION|DATE|APPROVED|[A-Z][.)])$/i,
  /^(?:ALL )?DIMENSIONS?(?: ARE)? IN (?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?)\.?$/i,
];
const BY = new RegExp(String.raw`^BY:? (?:${NAME}|${YEAR})$`, "i"); // only in the title block: a note can go on with BY
const OF_SHEET = /^\d{4}[-./]\d{1,2}[-./]\d{1,2}$|^\d{1,2}[-./]\d{1,2}[-./]\d{4}$|^(?:(?:SHEET|PAGE|BLATT):? ?)?\d{1,3} (?:OF|VON) \d{1,3}$/i;
const SCALE = /\d+(?:\.\d+)? ?[:/] ?\d+(?:\.\d+)?|\b(?:FULL|HALF) (?:SIZE|SCALE)\b/i;
// The words around a scale, and the size of the sheet that it is for: DRAWING SCALE, @ A3. In front, the number of the note.
const OF_SCALE = /^\d{1,2}[.)] |\b(?:(?:DRAWING|PLOT|PRINT) )?(?:SCALE|SIZE)\b|(?:@|\b(?:AT|ON|FOR)\b)? ?\bA[0-4]\b/gi;
// Texts of one or two words that speak about the shape all the same (#186): how thick the plate is, and what is done to its edges.
const SPEAKS = [
  /\d ?(?:(?:MM|CM|IN|INCH(?:ES)?|THK|THICK|DICK|GA(?:UGE)?)\b|")|\b(?:THK|THICK(?:NESS)?|DICKE)\.? ?[:=]? ?\.?\d|\b(?:T ?=|PL) ?\.?\d/i,
  /\b(?:BREAK|DEBURR(?:ED|ING)?|BURRS?|EDGES|CORNERS|CHAMFER(?:S|ED)?|FILLETS?|THRU|ENTGRATE[NT]|GRATFREI|KANTEN|FASEN?)\b/i,
];
const HEAD = /^UNLESS OTHERWISE (?:SPECIFIED|NOTED|STATED) ?:?$/i; // of the general tolerance
const WHAT = { outside: "outside of the frame of the sheet", frame: "a tolerance frame", finish: "a surface sign", flag: "the number of a note", table: "in a table", letter: "in a circle" };
// The most important ones first.
const ORDER = ["tolerance", "note", "scale", "strange", "outside", "zone", "frame", "finish", "flag", "letter", "table", "title"];

const words = (text) => text.split(" ").length;
const speaks = (text) => SPEAKS.some((test) => test.test(text));
// STEEL, 12 THICK is a material and says more.
const saysMore = (text) => /[°Ø]/.test(text) || (/\d/.test(text) && words(text) > 2) || speaks(text);
const isIdle = (text) => IDLE.some((test) => test.test(text));

// Is it the value of a field of the title block, alone or behind its label: REV 3?
const isField = (text, title) => Object.values(title ?? {}).some(({ text: value }) => value && !saysMore(value) && text.endsWith(value) && !/\d/.test(text.slice(0, -value.length)));

function inTitle(text, { title, scale }) {
  if (OF_SHEET.test(text) || isMonth(text) || BY.test(text) || isField(text, title)) return false;
  const rest = scale.said ? text.replace(SCALE, " ").trim() : text; // what stands beside the scale is looked at alone
  // What speaks of the shape is looked for in all of it: 1/4" STEEL looks like a scale too.
  return /\d/.test(rest) || words(rest) > 2 || speaks(text);
}

// Does a text that names a scale say more than that and the name of a view: SCALE 1:1, ALL CHAMFERS 1 X 45°? The two numbers of a
// scale can also be texts of their own, and those say no more.
function besideScale(text) {
  if (!SCALE.test(text)) return false;
  const rest = tidy(text.replace(SCALE, " ").replace(OF_SCALE, " ").replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, ""));
  return rest !== "" && !isIdle(rest);
}

function counts({ why, text }, result) {
  // Where such a sheet ends was found out by a rule: what it left out is named, whatever it is.
  if (!text || !ORDER.includes(why) || (why !== "outside" && isIdle(text))) return false;
  const { general } = result;
  if (general?.state === "read" && (HEAD.test(text) || tidy(general.text).split("; ").some((t) => t === text || (why === "title" && t.endsWith(text))))) return false;
  if (general?.state === "basic" && text.length > 3 && tidy(`${general.basic}; ${general.text}`).includes(tidy(text))) return false;
  if (why === "zone") return text.length > 2;
  if (why === "scale") return besideScale(text);
  if (why === "letter") return /^\d+$/.test(text) && Number(text) > (result.plan ?? 0);
  return why !== "title" || inTitle(text, result);
}

const shown = (text) => readable(text.length > LONG ? `${text.slice(0, LONG)}...` : text);

// `result`: what the page read (read.js). `noted`: the note that the part went by, or a text that the rules name already. Returns the sentences for
// the person, each once.
export function unused(result, noted = null) {
  if (result?.state !== "read") return [];
  const { general, scale, lost = [] } = result;
  const open = general?.state === "doubt" ? general.doubts : [];
  const texts = result.others.filter(({ text }) => text !== noted).map(({ why, text }) => ({ why, text: tidy(text).trim() })).filter((o) => counts(o, result) && !open.some(({ text }) => tidy(text).endsWith(o.text)));
  texts.sort((a, b) => ORDER.indexOf(a.why) - ORDER.indexOf(b.why));
  return [...new Set([
    ...open.map(({ text, why }) => `General tolerance "${shown(text)}": ${WHY[why]}`),
    ...(scale.state === "differ" ? [`The title block says ${scale.said.text}, but the lengths of the drawing say another scale`] : []),
    ...lost,
    ...texts.map(({ why, text }) => `"${shown(text)}"${WHAT[why] ? ` (${WHAT[why]})` : ""}`),
  ])];
}

// For beside the question how thick the part is. `texts` speak of it: THK 12, 12 THICK, T = 12. `material`: each one with a number,
// since 12 PLATE says it too, and an S235 too much does no harm there.
export function ofThickness(result) {
  const texts = (result?.others ?? []).map(({ text }) => tidy(text).trim()).filter((t) => /\d/.test(t) && /THICK|THK|(?:^|[^A-Z])T ?= ?\d/i.test(t));
  const { text, others = [] } = result?.title?.material ?? {};
  const material = [text, ...others].filter((m) => m && /\d/.test(m) && !texts.some((t) => t.includes(m)));
  return { texts: [...new Set(texts.map(shown))], material: [...new Set(material.map(shown))] };
}
