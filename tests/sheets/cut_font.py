"""Cuts a TrueType font down to the few signs that the made-up sheets need (#495), and writes the objects of such a font in a PDF.

python3 -I tests/sheets/cut_font.py <font.ttf> <signs> <out.ttf>

Of a font with a changeable weight its lightest form stays, which is the one in the table `glyf`. The signs are numbered in their order,
from 1 on. Written after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/) and ISO 32000-1, 9.7 and 9.10.
Original code, no packages.
"""

import pathlib
import struct
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from font import total  # noqa: E402

MORE, WORDS, SCALES = 0x20, 0x1, ((0x8, 2), (0x40, 4), (0x80, 8))  # flags of a shape that is put together from others
KEPT = b"cvt ", b"fpgm", b"prep"


def tables_of(data):
    n = struct.unpack(">H", data[4:6])[0]
    rows = (struct.unpack(">4sIII", data[12 + 16 * i:28 + 16 * i]) for i in range(n))
    return {name: data[at:at + long] for name, _, at, long in rows}


def shapes_of(cmap):
    """The number of the shape of each letter: format 12, which a font with so many signs has."""
    for i in range(struct.unpack(">H", cmap[2:4])[0]):
        at = struct.unpack(">I", cmap[8 + 8 * i:12 + 8 * i])[0]
        if struct.unpack(">H", cmap[at:at + 2])[0] == 12:
            groups = struct.unpack(">I", cmap[at + 12:at + 16])[0]
            return [struct.unpack(">III", cmap[at + 16 + 12 * k:at + 28 + 12 * k]) for k in range(groups)]
    raise ValueError("the font has no table of letters in format 12")


def cut(data, signs):
    """The bytes of a font with a first empty shape and these signs."""
    old = tables_of(data)
    groups, form = shapes_of(old[b"cmap"]), struct.unpack(">h", old[b"head"][50:52])[0]
    count, wides = struct.unpack(">H", old[b"maxp"][4:6])[0], struct.unpack(">H", old[b"hhea"][34:36])[0]
    places = struct.unpack(f">{count + 1}I", old[b"loca"]) if form else [2 * n for n in struct.unpack(f">{count + 1}H", old[b"loca"])]
    number = {c: next(g + ord(c) - a for a, b, g in groups if a <= ord(c) <= b) for c in signs}
    taken = [0, *number.values()]
    shapes, i = [], 0
    while i < len(taken):  # a shape that is put together brings its parts
        shape = bytearray(old[b"glyf"][places[taken[i]]:places[taken[i] + 1]])
        if shape and struct.unpack(">h", shape[:2])[0] < 0:
            at, flags = 10, MORE
            while flags & MORE:
                flags, part = struct.unpack(">HH", shape[at:at + 4])
                if part not in taken:
                    taken.append(part)
                shape[at + 2:at + 4] = struct.pack(">H", taken.index(part))
                at += 4 + (4 if flags & WORDS else 2) + next((n for flag, n in SCALES if flags & flag), 0)
        shapes.append(bytes(shape) + b"\0" * (-len(shape) % 4))
        i += 1
    far = [0]
    for shape in shapes:
        far.append(far[-1] + len(shape))

    def wide(n):
        row = min(n, wides - 1)
        side = old[b"hmtx"][4 * row + 2:4 * row + 4] if n < wides else old[b"hmtx"][4 * wides + 2 * (n - wides):][:2]
        return old[b"hmtx"][4 * row:4 * row + 2] + side

    new = {name: old[name] for name in KEPT if name in old}
    new |= {b"glyf": b"".join(shapes), b"loca": struct.pack(f">{len(far)}I", *far), b"hmtx": b"".join(map(wide, taken)),
            b"head": old[b"head"][:8] + b"\0" * 4 + old[b"head"][12:50] + struct.pack(">h", 1) + old[b"head"][52:54],
            b"hhea": old[b"hhea"][:34] + struct.pack(">H", len(taken)), b"maxp": old[b"maxp"][:4] + struct.pack(">H", len(taken)) + old[b"maxp"][6:]}
    return put_together(new)


def put_together(tables):
    n = len(tables)
    power = 1 << (n.bit_length() - 1)
    rows, body, at, head = b"", b"", 12 + 16 * n, 0
    for name in sorted(tables):
        data = tables[name]
        if name == b"head":
            head = at + len(body) + 8
        rows += name + struct.pack(">III", total(data), at + len(body), len(data))
        body += data + b"\0" * (-len(data) % 4)
    whole = struct.pack(">IHHHH", 0x10000, n, 16 * power, n.bit_length() - 1, 16 * (n - power)) + rows + body
    return whole[:head] + struct.pack(">I", (0xB1B0AFBA - total(whole)) % 2**32) + whole[head + 4:]


def objects(first, data, signs, name):
    """The objects of the PDF for a font that was cut, the first of which gets the number `first`, with the table that names its letters."""
    old = tables_of(data)
    em = struct.unpack(">H", old[b"head"][18:20])[0]
    wide = [round(struct.unpack(">H", old[b"hmtx"][4 * i:4 * i + 2])[0] * 1000 / em) for i in range(len(signs) + 1)]
    hexed = data.hex().upper() + ">"
    rows = [f"<{i:04X}> <{ord(c):04X}>" for i, c in enumerate(signs, 1)]
    blocks = "\n".join(f"{len(some)} beginbfchar\n" + "\n".join(some) + "\nendbfchar" for some in (rows[i:i + 100] for i in range(0, len(rows), 100)))
    said = ("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n"
            f"/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n{blocks}\n"
            "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend")
    return [
        f"<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{first + 1} 0 R] /ToUnicode {first + 4} 0 R >>",
        f"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>"
        f" /FontDescriptor {first + 2} 0 R /DW 1000 /W [0 [{' '.join(map(str, wide))}]] /CIDToGIDMap /Identity >>",
        f"<< /Type /FontDescriptor /FontName /{name} /Flags 4 /FontBBox [0 -120 1000 880] /ItalicAngle 0 /Ascent 880 /Descent -120 /CapHeight 733 /StemV 40 /FontFile2 {first + 3} 0 R >>",
        f"<< /Length {len(hexed)} /Length1 {len(data)} /Filter /ASCIIHexDecode >>\nstream\n{hexed}\nendstream",
        f"<< /Length {len(said)} >>\nstream\n{said}\nendstream",
    ]


if __name__ == "__main__":
    font, signs, out = sys.argv[1:]
    pathlib.Path(out).write_bytes(cut(pathlib.Path(font).read_bytes(), signs))
