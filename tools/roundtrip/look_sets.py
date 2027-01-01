"""Lengths that stand together (#554): a chain, sizes from a base line, distances from a zero; and one more size in brackets. Takes the lengths that
plan.py chose, view by view, and says the same places in another way: what hangs together there hangs together here. Original code."""

from shape import LeftOut, VIEWS

LEAST = {"chain": 3, "baseline": 3, "ordinate": 2}  # places: with fewer SolidCraft makes no such set


def together(lengths):
    """The lengths of one view and direction in groups: each shares a place with another one of its group."""
    groups = []
    for s in lengths:
        ends = {s["from"], s["to"]}
        mine = [g for g in groups if ends & g[0]]
        groups = [g for g in groups if all(g is not m for m in mine)]
        groups.append((ends.union(*(m[0] for m in mine)), [*(x for m in mine for x in m[1]), s]))
    return groups


def points(plan, view, axis, places, up):
    """{place: what a set takes hold of there}, a corner or a middle; None when one of them has neither."""
    found, out = plan.picks(view, axis), {}
    for k in places:
        some = [p for p in found.get(k, []) if p["kind"] != "face"]
        if not some:
            return None
        out[k] = (max if up else min)((p for p in some if p["hidden"] == some[0]["hidden"]), key=lambda p: p["other"])
    return out


def sets_of(plan, kind):
    """[(the lengths of the plan that it takes the place of, the set)]. A set has the places in the order in which its numbers come."""
    out = []
    for view in VIEWS:
        for across in (True, False):
            some = [s for s in plan.lengths if s["view"] == view and s["across"] == across]
            for places, mine in together(some):
                axis = mine[0]["axis"]
                held = points(plan, view, axis, places, view == "above" and across) if len(places) >= LEAST[kind] else None
                if held is None:
                    continue
                at, sign = plan.needs.places[axis].at, VIEWS[view][0 if across else 1][1]
                order = sorted(places, key=lambda k: at[k] * sign)  # from the left or from below: SolidCraft writes what is before its zero with a minus
                pairs = list(zip(order, order[1:])) if kind == "chain" else [(order[0], k) for k in order[1:]]
                out.append((mine, {"kind": kind, "view": view, "across": across, "axis": axis, "order": order, "held": held,
                                   "members": [{**mine[0], "from": a, "to": b, "value": abs(at[b] - at[a]), "hidden": held[a]["hidden"] or held[b]["hidden"]} for a, b in pairs]}))
    return out


def regroup(plan, kind):
    """Puts the sets into the plan, or LeftOut when it has no room for one. The lengths that no set takes stay as they are."""
    plan.sets = sets_of(plan, kind)
    if not plan.sets:
        raise LeftOut(f"no {kind} on this part: no view has enough sizes in one direction")
    taken = [s for mine, _ in plan.sets for s in mine]
    plan.sets = [one for _, one in plan.sets]
    plan.lengths = [s for s in plan.lengths if all(s is not t for t in taken)]
    for one in plan.sets:
        reach = [plan.needs.places[one["axis"]].at[k] for k in one["order"]]
        for m in one["members"]:
            m["set"] = one
        one["whole"] = {"low": min(reach), "high": max(reach)}
        plan.lengths += one["members"]


def one_more(plan):
    """A size in brackets that says nothing new: between two places of a view that have their numbers already."""
    there = {(s["axis"], frozenset((s["from"], s["to"]))) for s in plan.lengths}
    for view in plan.views:
        for side in (0, 1):
            axis = VIEWS[view][side][0]
            if plan.spin and (view != "front" or side):
                continue
            picks, at = plan.picks(view, axis), plan.needs.places[axis].at
            some = sorted((k for k in plan.known[axis] if k in picks), key=at.__getitem__)
            for a, b in [(a, b) for i, a in enumerate(some) for b in some[i + 1:]]:
                held = plan._pair(picks[a], picks[b])
                if held and not held[0] and (axis, frozenset((a, b))) not in there:
                    plan.lengths.append({"view": view, "kind": "length", "across": side == 0, "axis": axis, "from": a, "to": b, "picks": held[1],
                                         "value": abs(at[b] - at[a]), "hidden": False, "count": 1, "words": None, "depth": None, "extra": True})
                    return
    raise LeftOut("no place for one more size")


def command(layout, one, grips, first, row):
    """What drawing.dimension.add takes for a set. `grips`: how a pick is given; `first`, `row`: mm from the view to the first line, and between lines."""
    view, across = one["view"], one["across"]
    a, b, c, d = layout.box[view]
    up = layout.is_up(view) and across
    low, high = sorted(one["whole"][k] * VIEWS[view][0 if across else 1][1] for k in ("low", "high"))
    x, y = layout.on_paper(view, *([(low + high) / 2, d if up else c] if across else [a, (low + high) / 2]))
    away = first + row * min(m["row"] for m in one["members"])
    held = [grips(one["held"][k]) for k in one["order"]]
    kind = {"points": held} if one["kind"] == "chain" else {"origin": held[0], "targets": held[1:]}
    return {"kind": {one["kind"]: {**kind, "direction": "horizontal" if across else "vertical"}},
            "line_through_mm": [x, y + away if up else y - away] if across else [x - away, y]}


def replies(one, reply):
    """The reply for a set as one reply for each of its numbers."""
    drawn = reply.get("layout") or {}
    boxes, members = drawn.get("text_boxes") or [], reply.get("members") or []
    if len(members) != len(one["members"]) or len(boxes) < len(members):
        return [{"status": reply.get("status"), "text": None} for _ in one["members"]]
    boxes = boxes[-len(members):]  # a zero edge has the box of its 0 first
    return [{"status": reply["status"], "text": m["text"], "value": m["value"], "layout": {"text_boxes": [b], "arrows": []}} for m, b in zip(members, boxes)]
