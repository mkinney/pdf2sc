"""A sheet that knows the place of all that is drawn on it (#266): the pen of tests/drawings with colours, with widths of lines and
arrows that a style chooses, and with a list of labels. Places are points of the page from its lower left corner; in the
labels they are counted from the top left corner, y down, as in tests/drawings/truth.json. Original code, no packages.
"""

import importlib.util
import math
import pathlib

import letters
import ruler
import script
from font import code, objects
from letters import CBORE, DEEP, DEG, DIA, PM
from outlines import face_of, shapes_of
from styles import BY_MACHINE, Luck

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

# Helvetica's letters from the space to the tilde, in thousandths of their size: Adobe's public metrics of the 14 fonts that each PDF
# program has. pen.py knows the capitals only.
LETTERS = dict(zip(map(chr, range(32, 127)), (
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, *[556] * 10, 278, 278, 584, 584, 584, 556, 1015,
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611,
    278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278,
    556, 500, 722, 500, 500, 500, 334, 260, 334, 584)))
LETTERS |= {DIA: 778, PM: 584, DEG: 400}
CAP = 0.72  # how high a capital or a digit is, in sizes
BLACK = (0, 0, 0)


def around(*boxes):
    return (min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes))


def apart(a, b, room=0.0):
    return a[2] + room <= b[0] or b[2] + room <= a[0] or a[3] + room <= b[1] or b[3] + room <= a[1]


def marks(dash):
    return [float(n) for n in dash.split()]


class Paper(pen.Sheet):
    def __init__(self, width, height, look):
        super().__init__(width, height, unit=1.0, signs=look["signs"], size=look["size"], digits=look["digits"])
        self.look, self.colour = look if "by_hand" in look else {**BY_MACHINE, **look}, BLACK
        self.letters = look["letters"]  # one of the forms in styles.py
        self.reach = None  # the box around what was drawn since `measure`
        self.tips = 0  # so many arrow heads are drawn
        self.labels = {"views": [], "sizes": [], "others": []}
        self.hand, self.luck = look["hand"], Luck(f"{look.get('sheet')}/ink")  # who writes now, and how the pen runs
        self.starts = Luck(f"{look.get('sheet')}/starts")  # where in its pattern each dashed line begins
        if self.look["by_hand"]:
            self.out.append("1 J 1 j")  # a pen is round

    def measure(self):
        self.reach = None
        return self

    def reaches(self, *points):
        for x, y in points:
            self.reach = around(self.reach or (x, y, x, y), (x, y, x, y))

    def ink(self, colour):
        """What is drawn from now on has this colour."""
        if colour != self.colour:
            self.colour = colour
            red, green, blue = (f"{n:.2f}" for n in colour)
            self.out.append(f"{red} {green} {blue} RG {red} {green} {blue} rg")

    def box_down(self, box):
        """A box as the labels have it: the top left corner first."""
        x1, y1, x2, y2 = box
        return [*self.shown(x1, y2), *self.shown(x2, y1)]

    # Lines
    def ribbon(self, strokes):
        """Strokes of a pen as (x, y, width): each short piece has its own width."""
        for stroke in strokes:
            self.out += [f"{w:.2f} w [] 0 d {a:.3f} {b:.3f} m {x:.3f} {y:.3f} l S" for (a, b, w), (x, y, _) in zip(stroke, stroke[1:])]

    def strokes(self, points, width, dash):
        """A dashed line as some programs write it: each dash is a line of its own, and nothing says that they belong together."""
        way = marks(dash)
        i, left = 0, way[0]
        if self.look["strokes"] == "anywhere":  # the pattern begins in a dash or in a gap, as each program likes
            gone = self.starts.between(0, 0.99 * sum(way))
            while gone >= way[i]:
                i, gone = i + 1, gone - way[i]
            left = way[i] - gone
        for (x1, y1), (x2, y2) in zip(points, points[1:]):
            long, at = math.hypot(x2 - x1, y2 - y1), 0.0
            while long - at > 1e-6:
                end = min(long, at + left)
                if i % 2 == 0:
                    super().line(*(n for t in (at, end) for n in (x1 + (x2 - x1) * t / long, y1 + (y2 - y1) * t / long)), round(width, 2))
                left -= end - at
                if left < 1e-6:
                    i, left = i + 1, way[(i + 1) % len(way)]
                at = end

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        if (much := self.look["ruled"]) or dash and self.look["strokes"]:
            if much:
                self.ribbon(ruler.dashes([(x1, y1), (x2, y2)], marks(dash), width, much, self.luck) if dash else ruler.line((x1, y1), (x2, y2), width, much, self.luck))
            else:
                self.strokes([(x1, y1), (x2, y2)], width, dash)
            self.reaches((x1, y1), (x2, y2))
            return
        super().line(x1, y1, x2, y2, round(width, 2), dash)
        self.reaches((x1, y1), (x2, y2))

    def path(self, points, width, close=False, fill=False, dash=""):
        if self.look["ruled"] and not fill:
            around_it = [*points, points[0]] if close else points
            if len(around_it) > 8:  # a line that waves
                self.ribbon([ruler.flowing(around_it, width, self.luck)])
            else:
                for p, q in zip(around_it, around_it[1:]):
                    self.ribbon(ruler.line(p, q, width, 0.7 * self.look["ruled"], self.luck))
            self.reaches(*points)
            return
        way = " ".join(f"{x:.3f} {y:.3f} {'l' if i else 'm'}" for i, (x, y) in enumerate(points)) + (" h" if close else "")
        self.out.append(f"{way} f" if fill else f"{width:.2f} w [{dash}] 0 d {way} S")
        self.reaches(*points)

    def ring(self, x, y, r, width, dash="", start=0, end=360):
        if self.look["ruled"]:
            self.ribbon(ruler.ring(x, y, r, width, self.look["ruled"], self.luck, start, end, marks(dash) if dash else None))
        elif dash and self.look["strokes"]:
            self.strokes([(x + r * math.cos(math.radians(n)), y + r * math.sin(math.radians(n))) for n in range(start, end + 1, 3)], width, dash)
        else:
            super().arc(x, y, r, start, end, width=round(width, 2), dash=dash)
        self.reaches((x - r, y - r), (x + r, y + r))

    def tip(self, x, y, angle, form=None):
        """An arrow whose tip is at (x, y) and points along `angle`."""
        a, long, form = math.radians(angle), self.look["arrow"], form or self.look["arrows"]
        if form == "none":
            return
        if self.look["by_hand"]:
            strokes, shape = ruler.arrow(x, y, angle, long, self.look["spread"], form == "fill", self.luck)
            self.ribbon([[(u, v, w * self.look["thin"] * 1.15) for u, v, w in stroke] for stroke in strokes])
            if shape:
                self.path(shape, 0, close=True, fill=True)
            return
        if form == "dot":  # a small filled round on the end of the line
            r = 0.24 * long
            self.path([(x + r * math.cos(math.radians(n)), y + r * math.sin(math.radians(n))) for n in range(0, 360, 15)], 0, close=True, fill=True)
            return
        if form == "slash":
            b, half = a + math.radians(45), long / 2
            self.path([(x - half * math.cos(b), y - half * math.sin(b)), (x + half * math.cos(b), y + half * math.sin(b))], 1.0)
            return
        ends = [(x - long * math.cos(a + s), y - long * math.sin(a + s)) for s in (self.look["spread"], -self.look["spread"])]
        self.tips += 1
        if self.look.get("worn") and form == "fill" and self.tips % 2:  # as wide at its tip as at its back, and widest between
            half = long * math.sin(self.look["spread"])
            on = lambda back, out: (x - back * long * math.cos(a) - out * half * math.sin(a), y - back * long * math.sin(a) + out * half * math.cos(a))
            lump = [(0, 0.7), (0.3, 1), (0.65, 0.8), (0.9, 0.35)]
            self.path([on(*p) for p in lump] + [on(back, -out) for back, out in reversed(lump)], 0, close=True, fill=True)
        elif form == "open":
            self.path([ends[0], (x, y), ends[1]], self.look["thin"])
        else:
            self.path([(x, y), *ends], 0, close=True, fill=True)

    # Letters
    def wide(self, words, size=None):
        if self.letters == "written":
            return script.wide(words, self.hand) * (size or self.size)
        if self.letters not in ("helvetica", "outlines"):
            return letters.wide(words, None if self.letters == "printed" else self.look["hand"]) * (size or self.size)
        drawn = lambda c: c in pen.DRAWN and (self.signs != "text" or c in (DEEP, CBORE))
        return sum(pen.DRAWN[c] if drawn(c) else LETTERS[c] / 1000 for c in words) * (size or self.size)

    def text(self, x, y, words, size=None, turn=0):
        """The words as the sheet has its letters: Helvetica, a font of our own, or lines and filled shapes that no program can copy."""
        if self.letters == "helvetica":
            super().text(x, y, words, size, turn)
            return
        look, size, co, si = self.look, size or self.size, math.cos(math.radians(turn)), math.sin(math.radians(turn))
        if self.letters == "written":
            self.ribbon([(x + (u * co - v * si) * size, y + (u * si + v * co) * size, w * size) for u, v, w in stroke] for stroke in script.write(words, self.hand, look["pen"], self.luck))
            return
        if self.letters == "outlines":  # as long as in Helvetica: the sheet with text has each number at the same place
            self.out += shapes_of(face_of(look["face"]), words, self.wide(words, size), size, (x, y, co, si), look.get("narrow", 1.0))
            return
        hand = None if self.letters == "printed" else look["hand"]
        if self.letters == "font":
            self.fonts["F2"] = lambda first: objects(first, look["hand"], look["pen"], look["named"], look["own_table"])
            shown = "".join(f"{code(c):04X}" for c in words)
            self.out.append(f"BT /F2 {size} Tf {co:.5f} {si:.5f} {-si:.5f} {co:.5f} {x:.3f} {y:.3f} Tm <{shown}> Tj ET")
            return
        u = 0
        for c in words:
            on = lambda p: (x + (u + p[0]) * size * co - p[1] * size * si, y + (u + p[0]) * size * si + p[1] * size * co)
            if self.letters == "lines":
                for stroke in letters.strokes(c, hand)[1]:
                    self.path([on(p) for p in stroke], look["pen"] * size)
            elif c != " ":  # each letter is one filled shape
                ways = [" ".join(f"{a:.3f} {b:.3f} {'l' if i else 'm'}" for i, (a, b) in enumerate(map(on, shape))) + " h" for shape in letters.shapes(c, hand, look["pen"])]
                self.out.append(" ".join(ways) + " f")
            u += letters.strokes(c, hand)[0]

    def put(self, x, y, words, size=None, turn=0):
        """Words from (x, y) on; gives the box around them, on the page."""
        size = size or self.size
        self.text(x, y, words, round(size, 2), turn)
        co, si, long = math.cos(math.radians(turn)), math.sin(math.radians(turn)), self.wide(words, size)
        plain = self.letters in ("helvetica", "outlines")
        low, high = (-0.13 if plain else -0.17) * size, (0.8 if plain else 0.92) * size  # signs reach a little under the line and above the capitals
        if self.letters == "written":  # no two signs of a hand stand as high
            low, high = (n * size for n in script.reach(words, self.hand))
        corners = [(x + u * co - v * si, y + u * si + v * co) for u in (0, long) for v in (low, high)]
        self.reaches(*corners)
        xs, ys = zip(*corners)
        return min(xs), min(ys), max(xs), max(ys)

    # Labels
    def is_size(self, words, value, kind, box, measures, line=None, count=1, turn=0, broken=False, said=None, letter="", crossed=None):
        """`measures`: the points or the round of the view that this size belongs to; `line`: the ends of its dimension line; `broken`: a piece
        of what it measures is not on the paper; `said`: another number stands there; `letter`: no number does; `crossed`: the old number beside
        it, which is crossed out."""
        more = {name: n for name, n in (("broken", broken), ("letter", letter), ("drawn", said is not None and value), ("crossed", crossed)) if n}
        value = None if letter else value if said is None else said
        self.labels["sizes"].append({
            "text": words, "value": value, "kind": kind, "count": count, "view": len(self.labels["views"]) - 1, "box": self.box_down(box),
            "turn": turn, "line": line and [self.shown(*p) for p in line], "measures": measures, **more})

    def is_other(self, kind, box, words=None, form=None, means=None):
        """All that is no view and no size. `form`: which one of its kind it is; `means`: what a sign without words says."""
        self.labels["others"].append({"kind": kind, "box": self.box_down(box), **({"form": form} if form else {}), **({"text": words} if words else {}), **({"means": means} if means else {})})
