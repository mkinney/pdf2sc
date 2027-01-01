"""Do the sizes on the sheet alone fix the part (#8)? Takes only the texts that stand on the sheet, walks from place to
place along x, y and z, and compares each place and radius that comes out with the part. Knows nothing of how the
sizes were chosen. Original code."""

import re

from shape import LeftOut, SAME_VIEW

NUMBER = re.compile(r"^(?:(\d+)× )?(Ø|R)?(\d+(?:\.\d+)?)(?: THRU)?(?: x (\d+(?:\.\d+)?) DEEP)?$")
ROUNDED = 6e-4  # mm: what a text of three decimals can be away from the part


def said(size):
    """(count, sign, value, depth) of a text on the sheet."""
    m = NUMBER.match(size["text"] or "")
    if not m or size["status"] not in ("ok", "overridden"):
        raise LeftOut("a size that did not come onto the sheet")
    return int(m[1] or 1), m[2] or "", float(m[3]), float(m[4]) if m[4] else None


def overlap(a, b):
    """Do two texts lie on top of each other? Boxes along the paper's sides are enough: texts lie flat or upright."""
    return all(min(max(p[i] for p in a), max(p[i] for p in b)) - max(min(p[i] for p in a), min(p[i] for p in b)) > 1 for i in (0, 1))


def fixes(needs, sheet):
    """Why the sizes do not fix the part, as a list; empty when they do."""
    gaps = list(needs.shape.gaps.found)
    if not gaps:
        try:
            check(needs, sheet)
        except LeftOut as why:
            gaps.append(str(why))
    return gaps


def check(needs, sheet):
    """LeftOut when a place or radius of the part does not follow from the texts, or follows wrongly."""
    sizes = sheet["sizes"]
    radii = {}
    for size in sizes:
        count, sign, value, depth = said(size)
        size["_said"] = (count, sign, value, depth)
        if sign:
            radii.setdefault(size["round_key"], []).append((value / (2 if sign == "Ø" else 1), depth, count))
    seen, spoken = {}, speakers(needs.rounds)
    for r in needs.rounds:
        r = next((o for o in spoken if r is not o and same_circle(r, o)), r) if all(r is not o for o in spoken) else r
        got = radii.get(key(r))
        if not got or abs(got[0][0] - r.radius) > ROUNDED + 1e-3:
            raise LeftOut("a radius without a size")
    for r in spoken:
        seen[key(r)] = seen.get(key(r), 0) + 1
    for rim, _ in needs.rims:  # the ends of a cone: each is the edge of a sized round, or has a size of its own
        if any(r.axis == rim.axis and abs(r.radius - rim.radius) < 2e-3 and set(r.edges) & set(rim.edges) for r in needs.rounds):
            continue
        got = radii.get(key(rim))
        if not got or abs(got[0][0] - rim.radius) > ROUNDED + 1e-3:
            raise LeftOut("a radius without a size")
        seen[key(rim)] = seen.get(key(rim), 0) + 1
    if not sheet["turned"]:
        for k, n in seen.items():
            if sum(count for _, _, count in radii[k]) != n:
                raise LeftOut("a count on the sheet that is not the part's")
    for axis in range(3):
        places = needs.places[axis].at
        steps = []
        for size in sizes:
            if size["kind"] == "length" and size["axis"] == axis and not size.get("extra"):  # one for reference holds nothing
                a, b = size["places"]
                steps.append((a, b, size["_said"][2] * (1 if places[b] > places[a] else -1)))
        for a, m, p, r, sign in needs.ties:
            if a == axis:
                r = next(o for o in spoken if r is o or same_circle(r, o))
                steps.append((p, m, sign * radii[key(r)][0][0]))
        for r in needs.rounds:
            if r.axis == axis and r.depth is not None:
                depth = radii[key(r)][0][1]
                if depth is not None:
                    low, high = (next((i for i, v in enumerate(places) if abs(v - z) < SAME_VIEW), None) for z in (r.low, r.high))
                    if low is not None and high is not None:
                        steps.append((low, high, depth))
        at = {0: 0.0} if places else {}
        grown = True
        while grown:
            grown = False
            for a, b, step in steps:
                if a in at and b not in at:
                    at[b], grown = at[a] + step, True
                elif b in at and a not in at:
                    at[a], grown = at[b] - step, True
        if len(at) < len(places):
            raise LeftOut("a place without a size")
        if any(abs(at[i] - (v - places[0])) > 4 * ROUNDED + 1e-3 for i, v in enumerate(places)):
            raise LeftOut("sizes that do not add up to the part")
    boxes = [s["box"] for s in sizes if s["box"]]
    if len(boxes) < len(sizes):
        raise LeftOut("a size that did not come onto the sheet")
    if any(overlap(a, b) for i, a in enumerate(boxes) for b in boxes[:i]):
        raise LeftOut("numbers on top of each other")


def same_circle(r, o):
    """Is r on paper the same circle as o, and all said about it by the size of o? Two holes that lie behind each other
    are one circle when both go through; a piece of a round says nothing that the whole does not."""
    return (r.axis == o.axis and abs(r.radius - o.radius) < SAME_VIEW and all(a is None or abs(a - b) < SAME_VIEW for a, b in zip(r.centre, o.centre))
            and r.depth is None and o.depth is None and (key(r) == key(o) or not r.full))


def speakers(rounds):
    """The rounds that need a size of their own: of those that are one circle on paper only the first."""
    out = []
    for r in sorted(rounds, key=lambda r: not r.full):
        if not any(same_circle(r, o) for o in out):
            out.append(r)
    return out


def key(r):
    """What makes two rounds alike on paper."""
    even = lambda v: round(v + 1e-6, 3)  # half of 9.525 is 4.7625: noise must not round it to two numbers
    return (r.axis, even(2 * r.radius), bool(r.hollow), r.full, even(r.depth or 0), bool(r.through))
