"""The sizes of slopes, chamfers and roundings of a STEP part (#415), for step_plan.py: an angle where it is a plain one, one note for all equal
chamfers, and one note for the roundings that no view shows as an arc. Rules of our own. Original code."""

import math

import numpy as np
from step_part import ROUND, SAME, LeftOut, plus
from step_views import COST, EYE, NEAR, RIGHT, UP, VIEWS, axis_in

ALIKE = 0.02  # mm: radii nearer than this are one size, as in step_check.py
BEVEL = 0.12  # of the longest side: a shorter slope of 45 degrees is a chamfer


class Slopes:
    """The part of a plan that is about slopes. It takes the places and the views from step_plan.Plan."""

    def _slopes(self):
        """A slope with a plain angle gets the angle, once for each; its place and all other slopes follow from corners."""
        self._chamfers()
        for f in self.part.faces:
            if f.kind != "plane" or f.axis is not None or len(f.flat) != 1 or self.space.says({f.own["rot0"]: 1.0}):
                continue
            eye = f.flat[0]
            turn = math.degrees(math.acos(min(1.0, abs(f.along[[a for a in range(3) if a != eye][0]]))))
            if abs(turn * 2 - round(turn * 2)) > 0.002 or not self._slope_line(f):
                continue
            b = [a for a in range(3) if a != eye][0]
            sine = math.sqrt(1 - f.along[b] ** 2)
            sign = math.copysign(1, f.along[b])
            row = {f.own["rot0"]: math.degrees(sign * f.ways[0][b] / sine)}
            view, line = self._slope_line(f)
            if self.space.add(row):
                self.angles.append({"view": view, "line": line, "value": round(turn * 2) / 2, "row": row, "axis": b, "face": f})
        for f in sorted(self.part.faces, key=lambda f: -f.area):
            if f.own and (f.kind == "cone" or f.kind == "plane" and f.axis is None):
                for p in [p for p, faces in self.part.corners.items() if f in faces]:
                    for axis in range(3):
                        if self.space.says({f.own["off" if f.kind == "plane" else "high"]: 1.0}) and self.space.says({f.own["rot0" if f.kind == "plane" else "tan"]: 1.0}):
                            break
                        row = self.part.corner(p, axis)
                        if row:
                            self._place(axis, p[axis], row)

    def _chamfers(self):
        """Short slopes of 45 degrees: one note such as "4X .05 X 45" for all of one length in one view."""
        groups = {}
        for f in self.part.faces:
            if f.kind != "plane" or f.axis is not None or len(f.flat) != 1 or abs(abs(f.along).max() - math.sqrt(0.5)) > 1e-5:
                continue
            found = self._slope_line(f)
            if not found or abs(found[1][0][0] - found[1][1][0]) > BEVEL * max(self.part.box):
                continue
            view, (a, b) = found
            axis = axis_in(view, RIGHT)[0]
            rows = [self.part.corner(p, axis) for spot in (a, b) for p in [next((p for p, faces in self.part.corners.items() if f in faces and math.dist(self.spot(view, p), spot) < NEAR), None)] if p]
            if len(rows) == 2 and None not in rows:
                sign = math.copysign(1, (b[0] - a[0]) * axis_in(view, RIGHT)[1])
                leg = abs(a[0] - b[0])
                key = next((k for k in groups if k[0] == view and abs(k[1] - leg) < SAME), (view, leg))
                groups.setdefault(key, []).append((f, (a, b), plus((sign, rows[1]), (-sign, rows[0]))))
        for (view, leg), some in groups.items():
            fresh = False
            for f, _, row in some:
                fresh |= self.space.add({f.own["rot0"]: 1.0})
                fresh |= self.space.add(row)
            if fresh:
                self.bevels.append({"view": view, "value": leg, "lines": [line for _, line, _ in some]})

    def _slope_line(self, f):
        """The view that shows a slope as a line, and the line."""
        for name in sorted(VIEWS, key=lambda n: (n not in self.views, COST[n])):
            if axis_in(name, EYE)[0] != f.flat[0]:
                continue
            n = np.array(self.spot(name, f.along))
            off = float(np.dot(n, self.spot(name, f.at)))
            for a, b, seen, _ in self.view(name).lines:
                if seen and abs(np.dot(n, a) - off) < NEAR and abs(np.dot(n, b) - off) < NEAR and math.dist(a, b) > 0.5:
                    return name, (a, b)
        return None

    def _roundings(self):
        """The roundings that no view shows as an arc get one note, when they have one size."""
        for out, words in ((-1, "ALL FILLETS"), (1, "ALL ROUNDS")):
            left = [f for f in self.part.roundings(out) if not self.space.says({f.own["r"]: 1.0})]
            joined = {f.index for a, b, _ in self.part.joints for f in (a, b)}
            if any(f.kind == "cylinder" and f.axis is None and (f.index not in joined or sum(g.turn for g in left if g.own["r"] == f.own["r"]) > ROUND) for f in left):
                raise LeftOut("a hole or a round cut that runs aslant")
            if len({round(f.r, 2) for f in left}) > 1:
                self._ring_notes(left)
                left = [f for f in left if not self.space.says({f.own["r"]: 1.0})]
            sizes = {round(f.r, 2) for f in left}
            if not left:
                continue
            if len(sizes) > 1:
                raise LeftOut("roundings of several sizes that no view shows as an arc")
            for f in left:
                self.space.add({f.own["r"]: 1.0})
            self.general.append({"words": words, "value": left[0].r, "out": out})
            self._note_others(out, left[0].r)

    def _note_others(self, out, value):
        """Beside "ALL ..." each rounding of another size needs its own number, also one that follows from the rest: else the note is false."""
        def others():
            noted = {r.name for one in self.notes for r in one["rounds"]} | {name for one in self.rings for name in one["names"]}
            return [f for f in self.part.roundings(out) if abs(f.r - value) >= ALIKE and f.own["r"] not in noted]

        if others():
            self._ring_notes(others())
        names = {f.own["r"] for f in others()}
        for view, some in self.follow:
            if any(r.name in names for r, _ in some):
                self._note(view, some)
        if others():
            raise LeftOut("a note for all roundings that is not true of each")

    def _ring_notes(self, faces):
        """A fillet round a boss is an arc in a view from the side: there its radius stands, for all rings of this size."""
        for r in sorted({round(f.r, 2) for f in faces if f.kind == "ring" and f.axis is not None}):
            mine = [f for f in self.part.roundings(faces[0].out) if f.kind == "ring" and f.axis is not None and abs(f.r - r) < 0.01]
            best = None
            for f in mine:
                for name in self.views:
                    found = self.ring_arc(name, f)
                    if found and (best is None or COST[name] < best[0]):
                        best = COST[name], name, found
            if best:
                for f in mine:
                    self.space.add({f.own["r"]: 1.0})
                names = {f.own["r"] for f in mine}
                self.rings.append({"view": best[1], "arc": best[2], "value": mine[0].r, "count": len(names), "names": names})

    def ring_arc(self, name, f):
        """The open arc that a ring shows in a view from its side, or None."""
        if axis_in(name, EYE)[0] == f.axis:
            return None
        spot, i = self.spot(name, f.at), 0 if axis_in(name, UP)[0] == f.axis else 1
        for arc in self.view(name).arcs:
            if arc[4] and abs(arc[1] - f.r) < 0.01 and abs(arc[0][1 - i] - spot[1 - i]) < 0.01 and abs(abs(arc[0][i] - spot[i]) - f.R) < 0.01:
                return arc
        return None
