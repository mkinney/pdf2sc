// The pictures of the Workshop (#144), in headless Chrome: the cover, the web page, the plugin's words, the part, and the
// part with one size changed. The sheet is tests/drawings/15-shop-sheet.pdf, which shop.py there draws; the part and the
// words come from part.py. No picture shows SolidCraft's window, and none is made to look like it.
// Usage: node tools/workshop/pictures.mjs <built page> <out folder> <chrome> <folder of part.py>
// pdf.js (Mozilla, Apache-2.0) paints the sheet. Original code, no packages.

import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { open, serve } from "../../web/tests/chrome.mjs";
import { begin } from "../../web/tests/hands.mjs";

const [built, out, chrome, parts] = process.argv.slice(2);
const SHEET = fileURLToPath(new URL("../../tests/drawings/15-shop-sheet.pdf", import.meta.url));
const VIEWS = [0.095, 0.13, 0.595, 0.945]; // the views from above and from the front, as shares of the sheet
const SECTION = [0.545, 0.6]; // right of and below this is the third view
const [W, H] = [1200, 900]; // 4:3, as the cards of the Workshop
await mkdir(out, { recursive: true });
const words = JSON.parse(await readFile(join(parts, "words.json"), "utf8"));
const safe = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;");
const image = async (name, top) =>
  `<img style="padding-top:${top}px" src="data:image/png;base64,${(await readFile(join(parts, `${name}.png`))).toString("base64")}">`;

// The web page as a person sees it when the sheet was read.
const h = await begin("page", { width: 1000, height: 750, scale: 1.6 });
await h.choose(SHEET);
await h.says("The page has read this drawing");
await h.click("to-2");
await h.until(`!${h.id("step-2")}.hidden`);
await h.picture("page");
await h.quiet();
await h.end();
await copyFile(join(h.out, "page.png"), join(out, "workshop-page.png"));
await rm(h.out, { recursive: true });

const STYLE = `
* { box-sizing: border-box; margin: 0 }
body { width: ${W}px; height: ${H}px; overflow: hidden; font-family: Arial, "Liberation Sans", sans-serif; color: #16202c; background: #fff }
main { height: 100%; display: grid }
.two { grid-template-columns: 1fr 1fr }
h1 { font-size: 46px }
figure { position: relative; height: ${H}px; overflow: hidden }
figcaption { position: absolute; top: 30px; left: 0; right: 0; text-align: center; font-size: 46px; font-weight: bold }
.part { background: linear-gradient(#dfe8f3, #b9c9dc) }
img { display: block; width: 100%; height: 100%; object-fit: contain }
canvas { position: absolute; left: 14px; top: 120px }
.words { padding: 44px 54px; align-content: start; gap: 22px }
.words p { font-size: 27px; line-height: 1.38 }
.words .small { color: #4a5665; font-size: 24px }`;

const said = words.before.split(/ (?=Assumed: |Not built: |Tolerances\. |Press Build)/).filter((t) => /^(Will be built|Assumed|Not built): /.test(t));
assert.equal(said.length, 3, "what is built, what is assumed, what is left out");
const lines = said.map((t) => `<p>${safe(t).replace(/^[^:]+:/, "<b>$&</b>")}</p>`).join("");
const half = async (name, size) =>
  `<figure class="part"><figcaption style="font-size:38px">${safe(words.name)}<br>${size}</figcaption>${await image(name, 110)}</figure>`;
const CARDS = {
  cover: `<main class="two"><figure><figcaption>The drawing</figcaption><canvas id="sheet"></canvas></figure>
<figure class="part"><figcaption>The part</figcaption>${await image("part", 90)}</figure></main>`,
  words: `<main class="words"><h1>Before it builds, the plugin says:</h1>${lines}
<p class="small">The plugin's own words for the example drawing, set as text. This is no picture of SolidCraft's window.</p></main>`,
  part: `<main><figure class="part">${await image("corner", 0)}</figure></main>`,
  changed: `<main class="two">${await half("before", words.was)}${await half("after", words.now)}</main>`,
};

const PAINT = `const wrong = (e) => { document.title = "error: " + (e.reason ?? e.error ?? e.message); };
addEventListener("error", wrong);
addEventListener("unhandledrejection", wrong);
const pdfjs = await import("./pdf.min.mjs");
pdfjs.GlobalWorkerOptions.workerSrc = "pdf.worker.min.mjs";
const c = document.getElementById("sheet");
if (c) {
  const page = await (await pdfjs.getDocument({ url: "sheet.pdf" }).promise).getPage(1);
  const { width, height } = page.getViewport({ scale: 1 });
  const [left, top, right, bottom] = ${JSON.stringify(VIEWS)};
  c.width = c.parentElement.clientWidth - 28;
  const scale = c.width / ((right - left) * width);
  c.height = Math.round((bottom - top) * height * scale);
  const viewport = page.getViewport({ scale, offsetX: -left * width * scale, offsetY: -top * height * scale });
  await page.render({ canvas: c, viewport }).promise;
  // The section stands beside the front view and would be cut in two: it is left out.
  const [x, y] = ${JSON.stringify(SECTION)};
  const pen = c.getContext("2d");
  pen.fillStyle = "#fff";
  pen.fillRect((x - left) * width * scale, (y - top) * height * scale, c.width, c.height);
}
await Promise.all([...document.images].map((i) => i.decode()));
document.title = document.querySelector("main").scrollHeight > ${H} ? "too long" : "done";
`;

const folder = await mkdtemp(join(tmpdir(), "pdf2sc-cards-"));
for (const name of ["pdf.min.mjs", "pdf.worker.min.mjs"]) await copyFile(join(resolve(built), name), join(folder, name));
await copyFile(SHEET, join(folder, "sheet.pdf"));
await writeFile(join(folder, "paint.mjs"), PAINT);
const site = await serve(folder, []);
const page = await open(chrome, folder);
await page.send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
async function shot(name, body, file) {
  const html = `<!doctype html><meta charset="utf-8"><title>wait</title><style>${STYLE}</style>${body}<script type="module" src="paint.mjs"></script>`;
  await writeFile(join(folder, `${name}.html`), html);
  await page.send("Page.navigate", { url: `${site.url}${name}.html` });
  await page.until(`location.pathname.endsWith("/${name}.html") && !["wait", ""].includes(document.title)`, 15_000);
  assert.equal(await page.run("document.title"), "done", name);
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  await writeFile(join(out, file), Buffer.from(data, "base64"));
}
try {
  for (const [name, body] of Object.entries(CARDS)) await shot(name, body, `workshop-${name}.png`);
  // All of them as small as on a card, 400 pixels wide, for the person who looks at them.
  const names = ["cover", "page", "words", "part", "changed"];
  const small = await Promise.all(names.map(async (n) => `<img style="width:400px;height:300px;float:left" src="data:image/png;base64,${(await readFile(join(out, `workshop-${n}.png`))).toString("base64")}">`));
  await shot("at-400", `<main style="display:block">${small.join("")}</main>`, "at-400.png");
} finally {
  site.close();
  await page.close();
  await rm(folder, { recursive: true, force: true });
}
console.log(`written: page, ${Object.keys(CARDS).join(", ")}`);
