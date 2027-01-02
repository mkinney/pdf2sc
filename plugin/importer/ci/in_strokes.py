"""For test_import.py (#581): sheets whose file holds each dash as a line of its own, in the pen that draws the sizes too, with the measures
that were counted in a drawing by Autodesk Fusion: dashes of 6.8 points with gaps of 3.4, the first and the last one fitted so that both ends
touch the edge, thin lines of 0.72 and an outline of 1.02 points, and each centre mark a small cross with four lines. Once the plate, and once
a block with a groove and a cross hole. And blocks with a hole that ends in them, whose floor is too short for a row. Original code. By itself it writes both: python3 -I in_strokes.py <folder>."""

import math
import pathlib
import random
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, box, pen, rod  # noqa: E402

DASH, GAP, THIN, OUTLINE = 6.8, 3.4, 0.72, 1.02


class Strokes(pen.Sheet):
    def line(self, x1, y1, x2, y2, width=THIN, dash=""):
        super().line(x1, y1, x2, y2, OUTLINE if width == 1.0 else THIN, dash)

    def arc(self, x, y, r, start=0, end=360, width=OUTLINE, dash="", force=None):
        super().arc(x, y, r, start, end, OUTLINE if width == 1.0 else width, dash, force)

    def along(self, a, b, strokes):
        """Strokes between two points of the sheet, each from one length to another one."""
        long = math.dist(a, b)
        for ends in strokes:
            (x1, y1), (x2, y2) = ([p + (q - p) * t / long for p, q in zip(a, b)] for t in ends)
            self.line(x1, y1, x2, y2)

    def hidden(self, a, b):
        """From edge to edge: as many dashes as fit, and what is left goes to the first and the last one."""
        a, b = self.at(*a), self.at(*b)
        long = math.dist(a, b)
        inner = round((long - 2 * DASH - GAP) / (DASH + GAP))
        first = (long - inner * (DASH + GAP) - GAP) / 2
        starts = [first + GAP + i * (DASH + GAP) for i in range(inner)]
        self.along(a, b, [(0, first), *((s, s + DASH) for s in starts), (long - first, long)])

    def hole(self, x, y, d, centre=True, dash=""):
        super().hole(x, y, d, centre=False)
        (x, y), far = self.at(x, y), d / 2 * self.unit + 6
        for a, b in (((x - far, y), (x + far, y)), ((x, y - far), (x, y + far))):
            self.along(a, b, [(0, far - 2 * GAP), (far - GAP, far + GAP), (far + 2 * GAP, 2 * far)])


def sheet(title, scale):
    s = Strokes(size=11, scale=scale)
    rows = [("TITLE", title), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", f"{scale}:1"), ("PROJECTION", "THIRD ANGLE")]
    s.frame(rows, notes=("MADE UP. NO REAL PART.",))
    return s


def plate():
    """60 x 40 x 10 with one hole: only its hidden lines say how far the hole goes."""
    s = sheet("PLATE", 2).view(150, 130)
    box(s, 60, 10)
    for x in (24, 36):
        s.hidden((x, 0), (x, 10))
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((60, 0), (60, 10), -34, "10", 10)
    s.view(150, 260)
    box(s, 60, 40)
    s.hole(30, 20, 12)
    s.leader(30, 20, 6, 40, 40, f"{DIA}12", 12, drop=60)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((0, 40), (30, 40), 24, "30", 30)
    s.across((60, 0), (60, 20), -34, "20", 20)
    return s, 60 * 40 * 10 - rod(12, 10), (60, 40, 10)


def grooved():
    """60 x 40 x 30, a groove from front to back in its top, and a hole from side to side below it."""
    s = sheet("GROOVED BLOCK", 1).view(150, 200)
    s.edge([(0, 0), (60, 0), (60, 30), (40, 30), (40, 22), (20, 22), (20, 30), (0, 30)], close=True)
    for z in (6, 14):
        s.hidden((0, z), (60, z))
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((0, 0), (0, 30), 34, "30", 30)
    s.across((0, 30), (20, 30), 24, "20", 20)
    s.across((20, 30), (40, 30), 24, "20", 20)
    s.view(480, 200)
    box(s, 40, 30)
    s.hidden((0, 22), (40, 22))
    s.hole(20, 10, 8)
    s.leader(20, 10, 4, -40, 60, f"{DIA}8", 8, drop=60)
    s.across((0, 0), (40, 0), -48, "40", 40)
    s.across((0, 0), (20, 0), -24, "20", 20)
    s.across((40, 0), (40, 10), -34, "10", 10)
    s.across((40, 22), (40, 30), -34, "8", 8)
    s.view(150, 390)
    box(s, 60, 40)
    for x in (20, 40):
        s.edge([(x, 0), (x, 40)])
    for y in (16, 24):
        s.hidden((0, y), (60, y))
    return s, 60 * 40 * 30 - 20 * 8 * 40 - rod(8, 60), (60, 40, 30)


IN_STROKES = {"plate-in-strokes": plate, "groove-in-strokes": grooved}


class Blind(Strokes):
    """Its short hidden lines are two fitted strokes, or one. `starts`: chance, when the pattern begins anywhere instead; `own`: the hidden
    lines have a pen of their own."""
    starts, own = None, False

    def hidden(self, a, b):
        begin, long = len(self.out), math.dist(self.at(*a), self.at(*b))
        if self.starts:
            at = -self.starts.random() * (DASH + GAP)
            ends = [(at + i * (DASH + GAP), at + i * (DASH + GAP) + DASH) for i in range(math.ceil((long - at) / (DASH + GAP)))]
            self.along(self.at(*a), self.at(*b), [(max(p, 0), min(q, long)) for p, q in ends if q > 0.01])
        elif long < 1.5 * DASH:
            self.along(self.at(*a), self.at(*b), [(0, long)])
        else:
            super().hidden(a, b)
        if self.own:
            self.out[begin:] = [o.replace(f"{THIN} w", "0.5 w", 1) for o in self.out[begin:]]


def blind(wide, deep, said, own, starts):
    """60 x 40 x 20 with a hole from above that ends in it, and its flat floor. `said`: what the sheet says of its depth."""
    s = Blind(size=11)
    s.own, s.starts = own, starts
    rows = [("TITLE", "BLOCK"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")]
    s.frame(rows, notes=("ALL HOLES THROUGH",) if said == "note" else ())
    s.view(150, 200)
    box(s, 60, 20)
    walls = [30 - wide / 2, 30 + wide / 2]
    for x in walls:
        s.hidden((x, 20), (x, 20 - deep))
    s.hidden(*((x, 20 - deep) for x in walls))
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((60, 0), (60, 20), -34, "20", 20)
    s.view(150, 360)
    box(s, 60, 40)
    s.hole(30, 20, wide)
    s.leader(30, 20, wide / 2, 40, 40, f"{DIA}{wide}" + (f" {deep} DEEP" if said == "words" else ""), wide, drop=60)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((0, 40), (30, 40), 24, "30", 30)
    s.across((60, 0), (60, 20), -34, "20", 20)
    return s, 60 * 40 * 20 - rod(wide, deep)


def no_hole_through_its_floor(host, scratch, measure, sizes, own, anywhere):
    """A floor of one stroke or two is no row, and walls without a floor are a hole that goes through. Each sheet gives the right part, a
    question, or a size to check. In a pen of its own a hole with its depth in words is built, as it was before its walls were seen."""
    count = 0
    for wide in (2, 5, 6, 7):
        for deep, said in ((19, None), (19, "note"), (16, "words")):
            name = f"blind-{wide}-{deep}-{said}-{own}-{anywhere}"
            s, volume = blind(wide, deep, said, own, random.Random(name) if anywhere else None)
            path = scratch / f"{name}.pdf"
            path.write_bytes(s.pdf())
            reply, (measured, listed) = host.open(path, measure, sizes)
            is_right = [math.isclose(b["volume_mm3"], volume, rel_tol=1e-6) for b in measured["bodies"]] == [True]
            marked = [p["name"] for p in listed["parameters"] if p["comment"].startswith("?? check this: ")]
            rows = [i["title"] for i in reply["loss_report"]["items"]]
            assert is_right or marked or not measured["bodies"], (name, "another part, and nothing says so", rows)
            assert is_right or said != "words" or not own or anywhere, (name, rows)
            count += is_right
    print(f"blind holes in strokes{', in a pen of their own' if own else ''}{', begun anywhere' if anywhere else ''}: {count} of 12 right, and no other part without a mark", flush=True)


def sees_what_is_hidden(name, report):
    """No part of it is a guess, and no dash or centre mark is taken for an edge."""
    rows = [i["title"] for i in report["items"]]
    assert not any(words in r for r in rows for words in ("Guess", "are they edges", "nothing is hidden")), (name, rows)

if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(exist_ok=True)
    for name, draw in IN_STROKES.items():
        (out / f"{name}.pdf").write_bytes(draw()[0].pdf())
