"""What stands beside the views of a real sheet and is no view (#266): a logo, a stamp, small symbols, pictures of the part, notes that
stand aslant. Each one is drawn first on a scratch sheet, which tells how much room it needs. The logos are three plain forms, and the
names, words and marks are made up for the tests. Original code, no packages.
"""

import functools
import math

import letters
from paper import CAP, Paper, apart
from solid import cross, dot, facing, go, meets, slanted, span, unit
from styles import Luck

NAMES = ["EXAMPLE WORKS", "SAMPLE PARTS", "MADE-UP MACHINE CO", "TEST SHEET SHOP"]
STAMPS = ["RELEASED", "FOR QUOTE ONLY", "UNCONTROLLED COPY", "CHECKED", "PRELIMINARY"]
ASLANT = ["DEBURR ALL EDGES", "MASK THIS FACE", "PAINT BLACK", "KEEP CLEAN", "ASK BEFORE CHANGES"]
STAMP_INKS = [(0.8, 0.1, 0.1), (0.1, 0.2, 0.7), (0.1, 0.5, 0.2)]
BLACK = (0, 0, 0)


def logo(s, part, x, y, luck):
    """A mark of a company that does not exist: a ring with bars, a hexagon with a round, or a filled band; and mostly its name."""
    form, h, name = luck.pick(["ring", "hexagon", "band"]), luck.between(26, 44), luck.pick(NAMES)
    s.ink(luck.pick([BLACK, (0.1, 0.25, 0.6), (0.75, 0.15, 0.1), (0.35, 0.35, 0.35)]))
    r, cx, cy = h / 2, x + h / 2, y + h / 2
    if form == "ring":
        s.ring(cx, cy, r, 2.2)
        for k in (-0.35, 0, 0.35):
            half = math.sqrt(1 - k * k) * r * 0.75
            s.line(cx - half, cy + k * r, cx + half, cy + k * r, 2.2)
    elif form == "hexagon":
        s.path([(cx + r * math.cos(math.radians(60 * i)), cy + r * math.sin(math.radians(60 * i))) for i in range(6)], 1.8, close=True)
        s.ring(cx, cy, r * 0.45, 1.8)
    else:
        for i in range(3):
            s.path([(x + i * h * 0.4, y), (x + i * h * 0.4 + h * 0.25, y), (x + i * h * 0.4 + h * 0.5, y + h), (x + i * h * 0.4 + h * 0.25, y + h)], 0, close=True, fill=True)
        cx += h * 0.4
    named = luck.pick([True, True, False])
    if named:
        s.put(cx + r + 8, cy - CAP / 2 * 13, name, 13)
    s.ink(BLACK)
    return name if named else None


def stamp(s, part, x, y, luck):
    """Words in a double frame that somebody pressed on the sheet, not level."""
    words, size, turn = luck.pick(STAMPS), luck.between(12, 18), luck.between(-24, 24)
    s.ink(luck.pick(STAMP_INKS))
    co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    on = lambda u, v: (x + u * co - v * si, y + u * si + v * co)
    long = s.wide(words, size)
    for room in (5, 8):
        s.path([on(-room, -room), on(long + room, -room), on(long + room, CAP * size + room), on(-room, CAP * size + room)], 1.4, close=True)
    s.put(x, y, words, size, turn)
    s.ink(BLACK)
    return words


def watermark(s, luck):
    """Large pale words under the whole sheet, from corner to corner, as a program or a shop prints them. They say nothing of the part."""
    words, turn = luck.pick(["SAMPLE", "EXAMPLE", "TEST COPY"]), math.atan2(s.height, s.width)
    size = 0.62 * math.hypot(s.width, s.height) / letters.wide(words, None)
    co, si, u = math.cos(turn) * size, math.sin(turn) * size, -letters.wide(words, None) / 2
    s.ink((1 - s.look["watermark"],) * 3)
    for c in words:
        wide, strokes = letters.strokes(c, None)
        for stroke in strokes:
            on = [(u + p[0], p[1] - CAP / 2) for p in stroke]
            s.path([(s.width / 2 + a * co - b * si, s.height / 2 + a * si + b * co) for a, b in on], 0.13 * size)
        u += wide
    s.ink(BLACK)


def pressed(s, box, luck):
    """A red stamp over a view: it lies over its edges and says nothing of the part."""
    words, size, turn = luck.pick(STAMPS), luck.between(12, 15), luck.between(12, 24)
    co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    long, x, y = s.wide(words, size), 0.6 * box[0] + 0.4 * box[2], 0.8 * box[1] + 0.2 * box[3]
    on = lambda u, v: (x + (u - long / 2) * co - v * si, y + (u - long / 2) * si + v * co)
    s.ink((0.85, 0.1, 0.1))
    corners = [on(-7, -8), on(long + 7, -8), on(long + 7, CAP * size + 8), on(-7, CAP * size + 8)]
    s.path(corners, s.look["thick"], close=True)
    s.put(*on(0, 0), words, size, turn)
    s.ink(BLACK)
    s.is_other("stamp", (min(p[0] for p in corners), min(p[1] for p in corners), max(p[0] for p in corners), max(p[1] for p in corners)), words, "pressed")


def finish(s, part, x, y, luck):
    """The sign for a surface, with its value."""
    h, value = luck.between(12, 18), luck.pick(["1.6", "3.2"] if part.unit == "mm" else ["63", "125"])
    s.path([(x, y + h * 0.5), (x + h * 0.3, y), (x + h, y + h * 1.2)], 0.8)
    s.path([(x, y + h * 0.5), (x + h * 0.6, y + h * 0.5)], 0.8)
    s.put(x - 2, y + h * 0.62, value, 7)
    return value


def balloon(s, part, x, y, luck):
    """The number of a place in a list, in a circle with a short line."""
    r, words = luck.between(8, 11), str(int(luck.between(1, 9.9)))
    s.ring(x, y, r, 0.7)
    s.line(x + 0.7 * r, y - 0.7 * r, x + 2.2 * r, y - 2.2 * r, 0.5)
    s.put(x - s.wide(words, 9) / 2, y - CAP / 2 * 9, words, 9)
    return words


def change(s, part, x, y, luck):
    """The triangle of a revision, with its letter."""
    a, words = luck.between(18, 24), luck.pick("ABC")
    s.path([(x, y), (x + a, y), (x + a / 2, y + 0.87 * a)], 0.8, close=True)
    s.put(x + a / 2 - s.wide(words, 8) / 2, y + 3, words, 8)
    return words


def datum(s, part, x, y, luck):
    """A letter in a box on a filled triangle, away from any line."""
    words = luck.pick("ABC")
    s.path([(x - 7, y - 7), (x + 7, y - 7), (x + 7, y + 7), (x - 7, y + 7)], 0.7, close=True)
    s.line(x, y - 7, x, y - 18, 0.7)
    s.path([(x, y - 18), (x - 4.5, y - 26), (x + 4.5, y - 26)], 0, close=True, fill=True)
    s.put(x - s.wide(words, 9) / 2, y - CAP / 2 * 9, words, 9)
    return words


def small_symbol(s, part, x, y, luck):
    one = luck.pick([finish, balloon, change, datum])
    return one(s, part, x, y, luck), SYMBOLS[one]


SYMBOLS = {finish: "surface", balloon: "balloon", change: "revision", datum: "datum"}


def aslant(s, part, x, y, luck):
    """A short note that is not level."""
    words = luck.pick(ASLANT)
    s.ink(luck.pick([BLACK, s.look["ink_sizes"]]))
    s.put(x, y, words, luck.between(8, 11), luck.pick([1, -1]) * luck.between(14, 55))
    s.ink(BLACK)
    return words


def table(s, part, x, y, luck):
    """The table of the part: sizes for its letters, or the list of what an assembly is made of."""
    size, high = 9, luck.between(15, 20)
    columns = [max(s.wide(words, size) for words in column) + luck.between(12, 22) for column in zip(*part.table)]
    wide, rows = sum(columns), len(part.table)
    for i in range(rows + 1):
        s.line(x, y + i * high, x + wide, y + i * high, 1.2 if i in (0, rows) else 0.6)
    at = x
    for j, column in enumerate((*columns, 0)):
        s.line(at, y, at, y + rows * high, 1.2 if j in (0, len(columns)) else 0.6)
        for i, row in enumerate(part.table if column else ()):
            s.put(at + (column - s.wide(row[j], size)) / 2, y + (rows - 1 - i) * high + (high - CAP * size) / 2, row[j], size)
        at += column
    return [list(row) for row in part.table]


def balloons(view):
    """The number of each part of an assembly in a circle over its view, with a line to the part."""
    s, r, top = view.s, 1.1 * view.look["size"], view.box()[3] + view.look["lift"] + 12
    s.ink((0, 0, 0))
    for i, point in enumerate(view.part.items, 1):
        x, y = view.flat(point)
        u, v = x + 14, top
        far = math.dist((u, v), (x, y))
        s.ring(u, v, r, 0.7)
        s.line(x, y, u + (x - u) * r / far, v + (y - v) * r / far, view.look["thin"])
        s.path([(x + 1.6 * math.cos(math.radians(30 * n)), y + 1.6 * math.sin(math.radians(30 * n))) for n in range(12)], 0, close=True, fill=True)
        s.put(u - s.wide(str(i)) / 2, v - CAP / 2 * s.size, str(i))
        s.is_other("small symbol", (u - r, v - r, u + r, v + r), str(i), "balloon")


def eye_of(luck):
    """Where the eye of a picture stands: in front of the part, to one side, and above."""
    return luck.pick([1, -1]) * luck.between(0.6, 0.9), -1.0, luck.between(0.55, 0.8)


def size_of(part, luck):
    """Points for one unit of the part."""
    return luck.between(95, 145) / span(part)


def line_picture(s, part, x, y, luck):
    """The part from a corner, in lines, without a size."""
    eye, k = eye_of(luck), size_of(part, luck)
    width = luck.between(0.5, 1.1)
    for run in slanted(part, eye)[0]:
        s.path([(x + u * k, y + v * k) for u, v in run], width)


@functools.lru_cache(maxsize=64)
def shades(part, eye, step):
    """(columns, rows, where the lower left corner is, how light each point is, from the top left on). The points lie `step` apart."""
    eye = unit(eye)
    right = unit(cross((0, 0, 1), eye))
    up = cross(eye, right)
    light = unit((eye[0] * 0.4, -0.7, 1.1))
    corners = [(a, b, c) for a in (0, part.box()[1][0]) for b in (0, part.box()[1][1]) for c in (0, part.box()[1][2])]
    us, vs = [dot(p, right) for p in corners], [dot(p, up) for p in corners]
    far, back = 3 * span(part), tuple(-n for n in eye)
    columns, rows = (math.ceil((max(n) - min(n)) / step) for n in (us, vs))
    out = []
    for j in range(rows):
        for i in range(columns):
            u, v = min(us) + (i + 0.5) * step, max(vs) - (j + 0.5) * step
            start = go(go(go((0, 0, 0), right, u), up, v), eye, far)
            hit = meets(part, start, back)
            out.append(1.0 if hit is None else 0.3 + 0.62 * max(0.0, dot(facing(part, go(start, back, hit)), light)))
    return columns, rows, (min(us), max(vs) - rows * step), out


def shaded_picture(s, part, x, y, luck):
    """The part from a corner as a small picture of points, as a CAD program puts it on a sheet; sometimes with its edges."""
    eye, k = eye_of(luck), size_of(part, luck)
    tint = luck.pick([(1, 1, 1), (0.85, 0.92, 1), (1, 0.95, 0.75)])
    columns, rows, (u, v), light = shades(part, eye, 1.5 / k)
    points = "".join("ffffff" if n == 1.0 else "".join(f"{round(255 * n * c):02x}" for c in tint) for n in light)
    left, low, wide, high = x + u * k, y + v * k, columns * 1.5, rows * 1.5
    s.out.append(f"q {wide:.3f} 0 0 {high:.3f} {left:.3f} {low:.3f} cm BI /W {columns} /H {rows} /CS /RGB /BPC 8 /F /AHx ID {points}> EI Q")
    s.reaches((left, low), (left + wide, low + high))
    if luck.pick([True, False]):
        for run in slanted(part, eye)[0]:
            s.path([(x + a * k, y + b * k) for a, b in run], 0.5)


# The names that a style uses, and what the labels call them.
ASIDES = {"logo": logo, "stamp": stamp, "small symbol": small_symbol, "aslant note": aslant, "line picture": line_picture, "shaded picture": shaded_picture,
          "table": table}


def free(reach, taken, room, luck):
    """How far to move something that reaches so far, so that it stands on a free place inside of the box `room`; none when there is no place."""
    a, b, c, d = reach
    wide, high = room[2] - room[0] - (c - a), room[3] - room[1] - (d - b)
    for _ in range(400 if min(wide, high) > 0 else 0):
        x, y = room[0] + luck.between(0, 1) * wide, room[1] + luck.between(0, 1) * high
        if all(apart((x, y, x + c - a, y + d - b), other, 7) for other in taken):
            return x - a, y - b
    return None


def beside(s, part, some, taken, room, words, luck):
    """Puts each of `some` on a free place of the sheet inside of the box `room`; `taken`: boxes that are not free. False when there is no place."""
    for n, name in enumerate(some):
        draw = lambda paper, x, y: ASIDES[name](paper, part, x, y, Luck(f"{words}/{n}/{name}"))
        scratch = Paper(s.width, s.height, s.look)
        draw(scratch, 0, 0)
        if not (at := free(scratch.reach, taken, room, luck)):
            return False
        box = tuple(n + at[i % 2] for i, n in enumerate(scratch.reach))
        said = draw(s, *at)
        s.is_other(name, box, *(said if isinstance(said, tuple) else (said,)))
        taken.append(box)
    return True
