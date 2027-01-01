"""A STEP file as faces with unknowns, for the second maker of drawings (#415). Each face says how far its surface moves when a place, a
radius or a slope of it changes a little; so it can be asked whether some sizes fix the whole part (step_check.py), and what is still free.
Surfaces of school geometry, first derivatives by hand. It needs build123d (Apache-2.0). Original code."""

import collections
import math

import numpy as np
from build123d import Axis, Plane, Vector, import_step
from nanocct.BRepAdaptor import BRepAdaptor_Surface
from step_free import FLAW, read

SAME = 2e-3  # mm: two places nearer than this are one place; no sheet can say the difference
SMOOTH = 0.04  # radians between the two sides of an edge that nobody sees as an edge
KINDS = {"PLANE": "plane", "CYLINDER": "cylinder", "CONE": "cone", "SPHERE": "sphere", "TORUS": "ring"}
STEEP = 12.0  # a corner of two faces that nearly run into each other lies nowhere for sure: so much it may move for 1 mm of a face
SLIVER = 0.05  # radians: a shorter piece of a round that is also narrower than FLAW is a flaw of the file, and nobody gives it a radius
ROUND = 0.985 * 2 * math.pi  # so much of a turn is a whole round


class LeftOut(Exception):
    """A part that gets no drawing. The text is the reason that is counted; it never names the part."""


def xyz(v):
    return np.array([v.X, v.Y, v.Z]) if hasattr(v, "Y") and not callable(v.Y) else np.array([v.X(), v.Y(), v.Z()])


def axis_of(d):
    """0, 1 or 2 for a direction along x, y or z, else None."""
    k = int(np.argmax(np.abs(d)))
    return k if abs(abs(d[k]) - 1) < 1e-7 else None


def plus(*rows):
    """The sum of rows {unknown: factor}, each with its own factor: plus((1, a), (-1, b))."""
    out = collections.defaultdict(float)
    for factor, row in rows:
        for name, n in row.items():
            out[name] += factor * n
    return dict(out)


class Face:
    """`kind`, `axis` (0, 1, 2 or None), `at` (a point of the plane, or of the axis), `along` (normal or axis), `r`, `R`, `tan`; `out`: +1 when
    the material lies on the inner side of the surface (a boss), -1 when it lies outside (a hole)."""

    def __init__(self, face, index):
        self.face, self.index, self.area = face, index, face.area
        s = BRepAdaptor_Surface(face.wrapped)
        self.kind = KINDS.get(face.geom_type.name, "free")
        self.r = self.R = self.tan = 0.0
        if self.kind == "plane":
            self.at, self.along = xyz(s.Plane().Location()), xyz(s.Plane().Axis().Direction())
        elif self.kind != "free":
            body = {"cylinder": s.Cylinder, "cone": s.Cone, "sphere": s.Sphere, "ring": s.Torus}[self.kind]()
            place = body.Position()
            self.at, self.along = xyz(place.Location()), xyz(place.Direction())
            if self.kind == "ring":
                self.R, self.r = body.MajorRadius(), body.MinorRadius()
            elif self.kind == "cone":
                self.tan, self.at = math.tan(body.SemiAngle()), xyz(body.Apex())
            else:
                self.r = body.Radius()
        if self.kind != "free":
            self.axis = axis_of(self.along)
            if self.axis is not None:  # always with the axis, so that two faces of one plane say the same
                way = math.copysign(1.0, self.along[self.axis])
                self.along, self.tan = np.eye(3)[self.axis], self.tan * way
        else:
            self.axis = None
        points, corners = face.tessellate(max(0.02, 0.02 * math.sqrt(self.area)), 0.25)
        points = np.array([tuple(p) for p in points])
        if not len(corners):  # a face that the kernel cannot cut into triangles: one of them at its middle has to do
            m = xyz(face.center())
            points, corners = np.array([m, m + (1e-3, 0, 0), m + (0, 1e-3, 1e-3)]), [(0, 1, 2)]
        a, b, c = (points[[t[k] for t in corners]] for k in range(3))
        self.shares = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
        self.shares *= self.area / max(self.shares.sum(), 1e-12)
        self.middles, self.triangles = (a + b + c) / 3, (a, b, c)
        self.points = points
        self.middle = (self.middles * self.shares[:, None]).sum(0) / self.area
        self.out = 1.0
        if self.kind != "free":
            p = face.center() if self.kind == "plane" else face.position_at(0.5, 0.5)
            self.out = math.copysign(1.0, float(np.dot(self.normal(xyz(p)), xyz(face.normal_at(p)))))
        self.turn = s.LastUParameter() - s.FirstUParameter() if self.kind in ("cylinder", "cone", "ring") else 0.0
        if self.kind == "cylinder" and self.turn < SLIVER and self.turn * self.r < FLAW:
            self.kind, self.turn = "free", 0.0

    def normal(self, p):
        """The normal of the surface at p, away from the axis or the middle."""
        if self.kind == "plane":
            return self.along
        v = p - self.at
        if self.kind == "sphere":
            return v / max(np.linalg.norm(v), 1e-12)
        high = float(np.dot(v, self.along))
        flat = v - high * self.along
        flat = flat / max(np.linalg.norm(flat), 1e-12)
        if self.kind == "cylinder":
            return flat
        if self.kind == "cone":
            return (flat - self.tan * self.along) / math.hypot(1, self.tan)
        to = v - self.R * flat
        return to / max(np.linalg.norm(to), 1e-12)

    def low_high(self, axis):
        return float(self.points[:, axis].min()), float(self.points[:, axis].max())


class Part:
    """The part as it lies on its sheet: x to the right, y away from the person, z up, its box from 0 on, in mm."""

    def __init__(self, solid):
        self.solid = solid
        self.volume, self.middle = solid.volume, xyz(solid.center())
        self.box = xyz(solid.bounding_box().max)
        self.faces = [Face(f, i) for i, f in enumerate(solid.faces())]
        self.places = [[], [], []]  # the values that nodes stand for, by axis
        self.names = {}  # {what a surface is: the name of its unknown}
        self._unknowns()
        self._edges()
        read(self)

    # --- unknowns

    def node(self, axis, value):
        """The unknown of a place: one for all that lies there."""
        at = self.places[axis]
        for i, have in enumerate(at):
            if abs(have - value) < SAME:
                return "place", axis, i
        at.append(float(value))
        return "place", axis, len(at) - 1

    def value(self, node):
        return self.places[node[1]][node[2]]

    def shared(self, what, *numbers):
        """The name of an unknown that each surface with these numbers has together."""
        for (kind, have), name in self.names.items():
            if kind == what and len(have) == len(numbers) and all(abs(a - b) < SAME for a, b in zip(have, numbers)):
                return name
        name = self.names[(what, tuple(map(float, numbers)))] = (what, len(self.names))
        return name

    def _unknowns(self):
        for f in self.faces:
            f.own = {}
            if f.kind == "free":
                continue
            if f.kind == "plane":
                if f.axis is not None:
                    f.own = {"off": self.node(f.axis, f.at[f.axis])}
                    continue
                n = f.along * math.copysign(1, f.along[np.argmax(np.abs(f.along))])
                f.along, f.out = n, f.out * float(np.dot(n, f.along))
                key = (*(50 * n), float(np.dot(n, f.at)))
                f.own = {"off": self.shared("slope off", *key)}
                f.flat = [a for a in range(3) if abs(n[a]) < 1e-7]  # the axis that it runs with, if there is one
                f.ways = [np.cross(n, np.eye(3)[f.flat[0]])] if f.flat else list(np.linalg.svd(n[None])[2][1:])
                f.origin = f.middle
                same = self.names.setdefault(("origin", key), f.middle)
                f.origin = same if isinstance(same, np.ndarray) else f.middle
                f.own.update({f"rot{i}": self.shared(f"slope rot{i}", *key) for i in range(len(f.ways))})
                continue
            if f.axis is not None or f.kind == "sphere":
                off = range(3) if f.kind == "sphere" else [a for a in range(3) if a != f.axis]
                f.own = {f"c{a}": self.node(a, f.at[a]) for a in off}
                line = (f.axis if f.axis is not None else 3, *(f.at[a] for a in off))
            else:
                foot = f.at - np.dot(f.at, f.along) * f.along if f.kind != "ring" else f.at
                way = f.along * math.copysign(1, f.along[np.argmax(np.abs(f.along))])
                line = (4, *(50 * way), *foot)
                f.across = np.linalg.svd(way[None])[2][1:]
                f.own = {f"{what}{i}": self.shared(f"axis {what}{i}", *line) for what in ("move", "tilt") for i in (0, 1)}
                f.foot = foot
            if f.kind == "cylinder":
                f.own["r"] = self.shared("radius", *line, f.r)
            elif f.kind == "sphere":
                f.own["r"] = self.shared("ball", *line, f.r)
            elif f.kind == "cone":
                high = float(np.dot(f.at, f.along))
                f.own.update(high=self.shared("apex", *line, high, 50 * f.tan), tan=self.shared("slope", *line, high, 50 * f.tan))
            elif f.kind == "ring":
                high = float(np.dot(f.at, f.along))
                f.own.update(high=self.shared("ring high", *line, high), R=self.shared("ring wide", *line, high, f.R), r=self.shared("ring", *line, high, f.R, f.r))

    def moves(self, f, p):
        """How far the surface of f moves along its normal at p: {unknown: factor}."""
        if f.kind == "free":  # it goes with what it touches; its radius has to stand on the sheet, but the volume does not ask for it
            return {}
        own, n = f.own, f.normal(p)
        if f.kind == "plane":
            row = {own["off"]: 1.0}
            if f.axis is None:
                row.update({own[f"rot{i}"]: float(np.dot(p - f.origin, way)) for i, way in enumerate(f.ways)})
            return row
        row = collections.defaultdict(float)
        for a in range(3):
            if f"c{a}" in own:
                row[own[f"c{a}"]] += n[a]
        if "move0" in own:
            for i, way in enumerate(f.across):
                row[own[f"move{i}"]] += float(np.dot(n, way))
                row[own[f"tilt{i}"]] += float(np.dot(n, way) * np.dot(p - f.foot, f.along) - np.dot(n, f.along) * np.dot(p - f.foot, way))
        if f.kind in ("cylinder", "sphere", "ring"):
            row[own["r"]] += 1.0
        if f.kind == "ring":
            row[own["high"]] += float(np.dot(n, f.along))
            row[own["R"]] += math.sqrt(max(0.0, 1 - float(np.dot(n, f.along)) ** 2)) * self._side(f, p, n)
        if f.kind == "cone":
            long = math.hypot(1, f.tan)
            row[own["tan"]] += float(np.dot(p - f.at, f.along)) / long
            row[own["high"]] -= f.tan / long
        return dict(row)

    @staticmethod
    def _side(f, p, n):
        """Is p on the outer half of the ring, or on the inner one?"""
        v = p - f.at
        flat = v - np.dot(v, f.along) * f.along
        return math.copysign(1.0, float(np.dot(flat, n)))

    # --- edges

    def _edges(self):
        """`joints`: (face, face, points) where two faces run into each other smoothly. `corners`: {point: faces} of the sharp ones."""
        sides, self.edges = {}, []
        for f in self.faces:
            for e in f.face.edges():
                sides.setdefault(e, []).append(f)
        self.joints, self.corners = [], {}
        for e, two in sides.items():
            points = [xyz(e.position_at(t)) for t in (0.02, 0.35, 0.65, 0.98)]
            ends = [xyz(e.position_at(t)) for t in (0, 1)]
            pair = [f for i, f in enumerate(two) if f not in two[:i]]
            smooth = len(pair) == 2 and all(self._is_smooth(*pair, p) for p in points[1:3])
            self.edges.append((e, pair, smooth, ends))
            if len(pair) == 2 and smooth and "free" not in (pair[0].kind, pair[1].kind):
                self.joints.append((*pair, points))
            for p in ends:
                key = next((k for k in self.corners if max(abs(a - b) for a, b in zip(k, p)) < SAME), tuple(p))
                self.corners.setdefault(key, []).extend(f for f in pair if f not in self.corners.get(key, []))
        self.smooth_only = {f.index for f in self.faces if all(s for _, pair, s, _ in self.edges if f in pair and len(pair) == 2)}

    @staticmethod
    def _is_smooth(a, b, p):
        out = []
        for f in (a, b):
            out.append(f.out * f.normal(p) if f.kind != "free" else xyz(f.face.normal_at(Vector(*p))))
        return float(np.dot(*out)) > math.cos(SMOOTH) - 1e-9

    def corner(self, p, axis):
        """How a corner of the part moves along an axis: it stays on each of its faces. None when they do not fix it that way."""
        faces = [f for f in self.corners.get(p, []) if f.kind != "free"]
        if not faces:
            return None
        normals = np.array([f.normal(np.array(p)) for f in faces])
        back = np.linalg.pinv(normals, rcond=1e-3)
        if np.linalg.norm(np.eye(3)[axis] @ back @ normals - np.eye(3)[axis]) > 1e-3 or np.abs(back[axis]).sum() > STEEP:
            return None
        return plus(*((float(back[axis, i]), self.moves(f, np.array(p))) for i, f in enumerate(faces)))

    def ties(self):
        """What the picture says without a number: where a round runs smoothly into another face, it goes on touching it."""
        out = []
        for a, b, points in self.joints:
            for p in points:
                out.append(plus((a.out, self.moves(a, p)), (-b.out, self.moves(b, p))))
        return [row for row in out if any(abs(n) > 1e-9 for n in row.values())]

    def in_line(self):
        """What is drawn in line lies in line: a corner of a slope at the place of a flat face, of a middle or of another corner."""
        out = []
        for axis in range(3):
            firsts = []
            for p in self.corners:
                row = self.corner(p, axis)
                if not row:
                    continue
                near = next((i for i, v in enumerate(self.places[axis]) if abs(v - p[axis]) < SAME), None)
                other = {("place", axis, near): 1.0} if near is not None else next((r for v, r in firsts if abs(v - p[axis]) < SAME), None)
                if other is None:
                    firsts.append((p[axis], row))
                    continue
                row = {name: n for name, n in plus((1, row), (-1, other)).items() if abs(n) > 1e-9}
                if row:
                    out.append(row)
        return out

    def swell(self, change):
        """How much the volume grows when the unknowns change by {unknown: mm}."""
        total = 0.0
        for f in self.faces:
            for p, share in zip(f.middles, f.shares) if f.own else ():
                total += f.out * share * sum(n * change.get(name, 0.0) for name, n in self.moves(f, p).items())
        return total

    def roundings(self, out):
        """What a note for ALL FILLETS (`out` -1) or ALL ROUNDS (+1) speaks of: balls, rings, splines of one radius and pieces of a
        cylinder, but not the halves into which some programs cut a whole hole or boss."""
        def is_whole(f):
            low, high = f.low_high(f.axis) if f.axis is not None else (0.0, 0.0)
            beside = lambda g: f.axis is None or g.low_high(f.axis)[0] < high - SAME and g.low_high(f.axis)[1] > low + SAME
            return sum(g.turn for g in self.faces if g.kind == "cylinder" and g.out == out and g.own["r"] == f.own["r"] and beside(g)) > ROUND
        return [f for f in self.faces if f.out == out and (f.kind in ("ring", "sphere") or f.kind == "free" and f.own or f.kind == "cylinder" and f.turn < 3.3 and not is_whole(f))]

    # --- symmetry

    def is_mirrored(self, axis):
        """Is the part its own mirror image across the middle of this axis?"""
        flip = lambda p: np.array([self.box[axis] - n if a == axis else n for a, n in enumerate(p)])
        if abs(self.middle[axis] - self.box[axis] / 2) > SAME:
            return False
        left = [f for f in self.faces]
        for f in self.faces:
            to = flip(f.middle)
            twin = next((g for g in left if g.kind == f.kind and abs(g.r - f.r) < SAME and abs(g.area - f.area) < 1e-3 * f.area + SAME and np.abs(g.middle - to).max() < 10 * SAME), None)
            if twin is None:
                return False
            left.remove(twin)
        return True


def turned_axis(faces):
    """The axis that most of the round faces share, when the part is a turned one: 0, 1, 2 or None."""
    area = collections.Counter()
    for f in faces:
        if f.kind in ("cylinder", "cone", "ring") and f.axis is not None:  # some programs cut a round into two halves
            area[(f.axis, *(round(f.at[a], 2) for a in range(3) if a != f.axis))] += f.area
    if not area:
        return None
    (axis, *_), most = area.most_common(1)[0]
    side = sum(f.area for f in faces if not (f.kind == "plane" and f.axis == axis))
    return axis if most > 0.8 * side else None


def load(path):
    """(the part as it lies on its sheet, is it a turned one)"""
    solids = import_step(str(path)).solids()
    if len(solids) != 1:
        raise LeftOut("no solid body" if not solids else "more than one body")
    solid = solids[0]
    if solid.volume <= 0:
        raise LeftOut("the body is not closed")
    faces = [Face(f, i) for i, f in enumerate(solid.faces())]
    box = solid.bounding_box()
    size = xyz(box.max) - xyz(box.min)
    turned = turned_axis(faces)
    if turned is not None:
        right, eye = np.eye(3)[turned], np.eye(3)[(turned + 1) % 3]
    else:
        right, eye = front_of(faces, size)
    at = Plane(origin=(0, 0, 0), x_dir=Vector(*right), z_dir=Vector(*np.cross(right, -eye)))
    lying = at.to_local_coords(solid)
    if turned is None and shows_more(lying, "back", "front"):
        lying = lying.rotate(Axis.Z, 180)
    low = lying.bounding_box().min
    return Part(lying.translate((-low.X, -low.Y, -low.Z)).solids()[0]), turned is not None


def shows_more(solid, one, other):
    """Does one side of the part show more open lines and rounds, and hide fewer, than the other?"""
    from step_views import View

    def open_(name):
        view = View(solid, name)
        return sum((1 if arc[4] else -1) * 3 for arc in view.arcs) + sum(1 if line[2] else -1 for line in view.lines)

    return open_(one) > open_(other)


def front_of(faces, size):
    """(right, eye) of the front view: from where most holes are seen as rounds and the outline is large; the longer side lies across."""
    best = None
    for axis in range(3):
        others = [a for a in range(3) if a != axis]
        rounds = sum(1 for f in faces if f.kind == "cylinder" and f.axis == axis)
        flat = sum(f.area for f in faces if f.kind == "plane" and f.axis == axis)
        rank = flat / (size[others[0]] * size[others[1]]) + rounds / max(1, sum(f.kind == "cylinder" for f in faces)) + size[others[0]] * size[others[1]] / max(size) ** 2
        if best is None or rank > best[0]:
            best = rank, axis
    _, axis = best
    across = max((a for a in range(3) if a != axis), key=lambda a: size[a])
    return np.eye(3)[across], np.eye(3)[axis]
