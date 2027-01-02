"""How a part of parts.py looks from any side: its edges, which of them something hides, and what a ray meets first. The views and
the pictures of a sheet both come from here, so they can not tell of two different parts. School geometry: a ray runs through
a body in pieces, and what is cut away takes pieces out. Original code, no packages.
"""

import functools
import math

from parts import Rod

TINY = 1e-6
# Where the eye stands, and what of a point goes to the right and up in the view.
VIEWS = {
    "front": ((0, -1, 0), (1, 0, 0), (0, 0, 1)),
    "right": ((1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "left": ((-1, 0, 0), (0, -1, 0), (0, 0, 1)),
    "above": ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
    "below": ((0, 0, -1), (1, 0, 0), (0, -1, 0)),
}


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]


def unit(a):
    long = math.sqrt(dot(a, a))
    return a[0] / long, a[1] / long, a[2] / long


def go(p, way, t):
    return p[0] + way[0] * t, p[1] + way[1] * t, p[2] + way[2] * t


def slab(p, way, low, high):
    """From where to where a ray runs between two planes, for one of its three numbers."""
    if abs(way) < 1e-12:
        return (-math.inf, math.inf) if low < p < high else None
    a, b = (low - p) / way, (high - p) / way
    return (a, b) if a < b else (b, a)


def pieces(body, p, way):
    """The pieces of a ray that run inside of a body: (from, to)."""
    if hasattr(body, "ray"):  # a slot or a groove
        found = body.ray(p, way)
        return [found] if found and found[1] - found[0] > TINY else []
    if isinstance(body, Rod):
        k = body.axis
        between = slab(p[k], way[k], body.a, body.b)
        i, j = [n for n in (0, 1, 2) if n != k]
        u, v, r = p[i] - body.at[0], p[j] - body.at[1], body.d / 2
        a, b, c = way[i]**2 + way[j]**2, u * way[i] + v * way[j], u * u + v * v - r * r
        if a < 1e-12:
            inside = (-math.inf, math.inf) if c < 0 else None
        else:
            root = b * b - a * c
            inside = ((-b - math.sqrt(root)) / a, (-b + math.sqrt(root)) / a) if root > 0 else None
        found = [inside] if inside else []
    else:
        between = slab(p[1], way[1], 0, body.deep)
        corners = body.corners
        sides = list(zip(corners, corners[1:] + corners[:1]))
        if abs(way[0]) + abs(way[2]) < 1e-12:
            within = sum((b > p[2]) != (d > p[2]) and p[0] < a + (p[2] - b) / (d - b) * (c - a) for (a, b), (c, d) in sides) % 2
            found = [(-math.inf, math.inf)] if within else []
        else:
            # How far each corner lies beside the ray; a side that changes its sign is crossed.
            hits = []
            for (a, b), (c, d) in sides:
                e, f = ((x - p[0]) * way[2] - (z - p[2]) * way[0] for x, z in ((a, b), (c, d)))
                if (e > 0) != (f > 0):
                    share = e / (e - f)
                    x, z = a + share * (c - a), b + share * (d - b)
                    hits.append((x - p[0]) / way[0] if abs(way[0]) > abs(way[2]) else (z - p[2]) / way[2])
            hits.sort()
            found = list(zip(hits[::2], hits[1::2]))
    if not between:
        return []
    cut = [(max(a, between[0]), min(b, between[1])) for a, b in found]
    return [(a, b) for a, b in cut if b - a > TINY]


def union(found):
    """The same pieces of a ray, joined where they lie on each other."""
    out = []
    for a, b in sorted(found):
        if out and a <= out[-1][1] + TINY:
            out[-1] = out[-1][0], max(b, out[-1][1])
        else:
            out.append((a, b))
    return out


def meets(part, p, way, after=TINY):
    """How far a ray runs until it is inside of the part, or none."""
    adds = [q for body in part.adds for q in pieces(body, p, way)]
    if not adds:
        return None
    cuts = [q for body in part.cuts for q in pieces(body, p, way)]
    ends = sorted({after, *(max(n, after) for q in adds + cuts for n in q if n < math.inf)})
    for a, b in zip(ends, ends[1:]):
        t = (a + b) / 2
        if b - a > TINY and any(u < t < v for u, v in adds) and not any(u < t < v for u, v in cuts):
            return a
    return None


def edges(part, eye):
    """The edges as lines (two points) and rings (middle, axis, radius, from, to), and where a round turns away from the eye."""
    lines, rings = [], []
    for body in part.adds + part.cuts:
        if isinstance(body, Rod):
            rings += [(body.point(n), body.axis, body.d / 2, 0, 360) for n in (body.a, body.b)]
            axis = tuple(float(k == body.axis) for k in range(3))
            side = cross(axis, eye)
            if dot(side, side) > 1e-9:
                side = unit(side)
                for r in (body.d / 2, -body.d / 2):
                    lines.append((go(body.point(body.a), side, r), go(body.point(body.b), side, r)))
        elif hasattr(body, "ray"):
            lines += body.lines(eye)
            rings += body.arcs()
        else:
            corners = body.corners
            for (a, b), (c, d) in zip(corners, corners[1:] + corners[:1]):
                lines += [((a, 0, b), (c, 0, d)), ((a, body.deep, b), (c, body.deep, d)), ((a, 0, b), (a, body.deep, b))]
    return lines, rings


def seen(part, p, along, eye, near, cut=math.inf):
    """Does the eye see an edge at p? Its rays start a hair (`near`) to both sides of it. `cut`: what lies farther towards the eye is gone."""
    side = unit(cross(along, eye))
    room = cut - dot(p, eye) - near
    return any((t := meets(part, go(p, side, n), eye, near)) is None or t > room for n in (near, -near))


def is_filled(part, p, eye):
    """Is this point inside of the part?"""
    around = lambda bodies: any(a < 0 < b for body in bodies for a, b in pieces(body, p, eye))
    return around(part.adds) and not around(part.cuts)


def is_edge(part, p, along, eye, near):
    """Is something of the part beside this line? Over a groove the edge of its block is gone."""
    if not any(hasattr(c, "ray") for c in part.cuts):
        return True
    side = unit(cross(along, eye))
    return any(is_filled(part, go(go(p, side, m), eye, n), eye) for m in (near, -near) for n in (near, -near))


def cut_edge(part, p, along, eye, near, cut):
    """Is there a line at p when the part is cut? On the cut itself: where the part ends beside it. Else as for each edge, behind the cut."""
    side, low = unit(cross(along, eye)), dot(p, eye)
    beside = [is_filled(part, go(go(p, side, n), eye, cut - low - near), eye) for n in (near, -near)]
    if any(beside):
        return not all(beside)
    return low <= cut and seen(part, p, along, eye, near, cut)


@functools.lru_cache(maxsize=32)
def hatching(part, name, cut, step, turn):
    """Lines over the part where it is cut, `step` apart, turned by `turn` degrees: ((x, y), (x, y)) of the view."""
    eye, right, up = VIEWS[name]
    a, far = math.radians(turn), 2 * span(part)
    way = tuple(math.cos(a) * u + math.sin(a) * v for u, v in zip(right, up))
    over = tuple(math.cos(a) * v - math.sin(a) * u for u, v in zip(right, up))
    middle = tuple(n / 2 for n in part.box()[1])
    start = go(middle, eye, cut - dot(middle, eye) - span(part) * 1e-5)
    out = []
    for i in range(-int(far / step), int(far / step) + 1):
        p = go(start, over, (i + 0.37) * step)
        adds, cuts = ([q for body in some for q in pieces(body, p, way)] for some in (part.adds, part.cuts))
        ends = sorted({n for q in adds + cuts for n in q})
        run = None
        for s, t in zip(ends, ends[1:]):
            m = (s + t) / 2
            if any(u < m < v for u, v in adds) and not any(u < m < v for u, v in cuts):
                run = (run[0], t) if run and abs(run[1] - s) < TINY else (s, t)
                if out and out[-1][2] == (i, run[0]):
                    out.pop()
                out.append((*(tuple(dot(go(p, way, n), w) for w in (right, up)) for n in run), (i, run[0])))
    return [(a, b) for a, b, _ in out]


def span(part):
    return max(part.box()[1])


def view(part, name, cut=None):
    """The lines and rounds of a view as they are drawn: ((x, y), (x, y), seen) and ((x, y), radius, seen). `cut`: all that lies farther
    towards the eye is taken away, and what is hidden then is not drawn, as usual in a section."""
    eye, right, up = VIEWS[name]
    flat = lambda p: (dot(p, right), dot(p, up))
    near = span(part) * 1e-5
    looks_at = lambda p, along: seen(part, p, along, eye, near) if cut is None else cut_edge(part, p, along, eye, near, cut)
    lines, rings = edges(part, eye)
    rounds, flats, lines = {}, [], [(a, b, 0.0) for a, b in lines]
    points = [(flat(p), flat(p)) for body in part.cuts if hasattr(body, "ray") for ends in body.lines(eye) for p in ends]
    for middle, axis, r, start, end in rings:
        whole = end - start == 360
        if abs(eye[axis]) < 0.5:
            if not whole:
                continue  # it lies in a face, which has a line there
            way = cross(tuple(float(k == axis) for k in range(3)), eye)
            lines.append((go(middle, way, -r), go(middle, way, r), r))  # a round from its side
            continue
        looks = set()
        for turn in (start + (end - start) * n for n in (0.103, 0.397, 0.603, 0.897)):
            a = math.radians(turn)
            out = tuple(math.cos(a) * u + math.sin(a) * v for u, v in zip(right, up))
            looks.add(looks_at(go(middle, out, r), cross(out, eye)))
        assert len(looks) == 1, "a round that is hidden in part is not drawn yet"
        key = tuple(round(n, 6) for n in (*flat(middle), r)) + (() if whole else (start, end))
        rounds[key] = rounds.get(key, False) or looks.pop()
    for a, b, r in lines:
        p, q = flat(a), flat(b)
        if math.dist(p, q) > near:
            flats.append((p, q, a, b, r))
    drawn = {}
    for p, q, a, b, r in flats:
        cuts = sorted({0.0, 1.0, *(t for other in flats + points for t in crossings(p, q, *other[:2]))})
        for s, t in zip(cuts, cuts[1:]):
            if t - s < 1e-6:
                continue
            on = lambda n: tuple(round(u + n * (v - u), 6) + 0.0 for u, v in zip(p, q))
            m = (s + t) / 2
            middle, along = tuple(u + m * (v - u) for u, v in zip(a, b)), tuple(v - u for u, v in zip(a, b))
            bulge = 2 * r * math.sqrt(m * (1 - m))  # the half of a round that is nearer to the eye, and the other one
            if not is_edge(part, middle, along, eye, near):
                continue
            looks = any(looks_at(go(middle, eye, n), along) for n in {bulge, -bulge})
            key = tuple(sorted((on(s), on(t))))
            drawn[key] = drawn.get(key, False) or looks
    if cut is not None:
        drawn, rounds = ({key: True for key, looks in some.items() if looks} for some in (drawn, rounds))
    return joined(drawn), [((x, y), r, looks, *turns) for (x, y, r, *turns), looks in rounds.items()]


def crossings(p, q, a, b):
    """Where on p-q the line a-b crosses it, or ends on it: shares of its length."""
    way, other = (q[0] - p[0], q[1] - p[1]), (b[0] - a[0], b[1] - a[1])
    long = way[0]**2 + way[1]**2
    turn = way[0] * other[1] - way[1] * other[0]
    if abs(turn) > 1e-9:
        t = ((a[0] - p[0]) * other[1] - (a[1] - p[1]) * other[0]) / turn
        return [t] if 1e-6 < t < 1 - 1e-6 else []
    if abs((a[0] - p[0]) * way[1] - (a[1] - p[1]) * way[0]) > 1e-6 * math.sqrt(long):
        return []
    shares = [((x - p[0]) * way[0] + (y - p[1]) * way[1]) / long for x, y in (a, b)]
    return [t for t in shares if 1e-6 < t < 1 - 1e-6]


def joined(drawn):
    """Pieces that go on straight, in the same look, are one line, as a CAD program writes them."""
    left, out = dict(drawn), []
    for key in sorted(drawn):
        if key not in left:
            continue
        looks = left.pop(key)
        a, b = key
        way = (b[0] - a[0], b[1] - a[1])
        found = True
        while found:
            found = False
            for (c, d), other in list(left.items()):
                straight = abs(way[0] * (d[1] - c[1]) - way[1] * (d[0] - c[0])) < 1e-6
                if other == looks and straight and (c == b or d == a):
                    a, b = (a, d) if c == b else (c, b)
                    del left[c, d]
                    found = True
        out.append((a, b, looks))
    return out


def slanted(part, eye, steps=36):
    """The edges that an eye beside the part sees, as short lines on a plane across its look, for a picture; and the plane's two ways."""
    eye = unit(eye)
    right = unit(cross((0, 0, 1), eye))
    up = cross(eye, right)
    near = span(part) * 1e-4
    lines, rings = edges(part, eye)
    # Each second point is only for the look: the middle of an arc, not of its chord, which lies inside of the part.
    runs = [[tuple(u + i / steps / 2 * (v - u) for u, v in zip(a, b)) for i in range(2 * steps + 1)] for a, b in lines]
    for middle, axis, r, start, end in rings:
        i, j = [n for n in range(3) if n != axis]
        ring = []
        for n in range(4 * steps + 1):
            p, a = list(middle), math.radians(start + (end - start) * n / steps / 4)
            p[i] += r * math.cos(a)
            p[j] += r * math.sin(a)
            ring.append(tuple(p))
        runs.append(ring)
    out = []
    for run in runs:
        now = []
        for a, middle, b in zip(run[::2], run[1::2], run[2::2]):
            if seen(part, middle, tuple(v - u for u, v in zip(a, b)), eye, near):
                now = now or [a]
                now.append(b)
            elif now:
                out.append(now)
                now = []
        if now:
            out.append(now)
    return [[(dot(p, right), dot(p, up)) for p in run] for run in out], right, up


def facing(part, p):
    """The way out of the part at a point of its skin."""
    best = None
    for bodies, sign in ((part.adds, 1), (part.cuts, -1)):
        for body in bodies:
            if isinstance(body, Rod):
                i, j = [n for n in range(3) if n != body.axis]
                u, v = p[i] - body.at[0], p[j] - body.at[1]
                far = math.hypot(u, v) or 1
                out = [0.0] * 3
                out[i], out[j] = u / far, v / far
                walls = [(abs(far - body.d / 2), tuple(out), body.a - TINY < p[body.axis] < body.b + TINY)]
                walls += [(abs(p[body.axis] - n), tuple(float(k == body.axis) * w for k in range(3)), far < body.d / 2 + TINY) for n, w in ((body.a, -1), (body.b, 1))]
            elif hasattr(body, "ray"):
                walls = body.walls(p)
            else:
                walls = [(abs(p[1]), (0, -1, 0), True), (abs(p[1] - body.deep), (0, 1, 0), True)]
                for (a, b), (c, d) in zip(body.corners, body.corners[1:] + body.corners[:1]):
                    long = math.hypot(c - a, d - b)
                    out = ((d - b) / long, 0, (a - c) / long)
                    along = ((p[0] - a) * (c - a) + (p[2] - b) * (d - b)) / long**2
                    walls.append((abs((p[0] - a) * out[0] + (p[2] - b) * out[2]), out, -TINY < along < 1 + TINY))
            for off, out, there in walls:
                if there and (best is None or off < best[0] - TINY):
                    best = off, tuple(sign * n for n in out)
    return best[1]
