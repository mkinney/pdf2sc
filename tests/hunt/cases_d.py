"""Made-up sheets for the hunt (#301), batch d: a turned part with a round hole across its axis (#378), each in mm and in inches. Plain,
tapped and with a depth; through a pin, a stepped shaft, and one wall or both walls of a tube; from the side alone, with the view of
the end, and with a view from above, where the mouth of the hole is a curve, a straight line or a gap. And two equal holes in a tube,
and a square tube. Each gives (the sheet, the truth); `comes` in a truth is what has to come out, and `asks` at how many sizes it has to
say "one wall or both?". All parts are made up; none is a real part. The two tap drills are those of
plugin/src/build/thread_table.rs. Original code; draws with tests/drawings/pen.py.
"""

import math

from cases1 import INCH, THIRD, middle, truth
from sheets import DEEP, DIA, box, dashed, pen, rod

ROWS = {"mm": THIRD, "inch": [("DIMENSIONS IN", "INCHES"), *THIRD[1:]]}
# Diameter, length, hole, its place from the left end, how deep a blind one is, and the thread with its drill and its outside.
PIN = {"mm": (24, 60, 8, 38, 10, ("M6X1", 5, 6)), "inch": (1, 2.5, 0.25, 1.5, 0.4, ("1/4-20 UNC", 0.201, 0.25))}
BORE = {"mm": 14, "inch": 0.6}
TWO = {"mm": 14, "inch": 0.5}  # the place of a second equal hole, through both walls
SQUARE = {"mm": (30, 4), "inch": (1.2, 0.15)}  # a square tube: how wide it is, and its walls
# Holes across a tube, and across a square tube, that are as wide as the hollow or nearly: just under it, equal to it, and just over it.
AS_WIDE = {"mm": {"under": (13.87, 21.9), "equal": (14, 22), "over": (14.2, 22.2)},
           "inch": {"under": (0.595, 0.895), "equal": (0.6, 0.9), "over": (0.61, 0.91)}}
SAID = {"under": "just narrower than", "equal": "as wide as", "over": "just wider than"}
STEP = {"mm": (34, 20), "inch": (1.4, 0.8)}  # the head at the left end of a stepped shaft: diameter and length
COLLAR = {"mm": (36, 16), "inch": (1.5, 0.7)}  # the thick middle of a pin that is thinner at both ends: diameter and length
AT, END, ABOVE = (150, 200), (560, 200), (150, 400)


def half(r, off):
    """Half of how long a line is in a round of this radius, so far off its middle."""
    return math.sqrt(max(r * r - off * off, 0))


def hole_in(r, a, b=0, walls=2, n=2000):
    """What a hole of the radius `a` takes out of a round body of the radius `r` with a bore of the radius `b`, straight across its axis.
    By strips along the hole: with z = a sin t the sum has no corner at its ends."""
    total = 0.0
    for i in range(n):
        t = -math.pi / 2 + (i + 0.5) * math.pi / n
        z = a * math.sin(t)
        total += walls * (half(r, z) - half(b, z)) * 2 * half(a, z) * a * math.cos(t) * math.pi / n
    return total


def blind_in(r, a, deep, n=2000):
    """The same for one that ends with a flat floor so deep under the outside, before or behind the axis."""
    total = 0.0
    for i in range(n):
        t = -math.pi / 2 + (i + 0.5) * math.pi / n
        z = a * math.sin(t)
        total += (half(r, z) - (r - deep)) * 2 * half(a, z) * a * math.cos(t) * math.pi / n
    return total


def said(value, unit):
    return f"{value:g}" if unit == "mm" else f"{value:.3f}".lstrip("0")


def mouth(s, x, r, a, how, walls):
    """The mouth of a hole in the outline of a view from above, in front and behind, or in front only: a curve, a straight line or a gap."""
    if how == "gap":
        return
    for way in (-1, 1)[:walls]:
        turns = [math.pi * i / 24 for i in range(25)] if how == "curve" else [0, math.pi]
        s.edge([(x - a * math.cos(t), r + way * half(r, a * math.sin(t))) if how == "curve" else (x - a * math.cos(t), r + way * r) for t in turns])


def edges_of(axis, h, long, x, a):
    """The hidden edges of a hollow from end to end, so far on both sides of the axis. A hole that is wider takes a piece out of them."""
    gone = half(a, h)
    spans = ((0, x - gone), (x + gone, long)) if gone else ((0, long),)
    return [((p, axis + way * h), (q, axis + way * h)) for way in (-1, 1) for p, q in spans]


def across(unit, comes, about, words=" THRU", end=True, above=None, tapped=False, deep=False, bore=False, walls=2, step=False,
           sign=True, shown=True, off=0.0, place=None, needs_a_mark=False, two=False, asks=0, wide=None, hidden=True):
    """`end`: with the view of the end, `above`: how the view from above has the mouth. `walls`: through how many it goes. `shown`: the
    other views have the walls of the hole. `off`: how far beside the axis it is. `place`: what the sheet says in place of where it is. `two`:
    nearer to the left end there is an equal hole through both walls, with a THRU of its own. `wide`: the hole, when it is not that of PIN.
    `hidden`: without it the sheet has no hidden line at all, and the bore says THRU."""
    def draw():
        d, long, plain, x, depth, (thread, drill, outside) = PIN[unit]
        b = BORE[unit] if bore else 0
        hole = drill if tapped else wide or plain
        r, a = d / 2, hole / 2
        s = pen.Sheet(size=11, unit=pen.MM if unit == "mm" else pen.INCH)
        s.frame([("TITLE", "CROSS HOLE"), *ROWS[unit]], notes=("MADE UP. NO REAL PART.",))
        u = lambda points: points / s.unit  # points of the paper in the part's own units
        s.view(*AT)
        volume, big = rod(d, long) - rod(b, long), d
        if step:
            big, first = STEP[unit]
            low = (big - d) / 2
            s.edge([(0, 0), (first, 0), (first, low), (long, low), (long, low + d), (first, low + d), (first, big), (0, big)], close=True)
            s.edge([(first, low), (first, low + d)])
            s.across((0, 0), (first, 0), -34, said(first, unit), first)
            s.across((long, low), (long, low + d), -34, f"{DIA}{said(d, unit)}", d, kind="diameter")
            volume += rod(big, first) - rod(d, first)
        else:
            box(s, long, d)
        axis = big / 2
        if b:
            if hidden:
                dashed(s, *edges_of(axis, b / 2, long, x, a))
                s.across((long, axis - b / 2), (long, axis + b / 2), -34, f"{DIA}{said(b, unit)}", b, kind="diameter")
        middle(s, (-u(8), axis), (long + u(8), axis))
        s.across((0, 0), (long, 0), -60, said(long, unit), long)
        s.across((0, 0), (0, big), 40, f"{DIA if sign else ''}{said(big, unit)}", big, kind="diameter" if sign else "length")
        s.across((0, big), (x, big), 34, said(place or x, unit), x)
        s.hole(x, axis + off, hole)
        if tapped:
            s.arc(*s.at(x, axis + off), outside / 2 * s.unit, width=0.35, dash="4 2")
        text = f"{thread if tapped else DIA + said(hole, unit)}{words}" + (f" {DEEP}{said(depth, unit)}" if deep else "")
        s.leader(x, axis + off, a, -50, 30, text, hole, drop=big * s.unit * 0.75)
        if two:
            s.hole(TWO[unit], axis, hole)
            s.across((0, big), (TWO[unit], big), 58, said(TWO[unit], unit), TWO[unit])
            s.leader(TWO[unit], axis, a, -130, -30, text, hole, drop=big * s.unit * 0.75)
        # From where to where along the hole there is material at its walls, from the side of the eye of the front view.
        def spans(far, near, walls=walls):
            return [(-far, -near), (near, far)][:walls] if b else [(-far, depth - r)] if deep else [(-far, far)]
        if end:
            s.view(*END)
            s.hole(axis, axis, big)
            if step:
                s.hole(axis, axis, d, centre=False)
            if b:
                s.hole(axis, axis, b, centre=False)
                if not hidden:
                    s.leader(axis, axis, b / 2, 50, 30, f"{DIA}{said(b, unit)} THRU", b, drop=big * s.unit * 0.75)
            for p, q in spans(half(r, a), half(b / 2, a), 2 if two else walls) if shown else ():
                dashed(s, ((axis + p, axis - a), (axis + q, axis - a)), ((axis + p, axis + a), (axis + q, axis + a)))
            if deep and shown:
                dashed(s, ((axis + depth - r, axis - a), (axis + depth - r, axis + a)))
        if above:
            s.view(*ABOVE)
            holes = [*([(TWO[unit], 2)] if two else []), (x, walls)]
            for y, its in ((0, holes), (d, [h for h in holes if h[1] == 2])):
                ends = [0, *(e for at, _ in its for e in (at - a, at + a)), long]
                for p, q in zip(ends[::2], ends[1::2]):
                    s.edge([(p, y), (q, y)])
            for end_at in (0, long):
                s.edge([(end_at, 0), (end_at, d)])
            middle(s, (-u(8), r), (long + u(8), r))
            if b:
                dashed(s, ((0, r - b / 2), (long, r - b / 2)), ((0, r + b / 2), (long, r + b / 2)))
            for at, many in holes:
                mouth(s, at, r, a, above, many)
                for p, q in spans(r, b / 2, many):
                    dashed(s, ((at - a, r + p), (at - a, r + q)), ((at + a, r + p), (at + a, r + q)))
        cut = blind_in(r, a, depth) if deep else hole_in(r, a, b / 2, walls) + (hole_in(r, a, b / 2) if two else 0)
        out = truth(about, volume - cut, (long, big, big), k=1 if unit == "mm" else INCH, needs_a_mark=needs_a_mark)
        return s, {**out, "comes": comes, **({"asks": asks} if bore else {})}
    return draw


def beside(a, h):
    """How much of a round of the radius `a` is farther than `h` from a line through its middle, on both sides together."""
    return 2 * (a * a * math.acos(h / a) - h * half(a, h)) if a > h else 0


def square(unit, comes, about, shown, asks, hole=None):
    """A square tube with a hole THRU across it. `shown`: the view of the end has the walls of the hole. `hole`: how wide it is, when it
    is not that of PIN. This is no turned part."""
    def draw():
        (wide, wall), long, plain, x = SQUARE[unit], *(PIN[unit][i] for i in (1, 2, 3))
        d, window = hole or plain, wide - 2 * wall
        s = pen.Sheet(size=11, unit=pen.MM if unit == "mm" else pen.INCH)
        s.frame([("TITLE", "SQUARE TUBE"), *ROWS[unit]], notes=("MADE UP. NO REAL PART.",))
        s.view(*AT)
        box(s, long, wide)
        dashed(s, *edges_of(wide / 2, window / 2, long, x, d / 2))
        s.across((0, 0), (long, 0), -60, said(long, unit), long)
        s.across((0, 0), (0, wide), 40, said(wide, unit), wide)
        s.across((0, wide), (x, wide), 34, said(x, unit), x)
        s.across((long, 0), (long, wide / 2), -34, said(wide / 2, unit), wide / 2)
        s.hole(x, wide / 2, d)
        s.leader(x, wide / 2, d / 2, 50, 30, f"{DIA}{said(d, unit)} THRU", d, drop=wide * s.unit * 0.75)
        s.view(*END)
        box(s, wide, wide)
        s.edge([(wall, wall), (wide - wall, wall), (wide - wall, wide - wall), (wall, wide - wall)], close=True)
        s.across((0, 0), (wide, 0), -60, said(wide, unit), wide)
        s.across((0, 0), (wall, 0), -34, said(wall, unit), wall)
        s.across((wide - wall, 0), (wide, 0), -34, said(wall, unit), wall)
        s.across((wide, 0), (wide, wall), -34, said(wall, unit), wall)
        s.across((wide, wide - wall), (wide, wide), -34, said(wall, unit), wall)
        # The walls of a hole that is wider than the window lie beside it, in the material from side to side.
        for p, q in () if not shown else ((0, wide),) if d > window + 1e-9 else ((0, wall), (wide - wall, wide)):
            dashed(s, *(((p, wide / 2 + off), (q, wide / 2 + off)) for off in (-d / 2, d / 2)))
        volume = (wide**2 - window**2) * long - 2 * wall * math.pi * d * d / 4 - window * beside(d / 2, window / 2)
        out = truth(about, volume, (long, wide, wide), k=1 if unit == "mm" else INCH, needs_a_mark=asks > 0)
        return s, {**out, "comes": comes, "asks": asks}
    return draw


def collar(unit):
    """A pin with a thick middle, a tapped hole through that, and beside it a picture of the part, seen aslant. No size says where the
    thick middle is, or the hole: both are drawn in the middle."""
    def draw():
        d, long, *_, (thread, drill, outside) = PIN[unit]
        (big, wide), a = COLLAR[unit], drill / 2
        s = pen.Sheet(size=11, unit=pen.MM if unit == "mm" else pen.INCH)
        s.frame([("TITLE", "COLLAR PIN"), *ROWS[unit]], notes=("MADE UP. NO REAL PART.",))
        u = lambda points: points / s.unit
        s.view(*AT)
        (x, y), (p, q) = ((long - wide) / 2, (big - d) / 2), ((long + wide) / 2, (big + d) / 2)
        s.edge([(x, 0), (p, 0), (p, big), (x, big)], close=True)
        s.edge([(x, y), (0, y), (0, q), (x, q)])
        s.edge([(p, y), (long, y), (long, q), (p, q)])
        middle(s, (-u(8), big / 2), (long + u(8), big / 2))
        s.across((0, q), (long, q), 70, said(long, unit), long)
        s.across((x, big), (p, big), 20, said(wide, unit), wide)
        s.across((0, y), (0, q), 30, f"{DIA}{said(d, unit)}", d, kind="diameter")
        s.across((x, 0), (x, big), 90, f"{DIA}{said(big, unit)}", big, kind="diameter")
        s.hole(long / 2, big / 2, drill)
        s.arc(*s.at(long / 2, big / 2), outside / 2 * s.unit, width=0.35, dash="4 2")
        s.leader(long / 2, big / 2, a, -50, 30, f"{thread} THRU", drill, drop=big * s.unit * 0.75)
        picture(s, d, big, long, wide)
        volume = rod(big, wide) + rod(d, long - wide) - hole_in(big / 2, a)
        about = "a tapped hole through the thick middle of a pin, and a picture of the part beside it; no size says where either is"
        out = truth(about, volume, (long, big, big), k=1 if unit == "mm" else INCH, needs_a_mark=True)
        return s, {**out, "comes": MARKED}
    return draw


def picture(s, d, big, long, wide):
    """The part seen aslant, without a size: each end of a step is an ellipse, and two slanted lines go from one to the next."""
    s.view(600, 380)
    lean, along = math.radians(60), (math.cos(math.radians(-30)) * 0.8, math.sin(math.radians(-30)) * 0.8)
    def rim(at, r, whole=True):
        out = []
        for i in range(49 if whole else 25):
            t = math.tau * i / 48
            x, y = 0.58 * r * math.sin(t), r * math.cos(t)
            out.append((at * along[0] + x * math.sin(lean) + y * math.cos(lean), at * along[1] - x * math.cos(lean) + y * math.sin(lean)))
        return out
    for r, low, high in ((d / 2, 0, (long - wide) / 2), (big / 2, (long - wide) / 2, (long + wide) / 2), (d / 2, (long + wide) / 2, long)):
        s.edge(rim(high, r))
        near, far = rim(low, r), rim(high, r)
        s.edge([near[0], far[0]])
        s.edge([near[24], far[24]])
        s.edge([rim(low, r)[i % 48] for i in range(24, 49)])


# "marked" is fine for a plain one too: the check of slice 11 puts a mark on each part with a hole across it, until a shape says how far it goes.
# Two holes of which nobody can know the far wall are cut through both, and each says so: then the part can be another one.
RIGHT, MARKED, ASKED, WRONG = ("right", "marked"), ("marked",), ("question",), ("wrong, marked",)


def cases():
    out = {}
    for unit in PIN:
        def add(name, *said, unit=unit, **more):
            out[f"across-{name}-{unit}"] = across(unit, *said, **more)
        add("pin", RIGHT, "a hole through a pin, with the view of its end")
        add("pin-alone", RIGHT, "a hole through a pin, from the side alone", end=False)
        add("tap", MARKED, "a tapped hole through a pin: the hole is its drill", tapped=True)
        add("tap-alone", MARKED, "a tapped hole through a pin, from the side alone: the hole is its drill", tapped=True, end=False)
        add("deep", RIGHT, "a blind hole across a pin: its depth begins at the outside of the round body", words="", deep=True)
        add("step", RIGHT, "a hole through the thinner end of a stepped shaft", step=True)
        for how in ("curve", "line", "gap"):
            add(f"above-{how}", RIGHT, f"a hole through a pin, and the view from above has a {how} at its mouth", end=False, above=how)
        add("silent", MARKED, "a hole through a pin: only the walls in the view of the end say how far it goes", words="", needs_a_mark=True)
        add("bare", MARKED, "a hole across a pin: no word and no view says how far it goes", words="", end=False, needs_a_mark=True)
        # THRU across a tube says one wall or both (#378): a view has to show it, else it is marked.
        add("tube", RIGHT, "a hole through both walls of a tube, and the view of the end shows both", bore=True)
        add("tube-one", MARKED, "a hole through one wall of a tube: it says THRU, and the view of the end shows one wall", bore=True, walls=1, needs_a_mark=True, asks=1)
        add("tube-unsaid", MARKED, "a hole through one wall of a tube: no word, and the view of the end shows one wall", words="", bore=True, walls=1, needs_a_mark=True, asks=1)
        add("tube-unseen", MARKED, "a hole across a tube that says THRU, and no view shows whether it is one wall or both", bore=True, shown=False, needs_a_mark=True, asks=1)
        add("tube-two", WRONG, "two equal holes in a tube, each THRU, one through both walls and one through one: in the view of the end they draw the same lines",
            bore=True, walls=1, two=True, needs_a_mark=True, asks=2)
        add("tube-two-above", MARKED, "the same, and the view from above shows which one goes through one wall", bore=True, walls=1, two=True, above="curve", needs_a_mark=True, asks=1)
        out[f"across-square-{unit}"] = square(unit, RIGHT, "a hole through both walls of a square tube, and the view of the end shows both", True, 0)
        out[f"across-square-unseen-{unit}"] = square(unit, MARKED, "a hole across a square tube that says THRU, and no view shows whether it is one wall or both", False, 1)
        # A hole as wide as the hollow is no other one: its far wall is asked about in the same way. What is a question here is one for
        # another reason: two sizes at one round, or an edge of the hollow that the hole divides.
        for how, (in_round, in_square) in AS_WIDE[unit].items():
            about = f"a hole THRU {SAID[how]} the hollow that it crosses, and "
            shown, unseen = about + "the view of the end shows both walls", about + "no view shows whether it is one wall or both"
            tube, over = {"bore": True, "wide": in_round}, how == "over"
            add(f"tube-{how}", RIGHT + ASKED, shown, asks=0, **tube)
            add(f"tube-{how}-unseen", ASKED if over else MARKED, unseen, shown=False, needs_a_mark=True, asks=1, **tube)
            # Without hidden lines nothing shows how far the bore goes either, and the hole lies across it.
            add(f"tube-{how}-bare", MARKED, unseen + ", nor how far the bore goes", shown=False, hidden=False, needs_a_mark=True, asks=2, **tube)
            out[f"across-square-{how}-{unit}"] = square(unit, ASKED if over else ("right",), shown, True, 0, hole=in_square)
            out[f"across-square-{how}-unseen-{unit}"] = square(unit, ASKED if over else MARKED, unseen, False, 1, hole=in_square)
        add("bar", ASKED, "no sign says that it is round: it can be a flat bar", sign=False, end=False)
        add("wrong", ASKED, "the place of the hole is not where it is drawn", place=PIN[unit][3] * 0.75)
        out[f"across-collar-{unit}"] = collar(unit)
        add("beside", ASKED, "a hole beside the axis of a pin", off=PIN[unit][0] / 8)
    return out


CASES = cases()
