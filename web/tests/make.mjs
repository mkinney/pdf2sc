// Save for SolidCraft (#189), as somebody who sees the page for the first time: drop the drawing, answer what is missing, save.
// Each press is counted, with a mouse at 1440 and a finger at 390. tools/roundtrip/test_saved.py opens the saved files in
// SolidCraft. Usage: node web/tests/make.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pdf } from "./files.mjs";
import { fits, test } from "./hands.mjs";
import { drawing, person, PHONE, root, settled, visible, WIDE } from "./part.mjs";

// `answers`: [part of the question, what is typed, or {press: part of the button}].
async function way(h, file, answers, measures, finger = false) {
  const p = person(h, finger);
  const look = async (name) => {
    await fits(h, name);
    await h.picture(name);
  };
  await h.choose(file);
  let now = await settled(h);
  assert.equal(await visible(h, "step-1"), false, "the steps by hand are closed");
  await look("1-opened");
  for (const [i, [words, answer]] of answers.entries()) {
    assert.ok(now.includes(words), `question ${i + 1}: ${now}`);
    if (typeof answer === "string") {
      await p.press("#make-value");
      await p.type(answer);
      await h.key("Enter");
    } else {
      const n = await h.run(`[...document.querySelectorAll("#make-choices button")].findIndex((b) => b.textContent.includes(${JSON.stringify(answer.press)}))`);
      assert.ok(n >= 0, answer.press);
      await p.press(`#make-choices button:nth-child(${n + 1})`);
    }
    now = await settled(h, now);
    await look(`2-after-answer-${i + 1}`);
  }
  assert.equal(now, "can");
  assert.equal(await h.text("make-said"), `The part: ${measures}`);
  await p.press("#make-save");
  const name = file.split("/").at(-1).replace(/\.(pdf|png)$/, ".sc");
  const saved = await h.downloaded(name);
  assert.equal(saved.subarray(0, 2).toString(), "PK");
  await h.until(`${h.id("make-done")}.checkVisibility()`);
  await look("3-saved");
  assert.equal(await h.text("make-name"), name);
  assert.equal(await h.run("(() => { const e = new Event('beforeunload', { cancelable: true }); dispatchEvent(e); return e.defaultPrevented; })()"), false, "the page can be closed");
  // The drawing as it is in the file, for who looks at the pictures.
  const png = saved.indexOf(Buffer.from([0x89, 0x50, 0x4e, 0x47]));
  await writeFile(join(h.out, "4-in-the-file.png"), saved.subarray(png, saved.indexOf("IEND", png) + 8));
  await writeFile(join(h.out, "way.json"), JSON.stringify({ name, measures, presses: p.presses, typed: p.typed }));
  console.log(`${name}: ${p.presses} presses and ${p.typed} numbers after the drawing is open`);
  return p;
}

// What no text gives is measured from the lines, and named (#201).
const PLATE = [["How thick is the part?", "10"]];

await test("a plate at 1440", WIDE, (h) => way(h, drawing("01-plate"), PLATE, "130 x 80 x 10 mm"));
await test("a plate at 390", PHONE, (h) => way(h, drawing("01-plate"), PLATE, "130 x 80 x 10 mm", true));
await test("a bracket at 1440", WIDE, (h) => way(h, drawing("02-bracket"), [], "6 x 4.5 x 2 in"));
await test("a bracket at 390", PHONE, (h) => way(h, drawing("02-bracket"), [], "6 x 4.5 x 2 in", true));
await test("a shop sheet at 1440", WIDE, (h) => way(h, drawing("15-shop-sheet"), [], "5 x 1.75 x 3 in"));
await test("a shop sheet at 390", PHONE, (h) => way(h, drawing("15-shop-sheet"), [], "5 x 1.75 x 3 in", true));

// Sheets that need no answer (plugin/importer/ci/sheets.py), and a ring that needs one when a note speaks of a depth.
async function made(h, name, measures, answers = [], by = "sheets") {
  const done = spawnSync("python3", ["-I", root(`plugin/importer/ci/${by}.py`), h.out], { encoding: "utf8" });
  assert.equal(done.status, 0, done.stderr);
  const { presses } = await way(h, join(h.out, `${name}.pdf`), answers, measures);
  assert.equal(presses, 1 + answers.length, "drop, look, save");
}
await test("the made plate", WIDE, (h) => made(h, "plate", "100 x 60 x 8 mm"));
await test("the made angle bar", WIDE, (h) => made(h, "bar", "80 x 40 x 20 mm"));
await test("the made block", WIDE, (h) => made(h, "block", "90 x 30 x 40 mm"));
await test("the made tapped_block", WIDE, (h) => made(h, "tapped_block", "90 x 30 x 40 mm"));
await test("the made pin", WIDE, (h) => made(h, "pin", "90 x 30 x 30 mm"));
await test("the made bush", WIDE, (h) => made(h, "bush", "50 x 40 x 40 mm"));
await test("the made post", WIDE, (h) => made(h, "post", "30 x 60 x 30 mm", [["Is this one round part?", { press: "Yes" }]]));
await test("the made cover", WIDE, (h) => made(h, "cover", "80 x 40 x 15 mm"));
// The full lines of the bracket say how its views stand. The boss of the cover is hidden, so without the word it is asked.
await test("the made cover without its projection", WIDE, async (h) => {
  assert.equal(spawnSync("python3", ["-I", root("plugin/importer/ci/sheets.py"), h.out]).status, 0);
  const named = await readFile(join(h.out, "cover.pdf"), "latin1");
  assert.ok(named.includes("THIRD ANGLE"));
  await writeFile(join(h.out, "unnamed.pdf"), named.replaceAll("THIRD ANGLE", "SEE THE LAW"), "latin1");
  await way(h, join(h.out, "unnamed.pdf"), [["How do the views stand", { press: "third angle" }]], "80 x 40 x 15 mm");
});
await test("the made ring", WIDE, (h) => made(h, "ring", "8 x 60 x 60 mm", [], "only_end"));
// One view with a bevel, its angle and a word as outlines: the thickness is the one question (#148).
await test("the made bevel", WIDE, (h) => made(h, "bevel", "100 x 60 x 3 mm", [["How thick is the part?", "3"]], "bevel"));
// The note stands by itself, at the size of the outside, in a comment of the file, and in the title block.
// Each in a line of its own: all.mjs finds the tests by how their lines begin.
const asked = (h, name, says) => made(h, name, "8 x 60 x 60 mm", [[`go through? The page found no size or word that says it. But on the drawing stands "${says}".`, { press: "Yes" }]], "only_end");
await test("the made ring-noted", WIDE, (h) => asked(h, "ring-noted", "BORE DEPTH 5"));
await test("the made ring-outside", WIDE, (h) => asked(h, "ring-outside", "BLIND"));
await test("the made ring-comment", WIDE, (h) => asked(h, "ring-comment", "12 DEEP"));
await test("the made ring-title", WIDE, (h) => asked(h, "ring-title", "BLIND RING"));

// A clean picture of the screen, with each size in two units (tests/shots, #163): dropped, and there is the part. Nothing is
// asked, the steps by hand stay closed, and each size is read as it stands there, no more and no fewer.
async function shot(h, name, measures) {
  const truth = JSON.parse(await readFile(root("tests/shots/truth.json"), "utf8"))[name.replace(/-\d+$/, "")];
  const { presses } = await way(h, root(`tests/shots/${name}.png`), [], measures);
  assert.equal(presses, 1, "drop, save");
  assert.equal(await h.run(`${h.id("way")}.open || ${h.id("all-steps")}.open`), false, "neither which way is up nor the steps");
  const engine = (await readFile(join(h.dir, "app.js"), "utf8")).match(/work\.js(\?v=[\w.-]+)?/)[0];
  const read = await h.run(`import(new URL("${engine}", location.href).href).then(({ app }) => app.result.sizes.map((s) => [s.kind, s.value, s.count ?? 1].join(" ")).sort())`);
  assert.deepEqual(read, truth.sizes.map((s) => [s.kind, s.value, s.count].join(" ")).sort());
}
await test("the picture shelf-bracket-100", WIDE, (h) => shot(h, "shelf-bracket-100", "60 x 50 x 40 mm"));
await test("the picture shelf-bracket-150", WIDE, (h) => shot(h, "shelf-bracket-150", "60 x 50 x 40 mm"));
await test("the picture shelf-bracket-200", WIDE, (h) => shot(h, "shelf-bracket-200", "60 x 50 x 40 mm"));
await test("the picture hinge-block-100", WIDE, (h) => shot(h, "hinge-block-100", "70 x 45 x 24 mm"));
await test("the picture hinge-block-150", WIDE, (h) => shot(h, "hinge-block-150", "70 x 45 x 24 mm"));
await test("the picture hinge-block-200", WIDE, (h) => shot(h, "hinge-block-200", "70 x 45 x 24 mm"));
await test("the picture drill-guide-100", WIDE, (h) => shot(h, "drill-guide-100", "60 x 30 x 40 mm"));
await test("the picture drill-guide-150", WIDE, (h) => shot(h, "drill-guide-150", "60 x 30 x 40 mm"));
await test("the picture drill-guide-200", WIDE, (h) => shot(h, "drill-guide-200", "60 x 30 x 40 mm"));

// A size is missing. The page assumes it like the importer, or something on the sheet speaks against that (#201).
async function assumed(h, name) {
  const done = spawnSync("python3", ["-I", root("plugin/importer/ci/assumed.py"), h.out], { encoding: "utf8" });
  assert.equal(done.status, 0, done.stderr);
  const { [name]: volume } = JSON.parse(await readFile(join(h.out, "truth.json"), "utf8"));
  await h.choose(join(h.out, `${name}.pdf`));
  const now = await settled(h);
  assert.equal(now === "can", volume !== null, now);
  const says = { equal: /It was taken for all of them/, middle: /It is drawn in the middle of its view, and was put there/, measured: /The lines measure 30 .*and 30 mm was taken/ };
  if (volume) assert.match(await h.text(name === "measured" ? "make" : "make-sizes"), says[name]);
}
await test("assumed: equal rounds", WIDE, (h) => assumed(h, "equal"));
await test("assumed: not when the size counts one", WIDE, (h) => assumed(h, "equal-once"));
await test("assumed: not when a count of one stands beside it", WIDE, (h) => assumed(h, "equal-once-beside"));
await test("assumed: not when another size there was not read", WIDE, (h) => assumed(h, "equal-unread"));
await test("assumed: not when the scale is none", WIDE, (h) => assumed(h, "equal-scale-none"));
await test("assumed: the middle", WIDE, (h) => assumed(h, "middle"));
await test("assumed: not when a length has no line", WIDE, (h) => assumed(h, "middle-no-line"));
await test("assumed: what the lines measure", WIDE, (h) => assumed(h, "measured"));
await test("assumed: nothing is measured when a length has no line", WIDE, (h) => assumed(h, "measured-no-line"));
await test("assumed: not on a sheet that is not to be scaled", WIDE, (h) => assumed(h, "middle-not-scaled"));

// The way before there was a button for the part: the same sheet, up to the file for the plugin.
await test("a shop sheet by the longer way", WIDE, async (h) => {
  const p = person(h, false);
  await h.choose(drawing("15-shop-sheet"));
  await settled(h);
  await p.press("#all-steps > summary");
  p.presses = 0; // there was nothing to open before
  if (await visible(h, "to-2")) await p.press("#to-2");
  await p.press("#confirm-all");
  await p.press("#ask-yes");
  await h.says("sizes confirmed");
  for (let i = 0; i < 60 && await visible(h, "dimension"); i += 1) {
    await p.press("#add");
    await h.still();
  }
  await p.press("#to-3");
  await h.until(`!/^(Looking|$)/.test(${h.id("for-part")}.textContent)`);
  await p.press("#save-work");
  await h.downloaded(h.as());
  console.log(`the shop sheet by the longer way: ${p.presses} presses on the page, and then the plugin`);
});

await test("what else a person can answer", WIDE, async (h) => {
  const p = person(h, false);
  assert.equal(spawnSync("python3", ["-I", root("web/tests/no_scale.py"), h.out]).status, 0);
  await h.choose(join(h.out, "no-scale-plate.pdf"));
  let now = await settled(h);
  await p.press("#make-value");
  await p.type("0");
  await h.key("Enter");
  await h.until(`${h.id("make-error")}.textContent === "The value must be more than 0."`);
  await h.type("make-value", "10");
  await h.key("Enter");
  now = await settled(h, now);
  await p.press("#make-choices button:last-child");
  now = await settled(h, now);
  assert.match(now, /^How far is the marked place from the/, "who says no is asked where it is");
  await h.picture("place");
  // A number that the lines contradict is not taken; the right ones make the part.
  await p.press("#make-value");
  await p.type("23");
  await h.key("Enter");
  assert.equal(await h.text("make-error"), "The lines of the drawing say something else than 23. Check your number.");
  for (const right of ["65", "40", "15"]) {
    await h.type("make-value", right);
    await h.key("Enter");
    now = await settled(h, now);
    if (right !== "65") continue;
    // Not more than three questions in a row (asked.mjs).
    await p.press("#make-choices button");
    now = await settled(h, now);
  }
  assert.equal(now, "can");
  assert.equal(await h.text("make-said"), "The part: 130 x 80 x 10 mm");
  assert.deepEqual((await readdir(h.out)).filter((n) => n.endsWith(".sc")), []);
});

await test("a size is a press away", WIDE, async (h) => {
  await h.choose(drawing("02-bracket"));
  await settled(h);
  assert.equal(await visible(h, "all-steps") && await visible(h, "step-2"), false);
  await h.press([180, 462]); // on the line of 6.000
  await h.until(`${h.id("dimension")}.checkVisibility()`);
  assert.equal(await h.run(`${h.id("value")}.value`), "6.000");
  await h.picture("size");
});

await test("a size that does not fit makes no part", WIDE, async (h) => {
  assert.equal(spawnSync("python3", ["-I", root("plugin/importer/ci/sheets.py"), h.out]).status, 0);
  await h.choose(join(h.out, "bar.pdf"));
  assert.equal(await settled(h), "can");
  await h.click("to-2");
  const change = async (from, to) => {
    await h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.querySelector(".v").textContent === "${from} mm").click()`);
    await h.type("value", to);
    await h.click("add");
  };
  await change(20, 25);
  await h.until(`${h.id("make-said")}.textContent.startsWith("No part can be made")`);
  // The same button saves what is there, and the name of the file says that it is no part (#201).
  assert.match(await h.text("make-instead"), /^You can save the 2 views as sketches in true size and the \d+ sizes, .* It is no finished part/);
  // What the report in SolidCraft says of the sketches stands here before the save (#359).
  const told = await h.run(`[...document.querySelectorAll("#make-told-list summary")].map((s) => s.textContent)`);
  for (const row of ["View 2 has no dimension: it stays when a size is changed", "25 mm is only in Parameters: it has no place in a sketch"]) assert.ok(told.includes(row), `${row}: ${told}`);
  assert.ok(await visible(h, "make-told"));
  // How the views were taken is said first (#360).
  assert.ok(told.includes("The 2 views were taken as those of one part"), `${told}`);
  assert.equal(await h.text("make-told-above"), "How the views were taken. In the sketches, a size that you change moves the outline, but not everywhere:");
  await fits(h, "does-not-fit");
  await h.click("make-save");
  const saved = await h.downloaded("NOT A FINISHED PART bar.sc");
  assert.equal(saved.subarray(0, 2).toString(), "PK");
  await h.until(`${h.id("make-done")}.checkVisibility()`);
  assert.equal(await visible(h, "make-hidden"), false);
  await h.picture("does-not-fit");
  await change(25, 20);
  await h.until(`${h.id("make-said")}.textContent === "The part: 80 x 40 x 20 mm"`);
  assert.equal(await h.text("make-instead"), "");
  assert.equal(await visible(h, "make-told"), false);
});

await test("an unknown unit is the first question", WIDE, async (h) => {
  await h.choose(drawing("11-no-scale"));
  const now = await settled(h);
  assert.match(now, /^Are the sizes in millimeters or in inches\?/);
  assert.equal(await visible(h, "make-unused"), false, "the unit comes first");
  await h.picture("unit");
  await h.run(`document.querySelector("#make-choices button").click()`);
  assert.match(await settled(h, now), /^How thick is the part\?/);
  assert.equal(await h.text("make-label"), "Thickness in millimeters");
  assert.match(await h.run(`${h.id("make-unused")}.innerText`), /"3 SIDES"/);
});

// Two views that are not in line, so they make no part, with a page for each of `words`. All sizes agree with their lines, in
// each unit.
function twoViews(...words) {
  const across = (x, y, long) => `BT /F1 10 Tf ${x + long / 2 - 8} ${y + 3} Td (${long}) Tj ET 0.5 w ${x} ${y} m ${x + long} ${y} l S ${x} ${y} m ${x + 9} ${y + 1.5} l ${x + 9} ${y - 1.5} l f ${x + long} ${y} m ${x + long - 9} ${y + 1.5} l ${x + long - 9} ${y - 1.5} l f`;
  const up = (x, y, long) => `BT /F1 10 Tf 0 1 -1 0 ${x - 3} ${y + long / 2 - 8} Tm (${long}) Tj ET 0.5 w ${x} ${y} m ${x} ${y + long} l S ${x} ${y} m ${x + 1.5} ${y + 9} l ${x - 1.5} ${y + 9} l f ${x} ${y + long} m ${x + 1.5} ${y + long - 9} l ${x - 1.5} ${y + long - 9} l f`;
  const view = (x, y, wide, high) => `1.4 w ${x} ${y} ${wide} ${high} re S ${across(x, y - 30, wide)} ${up(x - 30, y, high)}`;
  const content = (say) => Buffer.from(`${view(80, 80, 200, 100)} ${view(400, 250, 120, 80)} BT /F1 8 Tf 350 30 Td (${say}) Tj ET`);
  const page = (i) => `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents ${5 + 2 * i} 0 R /Resources << /Font << /F1 3 0 R >> >> >>`;
  return pdf([
    "<< /Type /Catalog /Pages 2 0 R >>",
    `<< /Type /Pages /Kids [${words.map((_, i) => `${4 + 2 * i} 0 R`).join(" ")}] /Count ${words.length} >>`,
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ...words.flatMap((say, i) => [page(i), ["", content(say)]]),
  ]);
}
const pressUnit = (h, unit) => h.run(`document.querySelector('[name="unit"][value="${unit}"]').click()`);
// The page says how sure the two sketches are, and the saved file says the same in their names.
async function sketches(h, sure) {
  const marked = " The scale of the sketches is not sure: they are marked \"check this:\".";
  const said = `(${h.id("make-instead")}.textContent.startsWith("You can save the 2 views as sketches") && ${h.id("make-instead")}.textContent.endsWith(${JSON.stringify(marked)}) === ${!sure})`;
  // One of the two could be a flat plate, so that is asked first. Here it is none.
  const plate = `(!${h.id("make-ask")}.hidden && ${h.id("make-question")}.textContent.startsWith("Is this one flat plate"))`;
  await h.until(`${said} || ${plate}`);
  if (await h.run(plate)) await h.run(`document.querySelector("#make-choices button:last-child").click()`);
  await h.until(said);
  const name = `NOT A FINISHED PART ${h.stem}.sc`;
  await rm(join(h.out, name), { force: true });
  await h.click("make-save");
  const saved = (await h.downloaded(name)).toString("latin1");
  // They are not in line and each has all of its sizes, so they are of two parts (#360).
  const names = [1, 2].map((n) => (sure ? `"Part ${n}, view ${n} (no part)"` : `"?? check this: size of part ${n}, view ${n} (no part)"`));
  assert.deepEqual(names.map((n) => saved.includes(n)), [true, true]);
  assert.equal(saved.includes('"?? check this: size of part'), !sure);
}

await test("sketches in a unit that the drawing does not have", WIDE, async (h) => {
  await h.choose(await h.file("cm.pdf", twoViews("DIMENSIONS IN CENTIMETERS")));
  const now = await settled(h);
  assert.match(now, /^Are the sizes in millimeters or in inches\?/);
  await h.run(`document.querySelector("#make-choices button").click()`);
  assert.match(await settled(h, now), /^Is this one flat plate/);
  await sketches(h, false);
  assert.match(await settled(h), /^No part can be made/);
  await h.picture("centimeters");
});

async function otherUnit(h, own, other, words) {
  await h.choose(await h.file("sheet.pdf", twoViews(`DIMENSIONS IN ${words}`)));
  await settled(h);
  await sketches(h, true);
  await pressUnit(h, other);
  await sketches(h, false);
  await pressUnit(h, own);
  await sketches(h, true);
}
await test("sketches of a sheet in mm with inches chosen", WIDE, (h) => otherUnit(h, "mm", "inch", "MILLIMETERS"));
await test("sketches of a sheet in inches with mm chosen", WIDE, (h) => otherUnit(h, "inch", "mm", "INCHES"));

await test("sketches in the unit of another page", WIDE, async (h) => {
  await h.choose(await h.file("pages.pdf", twoViews("DIMENSIONS IN MILLIMETERS", "DIMENSIONS IN INCHES")));
  await settled(h);
  await pressUnit(h, "mm"); // the person says what the first page says too
  await sketches(h, true);
  await h.run(`{ const e = ${h.id("page")}; e.value = "2"; e.dispatchEvent(new Event("change")); }`);
  await h.until(`${h.id("ask")}.open || ${h.id("page")}.value === "2"`);
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  await h.until(`${h.id("page")}.value === "2" && !${h.id("view")}.inert`);
  await sketches(h, false);
  await pressUnit(h, "inch");
  await sketches(h, true);
});

await test("sketches of a sheet that names both units", WIDE, async (h) => {
  await h.choose(await h.file("both.pdf", twoViews("DIMENSIONS IN MM   TOLERANCES IN INCHES")));
  const now = await settled(h);
  await h.run(`document.querySelector("#make-choices button").click()`);
  await settled(h, now);
  await sketches(h, false);
});

// The unit is changed in step 1 after the thickness was typed: the part stays as thick as the person said (#206).
await test("a typed thickness and then another unit", WIDE, async (h) => {
  await h.choose(drawing("01-plate"));
  const now = await settled(h);
  const p = person(h, false);
  await p.press("#make-value");
  await p.type("10");
  await h.key("Enter");
  await settled(h, now);
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  await h.run(`document.querySelector('[name="unit"][value="inch"]').click()`);
  await h.says("The drawing is in inches. Your numbers are the same as before. The thickness that you typed is as thick as before: 0.3937008 inch.");
  await h.picture("unit-after-thickness");
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.says("The thickness that you typed is as thick as before: 10 mm.");
});

await test("a picture has the steps by hand", WIDE, async (h) => {
  await h.choose(root("tests/public/v-jaw.png"));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  assert.equal(await visible(h, "make"), false);
  assert.equal(await visible(h, "step-1"), true);
  // Letters of its title block look like digits: a digit alone at no line is no size.
  const values = await h.run(`[...document.querySelectorAll("#list .row .v")].map((e) => e.textContent.trim())`);
  assert.ok(values.length >= 11 && values.every((v) => !/^\d( mm|°)?$/.test(v) && v !== "?"), values.join());
});
