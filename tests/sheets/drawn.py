"""One view of a made-up part with its sizes on a sheet (#266): the outline, hidden lines, centre lines, dimensions and leaders, in the
look that a style chose. Each size is labelled with what it measures. The usual distances and forms are those that anybody
sees on the published sheets in tests/public. Original code, no packages.
"""

import math

import wording
import zero_edge
from byhand import Handwork
from paper import CAP, CBORE, DEEP, DIA
from parts import Long
from solid import VIEWS, dot, meets, view


def number(value, unit, look):
    """A number as a sheet of this unit has it: 12.5, .375 or 0.375."""
    if "decimals" in look:  # rounded.py rounds in the same way, also what lies just between two numbers
        value = round(value + 1e-9, look["decimals"])
    if unit == "mm":
        return f"{value:g}"
    words = f"{value:.{look.get('decimals', 3)}f}"
    return words[1:] if value < 1 and look["lead"] == "." else words


def half_round(body):
    return hasattr(body, "outline")


class View(Handwork):
    """`name`: front, above, right or left. `x`, `y`: where its lower left corner is on the page; `k`: points for one unit."""

    def __init__(self, s, part, name, asked, k, cut=None):
        self.s, self.part, self.name, self.asked, self.k, self.look = s, part, name, asked, k, s.look
        self.lines, self.rounds = view(part, name, cut)
        ends = [p for a, b, _ in self.lines for p in (a, b)] + [(c[0] + w * r, c[1] + w * r) for c, r, _, *turns in self.rounds if not turns for w in (1, -1)]
        self.low = min(p[0] for p in ends), min(p[1] for p in ends)
        self.size = tuple(max(p[i] for p in ends) - self.low[i] for i in (0, 1))
        self.x = self.y = 0.0

    def on(self, p):
        """A point of the view on the page."""
        return self.x + (p[0] - self.low[0]) * self.k, self.y + (p[1] - self.low[1]) * self.k

    def flat(self, p):
        """A point of the part on the page."""
        _, right, up = VIEWS[self.name]
        return self.on((dot(p, right), dot(p, up)))

    def box(self):
        return self.x, self.y, self.x + self.size[0] * self.k, self.y + self.size[1] * self.k

    def pieces(self, a, b):
        """What of a line is drawn."""
        return [(a, b)]

    def is_broken(self, one):
        """Is this size longer than its line on the paper?"""
        return False

    def has(self, rod):
        """Is something of this round still there?"""
        return True

    def label(self):
        return {"name": self.name}

    def draw(self):
        s, look = self.s.measure(), self.look
        seen_from = {"front": "the front", "above": "above", "below": "below"}.get(self.name, f"the {self.name}")
        s.labels["views"].append({**self.label(), "seen_from": seen_from, "box": s.box_down(self.box())})
        if look["filled"]:
            self.paint(look["filled"])
        for looks in (False, True) if look.get("hidden", True) else (True,):
            s.ink(look["ink"] if looks else look["ink_hidden"])
            width, dash = (look["thick"], "") if looks else (look["thin"], look["dash"])
            for a, b, there in self.lines:
                if there == looks:
                    for p, q in self.pieces(a, b):
                        s.line(*self.on(p), *self.on(q), width, dash)
            for c, r, there, *turns in self.rounds:
                if there == looks:
                    s.ring(*self.on(c), r * self.k, width, dash, *turns)
        s.ink(look["ink_centre"])
        self.centres()
        s.ink(look["ink_sizes"])
        rows, asked = {}, self.asked
        for side in ("below", "above", "left", "right") if look["zero_edge"] else ():
            its = [one for one in asked if isinstance(one, Long) and one.side == side]
            if its and not any(one.round for one in its):  # a diameter keeps its arrows, and what stands beside it
                far = zero_edge.row(self, side, its, lambda n: number(n, self.part.unit, look))
                rows[side] = math.ceil((far - look["first"]) / look["step"])
                asked = [one for one in asked if one not in its]
        for one in asked:
            if isinstance(one, Long):
                one.draw(self) if hasattr(one, "draw") else self.long(one)  # a bent line draws itself (bent.py)
                rows[one.side] = max(rows.get(one.side, -1), one.row)
        s.reaches(*(self.box()[:2], self.box()[2:]))
        ways = {"left": 0, "right": 0}
        for one in self.asked:
            if not isinstance(one, Long):
                self.round(one, rows.get("above", -1) + 1, ways[one.way])
                ways[one.way] += 1
        s.ink((0, 0, 0))

    def paint(self, tint):
        """The faces of the view in one light colour, and what goes through white again."""
        s, (eye, right, up) = self.s, VIEWS[self.name]
        facing = lambda body: hasattr(body, "axis") and abs(eye[body.axis]) > 0.5
        flat = lambda p: self.on((dot(p, right), dot(p, up)))
        rim = lambda rod: [flat(tuple(m + rod.d / 2 * (math.cos(a) * u + math.sin(a) * v) for m, u, v in zip(rod.point(rod.a), right, up))) for a in (math.pi * i / 36 for i in range(72))]
        s.ink(tint)
        for body in self.part.adds:
            low, high = body.box()
            (x1, y1), (x2, y2) = flat(low), flat(high)
            corners = [flat((x, 0, z)) for x, z in body.corners] if self.name == "front" and hasattr(body, "corners") else [(x1, y1), (x2, y1), (x2, y2), (x1, y2)]
            s.path(rim(body) if facing(body) else corners, 0, close=True, fill=True)
        s.ink((1, 1, 1))
        through = lambda body: meets(self.part, tuple(m - 50 * e + 0.45 * body.d * u for m, e, u in zip(body.middle(), eye, right)), eye) is None
        for body in self.part.cuts:
            if hasattr(body, "outline"):
                if self.name == "front":
                    s.path([flat((x, 0, z)) for x, z in body.outline()], 0, close=True, fill=True)
            elif facing(body) and through(body):
                s.path(rim(body), 0, close=True, fill=True)

    def centres(self):
        """A cross over each round, and a line along each axis that is seen from the side."""
        s, thin, chain = self.s, self.look["thin"], self.look["chain"]
        eye, over = VIEWS[self.name][0], self.look["over"]
        crosses, axes = {}, set()
        more = [rod for slot in self.part.cuts if hasattr(slot, "rods") for rod in slot.rods()]
        for rod in [a for a in (*self.part.adds, *self.part.cuts, *more) if hasattr(a, "axis") and self.has(a)]:
            if abs(eye[rod.axis]) > 0.5:
                at = tuple(round(n, 3) for n in self.flat(rod.point(rod.a)))
                r = rod.d / 2 * self.k
                crosses[at] = max(crosses.get(at, (0, 0)), (r, 0 if half_round(rod) else r))  # over a groove there is nothing
            else:
                axes.add((self.flat(rod.point(rod.a)), self.flat(rod.point(rod.b))))
        for (x, y), (r, top) in crosses.items():
            s.line(x - r - over, y, x + r + over, y, thin, chain)
            s.line(x, y - r - over, x, y + top + over, thin, chain)
        for circle in self.part.circles:
            if abs(eye[circle.axis]) > 0.5:
                s.ring(*self.flat(circle.point(circle.a)), circle.d / 2 * self.k, thin, chain)
        for name, a, b, *own in self.part.chains:
            if name == self.name:
                p, q = self.flat(a), self.flat(b)
                u, v = ((n - m) / math.dist(p, q) * (own[0] if own else over) for m, n in zip(p, q))
                s.line(p[0] - u, p[1] - v, q[0] + u, q[1] + v, thin, chain)
        ways = {}
        for (x1, y1), (x2, y2) in axes:  # pieces of one axis are one line
            level = abs(y1 - y2) < 1e-6
            key = level, round(y1 if level else x1, 3)
            ways.setdefault(key, []).extend((x1, x2) if level else (y1, y2))
        for (level, at), ends in sorted(ways.items()):
            a, b = min(ends) - over, max(ends) + over
            s.line(*((a, at, b, at) if level else (at, a, at, b)), thin, chain)

    def start(self, p, at, way, level):
        """Where an extension line begins: at the corner, or for a middle at the end of its cross or at the edge of the view."""
        u, v = (p if level else p[::-1])
        for rod in [c for c in self.part.cuts if hasattr(c, "axis")]:
            if abs(VIEWS[self.name][0][rod.axis]) > 0.5 and math.dist(self.flat(rod.point(rod.a)), p) < 1e-6:
                box = self.box()
                edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[at]
                return u, (v + way * (rod.d / 2 * self.k + self.look["over"]) if self.look["from_middle"] else edge + way * self.look["gap"])
        return u, v + way * self.look["gap"]

    def value(self, one):
        along = VIEWS[self.name][1 if one.side in ("below", "above") else 2]
        return round(abs(dot(one.a, along) - dot(one.b, along)), 6)

    def words(self, one):
        if self.look["by_hand"]:
            return wording.long(self.value(one), one.round and one.sign, self.part.unit, self.look, self.luck(one, "words"))
        words = (DIA if one.round and one.sign else "") + (one.letter or number(self.value(one) if one.said is None else one.said, self.part.unit, self.look))
        return f"({words})" if one.reference else words

    def along(self, one):
        """Where a size begins and ends along its line, and how much of that is to spare: less than nothing, and the arrows come from outside."""
        look, level = self.look, one.side in ("below", "above")
        a, b = sorted(self.flat(p)[0 if level else 1] for p in (one.a, one.b))
        takes = self.takes(one, self.words(one)) if level or not (look["words"] == "gap" and look["upright"]) else self.size_of(one)
        return a, b, b - a - (2 * look["arrow"] if look["arrows"] not in ("slash", "dot", "none") else 0) - (takes + 5)

    def long(self, one):
        """A dimension beside the view: two extension lines, a line with arrows, and the number."""
        s, look = self.s, self.look
        level = one.side in ("below", "above")
        turned = lambda u, v: (u, v) if level else (v, u)
        way = 1 if one.side in ("above", "right") else -1
        box = self.box()
        edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[one.side]
        # Level numbers at lines that stand need more room between the lines.
        most = 0 if level or not (look["words"] == "gap" and look["upright"]) else max(self.takes(o, self.words(o)) for o in self.asked if isinstance(o, Long) and o.side == one.side)
        at = edge + way * (max(look["first"], most / 2 + 8 + look["clear"]) + one.row * max(look["step"], most + 5))
        p, q = sorted((self.flat(one.a), self.flat(one.b)), key=lambda p: p[0 if level else 1])
        a, b, spare = self.along(one)
        value, words = self.value(one), self.words(one)
        for r in (p, q):
            u, v = self.start(r, one.side, way, level)
            s.line(*turned(u, v), *turned(u, at + way * look["over"]), look["thin"])
        size, long, thin = self.size_of(one), self.takes(one, words), look["thin"]
        gap = look["words"] == "gap"
        lying = gap and (level or look["upright"])  # the words are level, else they run along the line
        takes = long if level or not lying else size
        ahead = 0 if level else 90
        if spare >= 0:
            ends = (a, ahead + 180), (b, ahead)
            m = (a + b) / 2 + self.slide(one, spare)
            if gap:
                s.line(*turned(a, at), *turned(m - takes / 2 - 3, at), thin)
                s.line(*turned(m + takes / 2 + 3, at), *turned(b, at), thin)
            else:
                s.line(*turned(a, at), *turned(b, at), thin)
        else:  # no room: the arrows come from outside, and the words stand behind the one that is farther from the middle
            ends = (a, ahead), (b, ahead + 180)
            middle = (box[0] + box[2]) / 2 if level else (box[1] + box[3]) / 2
            out = -1 if (a + b) / 2 < middle - 1 else 1
            tail = 2.2 * look["arrow"]
            here, there = (b, a) if out > 0 else (a, b)
            if self.has_arrow(one, there, -out):
                ends = [e for e in ((a, ahead), (b, ahead + 180)) if e[0] == here]
            else:
                s.line(*turned(there, at), *turned(there - out * tail, at), thin)
            s.line(*turned(here, at), *turned(here + out * tail, at), thin)
            if not gap or look["arrows"] in ("slash", "dot", "none"):
                s.line(*turned(a, at), *turned(b, at), thin)
            m = here + out * (tail + 3 + takes / 2)
        for u, angle in ends:
            s.tip(*turned(u, at), angle)
        off = 0 if gap or spare < 0 else CAP / 2 * size + 2.5 + self.lift(one, words)  # from the line to the middle of the words
        if lying or level:
            x, y = turned(m, at)
            x, y, turn = x - long / 2, y + off - CAP / 2 * size, 0
        else:
            x, y, turn = at - off + CAP / 2 * size, m - long / 2, 90
        put, turn, crossed = self.write(one, x, y, words, turn)
        s.is_size(words, value, "diameter" if one.round else "length", put, {"points": [s.shown(*p), s.shown(*q)]}, [turned(a, at), turned(b, at)], turn=turn, broken=self.is_broken(one), said=one.said, letter=one.letter, crossed=crossed)

    def leader(self, one, rows, nth, half, lines):
        """The line from the round to where so many lines of words begin; gives its end."""
        s, look, box = self.s, self.look, self.box()
        (x, y), r, sign = self.flat(one.rod.point(one.rod.a)), (one.wide or one.rod).d / 2 * self.k, 1 if one.way == "right" else -1
        # The bend lies above the view, a little to the side of the round. A later one on the same side stands lower beside the view.
        up = box[3] + (look["first"] + (rows - 1) * look["step"] if rows else 0) + look["lift"] + (lines - 1) * 1.5 * look["size"]
        bend = (x + sign * (0.55 * (up - y) if half else max(0.55 * (up - y), r * 0.8)), up)
        if nth:
            bend = ((box[2] if sign > 0 else box[0]) + sign * look["first"] / 2, box[3] - r * 0.4)
        far = math.dist(bend, (x, y))
        way = (bend[0] - x) / far, (bend[1] - y) / far
        to = -r if half else r  # in a groove it runs through the middle to the far side
        tip = x + to * way[0], y + to * way[1]
        end = bend[0] + sign * look["shoulder"], bend[1]
        s.line(*tip, *bend, look["thin"])
        s.line(*bend, *end, look["thin"])
        s.tip(*tip, math.degrees(math.atan2(-way[1], -way[0])))
        return end

    def round(self, one, rows, nth):
        """A leader from the round to a place above the view, and its words there. `rows`: dimension lines above the view."""
        s, look, rod, unit = self.s, self.look, one.rod, self.part.unit
        size, (x, y) = look["size"], self.flat(rod.point(rod.a))
        sign = 1 if one.way == "right" else -1
        half = half_round(rod)  # it has a radius
        value = rod.d / 2 if half else rod.d
        if look["by_hand"]:
            return self.hole(one, rows, nth, half)
        words = ("R" if half else DIA) + (one.letter or number(value, unit, look)) + (f" {look['through']}" if one.through else "") + (f" {one.note}" if one.note else "")
        if one.count > 1:
            words = f"{one.count}X {words}" if look["count"] == "4X" else f"{words} {look['count'].replace('4', str(one.count))}"
        lines = [[words, *([f"{DEEP} {number(rod.b - rod.a, unit, look)}"] if one.deep else [])]]
        if one.wide:
            lines.append([f"{CBORE} {DIA}{number(one.wide.d, unit, look)}", f"{DEEP} {number(one.wide.b - one.wide.a, unit, look)}"])
        end = self.leader(one, rows, nth, half, len(lines))
        space = 0.5 * size
        long = max(sum(s.wide(w) for w in line) + space * (len(line) - 1) for line in lines)
        left = end[0] + 3 if sign > 0 else end[0] - 3 - long
        rounds = {"circle": [*s.shown(x, y), round(rod.d / 2 * self.k, 2)]}
        for i, line in enumerate(lines):
            u, v = left, end[1] - CAP / 2 * size - i * 1.5 * size
            for j, words in enumerate(line):
                put = s.put(u, v, words)
                u += s.wide(words) + space
                if i == 0 and j:
                    s.is_size(words, rod.b - rod.a, "depth", put, rounds)
                elif i == 0:
                    s.is_size(words, value, "radius" if half else "diameter", put, rounds, count=one.count, letter=one.letter)
                else:
                    wider = {"circle": [*s.shown(x, y), round(one.wide.d / 2 * self.k, 2)]}
                    s.is_size(words, *((one.wide.d, "diameter") if j == 0 else (one.wide.b - one.wide.a, "depth")), put, wider)
