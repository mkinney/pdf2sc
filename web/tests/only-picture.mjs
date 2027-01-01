// What stays of a picture's file when it goes into the saved work (#36): the picture and which way is up, and
// nothing that a camera wrote. Without a browser; camera.mjs does the same with one.
// Usage: node web/tests/only-picture.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chunk, png } from "./files.mjs";
import * as more from "./made-more.mjs";
import { AVIF, bmp, box, frame, gif } from "./made-pictures.mjs";
import * as photos from "./photos.mjs";

const { onlyPicture } = await import(pathToFileURL(resolve(process.argv[2], "only-picture.js")));
const [W, H] = [24, 16];
function clean(kind, b) {
  const before = Buffer.from(b);
  const out = Buffer.from(onlyPicture(kind, new Uint8Array(b)));
  assert.ok(before.equals(b), "the file itself is not changed");
  assert.ok(!out.includes("PLACE") && !out.includes("xmpmeta"), `${kind}: the place is still there`);
  assert.deepEqual(Buffer.from(onlyPicture(kind, new Uint8Array(out))), out, `${kind}: once more changes nothing`);
  return out;
}
function seg(marker, ...data) {
  const body = Buffer.concat(data.map((d) => Buffer.from(d, "latin1")));
  return Buffer.concat([Buffer.from([0xff, marker, (body.length + 2) >> 8, (body.length + 2) & 255]), body]);
}

// JPEG: two scans, a color profile and the mark of Adobe, which say how the colors are meant.
const [SOI, EOI] = [Buffer.from([0xff, 0xd8]), Buffer.from([0xff, 0xd9])];
const jfif = seg(0xe0, "JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
const colors = [seg(0xe2, "ICC_PROFILE\0\x01\x01colors"), seg(0xee, "Adobe\0\x64\0\0\0\0\x01")];
const scans = [seg(0xdb, "table"), seg(0xc2, "frame"), seg(0xda, "one"), Buffer.from([1, 0xff, 0, 2, 0xff, 0xd3, 3])];
const second = [seg(0xc4, "codes"), seg(0xda, "two"), Buffer.from([4, 0xff, 0, 5])];
const plain = Buffer.concat([SOI, jfif, ...colors, ...scans, ...second, EOI]);
assert.deepEqual(clean("jpeg", plain), plain, "a picture without notes stays as it is, byte by byte");
for (const turn of [1, 3, 6, 8]) {
  const left = seg(0xe1, "Exif\0\0", photos.small(turn));
  assert.deepEqual(clean("jpeg", photos.jpeg(plain, turn)), Buffer.concat([SOI, left, plain.subarray(2)]), `turn ${turn}`);
}
const between = Buffer.concat([SOI, jfif, ...colors, ...scans, seg(0xfe, "PLACE"), seg(0xe1, "PLACE"), ...second, EOI]);
assert.deepEqual(clean("jpeg", between), plain, "between two scans");
const preview = Buffer.concat([SOI, seg(0xe0, "JFIF\0\x01\x01\0\0\x01\0\x01\x02\x01PLACE."), seg(0xe0, "JFXX\0PLACE"), ...colors, ...scans, ...second, EOI]);
assert.deepEqual(clean("jpeg", preview), plain, "a small preview is another picture");
assert.ok(clean("jpeg", photos.jpeg(plain, 9)).includes(photos.small(1)), "a turn that does not exist");
const broken = Buffer.concat([SOI, Buffer.from([0xff, 0xe1, 0xff, 0xff]), Buffer.from("PLACE")]);
clean("jpeg", broken);

// PNG, also a moving one, whose pictures all stay.
const still = png(W, H, frame(W, H, () => 200));
assert.deepEqual(clean("png", still), still);
assert.deepEqual(clean("png", photos.pngPhoto(still, 6)), Buffer.concat([still.subarray(0, 33), chunk("eXIf", photos.small(6)), still.subarray(33)]));
const behind = Buffer.concat([still.subarray(0, -12), chunk("eXIf", photos.exif(3)), still.subarray(-12)]);
assert.deepEqual(clean("png", behind), Buffer.concat([still.subarray(0, -12), chunk("eXIf", photos.small(3)), still.subarray(-12)]), "in its own place");
const moving = Buffer.concat([still.subarray(0, 33), chunk("acTL", Buffer.alloc(8)), chunk("fcTL", Buffer.alloc(26)), still.subarray(33, -12), chunk("fdAT", Buffer.alloc(9)), still.subarray(-12)]);
assert.deepEqual(clean("png", moving), moving);

// WebP, GIF, BMP.
const lossy = Buffer.from("RIFF\x10\0\0\0WEBPVP8 \x04\0\0\0abcd", "latin1");
assert.deepEqual(clean("webp", lossy), lossy);
const w = clean("webp", photos.webp(lossy, 8, W, H));
assert.equal(w.readUInt32LE(4), w.length - 8);
assert.equal(w[20], 8, "it says that it has Exif, and no XMP");
assert.deepEqual(w.subarray(30), Buffer.concat([lossy.subarray(12), Buffer.from("EXIF\x1a\0\0\0", "latin1"), photos.small(8)]));
const two = gif(W, H, 2);
assert.equal(clean("gif", photos.gifPhoto(two)).length, two.length + 19, "only how often it repeats came with it");
assert.deepEqual(clean("gif", two), two);
assert.deepEqual(clean("bmp", bmp(W, H)), bmp(W, H));
for (const how of more.BMPS) {
  const [neat, notes] = [more.bmp(how), more.bmp({ ...how, notes: true })];
  assert.deepEqual(clean("bmp", neat), neat, `a neat BMP stays as it is: ${JSON.stringify(how)}`);
  assert.ok(notes.includes("PLACE"));
  const out = clean("bmp", notes);
  assert.ok(!out.includes("PLAC"));
  if (how.space !== undefined) assert.ok(out.includes("acsp"), "its color profile stays");
  assert.deepEqual(out, neat, `only the picture stays: ${JSON.stringify(how)}`);
}
// Single pixels that go on beyond the width of their row: those in it stay, the others become zero.
for (const [bits, pixels, left] of [[8, "ABCDEPLACE", "ABCDE\0\0\0\0\0"], [4, "ABUPLACE", "ABP\0\0\0\0\0"]]) {
  const file = (body) => {
    const b = more.bmp({ bits, way: bits === 8 ? 1 : 2 });
    const all = Buffer.concat([b.subarray(0, b.readUInt32LE(10)), Buffer.from([0, body.length * (8 / bits)]), Buffer.from(body, "latin1"), Buffer.from([0, 1])]);
    [5, 1].forEach((n, i) => all.writeInt32LE(n, 18 + 4 * i));
    all.writeUInt32LE(all.length, 2);
    all.writeUInt32LE(body.length + 4, 34);
    return all;
  };
  assert.deepEqual(clean("bmp", file(pixels)), file(left), `${bits} bits`);
}
// A name of a file as the color profile, and a table that is shorter than it says.
const linked = more.bmp({ size: 124, space: 0x4c494e4b, notes: true });
assert.deepEqual(clean("bmp", linked), more.bmp({ size: 124 }));
const short = more.bmp({ bits: 8 });
short.writeUInt32LE(14 + 40 + 8, 10);
assert.equal(clean("bmp", Buffer.concat([short.subarray(0, 62), short.subarray(14 + 40 + 1024)])).length, short.length);
const refused = (kind, b, why) => assert.throws(() => onlyPicture(kind, new Uint8Array(b)), /cannot leave out/, why);
const runs = more.bmp({ bits: 8, way: 1 });
refused("bmp", runs.subarray(0, -40), "runs without an end");
const jpegInside = more.bmp();
jpegInside.writeUInt32LE(4, 30);
refused("bmp", jpegInside, "another kind of file inside");
refused("tiff", Buffer.from("II*\0"), "a kind that is not known");

// AVIF and HEIC: nothing moves, and what is no picture becomes empty.
assert.deepEqual(clean("avif", AVIF), AVIF);
for (const kind of ["avif", "heic"]) {
  const photo = photos.heif(kind);
  const out = clean(kind, photo);
  assert.equal(out.length, photo.length);
  assert.equal(out.indexOf(photos.PIXELS), photo.indexOf(photos.PIXELS), "the picture");
  assert.ok(out.includes("irot\x01"), "which way is up");
  assert.ok(out.includes(photos.small(6)));
}
// As phones and programs write them, with more than one item, in both kinds.
for (const kind of ["avif", "heic"]) {
  const zero = (b, ...places) => places.reduce((x, [from, to]) => x.fill(0, from, to), Buffer.from(b));
  const count = (b, what) => b.toString("latin1").split(what.toString("latin1")).length - 1;
  for (const items of [more.clear(kind), more.bright(kind), more.phone(kind).slice(0, 4)]) {
    const neat = more.heif(kind, items, items.length === 4 ? 3 : 1);
    assert.deepEqual(clean(kind, neat), neat, "without notes it stays as it is, byte by byte");
    const loose = more.heif(kind, items, items.length === 4 ? 3 : 1, { loose: true });
    const out = clean(kind, loose);
    for (const { data } of items) assert.equal(count(out, data), count(loose, data), "each picture stays at its place");
  }
  const neat = more.heif(kind, more.phone(kind), 3);
  const [exif, xmp] = [neat.indexOf("MM\0*") - 4, neat.indexOf("<x:xmpmeta")];
  const left = zero(neat, [exif, neat.length]);
  photos.small(1).copy(left, exif + 4);
  assert.ok(xmp > exif);
  assert.deepEqual(clean(kind, neat), left, "only Exif and XMP go");
  const out = clean(kind, more.heif(kind, more.phone(kind, true), 3, { loose: true }));
  assert.equal(count(out, photos.PIXELS), 3, "two tiles and the small preview");

  // A film: its frames are named elsewhere than the still picture.
  for (const loose of [false, true]) assert.equal(count(clean(kind, more.moving(kind, { loose })), photos.PIXELS), 4, "the picture and three frames");
  // A list says what stays at each level: a box that is not in it becomes empty at its place, and so do a few bytes that are no
  // box. The track of the film that is no picture goes as a whole.
  for (const level of more.LEVELS) {
    for (const [what, left] of [[more.STRANGE, box("free", Buffer.alloc(more.STRANGE.length - 8))], [Buffer.from("SECRET!"), Buffer.alloc(7)]]) {
      const film = more.moving(kind, { level, what });
      const [track, notes] = [film.lastIndexOf("trak"), film.indexOf("PLACEPLACEPLACE")];
      const expected = zero(film, [track + 4, track - 4 + film.readUInt32BE(track - 4)], [notes, notes + 15]);
      expected.write("free", track);
      for (let at = expected.indexOf(what); at >= 0; at = expected.indexOf(what)) left.copy(expected, at);
      assert.ok(!expected.equals(film));
      assert.deepEqual(clean(kind, film), expected, `${left.length} bytes in "${level}"`);
    }
  }
  clean(kind, more.moving(kind, { level: "dref", what: box("url ", 0, "PLACE\0") })); // where the data is, on a disk
  const many = (n) => more.heif(kind, [{ type: more.own(kind), data: photos.PIXELS, props: [0x81, 2, 3], refs: [["thmb", ...Array(n).fill(2)]] }], 1);
  assert.deepEqual(clean(kind, many(9_000)), many(9_000));
  refused(kind, many(10_001), "more than a picture has");
  // Another picture that has nothing to do with the main one is not shown, so it does not come along.
  const other = Buffer.alloc(40, 9);
  assert.equal(count(clean(kind, more.heif(kind, [...more.clear(kind), { type: more.own(kind), data: other }], 1)), other), 0);
  refused(kind, more.heif(kind, more.phone(kind, true), 7), "the main picture is a note");
  refused(kind, Buffer.concat([neat, box("moof", 0)]), "a film in pieces");
}
// Cut short anywhere, each kind ends with the picture or with a clear message, never with another error.
const all = { jpeg: photos.jpeg(plain, 6), png: photos.pngPhoto(still, 6), webp: photos.webp(lossy, 6, W, H), gif: photos.gifPhoto(two), avif: photos.heif(), heic: more.moving("heic"), bmp: more.bmp({ bits: 4, way: 2 }) };
for (const [kind, b] of Object.entries(all)) {
  for (let cut = 14; cut < b.length; cut += 1) {
    try {
      onlyPicture(kind, new Uint8Array(b.subarray(0, cut)));
    } catch (e) {
      assert.match(e.message, /cannot leave out/, `${kind}, cut at ${cut}`);
    }
  }
}
console.log("only the picture is kept: ok");
