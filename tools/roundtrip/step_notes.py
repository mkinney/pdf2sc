"""The numbers and the notes of a view of a STEP part (#415): how a length is written in mm, in inches and in both; and the column of notes beside
the view, each with a leader that meets its round, or its arc square on. For step_draw.py. Rules of our own. Original code."""

import math

from letters import DEG
from paper import CAP, CBORE, DEEP, DIA
from step_part import ROUND

INCH = 25.4


def number(value, unit, look):
    """A length in mm as a sheet of this unit has it: 12.5, .375 or 0.375."""
    if unit == "mm":
        return f"{value_of(value, unit):g}"
    words = f"{value_of(value, unit):.4f}"
    words = words[:-1] if words.endswith("0") else words
    return words[1:] if words.startswith("0.") and look["lead"] == "." else words


def said(value, unit, look):
    """The number, and the one in the other unit behind it on a sheet with two."""
    other = "inch" if unit == "mm" else "mm"
    return number(value, unit, look) + (f" [{number(value, other, {'lead': '0.'})}]" if look.get("dual") else "")


def value_of(value, unit):
    """What the number on the sheet says."""
    exact, usual = (value, 2) if unit == "mm" else (value / INCH, 3)
    # One digit more where the usual number is not the size: .4375, 1.588.
    return round(exact + 1e-9, usual + (abs(round(exact, usual) - exact) > 0.15 * 10**-usual))


class Notes:
    """The part of a view that has the notes. It takes the places and the rows of sizes from step_draw.Drawn."""

    def _lines_of(self, one):
        """The lines of a note: [[(words, value, kind, row index), ...], ...]"""
        first, many = one["words"][0], len(one["rounds"])
        r, unit, look = one["rounds"][0], self.unit, self.look
        by = {w.form: w for w in first}
        val = lambda w: value_of(w.value, unit)
        head = by.get("diameter") or by["radius"]
        count = f"{many}X " if many > 1 else ""
        words = ("R" if head.form == "radius" else DIA) + said(head.value, unit, look)
        if r.hole and r.full and r.through and "depth" not in by:
            words += f" {look['through']}"
        lines = [[(count + words, val(head), head.form)]]
        if "depth" in by:
            lines[0].append((f"{DEEP} {said(by['depth'].value, unit, look)}", val(by["depth"]), "depth"))
        if "point" in by:
            lines[0].append((f"{by['point'].value:.4g}{DEG} POINT", round(by["point"].value, 2), "angle"))
        if "wide" in by:
            lines.append([(f"{CBORE} {DIA}{said(by['wide'].value, unit, look)}", val(by["wide"]), "wide")])
        if "deep" in by:
            lines[-1].append((f"{DEEP} {said(by['deep'].value, unit, look)}", val(by["deep"]), "deep"))
        if "sink" in by:
            lines.append([(f"CSK {DIA}{said(by['sink'].value, unit, look)} X {by['angle'].value:.4g}{DEG}", val(by["sink"]), "sink")])
        if one["circle"]:
            lines.append([(f"EQ SP ON {DIA}{said(2 * one['circle']['far'], unit, look)} B.C.", value_of(2 * one["circle"]["far"], unit), "bolt circle")])
        return lines

    def _arc_of(self, r):
        """The arc of the view that shows this round, seen before hidden."""
        spot = self.plan.spot(self.name, r.at)
        mine = [a for a in self.view.arcs if math.dist(a[0], spot) < 0.01 and abs(a[1] - r.r) < 0.01]
        return max(mine, key=lambda a: (a[4], a[3]))

    def _notes(self):
        """All notes stand in a column to the right of the view, in the order of what they point at, so that few leaders cross."""
        s, look, size = self.s, self.look, self.look["size"]
        every = []  # (arcs that it may point at, its lines, how many and which slope)
        for one in self.notes:
            arcs = [self._arc_of(r) for r in one["rounds"]]
            if one["rounds"][0].full:
                arcs = [max(arcs, key=lambda a: a[0][0])]
            every.append((arcs, self._lines_of(one), {"count": len(one["rounds"])}))
        for one in self.rings:
            many = f"{one['count']}X " if one["count"] > 1 else ""
            every.append(([one["arc"]], [[(f"{many}R{said(one['value'], self.unit, look)}", value_of(one["value"], self.unit), "radius")]], {"count": one["count"]}))
        for one in self.bevels:
            line = max(one["lines"], key=lambda line: line[0][0] + line[1][0])
            many = f"{len(one['lines'])}X " if len(one["lines"]) > 1 else ""
            every.append(([], [[(f"{many}{said(one['value'], self.unit, look)} X 45{DEG}", value_of(one["value"], self.unit), "chamfer")]], {"count": len(one["lines"]), "line": line}))
        if not every:
            return
        left, low, right, high = self.box()
        reach = right + (self._row_at("right", self.rows["right"] - 1) + 14 + (self.widest["right"] if look["upright"] else size) if self.rows.get("right") else 0)
        wide = self.size[0] * self.k
        beyond = max([self._span(o)[4] - wide for o in self.lengths if o["across"]] + [0.0])  # a number behind the arrow of a short size
        column = max(reach, right + beyond) + look["first"] * 0.8
        every = [(self._height(arcs, more, column), arcs, lines, more) for arcs, lines, more in every]
        every.sort(key=lambda e: -e[0])
        tall = [1.5 * size * len(lines) for _, _, lines, _ in every]
        whole = sum(tall) + 0.7 * size * (len(every) - 1)
        tops, at = [], max(high, (high + low) / 2 + whole / 2, *(e[0] + h / 2 for e, h in zip(every, tall)))
        for (level, *_), h in zip(every, tall):
            at = min(at, level + h * 0.5)
            tops.append(at)
            at -= h + 0.7 * size
        for (_, arcs, lines, more), top in zip(every, tops):
            y = top - 0.75 * size
            elbow = column - look["shoulder"] * 0.6, y
            arc, tip, way = self._tip(arcs, elbow, more.get("line"))
            s.line(*tip, *elbow, look["thin"])
            s.line(*elbow, column, y, look["thin"])
            s.tip(*tip, way, None if look["arrows"] == "open" else "fill")
            circle = {"circle": [*s.shown(*self.on(arc[0])), round(arc[1] * self.k, 2)]} if arc else {"slope": [s.shown(*self.on(p)) for p in more["line"]]}
            for i, line in enumerate(lines):
                u = column + 3
                for words, value, kind in line:
                    put = s.put(u, y - CAP / 2 * size - i * 1.5 * size, words)
                    self.taken.append(put)
                    s.is_size(words, value, kind, put, circle, count=more["count"])
                    u += s.wide(words) + 0.5 * size

    def _height(self, arcs, more, column):
        """At which height a note stands best: a leader at 20 to 50 degrees for a round, and square to the arc for a radius."""
        low, high = self.box()[1::2]
        if not arcs:
            (_, y), (_, v) = (self.on(p) for p in more["line"])
            return (y + v) / 2 + 0.2 * (high - low)
        if arcs[0][3] >= ROUND:
            return self.on(arcs[0][0])[1] + 0.35 * (high - low)
        best = None
        for arc in arcs:
            for tip, out in self._places_on(arc):
                way = out if out[0] > 0 else (-out[0], -out[1])
                if way[0] < 0.5:
                    continue
                y = tip[1] + (column - tip[0]) * way[1] / way[0]
                cost = column - tip[0] + 2 * max(0.0, y - high - 30, low - 30 - y) + 0.3 * abs(y - tip[1])
                if best is None or cost < best[0]:
                    best = cost, y
        return min(max(best[1], low - 30), high + 30) if best else self.on(arcs[0][0])[1]

    def _places_on(self, arc):
        """Points on an arc, a little inside of its ends, each with the direction away from the middle."""
        (x, y), r = self.on(arc[0]), arc[1] * self.k
        for i in range(15):
            turn = arc[2] + arc[3] * (0.15 + 0.05 * i)
            out = math.cos(turn), math.sin(turn)
            yield (x + r * out[0], y + r * out[1]), out

    def _tip(self, arcs, elbow, line):
        """(arc, where the leader touches it, its direction in degrees)"""
        way = lambda tip: math.degrees(math.atan2(tip[1] - elbow[1], tip[0] - elbow[0]))
        if not arcs:
            (x, y), (u, v) = (self.on(p) for p in line)
            tip = (x + u) / 2, (y + v) / 2
            return None, tip, way(tip)
        if arcs[0][3] >= ROUND:
            (x, y), r = self.on(arcs[0][0]), arcs[0][1] * self.k
            turn = math.atan2(elbow[1] - y, elbow[0] - x)
            tip = x + r * math.cos(turn), y + r * math.sin(turn)
            return arcs[0], tip, way(tip)
        best = None
        for arc in arcs:
            for tip, out in self._places_on(arc):
                u, v = tip[0] - elbow[0], tip[1] - elbow[1]
                long = math.hypot(u, v)
                square = abs(u * out[0] + v * out[1]) / max(long, 1e-9)
                rank = min(square, 0.95) - 0.15 * long / max(self.size[0] * self.k, 1.0)
                if best is None or rank > best[0]:
                    best = rank, arc, tip
        return best[1], best[2], way(best[2])
