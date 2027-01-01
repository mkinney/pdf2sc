"""From a real page to one value with its line (#525, kind B): only the lines that hang on it, as the text that `examples/ties.rs` reads.

What is drawn on the page comes from `examples/values lines` of slice 2. What a value measures is said by a person, who sees each arrow
with a letter (`values_eye.py`): `line A B`, `round A`, `round A B`, `edge A`, `angle A B`, `zero A` (from a common zero to A), `none` (it has no line), `other`. Here the
lines are gathered that belong to these arrows. So a case holds the true answer of the slices before, and no line of another size.
Original code, plane geometry, no packages; it shares no code with the crate.
"""

import collections
import math
import re

LARGEST = 20.0  # points: no arrow is longer
TOUCH = 0.9  # points: a line goes through a tip
SORTS = (("°", "angle"), ("Ø", "diameter"), ("M", "thread"), ("R", "radius"), ("C", "chamfer"))


def marks(ink):
    """[(pen or None when it is filled, [[(x, y), ...], ...])] in points."""
    out = []
    for word in ink.split(" "):
        if word[0] in "FS":
            out.append((int(word[1:]) / 100 if word[0] == "S" else None, [[]]))
        elif word == "/":
            out[-1][1].append([])
        else:
            x, y = word.split(",")
            out[-1][1][-1].append((int(x) / 100, int(y) / 100))
    return out


def unit(a, b):
    far = math.dist(a, b)
    return ((b[0] - a[0]) / far, (b[1] - a[1]) / far) if far > 1e-9 else (0.0, 0.0)


def aside(p, a, u):
    return abs((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0])


def along(p, a, u):
    return (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]


def to_piece(p, a, b):
    u, far = unit(a, b), math.dist(a, b)
    t = min(max(along(p, a, u), 0.0), far)
    return math.dist(p, (a[0] + t * u[0], a[1] + t * u[1]))


def head(ring):
    """(tip, the way it points, its corners) of a slim triangle, or None."""
    c = []
    for p in ring:
        if not c or math.dist(p, c[-1]) > 0.05:
            c.append(p)
    if len(c) > 1 and math.dist(c[0], c[-1]) <= 0.05:
        c.pop()
    if len(c) != 3:
        return None
    sides = sorted((math.dist(c[(i + 1) % 3], c[(i + 2) % 3]), i) for i in range(3))
    (short, tip), (middle, _), (long, _) = sides
    if not 1.2 < long < LARGEST or short > 0.7 * middle or middle < 0.75 * long:
        return None
    back = tuple((c[(tip + 1) % 3][k] + c[(tip + 2) % 3][k]) / 2 for k in (0, 1))
    return c[tip], unit(back, c[tip]), c


def circle(line):
    """(middle, radius, how many degrees) when the corners of a stroke lie on a circle: the one that fits all of them best (least
    squares), because many files round a place to a tenth of a point."""
    if len(line) < 6:
        return None
    own = line[:-1] if line[0] == line[-1] else line
    n, x0, y0 = len(own), sum(p[0] for p in own) / len(own), sum(p[1] for p in own) / len(own)
    near = [(x - x0, y - y0) for x, y in own]
    xx, yy, xy = (sum(f(x, y) for x, y in near) for f in (lambda x, y: x * x, lambda x, y: y * y, lambda x, y: x * y))
    u, v = (sum(f(x, y) * (x * x + y * y) for x, y in near) / 2 for f in (lambda x, y: x, lambda x, y: y))
    det = xx * yy - xy * xy
    if det < 1e-9:
        return None
    a, b = (u * yy - v * xy) / det, (v * xx - u * xy) / det
    m, r = (x0 + a, y0 + b), math.sqrt(a * a + b * b + (xx + yy) / n)
    if not 0.8 < r < 2000 or any(abs(math.dist(p, m) - r) > max(0.13, 0.01 * r) for p in own):
        return None
    turns = [math.degrees(math.atan2(p[1] - m[1], p[0] - m[0])) for p in line]
    return m, r, abs(sum((t - s + 180) % 360 - 180 for s, t in zip(turns, turns[1:])))


def chains(pieces):
    """Straight pieces that go on from end to end, as rows of corners. Many programs draw a circle so."""
    key = lambda p: (round(p[0] / 0.06), round(p[1] / 0.06))
    at, used, out = collections.defaultdict(list), set(), []
    for n, (a, b, _) in enumerate(pieces):
        at[key(a)].append(n)
        at[key(b)].append(n)
    for n, (a, b, pen) in enumerate(pieces):
        if n in used:
            continue
        used.add(n)
        row = [a, b]
        for _ in (0, 1):  # on from one end, and then from the other
            while True:
                more = [m for m in at[key(row[-1])] if m not in used and pieces[m][2] == pen]
                if not more:
                    break
                used.add(more[0])
                p, q, _ = pieces[more[0]]
                row.append(q if key(p) == key(row[-1]) else p)
            row.reverse()
        out.append((row, pen))
    return out


def split(row):
    """(the arcs in a row of corners, the straight pieces that are left)"""
    whole = circle(row)
    if whole and whole[2] > 25:
        return [whole], []
    arcs, lines, i = [], [], 0
    while i < len(row) - 1:
        end, found = i + 6, None
        while end <= len(row) and (more := circle(row[i:end])):
            found, end = more, end + 1
        if found and found[2] > 25:
            arcs.append(found)
            i = end - 2
        else:
            lines.append((row[i], row[i + 1]))
            i += 1
    return arcs, lines


class Page:
    """The lines, rounds and arrows of a page."""

    def __init__(self, ink):
        self.lines, arcs, self.heads, short = [], [], [], []
        for pen, rings in marks(ink):
            letter = pen is None and not all(map(head, rings))  # the hole in a 4 is no arrow
            for ring in rings:
                found = None if letter else head(ring)
                if found and not any(math.dist(found[0], h[0]) < 0.1 and math.dist(found[1], h[1]) < 0.1 for h in self.heads):
                    self.heads.append((*found, pen is None))
                elif pen is not None and not found:
                    for a, b in zip(ring, ring[1:]):
                        if a != b:
                            (short if math.dist(a, b) < 12 else self.lines).append((a, b, pen))
        for row, pen in chains(short):
            round_, straight = split(row)
            arcs += [(*arc, pen) for arc in round_]
            self.lines += [(a, b, pen) for a, b in straight if math.dist(a, b) > 0.3]
        # The pieces of one circle are one circle.
        found = {}
        for m, r, turn, pen in arcs:
            near = 0.3 + 0.02 * r
            key = next((k for k in found if math.dist(k[0], m) < near and abs(k[1] - r) < near), (m, r))
            old = found.get(key, (0, pen))
            found[key] = (old[0] + turn, max(old[1], pen))
        self.rounds = [(m, r, pen, turn > 340) for (m, r), (turn, pen) in found.items()]  # a gap of an arrow's width is none
        # Edges are drawn with the wider pen. A page with one pen has no such answer, and says so.
        long = collections.Counter()
        for a, b, pen in self.lines:
            long[pen] += math.dist(a, b)
        wide = [pen for pen, far in long.items() if far > 0.04 * sum(long.values())]
        least = min(wide, default=0)
        self.edge = min((pen for pen in wide if pen >= 1.35 * least and pen > least + 0.05), default=math.inf)

    def pen(self, pen):
        return "thick" if pen >= self.edge else "thin"

    def through(self, p, near=TOUCH):
        return [n for n, (a, b, _) in enumerate(self.lines) if to_piece(p, a, b) <= near]


def sort_of(text):
    """What the first statement of a value says: (sort, value, count)."""
    rows = [r for r in re.split(r" ¦ | ⏎ |↧|±", text) if r.strip() and not re.fullmatch(r"[+-][\d.]+|0", r.strip())]  # an upper limit can come first
    first = re.sub(r" [+-][\d.]+.*", "", (rows or [text])[0]).replace(" ", "")
    found = re.match(r"(\d+)[-xX×](?=[ØMRCS\d])", first)
    count = 1
    if found and not re.match(r"[\d.]+[xX×][\d.]+°", first):
        count, first = int(found[1]), first[found.end():]
    sort = next((name for sign, name in SORTS if sign in first), "length")
    number = re.search(r"\d*\.?\d+", first)
    return sort, float(number[0]) if number else None, count


def gather(page, tips, box, answer):
    """(numbers of the lines, numbers of the rounds) that hang on these tips."""
    lines, rounds, feet = set(), set(), []
    if len(tips) == 2:
        (a, b), u = tips, unit(*tips)
        far = math.dist(a, b)
        reach = 60 + max(box[2] - box[0], box[3] - box[1])
        for n, (p, q, _) in enumerate(page.lines):
            if max(aside(p, a, u), aside(q, a, u)) <= TOUCH:
                s, t = sorted((along(p, a, u), along(q, a, u)))
                if t > -reach and s < far + reach and (s < far + 1 and t > -1 or min(abs(s - far), abs(t)) < LARGEST):
                    lines.add(n)
    for tip in tips:
        for n in page.through(tip):
            lines.add(n)
            feet += page.lines[n][:2]
    if len(tips) == 1:  # the leader goes on to its words
        for _ in range(3):
            ends = [p for n in lines for p in page.lines[n][:2] if math.dist(p, tips[0]) > TOUCH]
            for p in ends:
                lines.update(n for n in page.through(p, 0.3) if page.pen(page.lines[n][2]) == "thin" or page.edge == math.inf)
    for n, (m, r, _, _) in enumerate(page.rounds):
        if any(abs(math.dist(t, m) - r) <= 1.5 for t in tips) or (answer == "line" and any(abs(math.dist(f, m) - r) <= 2 for f in feet)):
            rounds.add(n)
    for f in feet:
        lines.update(n for n in page.through(f, 3.0) if page.pen(page.lines[n][2]) == "thick")
    return lines, rounds


def case(page, answer, tips, box, turned, text):
    """The case as text, and what it measures, as `judge.py` takes it. `tips`: the arrows that were named."""
    lines, rounds = gather(page, [h[0] for h in tips], box, answer)
    rows, points = [], []
    for n in sorted(lines):
        a, b, pen = page.lines[n]
        rows.append(f"line {a[0]:.2f} {a[1]:.2f} {b[0]:.2f} {b[1]:.2f} {page.pen(pen)}")
        points += [a, b] if page.pen(pen) == "thick" else []
    for n in sorted(rounds):
        m, r, pen, is_whole = page.rounds[n]
        rows.append(f"round {m[0]:.2f} {m[1]:.2f} {r:.2f} {page.pen(pen)} {'whole' if is_whole else 'piece'}")
        points += [(m[0] - r, m[1] - r), (m[0] + r, m[1] + r)]
    points = points or [h[0] for h in tips] or [box[:2], box[2:]]
    view = [f(p[k] for p in points) for f in (min, max) for k in (0, 1)]
    for _, _, corners, filled in tips:
        rows.append(f"shape closed {'filled' if filled else 'stroked'} " + " ".join(f"{x:.2f} {y:.2f}" for x, y in corners))
    sort, value, count = sort_of(text)
    # The true scale of the view, as a title block would say it: one size alone cannot prove it.
    far = None
    if answer in ("line", "zero") and len(tips) == 2:
        far = math.dist(tips[0][0], tips[1][0])
    elif answer == "round" and sort in ("radius", "diameter"):
        on = [r for n in rounds for m, r, _, _ in page.rounds[n:n + 1] if abs(math.dist(tips[0][0], m) - r) <= 1.5]
        far = max(on) * (1 if sort == "radius" else 2) if on else None
    if far and value:
        rows.append(f"said {far / value:.5f}")
    number = " ".join(f"{n:.2f}" for n in box)
    rows.append(f"number {number} {turned} {sort} {'-' if value is None else value} {count} {text}")
    return "\n".join(["view " + " ".join(f"{n:.2f}" for n in view) + " 0", *rows]) + "\n"


def is_right(answer, tips, place, sort):
    """Is this place what a person said? As in `judge.py` a thread is no size in the plane: it is right when its arrow ends at its hole."""
    if answer == "zero":
        return False  # a place says both of its ends, and here the other one is the zero
    near = lambda p, q: math.dist(p, q) <= 1.5
    at = [place["tips"][:2], place["tips"][2:]]
    on = lambda t: "round" in place and abs(math.dist(t, place["round"][:2]) - place["round"][2]) <= 1.5
    if answer == "round":
        if sort == "thread" and place["way"] == "leader" and near(tips[0], at[0]):
            return True
        return all(on(t) for t in tips) or (len(tips) == 2 and both(tips, at, near))
    if answer == "edge":
        return near(tips[0], at[0]) and "round" not in place
    return place["way"] != "leader" and both(tips, at, near)


def both(tips, at, near):
    (a, b), (c, d) = tips, at
    return (near(a, c) and near(b, d)) or (near(a, d) and near(b, c))
