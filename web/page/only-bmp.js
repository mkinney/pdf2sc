// Writes a BMP again from its headers, its color table and its pixels (#36): a program can put anything between them
// and behind them. The pixels stay as they are. An error when it is not sure where the picture ends. Public source:
// Microsoft's documentation of BITMAPFILEHEADER, BITMAPCOREHEADER, BITMAPINFOHEADER, BITMAPV5HEADER and of the
// compression of bitmaps. Original code.

import { join, view, word } from "./only-parts.js";

const [RLE8, RLE4, MASKS, MASKS4] = [1, 2, 3, 6]; // how the pixels are written; 0: plainly
const PROFILE = 0x4d424544; // "MBED": a color profile is in the file
const PLAIN = 0x73524742; // "sRGB"

// Compressed pixels up to the mark for the end, or until all rows are full. What goes on beyond the width of a row is no
// picture: a run or single pixels that begin there go, and of others the part behind it becomes zero.
function onlyRuns(b, from, width, rows, four) {
  const out = b.slice(from);
  let [n, x, row] = [0, 0, 0];
  for (let at = 0; at + 2 <= out.length;) {
    const [count, what] = [out[at], out[at + 1]];
    let [size, seen] = [2, true];
    if (count) {
      seen = x < width;
      x += count;
    } else if (what === 0) [x, row] = [0, row + 1];
    else if (what === 2) {
      x += out[at + 2];
      row += out[at + 3];
      size = 4;
    } else if (what > 2) {
      const bytes = (pixels) => (four ? Math.ceil(pixels / 2) : pixels);
      const own = Math.min(what, width - x);
      size = 2 + 2 * Math.ceil(bytes(what) / 2);
      seen = own > 0;
      if (seen) out.fill(0, at + 2 + bytes(own), at + size);
      if (seen && four && own % 2) out[at + 1 + bytes(own)] &= 0xf0;
      x += what;
    }
    if (at + size > out.length) break;
    if (seen) out.copyWithin(n, at, at + size);
    if (seen) n += size;
    at += size;
    if (!count && what === 1) return out.subarray(0, n);
    if (row < rows) continue;
    const mark = out[at] === 0 && out[at + 1] === 1;
    if (mark) out.set([0, 1], n);
    return out.subarray(0, mark ? n + 2 : n);
  }
  throw new Error("the pixels have no end");
}

// Plain rows. Each is filled up to 4 bytes; what stands in these is no pixel.
function plainRows(b, from, width, rows, bits) {
  const [used, line] = [Math.ceil((width * bits) / 8), Math.ceil((width * bits) / 32) * 4];
  const pixels = b.slice(from, from + line * rows); // a file that is cut short has fewer
  for (let at = used; used < line && at < pixels.length; at += line) pixels.fill(0, at, at + line - used);
  return pixels;
}

export function bmp(b) {
  const v = view(b);
  const size = v.getUint32(14, true);
  const old = size === 12;
  if (![12, 40, 52, 56, 64, 108, 124].includes(size)) throw new Error("another header");
  const head = b.slice(14, 14 + size);
  const h = view(head);
  const [width, height] = old ? [h.getUint16(4, true), h.getUint16(6, true)] : [h.getInt32(4, true), Math.abs(h.getInt32(8, true))];
  const bits = h.getUint16(old ? 10 : 14, true);
  const way = old ? 0 : h.getUint32(16, true);
  const packed = (way === RLE8 && bits === 8) || (way === RLE4 && bits === 4);
  const masked = (way === MASKS || way === MASKS4) && (bits === 16 || bits === 32) && size !== 64;
  if (width < 1 || height < 1 || ![1, 2, 4, 8, 16, 24, 32].includes(bits) || !(way === 0 || packed || masked)) throw new Error("another kind of BMP");

  // The masks of the colors stand behind a header that has no place for them.
  let at = 14 + size + (masked && size === 40 ? (way === MASKS ? 12 : 16) : 0);
  const masks = b.slice(14 + size, at);
  const said = v.getUint32(10, true);
  // The color table; one that is shorter than it says is filled up with black. From 16 bits on, no picture needs one.
  const each = old ? 3 : 4;
  const most = bits <= 8 ? 2 ** bits : 0;
  const colors = old || !h.getUint32(32, true) ? most : Math.min(most, h.getUint32(32, true));
  const from = said || at + colors * each;
  if (from < at || from > b.length) throw new Error("the pixels are somewhere else");
  const table = new Uint8Array(colors * each);
  table.set(b.subarray(at, Math.min(from, at + table.length)));
  for (let i = 3; !old && i < table.length; i += 4) table[i] = 0; // no color
  at += table.length;

  const pixels = packed ? onlyRuns(b, from, width, height, way === RLE4) : plainRows(b, from, width, height, bits);
  let profile = new Uint8Array(0);
  if (!old) {
    if (h.getUint32(20, true) || packed) h.setUint32(20, pixels.length, true);
    head.fill(0, 24, 32); // how large it is on paper
    h.setUint32(32, bits <= 8 ? h.getUint32(32, true) && colors : 0, true);
    h.setUint32(36, 0, true);
    if (size === 64) head.fill(0, 40);
  }
  if (size >= 108) {
    const kind = h.getUint32(56, true);
    if (size === 124 && kind === PROFILE) {
      const start = 14 + h.getUint32(112, true);
      profile = b.slice(start, start + h.getUint32(116, true));
      if (profile.length !== h.getUint32(116, true) || !word(profile, 36, "acsp")) profile = new Uint8Array(0);
    }
    // Else a name of a file can stand there, or numbers that nobody reads.
    if (kind !== 0) head.fill(0, 60, 108);
    if (kind !== 0 && !profile.length) h.setUint32(56, PLAIN, true);
    if (size === 124) {
      h.setUint32(112, profile.length ? at - 14 + pixels.length : 0, true);
      h.setUint32(116, profile.length, true);
      h.setUint32(120, 0, true);
    }
  }
  const first = new Uint8Array(14);
  first.set([0x42, 0x4d]);
  view(first).setUint32(2, at + pixels.length + profile.length, true);
  view(first).setUint32(10, at, true);
  return join([first, head, masks, table, pixels, profile]);
}
