"""Turns an SVG of DraftForge into a PDF with lines, curves and real text (#115), as a CAD program writes one.
Usage: python3 -I tools/draftforge/topdf.py <folder of sample.py> [name of a sheet]...      all clean sheets, or these

The SVGs have paths of straight lines and arcs, circles, one line of text at a time, and small pictures. Anything else ends the program:
nothing is left out in silence. The page is as large as the paper that the sheet names, so its scale is true; a sheet that names none
has 96 units to the inch, as CSS says. The font of the sheet is not in the set. The text is in DejaVu Sans (free, with the signs of
drawings in it), each line made as wide as the set says it is; what that font lacks is in Droid Sans Fallback, and a letter that no
font has is an empty box with its right letter behind it. After ISO 32000 and W3C's SVG 1.1 (appendix F.6, arcs). Original code."""

import base64
import concurrent.futures
import json
import math
import pathlib
import re
import statistics
import sys
import xml.etree.ElementTree as ET
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from ttf import Font  # noqa: E402

FONTS = ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf")
PAPERS = {"ANSI A": 279.4, "ANSI B": 431.8, "ANSI C": 558.8, "ANSI D": 863.6, "ANSI E": 1117.6,
          "ISO A4": 297, "ISO A3": 420, "ISO A2": 594, "ISO A1": 841, "ISO A0": 1189}
SVG, LINK = "{http://www.w3.org/2000/svg}", "{http://www.w3.org/1999/xlink}"


def n(value):
    return f"{value:.3f}".rstrip("0").rstrip(".") if abs(value) >= 5e-4 else "0"


def styles(text):
    """{class: {property: value}}; a style sheet with anything but classes is not one of these."""
    rest = re.sub(r"\.([\w-]+)\{([^}]*)\}", "", text).strip()
    assert not rest, f"a style that is not known: {rest[:60]}"
    return {name: properties(body) for name, body in re.findall(r"\.([\w-]+)\{([^}]*)\}", text)}


def properties(body):
    return dict(p.split(":", 1) for p in body.split(";") if p)


def colour(word):
    assert re.fullmatch(r"#[0-9a-fA-F]{3}|#[0-9a-fA-F]{6}", word), word
    digits = word[1:] if len(word) == 7 else "".join(2 * d for d in word[1:])
    return " ".join(n(int(digits[i:i + 2], 16) / 255) for i in (0, 2, 4))


def arc(start, rx, ry, turn, large, sweep, end):
    """The pieces of an arc, each of a quarter at most, as Bezier curves. All arcs of the set are of circles."""
    assert rx == ry and not turn, "an arc of an ellipse"
    (x1, y1), (x2, y2), r = start, end, rx
    half = math.hypot(x2 - x1, y2 - y1) / 2
    r = max(r, half)
    off = math.sqrt(max(0, r * r - half * half)) * (1 if large == sweep else -1) / (2 * half)
    cx, cy = (x1 + x2) / 2 + off * (y2 - y1), (y1 + y2) / 2 - off * (x2 - x1)
    a, b = math.atan2(y1 - cy, x1 - cx), math.atan2(y2 - cy, x2 - cx)
    if sweep and b <= a:
        b += 2 * math.pi
    if not sweep and b >= a:
        b -= 2 * math.pi
    count = max(1, math.ceil(abs(b - a) / (math.pi / 2) - 1e-6))
    step = (b - a) / count
    k = 4 / 3 * math.tan(step / 4) * r
    for i in range(count):
        p, q = a + i * step, a + (i + 1) * step
        yield ((cx + r * math.cos(p) - k * math.sin(p), cy + r * math.sin(p) + k * math.cos(p)),
               (cx + r * math.cos(q) + k * math.sin(q), cy + r * math.sin(q) - k * math.cos(q)),
               end if i == count - 1 else (cx + r * math.cos(q), cy + r * math.sin(q)))


def path(words, at):
    """The path as PDF, each point moved by `at`."""
    parts = re.findall(r"[A-Za-z]|-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?", words)
    out, i, here, first = [], 0, None, None
    while i < len(parts):
        letter = parts[i]
        long = {"M": 2, "L": 2, "A": 7, "Z": 0}[letter]
        values, i = [float(v) for v in parts[i + 1:i + 1 + long]], i + 1 + long
        if letter == "Z":
            out.append("h")
            here = first
        elif letter == "A":
            end = (values[5], values[6])
            for curve in arc(here, *values[:3], values[3] != 0, values[4] != 0, end):
                out.append(" ".join(n(v) for p in curve for v in at(*p)) + " c")
            here = end
        else:
            here = tuple(values)
            first = here if letter == "M" else first
            out.append(" ".join(n(v) for v in at(*here)) + (" m" if letter == "M" else " l"))
    return out


def unpacked(data):
    """(wide, high, its pixels in RGB, over white) of a PNG with 8 bits, as its specification says (w3.org/TR/png)."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    at, packed = 8, b""
    while at < len(data):
        long, kind = int.from_bytes(data[at:at + 4]), data[at + 4:at + 8]
        body = data[at + 8:at + 8 + long]
        if kind == b"IHDR":
            wide, high = int.from_bytes(body[:4]), int.from_bytes(body[4:8])
            bits, form, *_, laced = body[8:13]
            assert bits == 8 and form in (2, 6) and not laced, (bits, form, laced)
        packed += body if kind == b"IDAT" else b""
        at += 12 + long
    step = 3 if form == 2 else 4
    raw, row, out = zlib.decompress(packed), bytearray(wide * step), bytearray()
    for y in range(high):
        begin = y * (wide * step + 1)
        way, new = raw[begin], bytearray(raw[begin + 1:begin + 1 + wide * step])
        for x in range(len(new)) if way else ():
            left, above = new[x - step] if x >= step else 0, row[x]
            if way == 1:
                more = left
            elif way == 2:
                more = above
            elif way == 3:
                more = (left + above) // 2
            else:
                corner = row[x - step] if x >= step else 0
                guess = left + above - corner
                more = min((left, above, corner), key=lambda v: abs(guess - v))
            new[x] = (new[x] + more) & 255
        row = new
        if step == 3:
            out += new
        else:
            for x in range(0, len(new), 4):
                a = new[x + 3]
                out += bytes((v * a + 255 * (255 - a)) // 255 for v in new[x:x + 3]) if a < 255 else new[x:x + 3]
    return wide, high, bytes(out)


class Letters:
    """The letters that a sheet uses, each with a number of its own, in the first of the fonts that has it."""

    def __init__(self, fonts):
        self.fonts, self.used = fonts, [{} for _ in fonts]

    def font_of(self, letter):
        return next((i for i, font in enumerate(self.fonts) if ord(letter) in font.shapes), 0)

    def shape(self, letter):
        return self.fonts[self.font_of(letter)].shapes.get(ord(letter), 0)

    def wide(self, text):
        return sum(self.fonts[self.font_of(c)].wide(self.shape(c)) for c in text)

    def ink(self, text):
        """From the left end of the first letter to the right end of the last one."""
        ends = [(self.fonts[self.font_of(c)], self.shape(c)) for c in (text[0], text[-1])]
        (first, a), (last, b) = ends
        left, right = first.ink(a) or (0, 0), last.ink(b) or (0, last.wide(b))
        return self.wide(text) - left[0] - (last.wide(b) - right[1])

    def runs(self, text):
        """(font, its codes) for each piece of the text in one font."""
        out = []
        for c in text:
            i = self.font_of(c)
            code = self.used[i].setdefault(c, len(self.used[i]) + 1)
            if out and out[-1][0] == i:
                out[-1][1].append(code)
            else:
                out.append((i, [code]))
        return out


def measured(meta, lines, letters, px):
    """{number of a line of text: how much wider it has to be}. The set says how wide each size and each field of the title block is;
    a line that it says nothing about gets what is usual on its sheet."""
    out = {}
    boxes = {a["id"]: a for a in meta["annotations"]}
    for group in {l["group"] for l in lines} & set(boxes):
        mine = [i for i, l in enumerate(lines) if l["group"] == group]
        a = boxes[group]
        quad, box = a.get("text_quad"), a["text_box"]
        wide = math.dist(quad[0], quad[1]) if quad else box[2] - box[0]
        inks = [letters.ink(lines[i]["text"]) * lines[i]["size"] / 1000 for i in mine]
        out.update((i, wide / px / max(inks)) for i in mine)
    for field in (meta["drawing"]["sheet"] or {}).get("fields", []):
        for i, l in enumerate(lines):
            at = {"start": field["box"][0], "middle": (field["box"][0] + field["box"][2]) / 2, "end": field["box"][2]}[l["anchor"]]
            if l["text"] == field["text"] and abs(l["x_px"] - at) < 6 and field["box"][1] - 4 < l["y_px"] < field["box"][3] + 6:
                out[i] = (field["box"][2] - field["box"][0]) / px / (letters.ink(l["text"]) * l["size"] / 1000)
    usual = statistics.median(out.values()) if out else 1
    return [min(2, max(0.4, out.get(i, usual))) for i in range(len(lines))]


def pdf(svg, meta, fonts):
    """(the PDF, its texts)"""
    root = ET.fromstring(svg)
    x0, y0, wide, high = (float(v) for v in root.get("viewBox").split())
    sheet = meta["drawing"]["sheet"]
    k = PAPERS[sheet["paper"]] / 25.4 * 72 / max(wide, high) if sheet else 0.75
    px = meta["drawing"]["image"]["width"] / wide
    at = lambda x, y: ((x - x0) * k, (high - (y - y0)) * k)
    looks, out, images, lines, letters = {}, [], [], [], Letters(fonts)

    def walk(element, group):
        assert element.tag.startswith(SVG), element.tag
        kind = element.tag.removeprefix(SVG)
        known = {"class", "id", "data-kind", "data-text", "style"}
        if kind in ("svg", "g"):
            assert kind == "svg" or not set(element.attrib) - known, element.attrib
            for child in element:
                walk(child, element.get("id") or group)
            return
        if kind == "style":
            looks.update(styles(element.text))
            return
        look = looks.get(element.get("class"), {}) | properties(element.get("style", ""))
        if kind == "rect":
            assert element.get("class") == "paper" and look["fill"] == "#fff", element.attrib
            return
        if kind == "image":
            source = element.get("href") or element.get(LINK + "href")
            assert source.startswith("data:image/png;base64,")
            picture = unpacked(base64.b64decode(source.split(",", 1)[1]))
            x, y, w, h = (float(element.get(a)) for a in ("x", "y", "width", "height"))
            assert abs(picture[0] / picture[1] / (w / h) - 1) < 0.02, "a picture that is stretched"
            (left, low), images_name = at(x, y + h), f"P{len(images)}"
            images.append(picture)
            out.append(f"q {n(w * k)} 0 0 {n(h * k)} {n(left)} {n(low)} cm /{images_name} Do Q")
            return
        if kind == "text":
            assert not set(element.attrib) - known - {"x", "y", "font-size", "text-anchor", "transform"} and not len(element), element.attrib
            x, y = float(element.get("x")), float(element.get("y"))
            lines.append({"group": group, "text": element.text, "size": float(element.get("font-size")), "x": x, "y": y,
                          "anchor": element.get("text-anchor", "start"), "turn": element.get("transform"), "fill": look["fill"],
                          "x_px": (x - x0) * px, "y_px": (y - y0) * px})
            out.append(len(lines) - 1)
            return
        if kind == "circle":
            x, y, r = (float(element.get(a)) for a in ("cx", "cy", "r"))
            words = f"M{x + r} {y}A{r} {r} 0 0 1 {x - r} {y}A{r} {r} 0 0 1 {x + r} {y}Z"
        else:
            assert kind == "path" and not set(element.attrib) - known - {"d"}, (kind, element.attrib)
            words = element.get("d")
        drawn = path(words, at)
        if look["fill"] != "none":
            assert look["stroke"] == "none", look
            out.append(f"{colour(look['fill'])} rg\n" + "\n".join(drawn) + "\nf")
            return
        dash = [float(v) * k for v in look.get("stroke-dasharray", "").replace(",", " ").split()]
        out.append(f"{colour(look['stroke'])} RG {n(float(look['stroke-width']) * k)} w [{' '.join(map(n, dash))}] 0 d "
                   f"{('butt', 'round', 'square').index(look.get('stroke-linecap', 'butt'))} J "
                   f"{('miter', 'round', 'bevel').index(look.get('stroke-linejoin', 'miter'))} j\n" + "\n".join(drawn) + "\nS")

    walk(root, None)
    wider = measured(meta, lines, letters, px)
    content = "\n".join(o if isinstance(o, str) else written(lines[o], wider[o], letters, at, k) for o in out)
    return packed(content, images, letters, [wide * k, high * k]), [l["text"] for l in lines]


def written(line, wider, letters, at, k):
    x, y, turn = line["x"], line["y"], 0.0
    long = letters.wide(line["text"]) * line["size"] / 1000 * wider
    x -= {"start": 0, "middle": long / 2, "end": long}[line["anchor"]]
    if line["turn"]:
        turn, cx, cy = (float(v) for v in re.fullmatch(r"rotate\((\S+) (\S+) (\S+)\)", line["turn"]).groups())
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        x, y = cx + c * (x - cx) - s * (y - cy), cy + s * (x - cx) + c * (y - cy)
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    (left, low), out = at(x, y), []
    for font, codes in letters.runs(line["text"]):
        out.append(f"/F{font} {n(line['size'] * k)} Tf <{''.join(f'{code:04x}' for code in codes)}> Tj")
    return (f"BT {colour(line['fill'])} rg {n(100 * wider)} Tz {c:.6f} {-s:.6f} {s:.6f} {c:.6f} {n(left)} {n(low)} Tm "
            + " ".join(out) + " ET")


def packed(content, images, letters, size):
    """The file: its objects, a table of their places, and the root."""
    objects = [None, b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b""]

    def add(head, data=None):
        if data is not None:
            data = zlib.compress(data, 9)
            head = head[:-2] + b"/Filter/FlateDecode/Length %d>>\nstream\n" % len(data) + data + b"\nendstream"
        objects.append(head)
        return len(objects) - 1

    page = add(b"<<>>", content.encode("ascii"))
    shown = [add(b"<</Type/XObject/Subtype/Image/Width %d/Height %d/ColorSpace/DeviceRGB/BitsPerComponent 8>>" % (w, h), data)
             for w, h, data in images]
    named = []
    for i, (font, used) in enumerate(zip(letters.fonts, letters.used)):
        if not used:
            continue
        shapes = [font.shapes.get(ord(c), 0) for c in used]
        name = b"/PDFSVG+" + font.name.encode()
        file = add(b"<<>>", font.only(shapes))
        said = add(b"<</Type/FontDescriptor/FontName%s/Flags 4/FontBBox[%s]/ItalicAngle 0/Ascent %d/Descent %d/CapHeight 729/StemV 80"
                   b"/FontFile2 %d 0 R>>" % (name, " ".join(map(str, font.box)).encode(), font.up, font.down, file))
        places = add(b"<<>>", b"\0\0" + b"".join(s.to_bytes(2) for s in shapes))
        widths = " ".join(n(font.wide(s)) for s in shapes).encode()
        inner = add(b"<</Type/Font/Subtype/CIDFontType2/BaseFont%s/CIDSystemInfo<</Registry(Adobe)/Ordering(Identity)/Supplement 0>>"
                    b"/FontDescriptor %d 0 R/DW 600/W[1[%s]]/CIDToGIDMap %d 0 R>>" % (name, said, widths, places))
        rows = [f"<{code:04x}> <{c.encode('utf-16-be').hex()}>" for c, code in used.items()]
        blocks = "".join(f"{len(rows[a:a + 100])} beginbfchar\n" + "\n".join(rows[a:a + 100]) + "\nendbfchar\n" for a in range(0, len(rows), 100))
        unicode = add(b"<<>>", ("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CMapName /A def\n/CMapType 2 def\n"
                                "1 begincodespacerange\n<0000> <ffff>\nendcodespacerange\n" + blocks
                                + "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n").encode("ascii"))
        named.append((i, add(b"<</Type/Font/Subtype/Type0/BaseFont%s/Encoding/Identity-H/DescendantFonts[%d 0 R]/ToUnicode %d 0 R>>"
                             % (name, inner, unicode))))
    fonts = "".join(f"/F{i} {o} 0 R" for i, o in named)
    pictures = "".join(f"/P{i} {o} 0 R" for i, o in enumerate(shown))
    objects[3] = (f"<</Type/Page/Parent 2 0 R/MediaBox[0 0 {n(size[0])} {n(size[1])}]/Contents {page} 0 R"
                  f"/Resources<</Font<<{fonts}>>/XObject<<{pictures}>>>>>>").encode()
    out, places = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n"), []
    for i, data in enumerate(objects[1:], 1):
        places.append(len(out))
        out += b"%d 0 obj\n" % i + data + b"\nendobj\n"
    table = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % len(objects) + b"".join(b"%010d 00000 n \n" % p for p in places)
    return bytes(out + b"trailer\n<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (len(objects), table))


def made(folder, names):
    fonts, out = [Font(f) for f in FONTS], {}
    (folder / "pdf").mkdir(exist_ok=True)
    for name in names:
        svg = (folder / "sheets" / f"{name}.svg").read_text(encoding="utf-8")
        meta = json.loads((folder / "sheets" / f"{name}.meta.json").read_text(encoding="utf-8"))
        data, out[name] = pdf(svg, meta, fonts)
        (folder / "pdf" / f"{name}.pdf").write_bytes(data)
    return out


def main(folder, *names):
    folder = pathlib.Path(folder).resolve()
    names = names or [s["id"] for s in json.loads((folder / "sample.json").read_text(encoding="utf-8")) if not s["dirty"]]
    with concurrent.futures.ProcessPoolExecutor(5) as pool:
        texts = {k: v for part in pool.map(made, [folder] * 5, [names[i::5] for i in range(5)]) for k, v in part.items()}
    (folder / "pdf" / "texts.json").write_text(json.dumps(texts, ensure_ascii=False, indent=0), encoding="utf-8")
    print(f"{len(texts)} PDFs in {folder / 'pdf'}, {sum(map(len, texts.values()))} lines of text")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(*sys.argv[1:])
