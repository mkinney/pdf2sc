"""What each view of a part shows, for the second maker of drawings (#415): lines, arcs and other curves, seen or hidden, by build123d's
geometry kernel (hidden line removal). A line that lies under another one is there once. And where on a view a size can take hold. Original code."""

import math

import numpy as np
from build123d import Edge, GeomType, Vector
from build123d.topology import downcast
from nanocct.BRepLib import BRepLib
from nanocct.gp import gp_Ax1, gp_Ax2
from nanocct.HLRAlgo import HLRAlgo_Projector
from nanocct.HLRBRep import HLRBRep_Algo, HLRBRep_HLRToShape
from nanocct.TopAbs import TopAbs_ShapeEnum
from nanocct.TopExp import TopExp_Explorer

# (to the eye, right, up) in the frame of the sheet: x to the right, y away from the person, z up.
VIEWS = {
    "front": ((0, -1, 0), (1, 0, 0), (0, 0, 1)),
    "above": ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
    "right": ((1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "left": ((-1, 0, 0), (0, -1, 0), (0, 0, 1)),
    "below": ((0, 0, -1), (1, 0, 0), (0, -1, 0)),
    "back": ((0, 1, 0), (-1, 0, 0), (0, 0, 1)),
}
# How gladly a shop takes a view for one more size.
COST = {"front": 0, "above": 1, "right": 1, "left": 1.5, "below": 1.5, "back": 6}
OUTSIDE = 0.1  # mm: no line of a view lies so far outside of the part
NEAR = 4e-3  # mm: two lines of a view nearer than this are one
EYE, RIGHT, UP = range(3)


def axis_in(view, which):
    """(axis, sign) of the direction to the eye, to the right or up of a view."""
    way = VIEWS[view][which]
    k = next(i for i in range(3) if way[i])
    return k, way[k]


def edges_in(compound):
    out = []
    if compound is None or compound.IsNull():
        return out
    look = TopExp_Explorer(compound, TopAbs_ShapeEnum.TopAbs_EDGE)
    while look.More():
        edge = downcast(look.Current())
        BRepLib.BuildCurves3d_s(edge, 1e-6)
        out.append(edge)
        look.Next()
    return out


class View:
    """`lines`: (p, q, seen, smooth), `arcs`: (middle, radius, start, sweep, seen, smooth) with angles in radians against the clock, `curves`:
    (points, seen, smooth). In mm of the part, u to the right and v up."""

    def __init__(self, solid, name):
        self.name = name
        eye, _, up = VIEWS[name]
        camera = gp_Ax2()
        camera.SetAxis(gp_Ax1(Vector(0, 0, 0).to_pnt(), Vector(*eye).to_dir()))
        camera.SetYDirection(Vector(*up).to_dir())
        work = HLRBRep_Algo()
        work.Add(solid.wrapped)
        work.Projector(HLRAlgo_Projector(camera))
        work.Update()
        work.Hide()
        shown = HLRBRep_HLRToShape(work)
        lines, arcs, self.curves = [], [], []
        for seen, smooth, some in ((True, False, shown.VCompound()), (True, False, shown.OutLineVCompound()), (True, True, shown.Rg1LineVCompound()),
                                   (False, False, shown.HCompound()), (False, False, shown.OutLineHCompound()), (False, True, shown.Rg1LineHCompound())):
            for raw in edges_in(some):
                e = Edge(raw)
                if e.length < NEAR:
                    continue
                kind = e.geom_type
                if kind not in (GeomType.LINE, GeomType.CIRCLE):
                    e = e.to_analytic()
                    kind = e.geom_type
                at = lambda t: (e.position_at(t).X, e.position_at(t).Y)
                if kind == GeomType.LINE:
                    lines.append((at(0), at(1), seen, smooth))
                elif kind == GeomType.CIRCLE:
                    c = e.arc_center
                    (a, b), (x, y), (m, n) = at(0), at(1), at(0.02)
                    start = math.atan2(b - c.Y, a - c.X)
                    way = 1 if math.sin(math.atan2(n - c.Y, m - c.X) - start) > 0 else -1
                    sweep = min(e.length / e.radius, 2 * math.pi)
                    arcs.append(((c.X, c.Y), e.radius, start if way > 0 else math.atan2(y - c.Y, x - c.X), sweep, seen, smooth))
                else:
                    points = [at(i / 24) for i in range(25)]
                    long = max(math.dist(points[0], p) for p in points)
                    far = max((p for p in points), key=lambda p: math.dist(points[0], p))
                    bent = max(abs((p[0] - points[0][0]) * (far[1] - points[0][1]) - (p[1] - points[0][1]) * (far[0] - points[0][0])) for p in points) / max(long, 1e-9)
                    if bent < NEAR:
                        lines.append((min(points), max(points), seen, smooth))
                    else:
                        self.curves.append((points, seen, smooth))
        self.lines, self.arcs = one_of_each_line(lines), one_of_each_arc(arcs)
        self.curves = one_of_each_curve(self.curves)
        every = [p for a, b, *_ in self.lines for p in (a, b)] + [p for points, *_ in self.curves for p in points] + [p for arc in self.arcs for p in on_arc(arc)]
        self.low = min(p[0] for p in every), min(p[1] for p in every)
        self.high = max(p[0] for p in every), max(p[1] for p in every)
        self.strays = goes_astray(solid.bounding_box(), name, self.low, self.high)

    def takes(self, across, at):
        """Where a size can take hold of the coordinate `at`, along u (`across`) or v: (from, to, seen, what) on the other coordinate."""
        i = 0 if across else 1
        out = []
        for a, b, seen, _ in self.lines:
            if abs(a[i] - at) < NEAR and abs(b[i] - at) < NEAR:
                out.append((*sorted((a[1 - i], b[1 - i])), seen, "line"))
            else:
                out += [(p[1 - i], p[1 - i], seen, "corner") for p in (a, b) if abs(p[i] - at) < NEAR]
        for arc in self.arcs:
            c, r, _, sweep, seen, _ = arc
            if abs(c[i] - at) < NEAR and sweep > 1.2:
                out.append((c[1 - i], c[1 - i], seen, "middle"))
            elif sweep > 0.5 and abs(abs(c[i] - at) - r) < NEAR and any(abs(p[i] - at) < NEAR for p in on_arc(arc)):
                out.append((c[1 - i], c[1 - i], seen, "side"))
        return out


def goes_astray(box, name, low, high):
    """Does a view reach from `low` to `high` beyond the box of the part? The kernel can send the outline of a spline far away from it, on one machine
    and not on another: then the whole view is not to be trusted."""
    sides = [sorted(way * tuple(end)[axis] for end in (box.min, box.max)) for axis, way in (axis_in(name, RIGHT), axis_in(name, UP))]
    return any(a < side[0] - OUTSIDE or b > side[1] + OUTSIDE for side, a, b in zip(sides, low, high))


def on_arc(arc):
    """The ends of an arc and its outermost points."""
    (x, y), r, start, sweep, *_ = arc
    quarter = math.pi / 2
    turns = [start, start + sweep] + [k * quarter for k in range(math.ceil(start / quarter), math.floor((start + sweep) / quarter) + 1)]
    return [(x + r * math.cos(t), y + r * math.sin(t)) for t in turns]


def joined(spans):
    """Spans (a, b) that touch become one."""
    out = []
    for a, b in sorted(spans):
        if out and a <= out[-1][1] + NEAR:
            out[-1][1] = max(out[-1][1], b)
        else:
            out.append([a, b])
    return out


def without(spans, taken):
    """What of the spans lies in none of the others."""
    out = []
    for a, b in spans:
        for c, d in taken:
            if d <= a or c >= b:
                continue
            if c - a > NEAR:
                out.append([a, c])
            a = max(a, d)
            if a >= b:
                break
        if b - a > NEAR:
            out.append([a, b])
    return out


def in_order(kinds):
    """Seen edges first, then smooth ones, then what is hidden: each shows only where no earlier one lies. `kinds`: {(seen, smooth): spans}"""
    taken = []
    for what in ((True, False), (True, True), (False, False), (False, True)):
        mine = without(joined(kinds.get(what, [])), taken)
        for span in mine:
            yield span, what
        taken = joined([*taken, *mine])


def one_of_each_line(lines):
    groups = []
    for a, b, seen, smooth in lines:
        way = np.subtract(b, a)
        way = way / np.linalg.norm(way)
        if way[0] < -1e-6 or abs(way[0]) <= 1e-6 and way[1] < 0:
            way = -way
        off = way[0] * a[1] - way[1] * a[0]
        for g in groups:
            if abs(g[0][0] * way[1] - g[0][1] * way[0]) < 1e-5 and abs(g[1] - off) < NEAR:
                break
        else:
            g = (way, off, {})
            groups.append(g)
        g[2].setdefault((seen, smooth), []).append(sorted((float(np.dot(g[0], a)), float(np.dot(g[0], b)))))
    out = []
    for way, off, kinds in groups:
        on = lambda t: (float(t * way[0] - off * way[1]), float(t * way[1] + off * way[0]))
        out += [(on(a), on(b), *what) for (a, b), what in in_order(kinds)]
    return out


def one_of_each_arc(arcs):
    groups, whole = [], 2 * math.pi
    for c, r, start, sweep, seen, smooth in arcs:
        g = next((g for g in groups if math.dist(g[0], c) < NEAR and abs(g[1] - r) < NEAR), None)
        if g is None:
            g = (c, r, {})
            groups.append(g)
        start %= whole
        spans = g[2].setdefault((seen, smooth), [])
        spans.append([start, min(start + sweep, whole)])
        if start + sweep > whole:
            spans.append([0.0, start + sweep - whole])
    out = []
    for c, r, kinds in groups:
        found = list(in_order(kinds))
        for what in {what for _, what in found}:
            mine = [span for span, w in found if w == what]
            if len(mine) > 1 and mine[0][0] < NEAR and mine[-1][1] > whole - NEAR:  # it runs on over the angle 0
                mine[0] = [mine.pop()[0] - whole, mine[0][1]]
            out += [(c, r, a, whole if b - a > whole - 0.02 else b - a, *what) for a, b in mine]
    return out


def one_of_each_curve(curves):
    out = []
    for points, seen, smooth in sorted(curves, key=lambda c: (not c[1], c[2])):
        same = lambda other: max(min(math.dist(p, q) for q in other) for p in points[::4]) < 0.05 * max(1.0, math.dist(min(points), max(points)))
        if not any(same(o[0]) for o in out):
            out.append((points, seen, smooth))
    return out
