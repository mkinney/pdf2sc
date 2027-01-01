"""The faces of a STEP part that no school surface fits (#415), for step_part.py: a rounding that the file has as a spline, such as the one between
a round boss and a round bar, has a radius when it bends alike everywhere; then it is read. Every other one stays unread, and a part with it gets
no sheet. A ball that rolls along two faces leaves a surface that bends with the radius of the ball across its way, wherever one asks. The two faces
say where the ball is; so at each place along the way both have to be there, and not in line with each other.
Original code."""

import numpy as np

FLAW = 0.1  # mm: a strip that is narrower is a flaw of the file; no sheet shows it
EVEN = 0.02  # mm: so much the radius may differ from place to place on one rounding, as ALIKE in step_hold.py; or
SHARE = 0.015  # of the radius: a kernel makes such splines only nearly round (measured between a boss and a bar: up to 0.012)
READ = 0.002  # of the radius: so exactly it is read from them (measured: 0.0012)
PLAIN = (1.0, 0.5, 25.4 / 16, 0.1, 2.54, 0.254, 0.05, 0.127)  # mm: the steps of usual radii in mm and in inches
GRID = np.linspace(0.04, 0.96, 12)  # where a face is asked, as shares of its two parameters
APART = 0.2  # the neighbours hold a rounding when their normals are at least so far from lying on one line: the sine of 11.5 degrees
STEPS = 200  # an edge is asked in so many steps
NEAR = 0.05  # of the radius: so near two middles of the ball are one place on its way
BALL = 0.9  # a face that bends both ways with nearly one radius is a ball, and has no way that it runs


def width(face):
    """The mean width of a face when it is a strip: its area by half of the way round it."""
    return 2 * face.area / max(sum(e.length for e in face.edges()), 1e-12)


def inner(face):
    """Places (u, v) within the borders of the face."""
    return [(float(u), float(v)) for u in GRID for v in GRID if face.is_inside(float(u), float(v))]


def bends(face, u, v, step=1e-3):
    """How the outer normal turns for a step on the face, 1/mm: the two principal curvatures, more than 0 where the material lies on the inner side,
    and the direction of each.
    By small steps: the curvatures that the kernel hands to Python (nanocct 8.0.2.2) are 0 wherever they should be more than 0."""
    ways = ((step, 0), (0, step))
    def moved(ask):
        return np.array([np.subtract(tuple(ask(u + a, v + b)), tuple(ask(u - a, v - b))) for a, b in ways])
    places = moved(face.position_at)
    much, ways = np.linalg.eig((moved(face.normal_at) @ np.linalg.pinv(places)).T)
    ways = ways.real.T @ places
    return much.real, ways / np.maximum(np.linalg.norm(ways, axis=1), 1e-12)[:, None]


def bend(face):
    """(radius, +1 when the material lies on the inner side, else -1) of a face that bends alike everywhere in one direction, or None."""
    found, places = [], inner(face)
    every = np.array([bends(face, u, v)[0] for u, v in places])
    for side in (1.0, -1.0):  # a saddle bends both ways
        most = (side * every).max(1) if len(places) >= 4 else np.zeros(1)
        if most.min() > 1e-6 and np.ptp(1 / most) < max(EVEN, SHARE / most.max()):
            found.append((float(np.median(1 / most)), side))
    return min(found, default=None)


def meant(r, have):
    """The radius that was meant: one that the part has at another face, or else a plain number, when it is as near as the reading is exact."""
    near = lambda n: n > 0 and abs(n - r) < READ * r
    return next((n for n in (*have, *(round(r / step) * step for step in PLAIN)) if near(n)), r)


def is_held(part, f, r, out):
    """Do the neighbours hold the face at each place along its way? From its edges: the ball that touches a neighbour there has its middle on the
    way. At a place of the way the balls of two edges have to be there, with normals that are not in line: then the ball can go neither up nor down
    between them. An end of the face says nothing about the places between the ends. A ball that runs no way needs three such normals."""
    lines = []  # for each edge with a smooth neighbour of known form: the middles of the balls, and the normals there
    for e, pair, smooth, _ in part.edges:
        if smooth and f in pair and (g := pair[pair[0] is f]).kind != "free":
            spots = np.array([tuple(e.position_at(t)) for t in np.linspace(0, 1, STEPS + 1)])
            normals = np.array([g.out * g.normal(p) for p in spots])
            lines.append((spots - out * r * normals, normals))
    places = inner(f.face)
    for u, v in places:
        n = np.array(tuple(f.face.normal_at(u, v)))
        middle = np.array(tuple(f.face.position_at(u, v))) - out * r * n
        there = []
        for middles, normals in lines:
            a, way = middles[:-1], np.diff(middles, axis=0)
            t = np.clip(((middle - a) * way).sum(1) / np.maximum((way**2).sum(1), 1e-18), 0, 1)
            far = np.linalg.norm(a + t[:, None] * way - middle, axis=1)
            there.append(normals[:-1][far < NEAR * r] if far.min() < NEAR * r else normals[:0])
            if len(there[-1]):
                there[-1] = np.vstack([normals[np.argmin(far)], there[-1]])  # the nearest one first
        there = [t for t in there if len(t)]
        much, ways = bends(f.face, u, v)
        across = int(np.argmin(abs(out * much - 1 / r)))
        if out * much[1 - across] * r > BALL:
            every = np.concatenate(there) if there else np.zeros((1, 3))
            sizes = np.linalg.svd(every / np.sqrt(len(every)), compute_uv=False)
            if len(sizes) < 3 or sizes[2] < APART / 2:
                return False
            continue
        along = np.cross(n, ways[across])
        flat = [t[0] - np.dot(t[0], along) * along for t in there]
        if not any(np.linalg.norm(np.cross(a, b)) > APART for i, a in enumerate(flat) for b in flat[:i]):
            return False
    return bool(places)


def read(part):
    """Gives each spline rounding of one radius its `r`, `out` and unknown. `unread`: is a face neither read nor a flaw of the file?
    `slides`: it has one radius, but what it touches does not say where it is."""
    for f in part.faces:
        f.unread = f.slides = False
        if f.kind != "free" or width(f.face) < FLAW:
            continue
        f.unread = True
        if found := bend(f.face):
            r, out = found
            if not is_held(part, f, r, out):
                f.slides = True
                continue
            f.out = out
            f.r = meant(r, [g.r for g in part.faces if g.kind != "free"])
            f.own, f.unread = {"r": part.shared("spline", f.r)}, False
