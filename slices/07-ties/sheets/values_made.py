"""One value with its line (#525, kind B): what does it measure? Made-up cases, each with the lines that hang on it and nothing else.

Each way in which a value stands on a drawing has its cases. A case has what the slices before this one find: the lines, the arrows, the
number with what it says, and the view. `truth` is what it measures: the two ends of its dimension line, or a round. Sizes of our own,
in points of the page, y down. Original code, no packages; it shares no code with the crate.
"""

import math

CAP, WIDE = 7.0, 4.3  # a capital, and one sign
AWAY = 24.0  # from the edge to the dimension line
TIP = (7.0, 1.2)  # an arrow: how long, and half as wide


class Case:
    def __init__(self, name, way):
        self.name, self.way, self.rows, self.numbers, self.truth, self.kind = name, way, [], [], None, "length"
        self.beside = ()  # numbers that only stand by, as the 0 of a row from a zero

    def line(self, a, b, pen="thin"):
        self.rows.append(f"line {a[0]:.3f} {a[1]:.3f} {b[0]:.3f} {b[1]:.3f} {pen}")

    def ring(self, m, r, pen="thick"):
        self.rows.append(f"round {m[0]:.3f} {m[1]:.3f} {r:.3f} {pen} whole")

    def arrow(self, tip, way):
        """An arrow that points along `way`, one long."""
        back = (tip[0] - TIP[0] * way[0], tip[1] - TIP[0] * way[1])
        side = (-TIP[1] * way[1], TIP[1] * way[0])
        corners = (tip, (back[0] + side[0], back[1] + side[1]), (back[0] - side[0], back[1] - side[1]))
        self.rows.append("shape closed filled " + " ".join(f"{x:.3f} {y:.3f}" for x, y in corners))

    def said(self, scale):
        """Points for one unit, as the title block says it: one size alone cannot prove it."""
        self.rows.append(f"said {scale:.5f}")

    def slash(self, at):
        self.rows.append(f"shape open stroked {at[0] - 2:.3f} {at[1] + 2:.3f} {at[0] + 2:.3f} {at[1] - 2:.3f}")

    def view(self, area):
        self.rows.insert(0, "view " + " ".join(f"{n:.3f}" for n in area) + " 0")

    def words(self, text, middle, sort, value, turn=0, count=1):
        wide, high = WIDE * len(text) / 2, CAP / 2
        if turn:
            wide, high = high, wide
        x, y = middle
        self.numbers.append(f"number {x - wide:.3f} {y - high:.3f} {x + wide:.3f} {y + high:.3f} {turn} {sort} {value!r} {count} {text}")

    def text(self):
        return "\n".join((*self.rows, *self.numbers)) + "\n"


def size(case, text, value, scale, upright=False, arrows="inside", stand="over", sort="length", count=1, tail=0):
    """A length with its two edges. `stand`: where the words are. `tail`: so far the line goes on beyond its second arrow."""
    far = value * scale
    case.said(scale)
    put = (lambda along, aside: (300 - aside, 400 - along)) if upright else (lambda along, aside: (200 + along, 300 + aside))
    way = (lambda s: (0, -s)) if upright else (lambda s: (s, 0))
    for along in (0, far):
        case.line(put(along, 0), put(along, -40), "thick")
        case.line(put(along, 1.5), put(along, AWAY + 4))
    case.line(put(0, 0), put(far, 0), "thick")
    corners = (put(0, 0), put(far, -40))
    case.view([min(c[k] for c in corners) for k in (0, 1)] + [max(c[k] for c in corners) for k in (0, 1)])
    a, b = put(0, AWAY), put(far, AWAY)
    half = WIDE * len(text) / 2
    if arrows in ("inside", "slash"):
        if arrows == "slash":
            case.slash(a)
            case.slash(b)
        else:
            case.arrow(a, way(-1))
            case.arrow(b, way(1))
        if stand == "in":
            case.line(a, put(far / 2 - half - 2, AWAY))
            case.line(put(far / 2 + half + 2, AWAY), b)
        else:
            case.line(a, b)
    else:
        case.arrow(a, way(1))
        case.arrow(b, way(-1))
        case.line(put(-16, AWAY), a)
        case.line(b, put(far + max(16, tail), AWAY))
        if arrows == "joined":
            case.line(a, b)
    over = -CAP / 2 - 1.5
    along, aside = {"over": (far / 2, over), "in": (far / 2, 0), "under": (far / 2, -over), "beside": (far + 18 + half, 0),
                    "tail": (far + 12 + half, over), "before": (-18 - half, 0)}[stand]
    turn = 90 if upright else 0
    case.words(text, put(along, AWAY + aside), sort, value, turn, count)
    case.truth, case.kind = {"line": [a, b], "measures": {"points": [a, b]}}, sort


def leader(case, rows, radius, angle=-50, shelf=True, outer=None):
    """A note at a leader that ends at a round. `rows`: the words of each row with their sort and value. `outer`: the thin round of a
    thread, at which the arrow ends then."""
    m = (300, 300)
    u = (math.cos(math.radians(angle)), math.sin(math.radians(angle)))
    case.ring(m, radius)
    sort, value = rows[0][1:3]
    case.said(radius * (1 if sort == "radius" else 2) / value)
    if outer:
        case.rows.append(f"round {m[0]} {m[1]} {outer} thin piece")
    case.view([m[0] - 60, m[1] - 60, m[0] + 60, m[1] + 60])
    for a, b in (((240, 240), (360, 240)), ((360, 240), (360, 360)), ((360, 360), (240, 360)), ((240, 360), (240, 240))):
        case.line(a, b, "thick")
    tip = (m[0] + (outer or radius) * u[0], m[1] + (outer or radius) * u[1])
    knee = (m[0] + 105 * u[0], m[1] + 105 * u[1])
    case.arrow(tip, (-u[0], -u[1]))
    case.line(tip, knee)
    side = 1 if u[0] > 0 else -1
    long = max(WIDE * len(row[0]) for row in rows)
    if shelf:
        case.line(knee, (knee[0] + side * (long + 6), knee[1]))
    for n, (text, sort, value, count) in enumerate(rows):
        down = -CAP / 2 - 1.5 + n * (CAP + 4) + (CAP / 2 + 1.5) * (not shelf)
        case.words(text, (knee[0] + side * (3 + WIDE * len(text) / 2), knee[1] + down), sort, value, 0, count)
    case.truth, case.kind = {"measures": {"circle": [*m, radius]}}, rows[0][1]


def across(case, text, value, scale, upright=False):
    """A diameter between two lines beside the round, as a length is."""
    r = value * scale / 2
    size(case, text, value, scale, upright, sort="diameter")
    a, b = case.truth["line"]
    m = ((a[0] + b[0]) / 2 - (AWAY + 20 if upright else 0) * -1, (a[1] + b[1]) / 2 - (0 if upright else AWAY + 20))
    case.rows = [row for row in case.rows if " thick" not in row]
    case.ring(m, r)
    case.truth["measures"] = {"circle": [*m, r]}


def ordinate(case, text, value, scale, upright=False):
    """A size from a zero: one line from the edge, the number at its end, and the zero at its own line."""
    far = value * scale
    put = (lambda along, aside: (300 - aside, 400 - along)) if upright else (lambda along, aside: (200 + along, 300 + aside))
    for along in (0, far):
        case.line(put(along, 0), put(along, -40), "thick")
        case.line(put(along, 1.5), put(along, AWAY))
    case.line(put(0, 0), put(far, 0), "thick")
    corners = (put(0, 0), put(far, -40))
    case.view([min(c[k] for c in corners) for k in (0, 1)] + [max(c[k] for c in corners) for k in (0, 1)])
    turn = 0 if upright else 90
    for words, number, along in ((text, value, far), ("0", 0.0, 0)):
        case.words(words, put(along, AWAY + 3 + WIDE * len(words) / 2), "length", number, turn)
    case.truth, case.beside = {"line": [put(0, AWAY), put(far, AWAY)], "measures": {"points": [put(0, 0), put(far, 0)]}}, (1,)


def angle(case, text, value, radius=70):
    """Two edges from one corner, and an arc with an arrow at each of them."""
    m, turn = (200, 300), lambda d, r: (200 + r * math.cos(math.radians(d)), 300 - r * math.sin(math.radians(d)))
    for d in (0, value):
        case.line(m, turn(d, radius + 25), "thick")
    case.rows.append(f"round {m[0]} {m[1]} {radius} thin piece")
    ends = [turn(0, radius), turn(value, radius)]
    case.arrow(ends[0], (0, 1))
    case.arrow(ends[1], (-math.sin(math.radians(value)), -math.cos(math.radians(value))))
    case.view([min(200, *(turn(d, radius + 25)[0] for d in (0, value))), turn(min(value, 90), radius + 25)[1], 200 + radius + 25, 300])
    case.words(text, turn(value / 2, radius + 14), "angle", value)
    case.truth = {"answer": "angle", "tips": ends}


def chamfer(case, text, value, scale=6):
    """A leader whose arrow ends at the slanted edge."""
    far, (x, y) = value * scale, (300, 300)
    for a, b in (((x - 90, y), (x - far, y)), ((x - far, y), (x, y + far)), ((x, y + far), (x, y + 70))):
        case.line(a, b, "thick")
    case.view([x - 90, y, x, y + 70])
    tip, k = (x - far / 2, y + far / 2), 0.5 ** 0.5
    knee = (tip[0] + 50 * k, tip[1] - 50 * k)
    case.arrow(tip, (-k, k))
    case.line(tip, knee)
    case.line(knee, (knee[0] + WIDE * len(text) + 6, knee[1]))
    case.words(text, (knee[0] + 3 + WIDE * len(text) / 2, knee[1] - CAP / 2 - 1.5), "chamfer", value)
    case.truth = {"answer": "edge", "tips": [tip]}


def rounded(row):
    """An arrow as many files have it: each place cut to a tenth of a point, and so it points a hair beside its line."""
    *head, x, y, x2, y2, x3, y3 = row.split()
    return " ".join([*head, x, y, x2, f"{float(y2) + 0.05:.3f}", x3, f"{float(y3) + 0.05:.3f}"])


def lengths(way, some, **how):
    """A case for each text, with its value and points for one unit."""
    for text, value, scale in some:
        case = Case(f"{way}: {text}", way)
        size(case, text, value, scale, **how)
        yield case


def notes(way, some, **how):
    for radius, *rows in some:
        case = Case(f"{way}: {' / '.join(row[0] for row in rows)}", way)
        leader(case, rows, radius, **how)
        yield case


def cases():
    yield from lengths("over its line", [("40", 40, 2), ("12.5", 12.5, 5), ("105", 105, 1), ("8", 8, 9), ("250", 250, 0.8)])
    yield from lengths("under its line", [("44", 44, 2), ("13.5", 13.5, 5), ("115", 115, 1), ("9", 9, 9), ("260", 260, 0.8)], stand="under")
    yield from lengths("upright beside its line", [("36", 36, 2), ("17.5", 17.5, 4), ("92", 92, 1), ("7", 7, 9), ("140", 140, 0.8)], upright=True)
    yield from lengths("in its line", [("55", 55, 2), ("21.5", 21.5, 4), ("120", 120, 1), ("14", 14, 5), ("300", 300, 0.6)], stand="in")
    yield from lengths("upright in its line", [("48", 48, 2), ("22.5", 22.5, 4), ("110", 110, 1), ("16", 16, 5), ("210", 210, 0.6)], upright=True, stand="in")
    yield from lengths("outside, its arrows from outside", [("3", 3, 4), ("5", 5, 2), ("1.5", 1.5, 8), ("2", 2, 5), ("6", 6, 2)], arrows="outside", stand="beside")
    yield from lengths("outside over a tail", [("4", 4, 3), ("2.5", 2.5, 4), ("7", 7, 2), ("1", 1, 9), ("3.2", 3.2, 4)], arrows="joined", stand="tail", tail=46)
    yield from lengths("outside over a tail, upright", [("4.5", 4.5, 3), ("2.2", 2.2, 4), ("6.5", 6.5, 2), ("1.2", 1.2, 9), ("3.4", 3.4, 4)], upright=True,
                       arrows="joined", stand="tail", tail=46)
    yield from lengths("over its line, its arrows from outside", [("10", 10, 1.5), ("9.5", 9.5, 2), ("18", 18, 1), ("5.5", 5.5, 3), ("24", 24, 0.8)], arrows="outside")
    yield from lengths("with a tolerance", [("40±0.1", 40, 2), ("25±0.05", 25, 3), ("110±0.2", 110, 1), ("18±0.02", 18, 4), ("200±0.5", 200, 0.8)])
    yield from lengths("with a count", [("4x15", 15, 3), ("2x30", 30, 2), ("3x12.5", 12.5, 5), ("6x20", 20, 3), ("2x9", 9, 7)])
    for text, value, scale in (("Ø20", 20, 3), ("Ø35", 35, 2), ("Ø8.5", 8.5, 7), ("Ø60", 60, 1.2), ("Ø14", 14, 4)):
        for upright in (False, True):
            case = Case(f"a diameter between two lines{', upright' * upright}: {text}", "a diameter between two lines")
            across(case, text, value, scale, upright)
            yield case
    for text, value, scale in (("35", 35, 2), ("12.5", 12.5, 5), ("80", 80, 1), ("150", 150, 0.8), ("6", 6, 9)):
        for upright in (False, True):
            case = Case(f"from a zero{', upright' * upright}: {text}", "from a zero")
            ordinate(case, text, value, scale, upright)
            yield case
    yield from lengths("with slashes for arrows", [("41", 41, 2), ("13", 13, 5), ("106", 106, 1), ("8.5", 8.5, 9), ("251", 251, 0.8)], arrows="slash")
    for case in lengths("on a sheet with one pen", [("42", 42, 2), ("14.5", 14.5, 5), ("108", 108, 1), ("7.5", 7.5, 9), ("255", 255, 0.8)]):
        case.rows = [row.replace(" thin", " thick") for row in case.rows]
        yield case
    yield from lengths("shorter than 2.5 points", [("0.5", 0.5, 2), ("1.1", 1.1, 2), ("0.8", 0.8, 1), ("0.3", 0.3, 5), ("2.3", 2.3, 1)], arrows="joined", stand="tail", tail=46)
    for case in lengths("a long line, its arrows rounded to a tenth of a point", [("170", 170, 1), ("200", 200, 1), ("260", 260, 1), ("320", 320, 1), ("450", 450, 1)]):
        case.rows = [rounded(row) if row.startswith("shape") else row for row in case.rows]
        yield case
    for value in (30, 45, 60, 90, 120):
        case = Case(f"an angle: {value}°", "an angle")
        angle(case, f"{value}°", value)
        yield case
    for text, value in (("C1", 1), ("C2", 2), ("1.5x45°", 1.5), ("4-C3", 3), ("C0.5", 0.5)):
        case = Case(f"a chamfer at a leader: {text}", "a chamfer at a leader")
        chamfer(case, text, value)
        yield case
    d = lambda text, value, count=1: (text, "diameter", value, count)
    yield from notes("a diameter at a leader", [(12, d("Ø12", 12)), (20, d("Ø8", 8)), (9, d("Ø5.5", 5.5)), (30, d("Ø40", 40)), (15, d("Ø16H7", 16))])
    yield from notes("a diameter at a leader without a shelf", [(12, d("Ø13", 13)), (20, d("Ø7", 7)), (9, d("Ø4.5", 4.5)), (30, d("Ø42", 42)), (15, d("Ø18", 18))], shelf=False)
    yield from notes("a radius at a leader", [(12, ("R6", "radius", 6, 1)), (20, ("R10", "radius", 10, 1)), (9, ("R4.5", "radius", 4.5, 1)),
                                              (30, ("R15", "radius", 15, 1)), (16, ("SR8", "radius", 8, 1))], angle=-130)
    yield from notes("a count at a leader", [(10, d("4-Ø5", 5, 4)), (14, d("2xØ7", 7, 2)), (8, d("6xØ3.4", 3.4, 6)), (22, d("3-Ø11", 11, 3)), (12, d("8xØ6", 6, 8))])
    yield from notes("a thread at a leader", [(8, ("M6", "thread", 6, 1)), (10, ("4-M5", "thread", 5, 4)), (12, ("M8-6H", "thread", 8, 1)),
                                              (16, ("M10x1", "thread", 10, 1)), (7, ("2xM3", "thread", 3, 2))])
    yield from notes("a small round at a leader", [(3.5, d("Ø3.5", 3.5)), (2.4, d("Ø2", 2)), (1.5, d("4-Ø3", 3, 4)), (3, ("M4", "thread", 4, 1)),
                                                   (2, ("2xM5", "thread", 5, 2)), (3.9, ("M2.5", "thread", 2.5, 1))])
    for radius, text, value in ((6, "M12", 12), (8, "M16", 16), (5, "M10", 10), (10, "M20x1.5", 20), (7, "M14", 14)):
        case = Case(f"a thread of two rounds at a leader: {text}", "a thread of two rounds at a leader")
        leader(case, [(text, "thread", value, 1)], radius, outer=round(radius * 1.2, 1))
        case.truth["measures"]["also"] = radius * 1.2
        yield case
    depth = lambda value: (f"↧ {value:g}", "depth", value, 1)
    yield from notes("a note of two rows at a leader", [(10, d("Ø5", 5), depth(12)), (14, d("2xØ7", 7, 2), depth(9)), (9, d("Ø4.2", 4.2), depth(13)),
                                                        (22, d("Ø11", 11), depth(6.5)), (16, d("4xØ8", 8, 4), depth(20))])


if __name__ == "__main__":
    for one in cases():
        print(f"# {one.name}\n{one.text()}")
