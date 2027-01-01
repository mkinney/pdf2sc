// AVIF and HEIC: only the bytes of the picture stay (#36). Nothing may move in these files, because they say at which
// byte the picture begins: what goes becomes empty. Kept are the main picture, what it is made of or shown with, and
// the frames of a moving one; each other byte of the data becomes zero, whether the file names it or not, and so does each
// box that is in no list. An error when it is not sure what belongs to the picture. Public sources: ISO/IEC 14496-12 and
// 23008-12. Original code.

import { name, small, view, word } from "./only-parts.js";

// The boxes between two places: {type, at, body, end}. The last one may be cut short.
function boxes(b, from, to) {
  const found = [];
  for (let at = from; at + 8 <= to;) {
    const said = view(b).getUint32(at);
    const body = at + (said === 1 ? 16 : 8);
    const size = said === 1 && body <= to ? Number(view(b).getBigUint64(at + 8)) : said;
    const end = size < body - at ? to : Math.min(to, at + size);
    found.push({ type: name(b, at + 4), at, body: Math.min(body, end), end });
    at = end;
  }
  return found;
}

function empty(b, { at, body, end }) {
  b.set([0x66, 0x72, 0x65, 0x65], at + 4); // "free"
  b.fill(0, body, end);
}

const CODECS = ["av01", "hvc1", "hev1", "avc1"];
const list = (names) => new Set(names.split(" "));
// How a picture is written, how large it is, its colors, how it is turned and cut, and what a second picture is for.
const LOOKS = list("av1C hvcC avcC a1op lsel a1lx ispe pasp pixi colr clli mdcv cclv amve reve ndwt irot imir clap iscl auxC auxi ccst btrt");
// The boxes that stay, by the box that they lie in ("": the file), each with the bytes that stand before the first of them.
// "iref" has no list: a reader takes no empty box in it, and what it holds is numbers of items.
const STAY = {
  "": [0, list("ftyp meta mdat moov")],
  meta: [4, list("hdlr pitm iinf iloc iref iprp idat dinf grpl")],
  iinf: [6, list("infe")],
  iprp: [0, list("ipco ipma")],
  ipco: [0, LOOKS],
  grpl: [0, list("altr")],
  dinf: [0, list("dref")],
  dref: [8, new Set(["url "])],
  moov: [0, list("mvhd trak")],
  trak: [0, list("tkhd tref edts mdia")],
  tref: [0, list("auxl prem")],
  edts: [0, list("elst")],
  mdia: [0, list("mdhd hdlr minf")],
  minf: [0, list("vmhd dinf stbl")],
  stbl: [0, list("stsd stts ctts cslg stsc stsz stco co64 stss sdtp")],
  stsd: [8, new Set(CODECS)],
};
for (const type of CODECS) STAY[type] = [78, LOOKS];

const within = (b, x, type) => (x ? boxes(b, x.body, x.end).find((y) => y.type === type) : undefined);

// Whether a track of a film is one of pictures, not of sound or of notes along the time.
function isSeen(b, track) {
  const handler = within(b, within(b, track, "mdia"), "hdlr");
  return Boolean(handler) && ["pict", "vide", "auxv"].includes(name(b, handler.body + 8));
}

// Empties each box in `x` that is not in the list, and the last bytes, which are too few for a box.
function sweep(b, x) {
  const [before, stay] = STAY[x.type];
  let at = x.body + (x.type === "iinf" && b[x.body] ? 8 : before);
  for (const y of boxes(b, at, x.end)) {
    if (!stay.has(y.type) || (y.type === "trak" && !isSeen(b, y))) empty(b, y);
    else if (y.type === "url ") b.fill(0, y.body + 4, y.end); // where else the data would be
    else if (y.type in STAY) sweep(b, y);
    at = y.end;
  }
  b.fill(0, at, x.end);
}

// Reads numbers one after the other; an error at the end of the box.
function reader(b, { body, end }) {
  const v = view(b);
  let at = body;
  return (size) => {
    at += size;
    if (at > end) throw new Error("a box is cut short");
    return size === 8 ? Number(v.getBigUint64(at - 8)) : size === 4 ? v.getUint32(at - 4) : size === 2 ? v.getUint16(at - 2) : size === 1 ? b[at - 1] : 0;
  };
}

const MOST = 10_000; // items, and what they say of each other: a photo of a phone has some hundred
const PICTURES = new Set([...CODECS, "grid", "iovl", "iden", "tmap"]);

// What each item says that it is ("iinf"): {number: type}.
function kindsOf(b, names) {
  const v = view(b);
  const kinds = new Map();
  for (const { type, body, end } of names ? boxes(b, names.body + (b[names.body] ? 8 : 6), names.end) : []) {
    if (type !== "infe" || b[body] < 2) continue;
    const long = b[body] > 2;
    if (body + (long ? 14 : 12) <= end) kinds.set(long ? v.getUint32(body + 4) : v.getUint16(body + 4), name(b, body + (long ? 10 : 8)));
  }
  return kinds;
}

// Where each item is ("iloc"): {id, method, parts: [[from, to], ...]}.
function placesOf(b, places, idat) {
  const read = reader(b, places);
  const version = read(1);
  read(1);
  read(2);
  const sizes = read(2);
  const [offset, length, base, index] = [sizes >> 12, (sizes >> 8) & 15, (sizes >> 4) & 15, version ? sizes & 15 : 0];
  if ([offset, length, base, index].some((n) => ![0, 4, 8].includes(n))) throw new Error("iloc has other sizes");
  const found = [];
  let all = 0;
  for (let left = read(version < 2 ? 2 : 4); left > 0; left -= 1) {
    const id = read(version < 2 ? 2 : 4);
    const method = version ? read(2) & 15 : 0;
    read(2);
    const start = read(base) + (method === 1 ? idat?.body ?? NaN : 0);
    const parts = [];
    for (let count = read(2); count > 0; count -= 1) {
      if (!length) throw new Error("iloc does not say how long an item is");
      if ((all += 1) > MOST) throw new Error("too many items");
      read(index);
      const from = start + read(offset);
      parts.push([from, from + read(length)]);
    }
    found.push({ id, method, parts });
  }
  return found;
}

// The main picture ("pitm") and what belongs to it by "iref": its tiles, what lies over it, such as how clear it is, a
// small preview, and the brighter form of it.
function belonging(b, get, kinds) {
  if (!get("pitm")) throw new Error("no main picture");
  const main = reader(b, get("pitm"));
  const wide = main(1);
  main(1);
  main(2);
  const kept = new Set([main(wide ? 4 : 2)]);
  const refs = [];
  const all = get("iref");
  const size = all && b[all.body] ? 4 : 2;
  let said = 0;
  for (const x of all ? boxes(b, all.body + 4, all.end) : []) {
    const read = reader(b, x);
    const from = read(size);
    const length = read(2);
    if ((said += 1 + length) > MOST) throw new Error("too many items");
    refs.push({ type: x.type, from, to: Array.from({ length }, () => read(size)) });
  }
  // Tiles of tiles are rare; more than a few steps only cost time.
  for (let before = 0, step = 0; before < kept.size && step < 8; step += 1) {
    before = kept.size;
    for (const { type, from, to } of refs) {
      const onIt = ["auxl", "thmb"].includes(type) || (type === "dimg" && kinds.get(from) === "tmap");
      if (onIt && to.some((id) => kept.has(id))) kept.add(from);
      if (["dimg", "prem"].includes(type) && kept.has(from)) for (const id of to) kept.add(id);
    }
  }
  return kept;
}

// Whether something that says it is a picture begins as Exif, TIFF or XMP.
function isNote(b, parts) {
  const start = new Uint8Array(64);
  let n = 0;
  for (const [from, to] of parts) {
    const some = b.subarray(from, Math.min(to, from + 64 - n));
    start.set(some, n);
    n += some.length;
  }
  if ([0, 4, 6, 10].some((at) => word(start, at, "II*\0") || word(start, at, "MM\0*"))) return true;
  const text = String.fromCharCode(...start);
  return ["Exif\0", "<?xpacket", "<x:xmpmeta", "<rdf:RDF", "<?xml", "http://ns.adobe.com/"].some((x) => text.includes(x));
}

// Empties each item that is not of the picture. Gives the places of those that stay.
function items(b, inside) {
  const get = (type) => inside.find((x) => x.type === type);
  if (!get("iloc")) return [];
  const kinds = kindsOf(b, get("iinf"));
  const own = belonging(b, get, kinds);
  const [stay, go, stays] = [[], [], new Set()];
  for (const item of placesOf(b, get("iloc"), get("idat"))) {
    const kind = kinds.get(item.id);
    const keep = own.has(item.id) && PICTURES.has(kind) && !isNote(b, item.parts);
    if (item.method > 1 || (keep && item.parts.some(([from, to]) => !(to > from)))) throw new Error("an item is somewhere else");
    if (keep) {
      stays.add(item.id);
      stay.push(...item.parts);
    } else go.push({ kind, parts: item.parts });
  }
  if (!stays.has([...own][0])) throw new Error("the main picture is none");
  for (const { kind, parts } of go) {
    for (const [from, to] of parts) {
      if (!(to <= b.length)) throw new Error("an item is somewhere else");
      if (stay.some(([a, z]) => a < to && from < z && from < to)) {
        if (PICTURES.has(kind)) continue; // two pictures share their data
        throw new Error("a note lies in the picture");
      }
      // Exif begins with the 4 bytes that say where its table begins.
      const exif = kind === "Exif" && parts.length === 1 && to - from >= 30 ? small(b.subarray(from + 4 + view(b).getUint32(from), to)) : null;
      b.fill(0, from, to);
      if (exif?.length !== 26) continue;
      b.set(exif, from + 4);
      stay.push([from, from + 30]);
    }
  }
  return stay;
}

// The places of the frames of a film ("moov").
function frames(b, film) {
  const found = [];
  for (const track of boxes(b, film.body, film.end).filter((x) => x.type === "trak" && isSeen(b, x))) {
    const table = within(b, within(b, within(b, track, "mdia"), "minf"), "stbl");
    const [sizes, groups, chunks] = [within(b, table, "stsz"), within(b, table, "stsc"), within(b, table, "stco") ?? within(b, table, "co64")];
    if (!sizes || !groups || !chunks) throw new Error("the film does not say where its frames are");
    const [size, group, chunk] = [sizes, groups, chunks].map((x) => reader(b, x));
    for (const read of [size, group, chunk]) read(4);
    const each = size(4);
    let left = size(4);
    const runs = Array.from({ length: Math.min(group(4), groups.end - groups.body) }, () => {
      const run = [group(4), group(4)];
      group(4);
      return run;
    });
    const wide = chunks.type === "co64" ? 8 : 4;
    const count = chunk(4);
    for (let n = 1, r = 0; n <= count && left > 0; n += 1) {
      while (runs[r + 1]?.[0] <= n) r += 1;
      const some = Math.min(left, runs[r]?.[1] ?? 0);
      const from = chunk(wide);
      let length = each * some;
      for (let i = 0; !each && i < some; i += 1) length += size(4);
      left -= some;
      found.push([from, from + length]);
    }
    if (left) throw new Error("the film does not say where its frames are");
  }
  return found;
}

// Fills with zeros what lies between the kept places.
function onlyKept(b, { body, end }, kept) {
  let at = body;
  for (const [from, to] of kept) {
    if (from > at) b.fill(0, at, Math.min(from, end));
    at = Math.max(at, to);
    if (at >= end) return;
  }
  b.fill(0, at, end);
}

export function family(bytes) {
  const b = bytes.slice();
  const top = boxes(b, 0, b.length);
  // A film in pieces names its frames in another way; no program saves a picture like that.
  if (top.some((x) => x.type === "moof")) throw new Error("a film in pieces");
  const [kept, data] = [[], top.filter((x) => x.type === "mdat")];
  for (const x of top) {
    if (x.type === "moov") kept.push(...frames(b, x));
    if (x.type !== "meta") continue;
    const inside = boxes(b, x.body + 4, x.end);
    kept.push(...items(b, inside));
    data.push(...inside.filter((y) => y.type === "idat"));
  }
  kept.sort((x, y) => x[0] - y[0]);
  for (const x of data) onlyKept(b, x, kept);
  sweep(b, { type: "", body: 0, end: b.length });
  return b;
}
