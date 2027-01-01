"""Made-up sheets with one view and no thickness (#359): no part can come from them, and their sketch has to carry their sizes.

python3 -I tests/outlines/make.py <folder> [name ...]     all sheets, or these: each as .pdf and .png, with its .truth.json

The truth has the corners of the outline in mm, the rounds, the sizes with the two places that each one holds, and what the sketch has
to make of them: which sizes are more than it needs (`over`), which do not agree with the lines (`off`), and whether the sizes hold
all of the outline (`whole`). All of it is made up; none is a real part. Original code; it draws with tests/drawings/pen.py and
tests/sheets/paper.py.
"""

import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "sheets")]
from paper import Paper, pen  # noqa: E402
from raster import picture  # noqa: E402
from styles import Luck, looks  # noqa: E402

DIA, DEG = "\u00d8", "\u00b0"
# Each size: how it runs, its two places, how far away its line stands in points, and its number.
SHEETS = {
    "right-angles": {
        "corners": [(0, 0), (80, 0), (80, 20), (35, 20), (35, 50), (0, 50)],
        "sizes": [("across", (0, 0), (80, 0), -36, 80), ("across", (0, 50), (35, 50), 30, 35), ("up", (80, 0), (80, 20), -30, 20),
                  ("up", (0, 0), (0, 50), 34, 50)],
    },
    "slope": {  # 40 along the slope: 32 to the left and 24 up
        "corners": [(0, 0), (70, 0), (70, 24), (38, 48), (0, 48)],
        "sizes": [("across", (0, 0), (70, 0), -36, 70), ("across", (0, 48), (38, 48), 30, 38), ("up", (0, 0), (0, 48), 34, 48),
                  ("along", (38, 48), (70, 24), 26, 40)],
    },
    "angle": {
        "corners": [(0, 0), (80, 0), (80, 36), (36 / math.tan(math.radians(60)), 36)],
        "sizes": [("across", (0, 0), (80, 0), -36, 80), ("up", (80, 0), (80, 36), -30, 36)],
        "angles": [((0, 0), 0, 60, 60, 60)],
    },
    "circle": {
        "corners": [(0, 0), (70, 0), (70, 44), (0, 44)],
        "holes": [(24, 18, 12)],
        "sizes": [("across", (0, 0), (70, 0), -62, 70), ("across", (0, 0), (24, 18), -34, 24), ("up", (0, 0), (0, 44), 62, 44),
                  ("up", (0, 0), (24, 18), 34, 18)],
    },
    "open-chain": {  # nothing says how wide the last step is, and nothing how wide all is
        "corners": [(0, 0), (84, 0), (84, 15), (52, 15), (52, 28), (22, 28), (22, 40), (0, 40)],
        "sizes": [("across", (0, 40), (22, 40), 30, 22), ("across", (22, 28), (52, 28), 64, 30), ("up", (84, 0), (84, 15), -30, 15),
                  ("up", (84, 0), (52, 28), -58, 28), ("up", (0, 0), (0, 40), 34, 40)],
        "whole": False,
    },
    "one-too-many": {
        "corners": [(0, 0), (84, 0), (84, 15), (52, 15), (52, 28), (22, 28), (22, 40), (0, 40)],
        "sizes": [("across", (0, 0), (84, 0), -62, 84), ("across", (0, 0), (22, 0), -34, 22), ("across", (22, 0), (52, 0), -34, 30),
                  ("across", (52, 0), (84, 0), -34, 32), ("up", (84, 0), (84, 15), -30, 15), ("up", (84, 0), (52, 28), -58, 28),
                  ("up", (0, 0), (0, 40), 34, 40)],
        "over": 1,
    },
    "contradiction": {  # 22 + 30 + 32 is 84, and the sheet says 88
        "corners": [(0, 0), (84, 0), (84, 15), (52, 15), (52, 28), (22, 28), (22, 40), (0, 40)],
        "sizes": [("across", (0, 0), (84, 0), -62, 88), ("across", (0, 0), (22, 0), -34, 22), ("across", (22, 0), (52, 0), -34, 30),
                  ("across", (52, 0), (84, 0), -34, 32), ("up", (84, 0), (84, 15), -30, 15), ("up", (84, 0), (52, 28), -58, 28),
                  ("up", (0, 0), (0, 40), 34, 40)],
        "off": [88],
    },
}
PLACE, SCALE, DOTS = (250, 215), 1.6, 170  # of the lower left corner in points; 1.6:1; dots per inch of the picture


def told(value):
    return f"{value:g}"


def size(s, how, a, b, off, value):
    """A length whose line stands `off` points away from its first place; its extension lines reach both places."""
    (x1, y1), (x2, y2) = s.at(*a), s.at(*b)
    if how == "along":
        s.across(a, b, off, told(value), value)
        return
    k = 0 if how == "across" else 1
    p, q = ((x1, y1 + off), (x2, y1 + off)) if k == 0 else ((x1 - off, y1), (x1 - off, y2))
    for (u, v), (x, y) in (((x1, y1), p), ((x2, y2), q)):
        long = math.hypot(x - u, y - v)
        c, d = (x - u) / long, (y - v) / long
        s.line(u + 2 * c, v + 2 * d, x + 4 * c, y + 4 * d, 0.25)
    turn = 90 * k
    s.arrow(*p, turn + 180)
    s.arrow(*q, turn)
    s.line(*p, *q, 0.25)
    half, (x, y) = s.wide(told(value)) / 2, ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
    s.text(*((x - half, y + 3) if k == 0 else (x - 3, y - half)), told(value), turn=turn)


def draw(s, sheet):
    s.unit = pen.MM * SCALE
    s.frame([("TITLE", "OUTLINE"), ("DIMENSIONS IN", "MM"), ("SCALE", "1.6:1")], notes=("MADE UP. NO REAL PART.",))
    s.view(*PLACE)
    s.edge(sheet["corners"], close=True, width=1.4)
    for one in sheet["sizes"]:
        size(s, *one)
    for (x, y), start, end, r, value in sheet.get("angles", ()):
        s.corner(x, y, start, end, r, told(value) + DEG, value)
    for x, y, d in sheet.get("holes", ()):
        cx, cy = s.at(x, y)
        s.arc(cx, cy, d / 2 * s.unit, width=1.4)
        s.leader(x, y, d / 2, 50, 14, DIA + told(d), d)
    return s


def truth(sheet):
    return {"unit": "mm", "corners": sheet["corners"], "holes": sheet.get("holes", []),
            "sizes": [[how, a, b, value] for how, a, b, _, value in sheet["sizes"]],
            "angles": [value for *_, value in sheet.get("angles", ())], "over": sheet.get("over", 0), "off": sheet.get("off", []),
            "whole": sheet.get("whole", True)}


def pdf(name):
    return draw(pen.Sheet(size=11), SHEETS[name]).pdf()


def png(name):
    """The same sheet as a clean picture of the screen, its letters drawn as lines."""
    look = {**looks("screenshot", Luck(f"outline/{name}")), "dpi": DOTS, "letters": "lines", "hand": None, "size": 12}
    return picture(draw(Paper(842, 595, look), SHEETS[name]), name, Luck(name))[0]


def write(folder, name):
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}.pdf").write_bytes(pdf(name))
    (folder / f"{name}.png").write_bytes(png(name))
    (folder / f"{name}.truth.json").write_text(json.dumps(truth(SHEETS[name]), indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    for each in sys.argv[2:] or SHEETS:
        write(sys.argv[1], each)
    print(f"{len(sys.argv[2:] or SHEETS)} sheets, each as PDF and as PNG at {DOTS} dots per inch")
