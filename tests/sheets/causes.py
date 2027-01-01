"""Sheets on which not each shape is a view of the part, or on which the views do not stand as they should (#301): one trouble each.

python3 -I tests/sheets/causes.py <cause> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/causes.py <cause> --dots 150                   the same sheet as a clean picture of the screen, a PNG
python3 -I tests/sheets/causes.py --list                               the causes, and what has to come out

The parts, the looks and the pen are those of make.py. Original code, no packages.
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import more_causes as more  # noqa: E402
from asides import shaded_picture  # noqa: E402
from drawn import View  # noqa: E402
from make import FORMAT, moved, placed, save  # noqa: E402
from paper import Paper, apart, around, pen  # noqa: E402
from parts import PARTS, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402

PAPER = 1191, 842  # A3


def slotted():
    """A bar with a small slot. How wide and how deep the slot is stands only at the detail."""
    outline = (0, 0), (100, 0), (100, 40), (66, 40), (66, 35), (60, 35), (60, 40), (0, 40)
    return Part("SLOTTED BAR", "mm", "STEEL", ("front", "side"), (Bar(outline, 30),), (), (
        Long("front", (0, 0, 0), (100, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, 40), "left"),
        Long("front", (0, 0, 40), (60, 0, 40), "above"), Long("side", (0, 0, 0), (0, 30, 0), "below"),
        Long("detail", (60, 0, 40), (66, 0, 40), "above"), Long("detail", (66, 0, 35), (66, 0, 40), "right")), "a bar with a small slot")


def plate_a():
    return flat_plate("PLATE A", 80, (20, 26), 12)


def plate_b():
    return flat_plate("PLATE B", 50, (32, 14), 9)


def flat_plate(name, long, at, wide):
    """A plate of 40 mm that shows only its face, with all sizes of that face. How thick it is stands nowhere."""
    hole = Rod(1, at, wide, 0, 8)
    return Part(name, "mm", "STEEL", ("front",), (Bar(((0, 0), (long, 0), (long, 40), (0, 40)), 8),), (hole,), (
        Long("front", (0, 0, 0), (long, 0, 0), "below", 1), Long("front", (0, 0, 0), (at[0], 0, at[1]), "below"),
        Long("front", (0, 0, 0), (0, 0, 40), "left", 1), Long("front", (0, 0, 0), (at[0], 0, at[1]), "left"),
        Round("front", hole, "right", through=True)), "one of two plates of the same width")


class Detail(View):
    """A piece of the front view, larger, and cut off at a frame that is not drawn. `window`: its corners in the unit of the part."""

    def __init__(self, s, part, asked, k, window):
        super().__init__(s, part, "front", asked, k)
        self.lines = [cut for a, b, there in self.lines if (cut := inside(a, b, there, window))]
        ends = [p for a, b, _ in self.lines for p in (a, b)]
        self.low = min(p[0] for p in ends), min(p[1] for p in ends)
        self.size = tuple(max(p[i] for p in ends) - self.low[i] for i in (0, 1))

    def centres(self):
        pass


class Broken(View):
    """The front view without a piece of its middle, between two equal zigzag lines. `cut`: where the piece begins and ends along x."""

    def __init__(self, s, part, name, asked, k, cut):
        self.cut, self.gap = cut, 10 / k
        super().__init__(s, part, name, asked, k)
        (a, b), out = cut, []
        for p, q, there in self.lines:
            low, high = sorted((p, q))
            pieces = [(low, (a, low[1])), ((b, high[1]), high)] if low[0] < a and high[0] > b else [(p, q)]
            out += [(*one, there) for one in pieces]
        self.lines = out
        self.edge = [p[1] for one in out for p in one[:2] if p[0] in cut]

    def on(self, p):
        a, b = self.cut
        return super().on((p[0] - (b - a) + self.gap if p[0] >= b else p[0], p[1]))

    def box(self):
        return (*self.on(self.low), *self.on((self.low[0] + self.size[0], self.low[1] + self.size[1])))

    def value(self, one):
        return round(math.dist(one.a, one.b) if one.round else abs(one.a[0] - one.b[0]), 6)

    def draw(self):
        super().draw()
        s, look = self.s, self.look
        for at in self.cut:
            (x, low), (_, high) = self.on((at, min(self.edge))), self.on((at, max(self.edge)))
            m, w = (low + high) / 2, 4
            s.path([(x, low - 6), (x, m - 5), (x - w, m - 3), (x + w, m + 3), (x, m + 5), (x, high + 6)], look["thick"])


# Where the front view has a gap, as a share of its length: beside each corner and hole.
WEAK = {"ANGLE BRACKET": 0.42, "BLOCK": 0.72, "SLOTTED BAR": 0.3, "SHORT BLOCK": 0.6}


class InPieces(View):
    """A view with a gap in each line that crosses one place, as a weak copy has it."""

    def pieces(self, a, b):
        at = self.low[0] + WEAK[self.part.title] * self.size[0]
        half = Luck(f"{self.part.title}/{self.k}/{self.look['thick']}").between(2.5, 6) / self.k / 2
        low, high = sorted((a, b))
        if low[0] < at - half and high[0] > at + half and abs(a[1] - b[1]) < 1e-9:
            return [(low, (at - half, low[1])), ((at + half, high[1]), high)]
        return [(a, b)]


def inside(a, b, there, window):
    """The piece of a level or upright line that lies in the window, or none."""
    low, high = window
    p = [max(low[i], min(a[i], b[i])) for i in (0, 1)]
    q = [min(high[i], max(a[i], b[i])) for i in (0, 1)]
    long = [q[i] - p[i] for i in (0, 1)]
    return (tuple(p), tuple(q), there) if min(long) >= 0 and max(long) > 1e-9 else None


class OneWidth(Paper):
    """Each line is as wide as the others, and an arrow head is a triangle of three lines."""

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        super().line(x1, y1, x2, y2, self.look["thick"], dash)

    def path(self, points, width, close=False, fill=False, dash=""):
        super().path(points, self.look["thick"], close, False, dash)

    def ring(self, x, y, r, width, dash=""):
        super().ring(x, y, r, self.look["thick"], dash)


class Table:
    """A table of a few rows, ruled, with words that say nothing about the part."""

    def __init__(self, s, luck):
        self.s, self.rows, self.wide = s, 3 + int(luck.between(0, 2.99)), luck.between(60, 90)
        self.x = self.y = 0.0

    def box(self):
        return self.x, self.y, self.x + 3 * self.wide, self.y + 18 * self.rows

    def draw(self):
        s, (x, y, right, top) = self.s, self.box()
        for i in range(self.rows + 1):
            s.line(x, y + 18 * i, right, y + 18 * i, s.look["thick"])
        for i in range(4):
            s.line(x + self.wide * i, y, x + self.wide * i, top, s.look["thick"])
        for i, words in enumerate(("REV", "CHANGE", "BY")):
            s.put(x + self.wide * i + 5, top - 13, words, 8)
        for i in range(1, self.rows):
            s.put(x + 5, top - 13 - 18 * i, "ABCDE"[i - 1], 8)
        s.is_other("table", self.box())


CUT = 24, 42  # in the neck of the pin
SECOND = {"equal-plates": plate_b, "equal-steps": more.steps_b}


def views_of(s, part, k, cause=None):
    if cause in SECOND:  # the other part stands where a view from the side would
        other = SECOND[cause]()
        return {"front": View(s, part, "front", part.sizes, k), "right" if s.look["angle"] == "third" else "left": View(s, other, "front", other.sizes, k)}
    names = [{"side": "right" if s.look["angle"] == "third" else "left"}.get(v, v) for v in part.views]
    asked = {n: [one for one in part.sizes if one.view == v] for n, v in zip(names, part.views)}
    front = {"broken": lambda *of: Broken(*of, CUT), "in-pieces": InPieces, "shortened": InPieces}.get(cause, View)
    kind = {n: front if n == "front" else more.view_of(cause) for n in names}
    return {n: kind[n](s, part, n, asked[n], k) for n in names}


def none(s, part, k, luck):
    return []


def detail(s, part, k, luck):
    own = [one for one in part.sizes if one.view == "detail"]
    return [Detail(s, part, own, k * luck.pick([2, 2.5, 4]), ((55, 30), (71, 40)))]


def twice(s, part, k, luck):
    """The slot of the bar that is cut, twice as large."""
    return [Detail(s, part, [one for one in part.sizes if one.view == "detail"], 2 * k, ((38, 20), (56, 30)))]


def other_scale(s, part, k, luck):
    """The first view once more, twice as large, with one of its sizes."""
    own = [one for one in part.sizes if one.view == part.views[0] and isinstance(one, Long)]
    return [View(s, part, part.views[0], own[:1], 2 * k)]


def table(s, part, k, luck):
    return [Table(s, luck)]


class Shaded:
    """The part from a corner, shaded."""

    def __init__(self, s, part, words):
        self.s, self.part, self.words, self.x, self.y = s, part, words, 0.0, 0.0

    def draw(self):
        shaded_picture(self.s, self.part, self.x, self.y, Luck(self.words))


def shaded(s, part, k, luck):
    return [Shaded(s, part, f"{part.title}/{luck.between(0, 1)}")]


class Whole:
    """All views of another part, in line with each other."""

    def __init__(self, s, part, k):
        self.s, self.x, self.y = s, 0.0, 0.0
        self.views, scratch, reach = views_of(s, part, k), Paper(s.width, s.height, s.look), {}
        for name, one in views_of(scratch, part, k).items():
            scratch.measure()
            one.draw()
            reach[name] = scratch.reach
        self.at = placed(list(reach), reach, s.look["space"], s.look["angle"])

    def draw(self):
        for name, one in self.views.items():
            one.x, one.y = self.at[name][0] + self.x, self.at[name][1] + self.y
            one.draw()


def a_view_more(s, part, k, luck):
    other = PARTS[luck.pick(["washer", "pin"])]()
    return [View(s, other, "front", [one for one in other.sizes if one.view == "front"], k)]


def two_parts(s, part, k, luck):
    return [Whole(s, PARTS[luck.pick(["washer", "bracket"])](), k * luck.pick([1, 1, 0.6]))]


# For each cause: what it is, its parts, what else stands on the sheet, and what has to come out of it.
CAUSES = {
    "detail": ("a small slot whose sizes stand only at an enlarged view of it", ["slotted"], detail, "part"),
    "other-scale": ("a view that stands there once more, twice as large", ["bracket", "pin", "slotted"], other_scale, "part"),
    "table": ("a ruled table beside the views", ["bracket", "pin"], table, "part"),
    "one-width": ("all lines have one width, and the arrow heads are drawn as lines", ["bracket", "slotted"], none, "part"),
    "broken": ("a turned part that is drawn broken, with sizes across the break", ["pin"], none, "part"),
    "moved": ("a view stands a few mm out of line", ["bracket"], none, "part"),
    "far-off": ("a view stands far out of line", ["bracket"], none, "question"),
    "a-view-more": ("one view of another part beside the views, with its own sizes", ["bracket", "slotted"], a_view_more, "question"),
    "pictured": ("three views and a shaded picture of the part, in first and in third angle", ["bracket", "block"], shaded, "part"),
    "in-pieces": ("a view with a gap in its edges", ["bracket", "block"], none, "part"),
    "equal-plates": ("two plates of one width beside each other, in line as two views are", ["plate-a"], none, "question"),
    "equal-steps": ("two parts of one height whose steps are equally high, each with all of its sizes, and one shaded picture", ["steps-a"], shaded, "question"),
    "shortened": ("a view that is drawn shorter than its size says, with a gap where the piece is missing", ["shortened"], none, "question"),
    "hatched": ("a section with hatching beside the front view", ["cut-bar"], none, "part"),
    "hatched-detail": ("the same with an enlarged view of its slot, which alone has the sizes of it", ["cut-bar"], twice, "part"),
    "two-parts": ("two whole parts on one sheet, in one scale or in two", ["pin", "slotted"], two_parts, "question"),
}
# The slot of this part has its sizes at the views themselves when there is no detail.
ALL = {**PARTS, "slotted": slotted, "plate-a": plate_a, **more.PARTS}


def part_of(cause, luck):
    part = ALL[luck.pick(CAUSES[cause][1])]()
    if cause in ("detail", "hatched-detail"):
        return part
    at_front = tuple(Long("front", one.a, one.b, one.side, 1) if one.view == "detail" else one for one in part.sizes)
    return Part(part.title, part.unit, part.material, part.views, part.adds, part.cuts, at_front, part.about)


def sheet(cause, seed=0, dots=None):
    """(the sheet, the truth of its part). `dots`: for one inch, when it will be a picture."""
    words = f"{cause}/{seed}"
    luck = Luck(words)
    look, part = looks("tidy", luck), part_of(cause, luck)
    if cause == "one-width":
        look = {**look, "arrows": "fill", "thick": 1.0, "thin": 1.0}
    look = more.look_of(cause, look, seed)
    if cause in ("pictured", "in-pieces", *SECOND):
        look = {**look, "angle": ("first", "third")[seed % 2]}
    if dots:
        look = {**look, "picture": "screen", "dpi": dots, "letters": "lines", "strokes": True}
    kind = OneWidth if cause == "one-width" else Paper
    k = {"mm": pen.MM, "inch": pen.INCH}[part.unit] 
    scratch, s = kind(*PAPER, look), kind(*PAPER, look)
    both, reach = {}, {}
    for on in (scratch, s):  # first to see how much room each takes, then on the sheet
        its = views_of(on, part, k, cause)
        its |= {f"more {i}": one for i, one in enumerate(CAUSES[cause][2](on, part, k, Luck(words + "/more")))}
        both[on] = its
    for name, one in both[scratch].items():
        scratch.measure()
        one.draw()
        reach[name] = scratch.reach
    names = [n for n in reach if not n.startswith("more")]
    at = placed(names, reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in names))
    title = Title(look, fields(part, look, "1:1", luck), s.width)
    low = MARGIN + title.high + 14
    x = MARGIN + (60 if cause == "far-off" else 20) + luck.between(0, 30) - whole[0]
    y = low + (s.height - MARGIN - 8 - low - (whole[3] - whole[1])) * luck.between(0.3, 0.7) - whole[1]
    at = {n: (a + x, b + y) for n, (a, b) in at.items()}
    if cause in ("moved", "far-off"):
        name = names[-1]
        off = luck.pick([1, -1]) * (luck.between(4, 11) if cause == "moved" else luck.between(30, 50))
        whole = around(whole, moved(reach[name], off, off))
        at[name] = (at[name][0] + off, at[name][1]) if name == "above" else (at[name][0], at[name][1] + off)
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    taken = [moved(reach[n], *at[n]) for n in names] + [title.box if title.form != "strip" else (MARGIN, MARGIN, s.width - MARGIN, low)]
    for name in (n for n in reach if n not in at):
        at[name] = free(reach[name], taken, s, luck)
        taken.append(moved(reach[name], *at[name]))
    for name, one in both[s].items():
        one.x, one.y = at[name]
        one.draw()
    s.labels = {"format": FORMAT, "made": {"cause": cause, "seed": seed, "comes": CAUSES[cause][3]},
                "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    return s, part.truth()


def free(reach, taken, s, luck):
    """Where a thing goes that belongs to no line of views."""
    a, b, c, d = reach
    edge = MARGIN + 8
    for _ in range(4000):
        x, y = luck.between(edge - a, s.width - edge - c), luck.between(edge - b, s.height - edge - d)
        if all(apart(moved(reach, x, y), other, 12) for other in taken):
            return x, y
    raise ValueError("the sheet has no room for it")


def write(out, cause, seed=0, dots=None):
    """The three files; gives the path of the drawing."""
    name = f"{cause}-{seed}" + (f"-{dots}" if dots else "")
    return save(out, name, *sheet(cause, seed, dots), f"{cause}/{seed}/picture")


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet whose shapes are not all views of the part.")
    ask.add_argument("cause", nargs="?", choices=CAUSES)
    ask.add_argument("--seed", type=int, default=0, help="another number, another sheet with the same trouble")
    ask.add_argument("--dots", type=int, choices=[100, 150, 200], help="as a PNG with so many dots for one inch, and not as a PDF")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the causes")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:12} {about}: a {comes}" for n, (about, _, _, comes) in CAUSES.items()), sep="\n")
    elif said.cause:
        print(write(said.out, said.cause, said.seed, said.dots))
    else:
        ask.error("name a cause, or --list")


if __name__ == "__main__":
    main()
