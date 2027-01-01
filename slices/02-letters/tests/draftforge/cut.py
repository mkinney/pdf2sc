"""Cuts the sizes out of sheets of DraftForge (#525): the ink of each size and what it says.

    python3 -I slices/02-letters/tests/draftforge/cut.py FOLDER      writes cases.tsv beside this file

FOLDER has the sheets as PDF, as `tools/draftforge/topdf.py` makes them from the SVG of the set: there each line of text is one
`BT ... ET` with its letters, and the table of the font says which letter each code is. So the true text comes out of the sheet itself,
and nobody reads it by eye. The outlines of the letters come from `pdftocairo -svg` (poppler, a program that runs by hand for this and is
no part of anything here). Names, titles and numbers of drawings are left out. Original code, no packages.
"""

import math
import pathlib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
import zlib

HERE = pathlib.Path(__file__).resolve().parent
SVG, LINK = "{http://www.w3.org/2000/svg}", "{http://www.w3.org/1999/xlink}href"
SIZE = re.compile(r"(\d+ ?[xX] )?(S?Ø|R|M|C)? ?\d+(\.\d+)?( ?[xX] ?\d+(\.\d+)?°?)?( ?[Hh]\d+)?°?( (THRU|H\d+))?")
CAPITAL = 0.729  # of DejaVu Sans, in heights of the font
EDGE = 30  # points: the numbers of the frame stand so near to the edge of the paper


def streams(data):
    return [zlib.decompress(m[1]) for m in re.finditer(rb"/FlateDecode/Length \d+>>\nstream\n(.*?)\nendstream", data, re.S)]


def texts(data):
    """[(text, height of the font, turn against the clock, left, foot)] in the order in which they are drawn."""
    content, *others = streams(data)
    fonts = [dict(re.findall(rb"<([0-9a-f]{4})> <([0-9a-f]+)>", s)) for s in others if b"beginbfchar" in s]
    out = []
    for block in re.findall(rb"BT (.*?) ET", content, re.S):
        a, b, _, _, x, y = (float(v) for v in re.search(rb"Tz (\S+) (\S+) (\S+) (\S+) (\S+) (\S+) Tm", block).groups())
        said, size = "", 0.0
        for font, high, codes in re.findall(rb"/F(\d) (\S+) Tf <([0-9a-f]+)> Tj", block):
            size = float(high)
            table = fonts[min(int(font), len(fonts) - 1)]
            said += "".join(bytes.fromhex(table[codes[i:i + 4]].decode()).decode("utf-16-be") for i in range(0, len(codes), 4))
        out.append((said, size, math.degrees(math.atan2(b, a)), x, y))
    return out


def outline(words):
    """The corners of a path of letters: lines and cubic curves."""
    parts, rings, i = re.findall(r"[MLCZ]|-?[\d.]+", words), [], 0
    while i < len(parts):
        letter, long = parts[i], {"M": 2, "L": 2, "C": 6, "Z": 0}[parts[i]]
        v, i = [float(n) for n in parts[i + 1:i + 1 + long]], i + 1 + long
        if letter == "M":
            rings.append([(v[0], v[1])])
        elif letter == "L":
            rings[-1].append((v[0], v[1]))
        elif letter == "C":
            p = [rings[-1][-1], (v[0], v[1]), (v[2], v[3]), (v[4], v[5])]
            for k in range(1, 7):
                t, u = k / 6, 1 - k / 6
                w = (u ** 3, 3 * u * u * t, 3 * u * t * t, t ** 3)
                rings[-1].append(tuple(sum(w[n] * p[n][axis] for n in range(4)) for axis in (0, 1)))
    return [r for r in rings if len(r) > 2]


def letters(svg):
    """[(x, y, its outline)] for each letter on the page, in their order."""
    root, shapes, out = ET.fromstring(svg), {}, []
    for g in root.iter(SVG + "g"):
        if g.get("id", "").startswith("glyph"):
            shapes["#" + g.get("id")] = [r for p in g.iter(SVG + "path") for r in outline(p.get("d"))]
    for use in root.iter(SVG + "use"):
        if use.get(LINK) in shapes:
            x, y = float(use.get("x")), float(use.get("y"))
            out.append([[(x + u, y + v) for u, v in ring] for ring in shapes[use.get(LINK)]])
    return out, float(root.get("viewBox").split()[2]), float(root.get("viewBox").split()[3])


def cases(path):
    svg = subprocess.run(["pdftocairo", "-svg", str(path), "-"], capture_output=True, check=True).stdout
    drawn, wide, high = letters(svg)
    said = texts(path.read_bytes())
    if sum(len(t[0]) for t in said) != len(drawn):
        raise ValueError(f"{path.name}: {sum(len(t[0]) for t in said)} letters in the text and {len(drawn)} on the page")
    at_edge = lambda x, y: min(x, wide - x) < EDGE or min(y, high - y) < EDGE
    framed = any(text in ("A", "B") and at_edge(x, y) for text, _, _, x, y in said)
    for text, size, turn, x, y in said:
        own, drawn = drawn[:len(text)], drawn[len(text):]
        if not SIZE.fullmatch(text) or (framed and len(text) == 1 and at_edge(x, y)):
            continue
        # Set level, as it is read.
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        rings = [[[(c * u - s * v, s * u + c * v) for u, v in ring] for ring in letter] for letter in own if letter]
        points = [p for letter in rings for ring in letter for p in ring]
        left, top = min(p[0] for p in points), min(p[1] for p in points)
        right, foot = max(p[0] for p in points), max(p[1] for p in points)
        cell = lambda v: str(round(100 * v))
        ink = " ".join("F " + " / ".join(" ".join(f"{cell(u - left)},{cell(v - top)}" for u, v in ring) for ring in letter) for letter in rings)
        yield path.stem, f"{x:.1f},{high - y:.1f}", f"{turn:.0f}", text, cell(CAPITAL * size), cell(right - left), cell(foot - top), ink


def main(folder):
    rows = [row for path in sorted(pathlib.Path(folder).glob("*.pdf")) for row in cases(path)]
    head = ["# Cut out of DraftForge by Siddhartha Datta, CC BY 4.0. Source, changes and the line of the author about training: README.md",
            "sheet\tplace\tturned\tsays\tcap\twide\thigh\tink"]
    (HERE / "cases.tsv").write_text("\n".join([*head, *("\t".join(r) for r in rows)]) + "\n", encoding="utf-8")
    print(f"{len(rows)} sizes of {len({r[0] for r in rows})} sheets")
    print(", ".join(r[3] for r in rows))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main(*sys.argv[1:])
