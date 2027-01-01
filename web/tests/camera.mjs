// A photo that holds a place is saved with the work, and the place is not in it (#36). The photos are made up
// here (photos.mjs). Usage: node web/tests/camera.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { png } from "./files.mjs";
import { sleep, test } from "./hands.mjs";
import * as more from "./made-more.mjs";
import * as photos from "./photos.mjs";

const j = JSON.stringify;
const [W, H] = [240, 160];
const OPEN = "The page cannot read the numbers in a picture";
const sha = (b) => createHash("sha256").update(b).digest("hex");

// White with a dark corner at the top left, so that one sees which way is up.
const corner = Buffer.alloc((W + 1) * H, 255);
for (let y = 0; y < H; y += 1) {
  corner[y * (W + 1)] = 0;
  if (y < 60) corner.fill(0, y * (W + 1), y * (W + 1) + 81);
}
const inPage = (h, type) => h.run(`(async () => {
  const c = new OffscreenCanvas(${W}, ${H}), x = c.getContext("2d");
  x.fillStyle = "#fff"; x.fillRect(0, 0, ${W}, ${H}); x.fillStyle = "#000"; x.fillRect(0, 0, 80, 60);
  return btoa(String.fromCharCode(...new Uint8Array(await (await c.convertToBlob({ type: ${j(type)}, quality: 0.9 })).arrayBuffer())));
})()`).then((b) => Buffer.from(b, "base64"));

// The picture as the browser shows it: [width, height, hash of all pixels].
const seen = (h, kind, b) => h.run(`(async () => {
  const bytes = Uint8Array.from(atob(${j(Buffer.from(b).toString("base64"))}), (c) => c.charCodeAt(0));
  const p = await createImageBitmap(new Blob([bytes], { type: "image/${kind}" }));
  const x = new OffscreenCanvas(p.width, p.height).getContext("2d");
  x.drawImage(p, 0, 0);
  const sum = new Uint8Array(await crypto.subtle.digest("SHA-256", x.getImageData(0, 0, p.width, p.height).data));
  return [p.width, p.height, sum.join()];
})()`);

// `dark`: the corner that has to be dark, where it is known how each browser turns this kind.
async function keeps(h, kind, name, photo, dark) {
  const before = await seen(h, kind, photo);
  const [w, hh] = before;
  await h.load();
  await h.choose(await h.file(name, photo));
  await h.says(OPEN);
  const colors = async () => {
    await sleep(500);
    const four = [];
    for (const at of [[20, 20], [w - 20, 20], [20, hh - 20], [w - 20, hh - 20]]) four.push((await h.color(at))[0] < 110 ? "dark" : "light");
    return four.join(" ");
  };
  const first = await colors();
  if (dark) assert.equal(first, dark, name);
  await h.click("to-3");
  const whole = await h.save(h.as(".pdf2sc-work.json"));
  await h.says("Your work is saved, with the picture in it.");
  const kept = Buffer.from(whole.picture, "base64");
  assert.ok(!kept.includes("PLACE") && !kept.includes("GPS"), `${name}: the place is in the saved work`);
  assert.deepEqual(await seen(h, kind, kept), before, `${name}: the same pixels, and the same way up`);
  // The person's own file is still found by its hash, and the picture inside has one of its own.
  assert.equal(whole.work.drawing.sha256, sha(photo));
  assert.equal(whole.picture_sha256, sha(kept));

  await h.load();
  await h.choose(join(h.out, h.as(".pdf2sc-work.json")));
  await h.says(OPEN);
  assert.equal(await colors(), first, `${name}: opened again`);
  await h.click("to-3");
  assert.deepEqual(await h.save(h.as(".pdf2sc-work.json")), whole, "saved again, it is the same");
  return whole;
}

await test("a JPEG that holds a place", {}, async (h) => {
  const jpeg = await inPage(h, "image/jpeg");
  // 6: the first row of the file is the right side of the picture. 3: it stands on its head.
  await keeps(h, "jpeg", "six.jpg", photos.jpeg(jpeg, 6), "light dark light light");
  const photo = photos.jpeg(jpeg, 3);
  const whole = await keeps(h, "jpeg", "three.jpg", photo, "light light light dark");

  // The sizes alone go with the person's own photo, without a question.
  await h.click("save-sizes");
  await h.downloaded(h.as());
  await h.load();
  await h.choose(join(h.out, h.as()), join(h.out, "three.jpg"));
  await h.says(OPEN);

  const open = async (change, message) => {
    const copy = structuredClone(whole);
    change(copy);
    await h.load();
    await h.choose(await h.file("changed.pdf2sc-work (1).json", j(copy)));
    await h.says(message);
  };
  await open((f) => { f.picture_sha256 = "0".repeat(64); }, "the picture in it is not the one that its marks were made on");
  await open((f) => { f.picture_sha256 = 7; }, "picture_sha256: has a form that is not allowed");
  // One that was saved before #36 still opens, and loses the place when it is saved again.
  await open((f) => {
    f.picture = photo.toString("base64");
    delete f.picture_sha256;
  }, OPEN);
  await h.click("to-3");
  // The browser has put a number into the name of the file. The name of the drawing is what stood before it.
  assert.deepEqual(await h.save("changed.pdf2sc-work.json"), whole);
});

await test("other photos that hold a place", {}, async (h) => {
  await keeps(h, "png", "six.png", photos.pngPhoto(png(W, H, corner), 6));
  await keeps(h, "webp", "six.webp", photos.webp(await inPage(h, "image/webp"), 6, W, H));
  await keeps(h, "avif", "lying.avif", photos.heif());
  assert.deepEqual((await seen(h, "avif", photos.heif())).slice(0, 2), [H, W], "the AVIF lies on its side");
});

await test("ordinary files of each kind look the same", {}, async (h) => {
  const { onlyPicture } = await import(pathToFileURL(resolve(process.argv[2], "only-picture.js")));
  const same = async (kind, b, name) => {
    const out = Buffer.from(onlyPicture(kind, new Uint8Array(b)));
    assert.ok(!out.includes("PLACE"), name);
    const before = await seen(h, kind, b);
    assert.deepEqual(await seen(h, kind, out), before, name);
    return before;
  };
  for (const how of more.BMPS) for (const notes of [false, true]) await same("bmp", more.bmp({ ...how, notes }), JSON.stringify({ ...how, notes }));
  for (const loose of [false, true]) {
    assert.deepEqual((await same("avif", more.heif("avif", more.phone("avif", loose), 3, { loose }), `tiles ${loose}`)).slice(0, 2), [160, 480]);
    await same("avif", more.heif("avif", more.clear("avif"), 1, { loose }), `clear ${loose}`);
    await same("avif", more.moving("avif", { loose }), `moving ${loose}`);
  }
  await keeps(h, "bmp", "notes.bmp", more.bmp({ notes: true }));
});

await test("a photo that cannot be cleaned", {}, async (h) => {
  await h.choose(await h.file("photo.jpg", photos.jpeg(await inPage(h, "image/jpeg"), 6)));
  await h.says(OPEN);
  // What is left has another size here, as if the page had lost something.
  await h.run(`{ const real = createImageBitmap; window.createImageBitmap = async (b) => real(b, 0, 0, 50, 50); }`);
  await h.click("to-3");
  await h.click("save-work");
  await h.says("Not saved. The page cannot leave out what the camera wrote into this picture. You can save only the sizes");
});
