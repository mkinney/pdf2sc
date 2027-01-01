"""Made-up bars whose end view is small on the paper (#78): only the end view shows what their long sides look like. Each bar has a
front view, a view from above and a view from the right, in third angle, and its truth: volume and box by school arithmetic.

python3 -I tests/bars/make.py <folder> [name ...]        all bars, or these; each with its .truth.json

A name says all: trapezoid-0.4mm-1to1-lean is a trapezoid of 0.4 mm at 1:1 with only its outer sizes; "full" has a size for each
corner as well. All parts are made up; none is a real part. Original code; draws with tests/drawings/pen.py.
"""

import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "drawings")]
import pen  # noqa: E402

INCH = 25.4
SHAPES = ("triangle", "trapezoid", "L", "chamfer", "hexagon", "round", "square")
# How wide the bar is, in the unit of the sheet: 0.2 to 12 mm.
WIDE = {"mm": (0.2, 0.4, 0.6, 1, 2, 3, 6, 12), "in": (0.008, 0.016, 0.024, 0.04, 0.08, 0.12, 0.24, 0.48)}
SCALES = {"1to2": ("1:2", 0.5), "1to1": ("1:1", 1.0), "2to1": ("2:1", 2.0), "5to1": ("5:1", 5.0)}
SIZES = ("lean", "full")
LONG = 200  # points of the paper, about


def end_of(shape, w):
    """The corners of the end view, seen from the right: how far behind the front, and how high."""
    cut = 0.1 * w
    return {
        "triangle": [(0, 0), (w, 0), (0, w)],
        "trapezoid": [(0, 0), (w, 0), (0.75 * w, w), (0.25 * w, w)],
        "L": [(0, 0), (w, 0), (w, 0.4 * w), (0.4 * w, 0.4 * w), (0.4 * w, w), (0, w)],
        "chamfer": [(0, 0), (w, 0), (w, w), (cut, w), (0, w - cut)],
        "hexagon": [(0.25 * w, 0), (0.75 * w, 0), (w, 0.5 * w), (0.75 * w, w), (0.25 * w, w), (0, 0.5 * w)],
        "square": [(0, 0), (w, 0), (w, w), (0, w)],
    }[shape]


def area(points):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(points, points[1:] + points[:1]))) / 2


def covered(points, k, at, depth, sign):
    """Whether the bar has something before the corner (at, depth) for a person who looks along the other way of the end view."""
    j = 1 - k
    for a, b in zip(points, points[1:] + points[:1]):
        low, high = sorted((a[k], b[k]))
        if low < at < high and high - low > 1e-9:
            hit = a[j] + (b[j] - a[j]) * (at - a[k]) / (b[k] - a[k])
            if (depth - hit) * sign > 1e-9:
                return True
        # An edge that ends just there and goes on to both sides hides nothing that is not hidden beside it.
    return False


def number(value, unit):
    if unit == "mm":
        return f"{value:g}" if value >= 1 else f"{value:.3f}".rstrip("0")
    return f"{value:.4f}".rstrip("0").removeprefix("0") if value < 1 else f"{value:g}"


def names():
    return [f"{shape}-{wide:g}{unit}-{scale}-{sizes}" for shape in SHAPES for unit, all_ in WIDE.items() for wide in all_ for scale in SCALES
            for sizes in SIZES if not (sizes == "full" and shape in ("round", "square", "triangle"))]


def places(points, k):
    """The places of the corners along one way, without the two ends."""
    all_ = sorted({round(p[k], 9) for p in points})
    return all_[1:-1]


def bar(name):
    """(the sheet, its truth)"""
    shape, wide, scale, sizes = name.split("-")
    unit, w = wide[-2:], float(wide[:-2])
    points = None if shape == "round" else end_of(shape, w)
    return drawn(points, w, unit, scale, sizes, f"{shape} {wide} at {SCALES[scale][0]}, {sizes}")


def drawn(points, w, unit, scale, sizes, about, pieces=None):
    """The sheet of a bar with this end view and its truth. Without points it is round. `pieces`: the same end with more places in its
    sides, which are no corners."""
    said, times = SCALES[scale]
    s = pen.Sheet(unit=pen.INCH if unit == "in" else pen.MM, scale=times, size=9)
    k, step = s.unit, 0.5 if unit == "in" else 5
    long = max(step, round(LONG / k / step) * step)
    s.frame([("TITLE", "BAR"), ("DIMENSIONS IN", "INCHES" if unit == "in" else "MILLIMETERS"), ("SCALE", said), ("PROJECTION", "THIRD ANGLE")],
            notes=("MADE UP. NO REAL PART.",))
    x, y, high = 150, 260, w * k
    above, right = y + high + 90, x + long * k + 110
    for low, way, sign in ((y, 1, 1), (above, 0, -1)):
        s.view(x, low)
        s.edge([(0, 0), (long, 0), (long, w), (0, w)], close=True)
        for at in places(points, way) if points else ():
            depths = [p[1 - way] for p in points if abs(p[way] - at) < 1e-9]
            # From the front the least depth is seen first, from above the greatest height.
            nearest = min(depths) if way == 1 else max(depths)
            s.edge([(0, at), (long, at)], dash="4 2" if covered(points, way, at, nearest, sign) else "")
    s.view(right, y)
    if points:
        s.edge(pieces or points, close=True)
    else:
        s.arc(right + high / 2, y + high / 2, high / 2)
    told = lambda v: number(v, unit)
    s.view(x, y)
    s.across((0, 0), (long, 0), -46, told(long), long)
    if points:
        s.across((0, 0), (0, w), 40, told(w), w, narrow=high < 34)
        s.view(right, y)
        s.across((0, 0), (w, 0), -46, told(w), w, narrow=high < 34)
        if sizes == "full":
            for i, at in enumerate(places(points, 0)):
                s.across((0, 0), (at, 0), -72 - 24 * i, told(at), at, narrow=at * k < 34)
            for i, at in enumerate(places(points, 1)):
                s.view(x, y).across((0, 0), (0, at), 74 + 26 * i, told(at), at, narrow=at * k < 34, side=1 if i % 2 == 0 else -1)
    else:
        s.view(right, y)
        s.leader(w / 2, w / 2, w / 2, 45, 14, "\u00d8" + told(w), w)
    to_mm = INCH if unit == "in" else 1.0
    face = area(pieces or points) if points else math.pi * w * w / 4
    # Points of the paper, for the tables: the least part of a slanted side, and how wide the bar is.
    sides = zip(points, points[1:] + points[:1]) if points else ()
    slants = [min(abs(a[0] - b[0]), abs(a[1] - b[1])) * k for a, b in sides]
    slants = [n for n in slants if n > 1e-9]
    truth = {"about": about, "volume_mm3": face * long * to_mm**3, "box_mm": [n * to_mm for n in (long, w, w)],
             "slant": round(min(slants), 3) if slants else None, "wide": round(w * k, 3)}
    return s, truth


def written(folder, name):
    s, truth = bar(name)
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{name}.pdf"
    path.write_bytes(s.pdf())
    path.with_suffix(".truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    return path, truth


if __name__ == "__main__":
    for each in sys.argv[2:] or names():
        written(pathlib.Path(sys.argv[1]), each)
    print(f"{len(sys.argv[2:] or names())} bars")
