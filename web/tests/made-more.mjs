// Makes ordinary BMP, AVIF and HEIC files of each kind for only-picture.mjs and camera.mjs (#36), each neat or with a
// text at every place that holds no picture. After Microsoft's documentation of BITMAPV5HEADER and of the compression
// of bitmaps, ISO/IEC 14496-12 and 23008-12. Original code, no packages.

import { AVIF, box } from "./made-pictures.mjs";
import { exif, PIXELS, PLACE } from "./photos.mjs";

const NOTE = Buffer.from(PLACE);
const NONE = Buffer.alloc(0);
const u16 = (...n) => Buffer.concat(n.map((x) => Buffer.from([x >> 8, x & 255])));

// The first 256 bytes of a color profile, as far as the page looks at it.
const profile = Buffer.alloc(256);
profile.write("acsp", 36);

const [W, H] = [61, 40]; // so that each row of each kind is filled up
const dark = (x, y) => x < 20 && y < 15;
// The pixels of a row from the left, `bits` for each.
function row(y, bits) {
  const line = Buffer.alloc(Math.ceil((W * bits) / 32) * 4);
  for (let x = 0; x < W; x += 1) {
    if (bits >= 16) line.fill(dark(x, y) ? 0x10 : 0x7b, (x * bits) / 8, ((x + 1) * bits) / 8);
    else if (!dark(x, y)) line[Math.floor((x * bits) / 8)] |= 1 << (8 - bits - ((x * bits) % 8));
  }
  return line;
}
// The same picture in runs: one row with a count of single pixels, the others with runs, and the mark for the end.
// `notes`: more pixels in a row than it is wide, as single ones and as a run.
function runs(bits, notes) {
  const rows = [];
  for (let y = H - 1; y >= 0; y -= 1) {
    const one = bits === 8 ? 1 : 0x11;
    if (y === 3) rows.push(Buffer.from([0, 5, ...Array(bits === 8 ? 5 : 3).fill(0), 0, W - 5, one]));
    else rows.push(Buffer.from(dark(0, y) ? [20, 0, W - 20, one] : [W, one]));
    if (notes && y % 9 === 3) rows.push(Buffer.from([0, bits === 8 ? 24 : 48]), NOTE.subarray(0, 24), Buffer.from([7, 0x50]));
    rows.push(Buffer.from([0, y ? 0 : 1]));
  }
  return Buffer.concat(rows);
}

// `size`: of the header; `way`: how the pixels are written; `space`: what the colors mean, with `profile`;
// `notes`: with a text wherever no picture is.
export function bmp({ size = 40, bits = 24, way = 0, down = false, space = 0x73524742, notes = false } = {}) {
  const [gap, tail] = notes ? [NOTE, NOTE] : [NONE, NONE];
  const old = size === 12;
  const masked = way === 3;
  const own = Buffer.alloc(size);
  own.writeUInt32LE(size, 0);
  if (old) [W, H, 1, bits].forEach((n, i) => own.writeUInt16LE(n, 4 + 2 * i));
  else {
    own.writeInt32LE(W, 4);
    own.writeInt32LE(down ? -H : H, 8);
    own.writeUInt16LE(1, 12);
    own.writeUInt16LE(bits, 14);
    own.writeUInt32LE(way, 16);
    if (notes) own.write("PLACE...", 24);
  }
  const masks = Buffer.alloc(masked ? 12 : 0);
  if (masked) (bits === 16 ? [0xf800, 0x07e0, 0x001f] : [0xff0000, 0xff00, 0xff]).forEach((n, i) => masks.writeUInt32LE(n, 4 * i));
  if (masked && size > 40) masks.copy(own, 40);
  const behind = size > 40 ? NONE : masks;
  const table = Buffer.alloc(bits <= 8 ? 2 ** bits * (old ? 3 : 4) : 0);
  if (table.length) table.fill(255, old ? 3 : 4, old ? 6 : 7);
  if (table.length && !old && notes) for (let i = 0; i < 5; i += 1) table[4 * i + 3] = (NOTE[i]);
  const lines = Array.from({ length: H }, (_, y) => row(down ? y : H - 1 - y, bits));
  const used = Math.ceil((W * bits) / 8);
  if (notes) for (const line of lines) line.fill("PLACE", used);
  const pixels = way === 1 || way === 2 ? runs(bits, notes) : Buffer.concat(lines);
  if (way === 1 || way === 2) own.writeUInt32LE(pixels.length, 20);
  const at = 14 + size + behind.length + table.length + gap.length;
  let last = NONE;
  if (size >= 108) {
    own.writeUInt32LE(space, 56);
    if (size === 124 && space === 0x4d424544) {
      last = profile;
      own.writeUInt32LE(at - 14 + pixels.length + tail.length, 112);
      own.writeUInt32LE(last.length, 116);
    }
    if (notes) own.write(PLACE, 60);
  }
  const head = Buffer.alloc(14);
  head.write(notes ? "BM....PLAC" : "BM");
  head.writeUInt32LE(at + pixels.length + tail.length + last.length, 2);
  head.writeUInt32LE(at, 10);
  return Buffer.concat([head, own, behind, table, gap, pixels, tail, last]);
}
export const BMPS = [{}, { down: true }, { size: 12 }, { size: 12, bits: 8 }, { bits: 1 }, { bits: 4 }, { bits: 8 }, { bits: 8, way: 1 }, { bits: 4, way: 2 },
  { bits: 16 }, { bits: 16, way: 3 }, { bits: 32 }, { size: 108, bits: 32, way: 3 }, { size: 124 }, { size: 124, space: 0x4d424544 }];

// A file with several items. `items`: [{type, data, inMeta, more, props, refs: [[type, ...numbers]]}], the first is
// number 1; `main`: the number of the main one; `loose`: a text between the items, behind them and in a "mdat" of its own,
// and a box that nobody knows at each level where Chrome passes over it (not in "iprp" and "grpl"); `level` with `what`:
// these bytes at the end of that one box.
export const STRANGE = box("abcd", NOTE);
export const LEVELS = ["", "meta", "iprp", "ipco", "grpl", "moov", "trak", "tref", "edts", "mdia", "minf", "dinf", "dref", "stbl", "stsd", "entry"];
const strangers = ({ loose = false, level, what = STRANGE }) => (here) => ((loose && !["iprp", "grpl"].includes(here)) || level === here ? what : NONE);
export function heif(brand, items, main, { more = [], brands = ["mif1", brand], ...how } = {}) {
  const { loose = false } = how;
  const odd = strangers(how);
  const gap = loose ? NOTE : NONE;
  const setups = [AVIF.indexOf("av1C"), AVIF.lastIndexOf("av1C")].map((at) => AVIF.subarray(at - 4, at + 8));
  const auxC = AVIF.subarray(AVIF.indexOf("auxC") - 4, AVIF.indexOf("auxC") + 52);
  const props = [setups[0], box("ispe", 0, 240, 160), box("pixi", 0, Buffer.from([3, 12, 12, 12])), setups[1], box("pixi", 0, Buffer.from([1, 12])), auxC, box("ispe", 0, 480, 160), box("irot", Buffer.from([1]))];
  const lie = (inMeta) => {
    const [parts, places] = [[], new Map()];
    let at = 0;
    for (const [i, x] of items.entries()) {
      if (Boolean(x.inMeta) !== inMeta) continue;
      parts.push(gap, x.data);
      places.set(i, at + gap.length);
      at += gap.length + x.data.length;
    }
    return { all: Buffer.concat([...parts, gap]), places };
  };
  const [near, far] = [lie(true), lie(false)];
  const refs = items.flatMap((x, i) => (x.refs ?? []).map(([type, ...to]) => box(type, u16(i + 1, to.length, ...to))));
  const meta = (first) => box("meta", 0, box("hdlr", 0, 0, "pict", Buffer.alloc(13)), box("pitm", 0, u16(main)),
    box("iinf", 0, u16(items.length), ...items.map((x, i) => box("infe", 0x02000000, u16(i + 1, 0), x.type, "\0", x.more ?? ""))),
    box("iloc", 0x01000000, u16(0x4400, items.length), ...items.map((x, i) => Buffer.concat([u16(i + 1, x.inMeta ? 1 : 0, 0, 1), box("", x.inMeta ? near.places.get(i) : first + far.places.get(i), x.data.length).subarray(8)]))),
    ...(refs.length ? [box("iref", 0, ...refs)] : []),
    box("iprp", box("ipco", ...props, odd("ipco")), box("ipma", 0, items.filter((x) => x.props).length, ...items.map((x, i) => (x.props ? Buffer.concat([u16(i + 1), Buffer.from([x.props.length, ...x.props])]) : NONE))), odd("iprp")),
    box("grpl", box("altr", 0, 9, 2, 1, 2), odd("grpl")), ...(near.places.size ? [box("idat", near.all)] : []), odd("meta"));
  const head = Buffer.concat([box("ftyp", brand, 0, ...brands), loose ? box("mdat", NOTE) : NONE]);
  const middle = (first) => Buffer.concat(more.map((make) => make(first)));
  const start = head.length + meta(0).length + middle(0).length + 8;
  return Buffer.concat([head, meta(start), middle(start), box("mdat", far.all), loose ? box("mdat", NOTE) : NONE, odd("")]);
}

const CLEAR = AVIF.subarray(0x229, 0x229 + 0x29); // how clear the made-up AVIF is at each place
const tile = [0x81, 2, 3];
const note = () => ({ data: Buffer.concat([Buffer.alloc(4), exif(1)]) });
const xmp = { type: "mime", more: "application/rdf+xml\0", data: Buffer.from(`<x:xmpmeta>${PLACE}</x:xmpmeta>`) };
export const own = (brand) => (brand === "avif" ? "av01" : "hvc1");

// As a phone writes it: two tiles, the picture that is made of them, a small preview, Exif and XMP.
export const phone = (brand, wrong = false) => {
  const type = own(brand);
  const list = [{ type, data: PIXELS, props: tile }, { type, data: PIXELS, props: tile },
    { type: "grid", inMeta: true, data: u16(0, 1, 480, 160), props: [7, 3, 0x88], refs: [["dimg", 1, 2]] },
    { type, data: PIXELS, props: tile, refs: [["thmb", 3]] },
    { type: "Exif", ...note(), refs: [["cdsc", 3]] }, { ...xmp, refs: [["cdsc", 3]] }];
  // Notes that say they are pictures: one beside the picture, one as its small preview, and one as XMP.
  if (wrong) list.push({ type: "hvc1", ...note(), refs: [["cdsc", 3]] }, { type: "hvc1", ...note(), refs: [["thmb", 3]] }, { type: "avc1", data: xmp.data, refs: [["thmb", 3]] });
  return list;
};
// A picture that is clear at some places, and one with a brighter form.
export const clear = (brand) => [{ type: own(brand), data: PIXELS, props: tile }, { type: own(brand), data: CLEAR, props: [0x84, 2, 5, 6], refs: [["auxl", 1]] }];
export const bright = (brand) => [{ type: own(brand), data: PIXELS, props: tile }, { type: own(brand), data: CLEAR, props: tile }, { type: "tmap", data: Buffer.alloc(62, 7), props: [2, 3], refs: [["dimg", 1, 2]] }];

// A film of three frames beside a still picture, and a track that is no picture. Its frames lie in the "mdat" as items
// that are in no list: `film(first)` names them by their places.
export function moving(brand, how = {}) {
  const { loose = false } = how;
  const odd = strangers(how);
  const items = [{ type: own(brand), data: PIXELS, props: tile }];
  const gap = loose ? NOTE.length : 0;
  const matrix = [0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000];
  const track = (id, handler, entry, at, sizes) => box("trak",
    box("tkhd", 7, 0, 0, id, 0, 3, 0, 0, 0, 0, ...matrix, 240 << 16, 160 << 16),
    box("tref", box("prem", 1), odd("tref")), box("edts", box("elst", 0, 1, 3, 0, 0x10000), odd("edts")),
    box("mdia", box("mdhd", 0, 0, 0, 10, 3, 0), box("hdlr", 0, 0, handler, Buffer.alloc(13)),
      box("minf", box("vmhd", 1, 0, 0), box("dinf", box("dref", 0, 1, box("url ", 1), odd("dref")), odd("dinf")),
        box("stbl", box("stsd", 0, 1, entry, odd("stsd")), box("stts", 0, 1, sizes.length, 1), box("stsc", 0, 2, 1, 2, 1, 2, 1, 1), box("stsz", 0, 0, sizes.length, ...sizes), box("stco", 0, 2, at, at + sizes[0] + sizes[1] + gap), box("stss", 0, 1, 1), odd("stbl")), odd("minf")), odd("mdia")), odd("trak"));
  const setup = AVIF.subarray(AVIF.indexOf("av1C") - 4, AVIF.indexOf("av1C") + 8);
  const entry = box(own(brand), 0, u16(0, 1), 0, 0, 0, 0, u16(240, 160), 0x480000, 0x480000, 0, u16(1), Buffer.alloc(32), u16(24, 0xffff), setup, odd("entry"));
  const n = PIXELS.length;
  const film = (first) => {
    const at = first + gap + n + gap;
    return box("moov", box("mvhd", 0, 0, 0, 10, 3, 0x10000, 0x01000000, 0, 0, ...matrix, 0, 0, 0, 0, 0, 0, 3),
      track(1, "pict", entry, at, [n, n, n]), track(2, "meta", box("mett", 0, u16(0, 1)), at + 3 * n + 2 * gap, [5, 5, 5]), odd("moov"));
  };
  // Behind the still picture: two frames, the third one, and what the other track has.
  const more = [{ data: Buffer.concat([PIXELS, PIXELS]) }, { data: PIXELS }, { data: Buffer.from("PLACEPLACEPLACE") }];
  const whole = heif(brand, items, 1, { ...how, more: [film], brands: ["avis", "msf1", "mif1", "miaf", brand] });
  const at = whole.indexOf(PIXELS) - gap - 8;
  const tail = whole.subarray(at + whole.readUInt32BE(at));
  const body = [whole.subarray(at + 8, at + 8 + gap + n), ...more.flatMap((x) => [loose ? NOTE : NONE, x.data]), loose ? NOTE : NONE];
  return Buffer.concat([whole.subarray(0, at), box("mdat", ...body), tail]);
}
