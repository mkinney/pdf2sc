"""Is a rounding that a STEP file has as a spline what the sheet can say of it (#415)? For step_check.py, and in another way than step_free.py, which
asks the bends and the edges: here a ball of the radius lies in the face, and somebody walks across the face on it, to both sides, until the face
ends. What touches the ball there holds it, or the rounding can slide and a size is missing. Original code."""

import numpy as np
from step_free import SHARE as UNEVEN
from step_free import inner

ALIKE = 0.02  # mm: radii nearer than this are one size
TOUCH = 5e-3  # mm: so near a neighbour is where the walk ends
APART = 11.5  # degrees: nearer to one line than this, two neighbours do not say where the ball is
SMOOTH = 0.06  # radians between two faces that run into each other, with what the end of the walk is off
PACE = 0.1  # radians on the ball for one step of the walk


def plain(v):
    return np.array(tuple(v))


def turned(f, u, v, step=1e-3):
    """At (u, v): how far the spot goes for each parameter; how much the middle of the ball moves for 1 mm on the face, at least and at most; and
    the step of (u, v) that goes 1 mm across, which is square to the direction in which the middle moves most."""
    spot = lambda a, b: plain(f.face.position_at(u + a, v + b))
    ball = lambda a, b: spot(a, b) - f.out * f.r * plain(f.face.normal_at(u + a, v + b))
    spots, middles = (np.array([(at(*w) - at(-w[0], -w[1])) / (2 * step) for w in ((step, 0), (0, step))]) for at in (spot, ball))
    ways, sizes, _ = np.linalg.svd(np.linalg.pinv(spots) @ middles)
    across = np.cross(np.cross(*spots), ways[:, 0])
    return spots, (sizes[1], sizes[0]), across / np.linalg.norm(across) @ np.linalg.pinv(spots)


def rolls(f):
    """Is the face what a ball of its radius leaves? In one direction the middle of the ball stays."""
    return all(turned(f, u, v)[1][0] <= max(ALIKE / f.r, UNEVEN) for u, v in inner(f.face)[::5])


def end_of(f, u, v, first):
    """The spot where a walk across the face ends, or None when it comes round to where it began. `first`: the direction in space."""
    at, way = np.array([u, v]), first
    for _ in range(int(2 * np.pi / PACE)):
        spots, _, go = turned(f, *at)
        go = go * np.copysign(f.r * PACE, np.dot(go @ spots, way))
        way = go @ spots
        if not f.face.is_inside(*map(float, at + go)):
            low, high = 0.0, 1.0
            for _ in range(16):
                half = (low + high) / 2
                low, high = (half, high) if f.face.is_inside(*map(float, at + half * go)) else (low, half)
            return plain(f.face.position_at(*map(float, at + low * go))), plain(f.face.normal_at(*map(float, at + low * go)))
        at = at + go
    return None


def stands(part, f):
    """Do the neighbours at both ends of the walk hold the ball, wherever the walk begins?"""
    places = inner(f.face)
    for u, v in places[::4]:
        spots, moves, across = turned(f, u, v)
        if moves[1] < 0.1:
            return False  # a ball that runs nowhere: two ends do not say where it is
        normals = []
        for way in (1, -1):
            end = end_of(f, u, v, way * across @ spots)
            if end is None:
                return False
            p, n = end
            beside = [g for g in part.faces if g.kind != "free" and g.face.distance_to(tuple(p)) < TOUCH]
            held = [g.normal(p) for g in beside if g.out * np.dot(g.normal(p), n) > np.cos(SMOOTH)]
            if not held:
                return False
            normals.append(held[0])
        if np.linalg.norm(np.cross(*normals)) < np.sin(np.radians(APART)):
            return False
    return bool(places)
