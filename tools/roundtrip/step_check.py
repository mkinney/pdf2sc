"""Do the sizes on a finished sheet of a STEP part give the part (#415)? Reads only what stands on the sheet: the number in each text, the
points or the round of the view that it measures, and the count. From these numbers alone it reckons where each face of the part lies, and
from that the volume. A face that stays free, a count that is not the part's or another volume: the sheet is not enough; nor is it when THRU or
ALL is not true of the part, or when the part has a free form, whose size no number says. It does not ask step_plan.py what it meant. Original code."""

import math
import re

import numpy as np
from build123d import Plane, Solid
from step_hold import ALIKE, rolls, stands
from step_part import SAME, plus
from step_views import RIGHT, UP, View, axis_in

INCH = 25.4
SHARE = 1e-3  # of the volume: what rounded numbers may change
OFF = 0.06  # mm: so far a face may lie from its place, by all rounding together
ON_PAPER = 0.25  # points: how exactly a place on the paper is known
FIRST = re.compile(r"(?:(\d+)X )?(?:ALL (?:FILLETS|ROUNDS) |EQ SP ON |CSK |[\u21a7\u2334] ?)*(?:\u00d8|R)?(\d*\.?\d+)")
BESIDE = 0.02  # mm: so much slimmer than the hole is the rod that has to pass where a note says THRU
DRILL = 59.0  # degrees: half of the point of a usual drill, which no sheet says


class NotEnough(Exception):
    """What the sheet does not say, or says wrongly."""


def number_in(text):
    """(count, value) of a text on the sheet."""
    found = FIRST.match(text)
    if not found:
        raise NotEnough(f"a text without a number")
    return int(found[1] or 1), float(found[2])


class Check:
    def __init__(self, part, labels):
        self.part, self.labels = part, labels
        self._no_free_forms()
        self.unit = INCH if labels["unit"] == "inch" else 1.0
        self.rows = [(row, 0.0) for row in part.ties() + part.in_line()]
        self.lows = {v["name"]: View(part.solid, v["name"]).low for v in labels["views"]}
        self.tubes = {}  # {(axis, name of the radius): faces}
        for f in part.faces:
            if f.kind == "cylinder" and f.axis is not None:
                self.tubes.setdefault((f.axis, f.own["r"]), []).append(f)
        self.note, self.note_at, self.more = [], None, 0  # the rounds of the note that was read last, and where it points
        self.noted, self.general = set(), []  # the radii that have a number of their own, and the notes for all: (out, mm, unless noted)
        for axis in labels.get("middle_lines", []):
            self._middle_line(axis)
        for f in part.faces:
            if f.kind == "cone" and abs(math.degrees(math.atan(abs(f.tan))) - DRILL) < 0.05 and f.out < 0:
                self.rows.append(({f.own["tan"]: 1.0}, 0.0))
        for axis in range(3):
            self.rows.append((self.place(axis, 0.0), 0.0))
        for one in labels["sizes"]:
            self._size(one)
        for out, mm, unless in self.general:
            if any(abs(f.r - mm) >= ALIKE and not (unless and f.own["r"] in self.noted) for f in part.roundings(out)):
                raise NotEnough("a note for all roundings that is not true of each")

    def _no_free_forms(self):
        """A spline is no flaw of the file and no rounding of one radius: no number on the sheet can say it. The radius that step_free.py read is
        asked in another way: a ball of this size that touches the face at one spot touches it all along an arc, so the middles of all balls
        lie on a line and not on a surface. And at each place its neighbours have to hold this ball from both sides, or a size is missing."""
        for f in self.part.faces:
            if f.unread:
                raise NotEnough("a free form that no size tells")
            if f.kind == "free" and f.own and not rolls(f):
                raise NotEnough("a rounding of another radius than was read")
            if f.kind == "free" and f.own and not stands(self.part, f):
                raise NotEnough("a rounding that its neighbours do not hold")

    # --- from the paper to the part

    def spot(self, view, p):
        """A point of the page as (axis, value) to the right and up, in mm of the part."""
        x, y = self.labels["views_at"][view]
        k, low = self.labels["points_per_mm"], self.lows[view]
        u, v = (p[0] - x) / k + low[0], (self.labels["page"]["height"] - p[1] - y) / k + low[1]
        return [(axis, sign * n) for (axis, sign), n in zip((axis_in(view, RIGHT), axis_in(view, UP)), (u, v))]

    def place(self, axis, value, near=SAME):
        """What lies at this place: a face or a middle first, then a corner, then the side of a round."""
        part = self.part
        best = min(range(len(part.places[axis])), key=lambda i: abs(part.places[axis][i] - value), default=None)
        if best is not None and abs(part.places[axis][best] - value) < near:
            return {("place", axis, best): 1.0}
        for p in sorted(part.corners, key=lambda p: abs(p[axis] - value)):
            if abs(p[axis] - value) > near:
                break
            if row := part.corner(p, axis):
                return row
        for f in part.faces:
            if f"c{axis}" in f.own:
                far = f.r + (f.R if f.kind == "ring" else 0.0)
                for way in (-1, 1):
                    if abs(f.at[axis] + way * far - value) < near:
                        return plus((1, {f.own[f"c{axis}"]: 1.0}), (way, {f.own["r"]: 1.0}), *([(way, {f.own["R"]: 1.0})] if f.kind == "ring" else []))
        raise NotEnough("a size that ends at nothing of the part")

    def at_point(self, axis, value, spot):
        """All that the picture shows at this very point of a view: its corners there, else what lies in line with it."""
        near = 2 * ON_PAPER / self.labels["points_per_mm"]
        rows = [self.part.corner(p, axis) for p in self.part.corners if abs(p[axis] - value) < SAME and all(abs(p[a] - v) < near for a, v in spot)]
        rows = [row for row in rows if row]
        return rows or [self.place(axis, value)]

    def where(self, axis, value):
        """The exact place that a point of the paper means."""
        near = ON_PAPER / self.labels["points_per_mm"]
        part = self.part
        every = list(part.places[axis]) + [p[axis] for p in part.corners] + [f.at[axis] + way * (f.r + (f.R if f.kind == "ring" else 0)) for f in part.faces if f"c{axis}" in f.own for way in (-1, 1)]
        best = min(every, key=lambda v: abs(v - value))
        if abs(best - value) > near:
            raise NotEnough("a size that ends at nothing of the part")
        return best

    # --- what is said

    def _middle_line(self, axis):
        part, long = self.part, self.part.box[axis]
        if not part.is_mirrored(axis):
            raise NotEnough("a line of symmetry on a part without one")
        ends = plus((1, self.place(axis, 0.0)), (1, self.place(axis, long)))
        for i, v in enumerate(part.places[axis]):
            for j, w in enumerate(part.places[axis]):
                if j >= i and abs(v + w - long) < SAME:
                    self.rows.append((plus((1, {("place", axis, i): 1.0}), (1, {("place", axis, j): 1.0}), (-1, ends)), 0.0))

    def _say(self, row, said, true):
        """`said`: the number on the sheet in mm or degrees, `true`: what the part has there."""
        self.rows.append((row, said - true))

    def _size(self, one):
        count, value = number_in(one["text"])
        view, measures, mm = self.labels["views"][one["view"]]["name"] if "all" not in one["measures"] else None, one["measures"], value * self.unit
        if "all" in measures:
            out = -1 if measures["all"] == "fillets" else 1
            self.general.append((out, mm, "UNLESS NOTED" in one["text"]))
            for f in self.part.roundings(out):
                if abs(f.r - mm) < ALIKE:
                    self._say({f.own["r"]: 1.0}, mm, f.r)
        elif "points" in measures:
            i = 0 if measures["along"] == "across" else 1
            both = [self.spot(view, p) for p in measures["points"]]
            (axis, a), (_, b) = (p[i] for p in both)
            if one["kind"] == "diameter":
                return self._across(axis, sorted((a, b)), mm)
            ends = sorted(((self.where(axis, v), p) for v, p in ((a, both[0]), (b, both[1]))), key=lambda e: e[0])
            for low in self.at_point(axis, *ends[0]):
                for high in self.at_point(axis, *ends[1]):
                    self._say(plus((1, high), (-1, low)), mm, ends[1][0] - ends[0][0])
        elif "circle" in measures:
            self._round(one, view, count, mm, value)
        else:
            self._slope(one, view, count, mm, value)

    def _across(self, axis, ends, mm):
        """A diameter that is seen from the side: of the round whose sides lie there."""
        near = ON_PAPER / self.labels["points_per_mm"]
        for faces in self.tubes.values():
            f = faces[0]
            if f"c{axis}" in f.own and abs(f.at[axis] - f.r - ends[0]) < near and abs(f.at[axis] + f.r - ends[1]) < near:
                return self._say({f.own["r"]: 2.0}, mm, 2 * f.r)
        raise NotEnough("a diameter that belongs to no round")

    def _round(self, one, view, count, mm, value):
        """A piece of a note at a round. It speaks for as many rounds as it counts, all alike."""
        x, y, r = one["measures"]["circle"]
        middle = self.spot(view, (x, y))
        axis = next(a for a in range(3) if a not in (middle[0][0], middle[1][0]))
        r, near = r / self.labels["points_per_mm"], 2 * ON_PAPER / self.labels["points_per_mm"]
        here = [t for t in self.tubes.values() if t[0].axis == axis and abs(t[0].r - r) < near and all(abs(t[0].at[a] - v) < near for a, v in middle)]
        if not here:
            return self._ring(axis, middle, r, near, one["count"], mm)
        first = min(here, key=lambda t: abs(t[0].r - r))
        alike = [t for t in self.tubes.values() if t[0].axis == axis and t[0].out == first[0].out and abs(t[0].r - first[0].r) < SAME]
        kind = one["kind"]
        if kind in ("diameter", "radius"):
            self.note, self.note_at = self._same(first, alike, view, one["count"]), (view, x, y, one["count"])
            self.noted |= {t[0].own["r"] for t in self.note}
            if "THRU" in one["text"] and not all(self._is_free(t[0]) for t in self.note):
                raise NotEnough("THRU at a hole with material in its way")
            for t in self.note:
                self._say({t[0].own["r"]: 2.0 if kind == "diameter" else 1.0}, mm, t[0].r * (2 if kind == "diameter" else 1))
            return
        if self.note_at != (view, x, y, one["count"]):
            raise NotEnough("a piece of a note without its diameter")
        for t in self.note:
            f = t[0]
            low, high = min(g.low_high(axis)[0] for g in t), max(g.low_high(axis)[1] for g in t)
            if kind == "depth":
                self._say(plus((1, self.place(axis, high)), (-1, self.place(axis, low))), mm, high - low)
            elif kind in ("wide", "deep"):
                wide = min((w for w in self.tubes.values() if w[0].axis == axis and w[0].r > f.r and self._on_axis(w[0], f) and self._meet(w, low, high)), key=lambda w: w[0].r, default=None)
                if wide is None:
                    raise NotEnough("a counterbore that the part does not have")
                a, b = min(g.low_high(axis)[0] for g in wide), max(g.low_high(axis)[1] for g in wide)
                if kind == "wide":
                    self._say({wide[0].own["r"]: 2.0}, mm, 2 * wide[0].r)
                else:
                    self._say(plus((1, self.place(axis, b)), (-1, self.place(axis, a))), mm, b - a)
            elif kind in ("sink", "angle"):
                self._cone(t[0], low, high, kind, mm, one["text"])
        if kind == "bolt circle":
            self._bolt_circle(axis, mm)

    def _is_free(self, f):
        """Does a rod nearly as wide as the hole pass through the whole part without meeting it? By the volume that both have together."""
        foot = [float(n) for n in f.at]
        foot[f.axis] = -1.0
        rod = Solid.make_cylinder(f.r - BESIDE, float(self.part.box[f.axis]) + 2, Plane(origin=tuple(foot), z_dir=tuple(np.eye(3)[f.axis])))
        both = self.part.solid.intersect(rod)
        return sum(s.volume for s in (both.solids() if both else [])) < 1e-3

    def _ring(self, eye, middle, r, near, count, mm):
        """A radius at the arc that a fillet round a boss shows from the side. It speaks for all rings of this radius, on the same side of the skin."""
        rings = [f for f in self.part.faces if f.kind == "ring" and f.axis is not None and f.axis != eye and abs(f.r - r) < near]
        def is_there(f):
            return all(abs(abs(v - f.at[a]) - (0 if a == f.axis else f.R)) < near for a, v in middle)
        first = next((f for f in rings if is_there(f)), None)
        if first is None:
            raise NotEnough("a note that points at no round")
        alike = [f for f in self.part.faces if f.kind == "ring" and f.axis is not None and f.out == first.out and abs(f.r - first.r) < 0.01]
        if len({f.own["r"] for f in alike}) != count:
            raise NotEnough("a note that counts other rings than there are")
        self.noted |= {f.own["r"] for f in alike}
        for f in alike:
            self._say({f.own["r"]: 1.0}, mm, f.r)

    @staticmethod
    def _on_axis(a, b):
        return all(abs(a.at[k] - b.at[k]) < SAME for k in range(3) if k != a.axis)

    @staticmethod
    def _meet(some, low, high):
        ends = [g.low_high(g.axis) for g in some]
        return min(abs(min(e[0] for e in ends) - high), abs(max(e[1] for e in ends) - low)) < SAME

    def _same(self, first, alike, view, count):
        """Which rounds a note means: those that look like the one that it points at; as many as it says."""
        axis = first[0].axis
        def form(t):
            ends = min(g.low_high(axis)[0] for g in t), max(g.low_high(axis)[1] for g in t)
            behind = sorted((round(w[0].r, 2), round(sum(g.low_high(axis)[1] - g.low_high(axis)[0] for g in w) / len(w), 2)) for w in self.tubes.values() if w is not t and w[0].axis == axis and self._on_axis(w[0], t[0]) and w[0].r > t[0].r and self._meet(w, *ends))
            turn = sum(g.turn for g in t if g.low_high(axis)[0] < ends[0] + SAME)
            return round(ends[1] - ends[0], 2) if turn > 6 else None, behind, turn > 6
        shapes = [t for t in alike if form(t) == form(first)] if count != len(alike) else alike
        if len(shapes) != count:
            shapes = [t for t in alike if (form(t)[1:]) == form(first)[1:]]
        if len(shapes) != count:
            raise NotEnough(f"a note for {count} rounds where {len(shapes)} look alike")
        return shapes

    def _cone(self, f, low, high, kind, mm, text):
        axis = f.axis
        for g in self.part.faces:
            if g.kind == "cone" and g.axis == axis and g.out < 0 and self._on_axis(g, f):
                a, b = g.low_high(axis)
                wide = max((a, b), key=lambda z: abs(z - g.at[axis]))
                rim = abs(wide - g.at[axis]) * abs(g.tan)
                turn = {g.own["tan"]: math.copysign(2 * math.degrees(1) / (1 + g.tan**2), g.tan)}
                if kind == "angle" and min(abs(a - high), abs(b - low)) < SAME:
                    self._say(turn, number_in(text)[1], 2 * math.degrees(math.atan(abs(g.tan))))
                elif kind == "sink" and rim > f.r + SAME and min(abs(a - high), abs(b - low)) < SAME:
                    sign, off = math.copysign(1, (wide - g.at[axis]) * g.tan), wide - g.at[axis]
                    self._say(plus((2 * sign * g.tan, self.place(axis, wide)), (2 * sign, {g.own["high"]: -g.tan, g.own["tan"]: off})), mm, 2 * rim)
                    self._say(turn, float(re.search(r"X ([\d.]+)\u00b0", text)[1]), 2 * math.degrees(math.atan(abs(g.tan))))

    def _bolt_circle(self, axis, mm):
        """The rounds of the note stand evenly on a circle about the round in the middle of them."""
        b, c = [a for a in range(3) if a != axis]
        middle = [np.mean([t[0].at[a] for t in self.note]) for a in (b, c)]
        hub = next((t[0] for t in self.tubes.values() if t[0].axis == axis and abs(t[0].at[b] - middle[0]) < SAME and abs(t[0].at[c] - middle[1]) < SAME), None)
        if hub is None:
            raise NotEnough("a circle of holes about nothing")
        self.more += 1
        name = ("bolt circle", self.more)
        for t in self.note:
            for a, m in zip((b, c), middle):
                way = (t[0].at[a] - m) / (math.dist((t[0].at[b], t[0].at[c]), middle))
                self.rows.append((plus((1, {t[0].own[f"c{a}"]: 1.0}), (-1, {hub.own[f"c{a}"]: 1.0}), (-way, {name: 1.0})), 0.0))
        self._say({name: 2.0}, mm, 2 * math.dist((self.note[0][0].at[b], self.note[0][0].at[c]), middle))

    def _slope(self, one, view, count, mm, value):
        """An angle or a chamfer at a line of the view."""
        ends = [self.spot(view, p) for p in one["measures"]["slope"]]
        near = 2 * ON_PAPER / self.labels["points_per_mm"]
        axes = [a for a, _ in ends[0]]
        eye = next(a for a in range(3) if a not in axes)
        slopes = [f for f in self.part.faces if f.kind == "plane" and f.axis is None and f.flat == [eye]]
        on = lambda f: all(abs(sum(f.along[a] * (v - f.at[a]) for a, v in p)) < near for p in ends)
        first = next((f for f in slopes if on(f)), None)
        if first is None:
            raise NotEnough("an angle at no slope of the part")
        if one["kind"] == "angle":
            steep = [math.degrees(math.acos(min(1.0, abs(first.along[a])))) for a in axes]
            i = min((0, 1), key=lambda i: abs(steep[i] - value))
            sign = math.copysign(1, first.along[axes[i]]) * first.ways[0][axes[i]] / math.sqrt(1 - first.along[axes[i]] ** 2)
            return self._say({first.own["rot0"]: math.degrees(sign)}, value, steep[i])
        found = {}
        for f in slopes:
            if abs(abs(f.along).max() - math.sqrt(0.5)) > 1e-5:
                continue
            its = [p for p, faces in self.part.corners.items() if f in faces]
            a, b = min(its, key=lambda p: p[axes[0]]), max(its, key=lambda p: p[axes[0]])
            if abs(b[axes[0]] - a[axes[0]] - mm) < 0.02:
                found[f.own["off"], round(a[axes[0]], 2)] = f, a, b
        if len(found) != count:
            raise NotEnough(f"a note for {count} chamfers where there are {len(found)}")
        for f, a, b in found.values():
            self._say({f.own["rot0"]: 1.0}, 0.0, 0.0)
            self._say(plus((1, self.part.corner(b, axes[0]) or {}), (-1, self.part.corner(a, axes[0]) or {})), mm, b[axes[0]] - a[axes[0]])

    # --- the part from the numbers

    def volume(self):
        """The volume of the part whose faces lie where the numbers say, or NotEnough."""
        names = sorted({n for f in self.part.faces for n in f.own.values()} | {n for row, _ in self.rows for n in row}, key=str)
        at = {name: i for i, name in enumerate(names)}
        scale = np.array([0.1 if n[0].startswith(("slope", "axis tilt")) else 1.0 for n in names])
        table, right = np.zeros((len(self.rows), len(names))), np.array([b for _, b in self.rows])
        for i, (row, _) in enumerate(self.rows):
            for name, n in row.items():
                table[i, at[name]] += n * scale[at[name]]
        long = np.linalg.norm(table, axis=1)
        keep = long > 1e-9
        table, right = table[keep] / long[keep, None], right[keep] / long[keep]
        _, sizes, back = np.linalg.svd(table, full_matrices=len(table) < len(names))
        rank = int((sizes > 1e-5 * sizes[0]).sum())
        if rank < len(names):
            free = np.abs(back[rank:]).max(0)
            raise NotEnough(f"{len(names) - rank} unknowns stay free, such as {names[int(np.argmax(free))][0]}")
        change, *_ = np.linalg.lstsq(table, right, rcond=None)
        self.off = float(np.abs(table @ change - right).max())
        moved = {name: float(n * f) for name, n, f in zip(names, change, scale)}
        self.farthest = max((abs(n) for name, n in moved.items() if name[0] == "place"), default=0.0)
        if self.off > OFF:
            raise NotEnough("sizes that do not agree")
        return self.part.volume + self.part.swell(moved)


def enough(part, labels):
    """The volume that the sheet gives by itself. NotEnough when it gives none, or another one than the part has."""
    volume = Check(part, labels).volume()
    if abs(volume - part.volume) > SHARE * part.volume:
        raise NotEnough(f"the numbers give {volume:.1f} mm3, and the part has {part.volume:.1f}")
    return volume


__all__ = ["Check", "NotEnough", "enough"]
