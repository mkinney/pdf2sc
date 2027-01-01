"""One view of a STEP part on a sheet, with its sizes and notes (#415), on the paper of the made-up sheets (tests/sheets/paper.py): lines by
their kind, middle lines, rows of sizes beside the view, notes at leaders in a column, angles. Each size is labelled with what it measures.
Distances and forms are those of the styles there. Original code."""

import math

from letters import DEG
from paper import CAP, DIA, apart
from step_notes import Notes, said, value_of
from step_views import EYE, RIGHT, UP, axis_in

MOST_ROWS = 7  # then the other side of the view takes some
LEAN = math.tan(math.radians(20))


class Drawn(Notes):
    """`x`, `y`: where the lower left corner of the view is on the page; `k`: points for one mm of the part."""

    def __init__(self, s, plan, name, k, unit):
        self.s, self.plan, self.name, self.k, self.unit, self.look = s, plan, name, k, unit, s.look
        self.view = plan.view(name)
        self.size = tuple(b - a for a, b in zip(self.view.low, self.view.high))
        self.x = self.y = 0.0
        self.push = 0.0  # so much farther out stand the rows above and below, when a number at a corner would lie on another one
        self.lengths = [one for one in plan.lengths if one["view"] == name]
        self.notes = [one for one in plan.notes if one["view"] == name]
        self.angles = [one for one in plan.angles if one["view"] == name]
        self.bevels = [one for one in plan.bevels if one["view"] == name]
        self.rings = [one for one in plan.rings if one["view"] == name]
        self.taken, self.numbers = [], []  # boxes of words, and the lines that no number may stand on
        self._rows()

    def on(self, p):
        return self.x + (p[0] - self.view.low[0]) * self.k, self.y + (p[1] - self.view.low[1]) * self.k

    def box(self):
        return self.x, self.y, self.x + self.size[0] * self.k, self.y + self.size[1] * self.k

    # --- the lines of the part

    def draw(self):
        s, look = self.s.measure(), self.look
        s.labels["views"].append({"name": self.name, "seen_from": {"front": "the front", "above": "above", "below": "below"}.get(self.name, f"the {self.name}"), "box": s.box_down(self.box())})
        for seen, smooth, ink, width, dash in ((False, False, "ink_hidden", look["thin"], look["dash"]), (True, True, "ink", look["thin"], ""), (True, False, "ink", look["thick"], "")):
            if smooth and not look.get("smooth", True):
                continue
            s.ink(look[ink])
            for a, b, *what in self.view.lines:
                if what == [seen, smooth]:
                    s.line(*self.on(a), *self.on(b), width, dash)
            for c, r, start, sweep, *what in self.view.arcs:
                if what == [seen, smooth]:
                    s.ring(*self.on(c), r * self.k, width, dash, math.degrees(start), math.degrees(start + sweep))
            for points, *what in self.view.curves:
                if what == [seen, smooth]:
                    s.path([self.on(p) for p in points], width, dash=dash)
        s.ink(look["ink_centre"])
        self._middles()
        s.ink(look["ink_sizes"])
        for one in self.lengths:
            self._length(one)
        for one in self.angles:
            self._angle(one)
        s.reaches(*(self.box()[:2], self.box()[2:]))
        self._notes()
        s.ink((0, 0, 0))
        words = [size["text"] for size in s.labels["sizes"][-len(self.taken):]] if self.taken else []
        self.clash = [(words[i], words[j]) for i, a in enumerate(self.taken) for j, b in enumerate(self.taken[:i]) if not apart(a, b, 1.5)]

    def _middles(self):
        """A cross over each round, a line along each hole that is seen from the side, and the line of symmetry."""
        s, thin, chain, over = self.s, self.look["thin"], self.look["chain"], self.look["over"]
        eye = axis_in(self.name, EYE)[0]
        crosses, axes = {}, {}
        for r in self.plan.rounds:
            if not r.full and (r.turn < 3.0 or r.axis != eye):
                continue
            x, y = self.on(self.plan.spot(self.name, r.at))
            if r.axis == eye:
                if any(math.dist(arc[0], self.plan.spot(self.name, r.at)) < 0.01 for arc in self.view.arcs):
                    at = round(x, 1), round(y, 1)
                    crosses[at] = max(crosses.get(at, 0), r.r * self.k)
                continue
            level = axis_in(self.name, RIGHT)[0] == r.axis
            i = 0 if level else 1
            sign = axis_in(self.name, RIGHT if level else UP)[1]
            low, high = ((sign * v - self.view.low[i]) * self.k + (self.x, self.y)[i] for v in (r.low, r.high))
            axes.setdefault((level, round(y if level else x, 1)), []).extend((low, high))
        for (x, y), r in crosses.items():
            far = r + min(over, 0.5 * r + 2)
            s.line(x - far, y, x + far, y, thin, chain if far > 12 else "4 1.2 1.2 1.2")
            s.line(x, y - far, x, y + far, thin, chain if far > 12 else "4 1.2 1.2 1.2")
        a, b, c, d = self.box()
        for axis in self.plan.mirrors:
            if axis != eye:
                level = axis_in(self.name, UP)[0] == axis
                axes[(level, round((b + d) / 2 if level else (a + c) / 2, 1))] = [a, c] if level else [b, d]
        for (level, at), ends in sorted(axes.items()):
            low, high = min(ends) - over, max(ends) + over
            s.line(*((low, at, high, at) if level else (at, low, at, high)), thin, chain)

    # --- sizes beside the view

    def _words(self, one):
        sign = DIA if one["round"] else ""
        return sign + said(one["value"], self.unit, self.look)

    def _span(self, one):
        """(a, b, spare, from, to) along the line of the size, from the corner of the view on: `from`, `to` with its number and arrows."""
        i = 0 if one["across"] else 1
        a, b = sorted((v - self.view.low[i]) * self.k for v in one["ends"])
        look, size = self.look, self.look["size"]
        level = one["across"] or look["upright"]
        long = self.s.wide(self._words(one))
        takes = long if one["across"] or not level else (size if look["words"] == "gap" else 1.6 * size)
        spare = b - a - (2 * look["arrow"] if look["arrows"] not in ("slash", "dot") else 0) - (takes + 5)
        if spare >= 0:
            return a, b, spare, a, b, 0
        out = -1 if (a + b) / 2 < self.size[i] * self.k / 2 - 1 else 1
        tail = 2.2 * look["arrow"]
        more = tail + 6 + takes
        return a, b, spare, a - (more if out < 0 else tail), b + (more if out > 0 else tail), out

    def _rows(self):
        """Which side and which row each size has: the short ones next to the view, no two on each other, no line through a number."""
        usual = {"front": ("below", "left"), "above": ("above", "left"), "below": ("below", "left"), "right": ("below", "right"), "left": ("below", "left"), "back": ("below", "left")}[self.name]
        placed = {}
        for one in sorted(self.lengths, key=lambda o: abs(o["ends"][0] - o["ends"][1])):
            side = usual[0 if one["across"] else 1]
            a, b, _, low, high, _ = self._span(one)
            other = {"below": "above", "above": "below", "left": "right", "right": "left"}[side]
            tried = []
            for where in (side, other):
                rows, row = placed.setdefault(where, []), 0
                for row in range(60):
                    clash = any(r == row and low < h + 3 and high > c - 3 for r, c, h, *_ in rows)
                    through = any(r < row and any(c < e < h and not (p - 1 <= e <= q + 1) for e in (a, b)) for r, c, h, p, q in rows)
                    mine = any(r > row and any(low < e < high and not (a - 1 <= e <= b + 1) for e in (p, q)) for r, _, _, p, q in rows)
                    if not (clash or through or mine):
                        break
                tried.append((row + (MOST_ROWS if where == other else 0), row, where))
            _, one["nth"], one["side"] = min(tried)
            placed[one["side"]].append((one["nth"], low, high, a, b))
        self.rows = {side: max((r for r, *_ in rows), default=-1) + 1 for side, rows in placed.items()}
        self.widest = {side: max((self.s.wide(self._words(o)) for o in self.lengths if o["side"] == side), default=0) for side in placed}

    def _grip(self, takes, way):
        """The end of what the size takes hold of that is nearest to its line, seen before hidden, an edge before a middle."""
        rank = {"line": 0, "side": 1, "corner": 1, "middle": 2}
        best = min(takes, key=lambda t: (not t[2], rank[t[3]], -way * (t[1] if way > 0 else t[0])))
        return best[1] if way > 0 else best[0], best[3]

    def _row_at(self, side, row):
        look, level = self.look, side in ("below", "above")
        most = 0 if level or not look["upright"] else self.widest[side]
        # Level numbers beside upright lines: a short size has its number on its line, the others beside it.
        first, step = max(look["first"], most + 8 if most else 0), max(look["step"], 1.5 * most + 8 if most else 0)
        return first + row * step + (self.push if level else 0)

    def _length(self, one):
        """Two extension lines, a line with arrows, and the number."""
        s, look, level, side = self.s, self.look, one["across"], one["side"]
        turned = (lambda u, v: (u, v)) if level else (lambda u, v: (v, u))
        way = 1 if side in ("above", "right") else -1
        box = self.box()
        edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[side]
        at = edge + way * self._row_at(side, one["nth"])
        a, b, spare, _, _, out = self._span(one)
        corner, i = (self.x, self.y) if level else (self.y, self.x), 0 if level else 1
        a, b = a + corner[0], b + corner[0]
        takes = [t for _, t in sorted(zip(one["ends"], one["takes"]), key=lambda t: t[0])]
        grips, thin = [], look["thin"]
        for u, its in zip((a, b), takes):
            v, what = self._grip(its, way)
            grips.append((u, corner[1] + (v - self.view.low[1 - i]) * self.k, what))
        near = all(abs(v - edge) < 2 for _, v, _ in grips)
        lean = look.get("lean", 0) * LEAN * abs(at - edge) if near else 0.0
        for u, v, what in grips:
            start = v + way * (look["gap"] if what != "middle" else 4)
            if way * (at - start) > 0:
                far = at + way * look["over"]
                s.line(*turned(u, start), *turned(u + lean * abs(far - start) / max(1, abs(at - start)), far), thin)
        p, q = (turned(u, v) for u, v, _ in grips)
        a, b = a + lean, b + lean
        words, size = self._words(one), look["size"]
        gap, flat = look["words"] == "gap", level or look["upright"]
        long = s.wide(words)
        room = long if level or not flat else size
        ahead = 0 if level else 90
        if spare >= 0:
            ends, m = ((a, ahead + 180), (b, ahead)), (a + b) / 2
            if gap:
                s.line(*turned(a, at), *turned(m - room / 2 - 3, at), thin)
                s.line(*turned(m + room / 2 + 3, at), *turned(b, at), thin)
            else:
                s.line(*turned(a, at), *turned(b, at), thin)
        else:
            ends, tail = ((a, ahead), (b, ahead + 180)), 2.2 * look["arrow"]
            here, there = (b, a) if out > 0 else (a, b)
            s.line(*turned(there, at), *turned(there - out * tail, at), thin)
            s.line(*turned(here, at), *turned(here + out * tail, at), thin)
            if not gap or look["arrows"] in ("slash", "dot"):
                s.line(*turned(a, at), *turned(b, at), thin)
            m = here + out * (tail + 3 + room / 2)
        for u, angle in ends:
            s.tip(*turned(u, at), angle)
        off = 0 if gap or spare < 0 else CAP / 2 * size + 2.5
        if flat:
            x, y = turned(m, at)
            x, y, turn = (x - long / 2, y + off - CAP / 2 * size, 0) if level or gap or spare < 0 else (x - long - 3, y - CAP / 2 * size, 0)
        else:
            x, y, turn = at - off + CAP / 2 * size, m - long / 2, 90
        put = s.put(x, y, words, turn=turn)
        self.taken.append(put)
        s.is_size(words, value_of(one["value"], self.unit), "diameter" if one["round"] else "length", put,
                  {"points": [s.shown(*p), s.shown(*q)], "along": "across" if level else "up"}, [turned(a, at), turned(b, at)], turn=turn)

    # --- angles

    def _angle(self, one):
        """An arc between the slope and a level or upright line from one of its ends, with the number behind it."""
        s, look = self.s, self.look
        a, b = one["line"]
        level = axis_in(self.name, RIGHT)[0] == one["axis"]  # the normal is measured from this axis, the slope from the other one
        best = None
        for p, q in ((a, b), (b, a)):
            (x, y), (u, v) = self.on(p), self.on(q)
            way = math.atan2(v - y, u - x)
            base = (math.pi / 2 if v > y else -math.pi / 2) if level else (0.0 if u > x else math.pi)
            turn = (way - base + math.pi) % (2 * math.pi) - math.pi
            rank = -abs(x - (self.box()[0] + self.box()[2]) / 2)
            if best is None or rank < best[0]:
                best = rank, x, y, base, turn, math.hypot(u - x, v - y)
        _, x, y, base, turn, long = best
        r = max(24.0, min(0.7 * long, 60.0))
        s.line(x + 3 * math.cos(base), y + 3 * math.sin(base), x + (r + 6) * math.cos(base), y + (r + 6) * math.sin(base), look["thin"])
        if long < r:
            s.line(x + long * math.cos(base + turn), y + long * math.sin(base + turn), x + (r + 6) * math.cos(base + turn), y + (r + 6) * math.sin(base + turn), look["thin"])
        start, end = sorted((base, base + turn))
        s.ring(x, y, r, look["thin"], "", math.degrees(start), math.degrees(end))
        s.tip(x + r * math.cos(start), y + r * math.sin(start), math.degrees(start) - 90)
        s.tip(x + r * math.cos(end), y + r * math.sin(end), math.degrees(end) + 90)
        words, m = f"{one['value']:g}{DEG}", (start + end) / 2
        far = r + 4 + s.wide(words) / 2 * abs(math.cos(m)) + 0.5 * look["size"] * abs(math.sin(m))
        put = s.put(x + far * math.cos(m) - s.wide(words) / 2, y + far * math.sin(m) - CAP / 2 * look["size"], words)
        self.taken.append(put)
        s.is_size(words, one["value"], "angle", put, {"slope": [s.shown(*self.on(p)) for p in one["line"]]})
