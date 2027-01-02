"""One value of our own as ink (#529): in a font, with its limits and rows, with what real sheets do to a number, and turned. And the same ink
as a picture of some quality, as lines and filled shapes, or as a PDF with drawn letters.

Here a capital is 1 high, stands on 0, and y goes up. The letters, the strokes of a hand, the painter and the damage of a scan are those of
tests/signs; five more open fonts come from tests/charts/fonts. PDF after ISO 32000-1. Original code, no packages.
"""

import functools
import math
import pathlib
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tests/signs"))
import cases  # noqa: E402
import damage  # noqa: E402
import faces  # noqa: E402
import fonts  # noqa: E402
import hand  # noqa: E402
import paint  # noqa: E402
import signs  # noqa: E402
import text_page  # noqa: E402

CHARTS = {"old-serif": "OldStandard", "round": "Questrial", "narrow-3": "PathwayGothicOne", "mono-slash": "Cousine", "hand-4": "ReenieBeanie"}
HAND = "by hand"  # no font: strokes that are never quite steady
FACES = (*text_page.FACES, *CHARTS, HAND)
NAMES = text_page.NAMES
LOW = set("hgfk")  # no face of single strokes has them
BLANK, STEP, LINE = 0.5, 1.75, 0.03  # a blank, a row below the next, half the width of a thin line
DPI, ROOM = 300, 2.0  # the paper around the ink, in capitals
BESIDE = "SECTION"  # stands below the value in a PDF, as no sheet has one text alone: the reader learns from it how high letters are. Not judged


def of_charts(name, others=fonts.fetched):
    return (ROOT / f"tests/charts/fonts/{CHARTS[name]}.ttf").read_bytes() if name in CHARTS else others(name)


fonts.fetched = of_charts


def strokes(c, way=0):
    if c == ":":
        return [(nib, [(x, y + up) for x, y in points]) for up in (0, 0.5) for nib, points in signs.strokes("point", way)]
    return cases.line_of(c, 0) if c in "()" else signs.strokes(NAMES.get(c, c.upper()), way)


@functools.lru_cache(maxsize=4096)
def letter(face, c):
    """(its marks, how far the next one stands). A mark: (half the width of its pen, [one line]), or (None, [the outlines of a filled shape])."""
    line = face in faces.CAD
    if not line and fonts.font(face).has(c) and fonts.font(face).outline(c):
        f = fonts.font(face)
        return [(None, faces.set_in(face, c))], f.wide(c) / f.cap
    lean, wide, _ = faces.CAD.get(face, (0.0, 1.0, 0.0))
    pen, drawn = faces.pen(face), strokes(c)
    left = min(x for _, points in drawn for x, _ in points) - pen - 0.07
    right = max(x for _, points in drawn for x, _ in points)
    return [(pen * nib if nib else None, [[((x - left) * wide + y * lean, y) for x, y in points]]) for nib, points in drawn], (right - left) * wide + pen + 0.1


def row(face, text, luck):
    """(the marks of a text in one row, its width)"""
    out, at, way, trouble = [], 0.0, luck.randrange(4), luck.choice(("plain", "slanted", "unsteady"))
    for c in text:
        if c == " ":
            at += BLANK
        elif face == HAND:
            drawn = strokes(c, way)
            xs = [x for _, points in drawn for x, _ in points]
            out += [(nib, [(x - min(xs) + at, y) for x, y in points]) for nib, points in drawn]
            at += max(xs) - min(xs) + 0.26
        else:
            marks, wide = letter(face, c)
            out += moved(marks, at, 0)
            at += wide
    if face == HAND:
        out = [(0.05 * nib if nib else None, [points]) for nib, points in hand.by_hand(out, f"{text}/{luck.random()}", trouble)]
    return out, at


def moved(marks, dx, dy, k=1.0):
    return [(half and half * k, [[(x * k + dx, y * k + dy) for x, y in line] for line in lines]) for half, lines in marks]


def box(marks):
    xs, ys = zip(*(p for _, lines in marks for line in lines for p in line))
    return min(xs), min(ys), max(xs), max(ys)


def reach(marks, y, side):
    """How far the ink goes to the left (-1) or to the right (1) at this height."""
    hits = []
    for half, lines in marks:
        for line in lines if half is None else [faces.piece(p, q, half) for line in lines for p, q in zip(line, line[1:])]:
            hits += [p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]) for p, q in zip(line, (*line[1:], line[0])) if (p[1] <= y) != (q[1] <= y)]
    return side * max(side * x for x in hits) if hits else box(marks)[1 + side]


class Value:
    """The ink of a value and what is right about it: `parts` has each text with its box. `asks`: nobody can read it, so it has to be asked."""

    def __init__(self, text, face, small, luck):
        self.marks, self.parts, self.asks, self.floor = [], [], False, -math.inf
        self.luck, self.face = luck, face
        for i, words in enumerate(text.split(" ⏎ ")):
            self.rows(words.split(" ¦ "), -STEP * i, small)

    def rows(self, parts, y, small):
        size, *limits = parts
        wide = self.put(size, 0.0, y, 1.0)
        for i, limit in enumerate(limits):
            if limit.startswith("±"):
                self.put(limit, wide + 0.8, y, small)
            else:
                over = i == 0 and (len(limits) == 2 or limit.startswith("+"))
                self.put(limit, wide + 0.25, y + (0.62 if over else -0.28), small)

    def put(self, text, x, y, k):
        marks, wide = row(self.face, text, self.luck)
        marks = moved(marks, x, y, k)
        self.marks += marks
        self.parts.append((text, box(marks)))
        return x + wide * k

    def below(self):
        """Another text below, which nobody judges."""
        foot = box(self.marks)[1]
        self.floor = foot - 0.75
        self.marks += moved(row("plain" if self.face in LOW else self.face, BESIDE, self.luck)[0], 0.0, foot - 2.5)


# What real sheets do to a number. Each one does it to the first text of the value.
def underline(v, luck):
    (x0, _, x1, _) = v.parts[0][1]
    v.marks.append((LINE, [[(x0 - 0.1, -0.32), (x1 + 0.1, -0.32)]]))


def line_through(v, luck):
    (x0, y0, x1, y1) = v.parts[0][1]
    x = luck.uniform(x0 + 0.05, x1 - 0.05)
    v.marks.append((0.02, [[(x, y0 - 1.2), (x, y1 + 1.2)]]))


def crossing(half, past, lean=0.0, along=False):
    """A line through the number that goes on `past` it on both sides, in capitals. `along`: with the row, not across it."""
    def draw(v, luck):
        (x0, y0, x1, y1), more = v.parts[0][1], luck.uniform(*past)
        if along:
            y = luck.uniform(y0 + 0.15, y1 - 0.15)
            v.marks.append((half, [[(x0 - more, y), (x1 + more, y)]]))
        else:
            x, off = luck.uniform(x0 + 0.05, x1 - 0.05), luck.choice((-1, 1)) * lean * (y1 - y0 + 2 * more) / 2
            v.marks.append((half, [[(x - off, y0 - more), (x + off, y1 + more)]]))
    return draw


def arrow(v, luck):
    """The tip of an arrow touches the number. It is no letter."""
    side, first = luck.choice((-1, 1)), [m for m in v.marks if inside(m, v.parts[0][1])]
    side = -1 if len(v.parts) > 1 else side  # not over the limits
    x = reach(first, 0.5, side) - side * 0.02
    v.marks += [(None, [[(x, 0.5), (x + side, 0.67), (x + side, 0.33)]]), (LINE, [[(x + side, 0.5), (x + side * 3, 0.5)]])]


def extension(v, luck):
    """The end of an extension line touches the number and looks like a minus."""
    first = [m for m in v.marks if inside(m, v.parts[0][1])]
    x = reach(first, 0.5, -1) + 0.02
    v.marks.append((LINE + 0.01, [[(x - luck.uniform(0.35, 0.8), 0.5), (x, 0.5)]]))


def surface(v, luck):
    """The sign for a machined face, without a number of its own."""
    marks = [(0.05 * nib if nib else None, [list(points)]) for nib, points in signs.strokes("surface-cut", 0)]
    (x0, _, x1, _), (a, _, b, _) = v.parts[0][1], box(marks)
    right = len(v.parts) == 1 and luck.random() < 0.5
    v.marks += moved(marks, x1 + 0.35 - a if right else x0 - 0.35 - b, 0.0)


def inside(mark, place):
    a, b, c, d = box([mark])
    return a >= place[0] - 1e-6 and b >= place[1] - 1e-6 and c <= place[2] + 1e-6 and d <= place[3] + 1e-6


CLEAN, ZERO, TWO = "clean", "a limit of 0 beside it", "two numbers over each other"
DONE = {CLEAN: None, "underlined": underline, "a line through it": line_through, "an arrow touches it": arrow, "an extension line touches it": extension,
        "a surface sign beside it": surface, ZERO: None, TWO: None}
# Other lines through a number (#530). They are no part of DONE, so that each seed stays the value that it was.
CROSSED = {"a line through it": line_through, "a short line through it": crossing(0.02, (0.3, 0.7)), "a thick line through it": crossing(0.06, (1.2, 2.5)),
           "a line aslant through it": crossing(0.025, (1.2, 2.5), 0.4), "a line along it": crossing(0.02, (1.2, 2.5), along=True)}


def can(pattern, done):
    """Only one number without a limit gets a limit of 0, or another number over it."""
    return done not in (ZERO, TWO) or not set(pattern) & set("¦⏎±+-:(xX°")


def made(case, other=None):
    """The value of a case. `other`: a second value in the same pattern, for two numbers over each other."""
    luck = random.Random("/".join(map(str, case)))
    large, _, low = case.size.partition("/")
    small, text = float(low) / float(large) if low else 0.6, case.value
    if case.done == ZERO:
        text += luck.choice((" ¦ 0", " ¦ +0.1 ¦ 0", " ¦ +0.05 ¦ 0", " ¦ +0.02 ¦ 0"))
    v = Value(text, case.font, small, luck)
    if case.done == TWO:
        v.marks += moved(row(case.font, other, luck)[0], luck.uniform(0.15, 0.5), luck.choice((-1, 1)) * luck.uniform(0.1, 0.35))
        v.asks = True
    elif do := {**DONE, **CROSSED}[case.done]:
        do(v, luck)
    return v, luck


def dark(p):
    return 255 * len(p["grey"]) - sum(p["grey"])


class Page:
    """A value on its own paper, in points from the top left corner, y down."""

    def __init__(self, value, size, angle):
        self.size, self.angle = size, angle
        c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        turned = [(half, [[(x * c - y * s, x * s + y * c) for x, y in line] for line in lines]) for half, lines in value.marks]
        x0, y0, x1, y1 = box(turned)
        self.x, self.y = x0 - ROOM, y1 + ROOM
        self.wide, self.high = (x1 - x0 + 2 * ROOM) * size, (y1 - y0 + 2 * ROOM) * size
        self.marks = [(half and half * size, [[((x - self.x) * size, (self.y - y) * size) for x, y in line] for line in lines]) for half, lines in turned]

    def level(self, x, y):
        """From a place on the paper to the place beside the value as it is written."""
        u, v = x / self.size + self.x, self.y - y / self.size
        c, s = math.cos(math.radians(self.angle)), math.sin(math.radians(self.angle))
        return u * c + v * s, v * c - u * s

    def picture(self, quality, luck):
        """{w, h, grey, cap} in pixels."""
        k = DPI / 72
        paper = paint.Paper(math.ceil(self.wide * k), math.ceil(self.high * k))
        for half, lines in self.marks:
            lines = [[(x * k, y * k) for x, y in line] for line in lines]
            if half is None:
                paper.fill(lines)
            for p, q in [] if half is None else [pair for line in lines for pair in (zip(line, line[1:]) if len(line) > 1 else [(line[0], line[0])])]:
                paper.segment(p, q, half * k)
        ink = luck.uniform(90, 150) if quality == "gray" else 0
        p = {"w": paper.w, "h": paper.h, "grey": paper.grey(ink=ink), "cap": self.size * k}
        for kind, least, most in QUALITY[quality]:
            much, before = luck.uniform(least, most), p
            p = damage.KINDS[kind][1](before, much, luck)
            while kind == "strokes thinned" and dark(p) < dark(before) / 3:  # a person has to be able to read it still
                much *= 0.8
                p = damage.KINDS[kind][1](before, much, luck)
        return p

    def vectors(self):
        """The lines of a pack: what slice 1 hands on of a PDF."""
        say = lambda line: " ".join(f"{x:.3f},{y:.3f}" for x, y in line)
        return [f"f {' ; '.join(map(say, lines))}" if half is None else f"s {2 * half:.3f} {say(lines[0])}" for half, lines in self.marks]

    def pdf(self):
        """A file of one page whose letters are drawn: it has no font."""
        say = lambda line: " ".join(f"{x:.3f} {self.high - y:.3f} {'l' if i else 'm'}" for i, (x, y) in enumerate(line))
        out = ["1 J 1 j"]
        for half, lines in self.marks:
            out.append(" ".join(map(say, lines)) + " h f" if half is None else f"{2 * half:.3f} w {say(lines[0])} S")
        words = "\n".join(out).replace(" h f", " f").encode()
        objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
                   f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {self.wide:.3f} {self.high:.3f}] /Contents 4 0 R /Resources << >> >>".encode(),
                   f"<< /Length {len(words)} >>\nstream\n".encode() + words + b"\nendstream"]
        data, places = b"%PDF-1.4\n", []
        for i, o in enumerate(objects, 1):
            places.append(len(data))
            data += f"{i} 0 obj\n".encode() + o + b"\nendobj\n"
        table = "".join(f"{p:010d} 00000 n \n" for p in places)
        return data + f"xref\n0 5\n0000000000 65535 f \n{table}trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


# The quality of a picture: kinds of damage of tests/signs/damage.py, one after the other, each with its least and its greatest strength.
QUALITY = {
    "clean": (), "gray": (), "thin pen": (("strokes thinned", 0.4, 0.9),), "thick pen": (("strokes grown", 0.15, 0.45),),
    "coarse pixels": (("fewer dots", 0.34, 1.0),), "jpeg": (("jpeg", 0.3, 1.0),), "scan with specks": (("gray paper", 0.1, 0.4), ("specks", 0.1, 0.5)),
    "slight turn": (("turned", 0.3, 1.0),), "copy of a copy": (("strokes grown", 0.2, 0.5), ("fewer dots", 0.1, 0.3), ("bad threshold", 0.1, 0.5), ("specks", 0.05, 0.3)),
}
