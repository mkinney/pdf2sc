#!/usr/bin/env python3
"""Writes tests/cadcraft/sizes.json: for the two sheets whose ends the page's old reader does not know (#577, #578) the sizes that CADCraft wrote
into the DXF beside each PDF: what was measured, where its text stands, and between which two points its line goes. Nothing in it comes
from a reader, and the PDF is not opened: web/tests/tip.mjs believes it for that reason.
Usage: python3 -I tools/roundtrip/cadcraft_places.py [--check]   --check: writes nothing, red when the file is not what the DXF files say

The places are points of the PDF, y down. The group codes are those of Autodesk's public DXF reference. DIMENSION: 70 its kind, 42 measured, 11 the
middle of the text, 10 a point of the line, 13 and 14 what is measured, 50 the turn of the line; of a diameter 10 and 15 are its two ends.
VIEWPORT: 69 its number (1 is the paper), 10 and 41 its middle and height on the paper, 12 and 45 the same in the model. Original code."""

import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from cadcraft_dxf import entities, flat  # noqa: E402

SHEETS = pathlib.Path(__file__).resolve().parents[2] / "tests/cadcraft"
NAMES = ("plain-open-90", "plain-tick")
LINEAR, DIAMETER = 0, 3  # the lowest three bits of code 70


def point(one, code):
    return float(one[code][0]), float(one[code + 10][0])


def sizes(text):
    """[{kind, value, text, at, line}] of one DXF."""
    model, blocks = entities(text, ("DIMENSION", "MTEXT", "VIEWPORT"))
    views = {int(one[69][0]): one for some in blocks.values() for kind, one in some if kind == "VIEWPORT"}
    paper, view = views[1], views[2]
    k, middle, seen = float(view[41][0]) / float(view[45][0]), point(view, 10), point(view, 12)

    def place(p):
        x, y = (middle[i] + (p[i] - seen[i]) * k for i in (0, 1))
        return [round(x * 72 / 25.4, 2), round((float(paper[41][0]) - y) * 72 / 25.4, 2)]

    out = []
    for kind, one in model:
        if kind != "DIMENSION":
            continue
        form = int(one[70][0]) & 7
        if form == LINEAR:
            turn, at = math.radians(float(one[50][0])), point(one, 10)
            way = math.cos(turn), math.sin(turn)
            on = [sum((p[i] - at[i]) * way[i] for i in (0, 1)) for p in (point(one, 13), point(one, 14))]
            line = [[at[i] + far * way[i] for i in (0, 1)] for far in on]
        elif form == DIAMETER:
            line = [point(one, 10), point(one, 15)]
        else:
            raise ValueError(f"a dimension of the kind {form}: say first what its two points are")
        words = [flat("".join([*o.get(3, []), *o.get(1, [])])) for name, o in blocks[one[2][0]] if name == "MTEXT"]
        out.append({"kind": "length" if form == LINEAR else "diameter", "value": round(float(one[42][0]), 9), "text": " ".join(words),
                    "at": place(point(one, 11)), "line": [place(p) for p in line]})
    return out


def main(check):
    rows = []
    for name in NAMES:
        lines = ",\n".join("  " + json.dumps(size, ensure_ascii=False) for size in sizes((SHEETS / f"{name}.dxf").read_text(encoding="utf-8")))
        rows.append(f' "{name}": {{"sizes": [\n{lines}\n ]}}')
    file, text = SHEETS / "sizes.json", "{\n" + ",\n".join(rows) + "\n}\n"
    if not check:
        file.write_text(text, encoding="utf-8")
    elif file.read_text(encoding="utf-8") != text:
        sys.exit("tests/cadcraft/sizes.json is not what the DXF files say: python3 -I tools/roundtrip/cadcraft_places.py")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit(__doc__)
    main(bool(sys.argv[1:]))
