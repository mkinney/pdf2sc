"""A whole part on one sheet with one thing that a drawing standard allows (#301): the views of tests/sheets at places that are chosen by hand, so that
a mark, a note or a table can be drawn at the part. All parts, sizes and names are made up. Original code, no packages.
"""

import math
import pathlib
import sys

sys.dont_write_bytecode = True
SHEETS = pathlib.Path(__file__).resolve().parents[2] / "sheets"
sys.path.insert(0, str(SHEETS))
import paper  # noqa: E402
from cuts import Broken, broken  # noqa: E402
from drawn import View  # noqa: E402
from paper import CAP, Paper, pen  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, frame  # noqa: E402

paper.LETTERS |= {"·": 278}
SMALL, LARGE = {"mm": (842, 595), "inch": (792, 612)}, {"mm": (1191, 842), "inch": (1224, 792)}
LOOK = {"arrows": "fill", "title": "rows", "words": "gap", "upright": True, "zones": False, "lead": ".", "through": "THRU", "signs": "text", "size": 10, "arrow": 8.5,
        "spread": 0.17, "first": 28, "step": 22, "lift": 26, "shoulder": 10, "gap": 2, "over": 5, "thick": 1.4, "thin": 0.55, "names_angle": True, "angle_symbol": False,
        "from_middle": False, "digits": 3, "chain": "10 2 2 2", "dash": "4 2"}


class Some(View):
    """A view without some of its edges: `gone` says of the two ends of an edge whether it is left out."""
    gone = staticmethod(lambda p, q: False)

    def pieces(self, a, b):
        return [] if self.gone(a, b) else [(a, b)]


class Sheet:
    """`k`: points for one unit; `at`: the lower left corner of the front view; `space`: between the views; `angle`: third or first;
    `off`: how many points the view from the side is too high."""

    def __init__(self, name, part, scale=1.0, at=(130, 250), space=95, angle="third", large=False, cut=False, gone=None, general="", more=(), off=0, **look):
        self.name, self.part = name, part
        self.look = {**looks("tidy", Luck(name)), **LOOK, "angle": angle, **look}
        self.k = scale * (pen.MM if part.unit == "mm" else pen.INCH)
        self.s = s = Paper(*(LARGE if large else SMALL)[part.unit], self.look)
        s.labels["unit"] = part.unit
        frame(s, self.look)
        said = scale if scale >= 1 else 1 / scale
        words = [("TITLE", part.title), ("DWG NO", "S1001"), ("SCALE", f"{said:g}:1" if scale >= 1 else f"1:{said:g}"), ("MATERIAL", part.material)]
        words += [("UNITS", "ALL DIMENSIONS IN " + ("MM" if part.unit == "mm" else "INCHES"))] if self.look["names_unit"] else []
        words += [("TOLERANCES", general)] if general else []
        words += [("PROJECTION", f"{angle.upper()} ANGLE")] if self.look["names_angle"] else []
        Title(self.look, [*words, *more], s.width).draw(s, s.width - MARGIN, MARGIN)
        self.views, side = {}, "right" if angle == "third" else "left"
        for of in part.views:
            view = side if of == "side" else of
            asked = [one for one in part.sizes if one.view == of]
            v = Broken(s, part, view, asked, self.k, broken(part)) if cut and of != "side" else Some(s, part, view, asked, self.k)
            if gone and of == "front":
                v.gone = gone
            self.views[of] = v
        front = self.views["front"]
        front.x, front.y = at
        wide, high = (n * self.k for n in front.size)
        for of, v in self.views.items():
            if of == "side":
                v.x, v.y = at[0] + wide + space, at[1] + off  # in first angle it is what is seen from the left
            elif of == "above":
                v.x, v.y = at[0], (at[1] + high + space if angle == "third" else at[1] - space - v.size[1] * self.k)
        for v in self.views.values():
            v.draw()

    def on(self, view, u, v):
        """A place of a view, in units of the part from the lower left corner of that view, on the page."""
        x, y = self.views[view].x, self.views[view].y
        return x + u * self.k, y + v * self.k

    # What is drawn by hand
    def words(self, x, y, *rows, size=None, kind="note", at="left"):
        """Rows of words; `at`: (x, y) is the left end, the middle or the right end of the first row, at half of its height."""
        s, size = self.s, size or self.look["size"]
        for i, row in enumerate(rows):
            back = {"left": 0, "middle": 0.5, "right": 1}[at] * s.wide(row, size)
            s.is_other(kind, s.put(x - back, y - CAP / 2 * size - 1.5 * i * size, row, size), row)

    def note(self, tip, bend, *rows, side=1):
        """A leader with rows of words at its end; `tip`, `bend`: points of the page."""
        s, thin = self.s, self.look["thin"]
        s.line(*tip, *bend, thin)
        s.line(*bend, bend[0] + 10 * side, bend[1], thin)
        s.tip(*tip, math.degrees(math.atan2(tip[1] - bend[1], tip[0] - bend[0])))
        self.words(bend[0] + 13 * side, bend[1], *rows, at="left" if side > 0 else "right")

    def at_hole(self, view, u, v, d, angle, out, *rows, side=1):
        """A note at a round of a view."""
        (x, y), r, t = self.on(view, u, v), d / 2 * self.k, math.radians(angle)
        spot = lambda q: (x + q * math.cos(t), y + q * math.sin(t))
        self.note(spot(r), spot(r + out), *rows, side=side)

    def level(self, a, b, y, words, arrows=(True, True), over=0.0, extend=(True, True)):
        """A level size: from the point `a` to the point `b` of the page, its line at the height `y`. Without its second arrow the line runs `over` farther."""
        s, thin = self.s, self.look["thin"]
        for (u, v), drawn in zip((a, b), extend):
            way = 1 if y > v else -1
            if drawn:
                s.line(u, v + 2 * way, u, y + 5 * way, thin)
        x1, x2 = a[0], b[0] + over
        m, half = (x1 + x2) / 2, s.wide(words) / 2 + 3
        s.line(x1, y, m - half, y, thin)
        s.line(m + half, y, x2, y, thin)
        for x, way, drawn in ((x1, 180, arrows[0]), (b[0], 0, arrows[1])):
            if drawn:
                s.tip(x, y, way)
        self.words(m, y, words, kind="size", at="middle")

    def table(self, x, top, wide, rows, high=16, size=9):
        """A table from its upper left corner."""
        s, thin = self.s, self.look["thin"]
        for i in range(len(rows) + 1):
            s.line(x, top - i * high, x + sum(wide), top - i * high, thin)
        for i in range(len(wide) + 1):
            s.line(x + sum(wide[:i]), top, x + sum(wide[:i]), top - len(rows) * high, thin)
        for i, row in enumerate(rows):
            for j, cell in enumerate(row):
                self.words(x + sum(wide[:j]) + wide[j] / 2, top - (i + 0.5) * high, cell, size=size, kind="table", at="middle")

    def cross(self, view, u1, v1, u2, v2):
        """Two thin lines from corner to corner: this face is flat."""
        for a, b in (((u1, v1), (u2, v2)), ((u1, v2), (u2, v1))):
            self.s.line(*self.on(view, *a), *self.on(view, *b), 0.5)

    def middle(self, view, u, v1, v2, strokes=True, over=9):
        """An upright middle line; `strokes`: two short level ones across each of its ends, for a view of which one half is drawn."""
        (x, y1), (_, y2) = self.on(view, u, v1), self.on(view, u, v2)
        self.s.line(x, y1 - over, x, y2 + over, 0.5, "10 2 2 2")
        for y in (y1 - over + 2, y2 + over - 5) if strokes else ():
            for off in (0, 3):
                self.s.line(x - 5, y + off, x + 5, y + off, 0.6)
