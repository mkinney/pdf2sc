"""Draws a plan (plan.py) as a sheet with solidcraft-cli and writes its PDF (#8): scale and paper by the size of the
part, sizes in rows beside their view, callouts in a column. Returns every size that was set, with its text, its place
and what it measures. The scales and the distances of the rows are choices of ours. The look is the usual one, or another of
sheet_look.py (#554). Original code."""

from cad import CadError, Late, run
from fixed import key, overlap, said
from look_sets import command, replies
from shape import LeftOut, VIEWS
from sheet_look import NAMED, Look

SCALES = [(20, 1), (10, 1), (5, 1), (2, 1), (1, 1), (1, 2), (1, 5), (1, 10), (1, 20), (1, 50), (1, 100), (1, 200), (1, 500)]
PAPERS = [("iso-a3-part", 420, 297), ("iso-a2-part", 594, 420), ("iso-a1-part", 841, 594)]
EDGE = (22, 12)  # the border: left, and the other sides
TITLE = 78  # the height kept free for the title block and the line above it
FIRST, ROW, LETTER = 11.0, 8.0, 2.6  # mm: first row, next rows, width of a letter of 3.5 mm
CALL = 9.0  # mm from one callout to the next
TIGHT = 15.0  # a shorter dimension line has its number beside it
MOST_ROWS = 14
MARK = 12.0  # mm: how far the line of a section goes beyond the view, so that its thick ends stand free
SMALLEST = 1.2  # mm on paper: anything smaller cannot be read
DENSITY = 2.7  # g/cm3: only so that the title block has a weight that belongs to the volume


USUAL = Look().on(False)
OTHER = {"above": "below", "below": "above", "left": "right", "right": "left"}


def rows_of(sizes, scale, look):
    """Puts dimension lines side by side into rows, the shortest next to the view."""
    rows = []
    for size in sorted(sizes, key=lambda s: s["reach"][1] - s["reach"][0]):
        low, high = (v * scale for v in size["reach"])
        size["short"] = high - low < TIGHT
        if size["short"]:
            high += LETTER * len(look.text(size)) + 6
        else:
            extra = max(0, LETTER * len(look.text(size)) + 4 - (high - low)) / 2
            low, high = low - extra, high + extra
        # The outer sizes stay outside: a row is used again only by one that lies beside all of its lines.
        row = next((i for i, taken in enumerate(rows) if all(high < a + 0.1 or low > b - 0.1 for a, b in taken)), None)
        if row is None:
            rows.append([])
            row = len(rows) - 1
        rows[row].append((low, high))
        size["span"] = (low, high)
        size["row"] = row
    return len(rows)


class Layout:
    """Where the views and the rows of sizes stand on the paper at one scale."""

    def __init__(self, plan, scale, paper, look):
        self.plan, self.scale, self.look = plan, scale, look
        self.box = {}
        margins = {}
        lows, highs = plan.shape.box
        for view in plan.views:
            (ra, rs), (ua, us), _ = VIEWS[view]
            u, v = sorted((lows[ra] * rs, highs[ra] * rs)), sorted((lows[ua] * us, highs[ua] * us))
            self.box[view] = (*u, *v)
            across = [s for s in plan.lengths if s["view"] == view and s["across"]]
            upright = [s for s in plan.lengths if s["view"] == view and not s["across"]]
            sides = [s for s in plan.rounds if s["view"] == view and s["side"]]
            calls = [s for s in plan.rounds if s["view"] == view and not s["side"]]
            n, m = rows_of(across, scale, look), rows_of(upright, scale, look)
            for s in sides:
                s["row"] = 0
            down = FIRST + ROW * look.high * n if n else 6
            right = 14 + LETTER * max(len(look.text(s)) for s in calls) if calls else 6
            right = max(right, 8 + 16 * look.side * len(sides)) if sides else right
            margins[view] = {"left": FIRST + ROW * look.high * look.side * m if m else 6, "right": right, "down": 6 if self.is_up(view) else down, "up": down if self.is_up(view) else 10}
            room = margins[view]
            for list_, ends, near, far in ((across, (u[0], u[1]), "left", "right"), (upright, (v[0], v[1]), "down", "up")):
                for s in list_:  # the middle of a large arc can lie beside the part, and a short size has its number there
                    room[near] = max(room[near], ends[0] * scale - s["span"][0] + 2)
                    room[far] = max(room[far], s["span"][1] - ends[1] * scale + 2)
            column = (CALL * look.high * len(calls) - (v[1] - v[0]) * scale) / 2
            room.update(up=max(room["up"], column), down=max(room["down"], column))
            if plan.cut and view == "left":
                margins[view].update(up=MARK + 6, down=MARK + 6)
            self.crowded = max(n, m) > MOST_ROWS
            if self.crowded:
                return
        size = lambda view: ((self.box[view][1] - self.box[view][0]) * scale, (self.box[view][3] - self.box[view][2]) * scale)
        columns, lines = [["left"], ["front", "above", "below"], ["right"]], [["below"], ["left", "front", "right"], ["above"]]
        if look.first:
            columns, lines = columns[::-1], lines[::-1]
        self.centre = {view: [0.0, 0.0] for view in plan.views}
        ends = []
        for k, (groups, near, far) in enumerate(((columns, "left", "right"), (lines, "down", "up"))):
            at = 0.0
            for group in groups:
                here = [v for v in group if v in plan.views]
                if not here:
                    continue
                before = max(size(v)[k] / 2 + margins[v][near] for v in here)
                after = max(size(v)[k] / 2 + margins[v][far] for v in here)
                for v in here:
                    self.centre[v][k] = at + before
                at += before + after
            ends.append(at)
        wide, high = paper[1] - EDGE[0] - EDGE[1], paper[2] - TITLE - EDGE[1]
        self.fits = ends[0] <= wide and ends[1] <= high
        for c in self.centre.values():
            c[0] += EDGE[0] + max(0, (wide - ends[0]) / 2)
            c[1] += TITLE + max(0, (high - ends[1]) / 2)

    def is_up(self, view):
        """Do its sizes stand above it, away from the front view?"""
        return view == ("below" if self.look.first else "above")

    def on_paper(self, view, u, v):
        a, b, c, d = self.box[view]
        return [self.centre[view][0] + (u - (a + b) / 2) * self.scale, self.centre[view][1] + (v - (c + d) / 2) * self.scale]


def reaches(plan):
    for s in plan.lengths:
        (ra, rs), (ua, us), _ = VIEWS[s["view"]]
        sign = rs if s["across"] else us
        at = plan.needs.places[s["axis"]].at
        s["reach"] = sorted((at[s["from"]] * sign, at[s["to"]] * sign))


def beside(plan, s):
    """How far a size reaches beyond the part."""
    axis, sign = VIEWS[s["view"]][0 if s["across"] else 1]
    low, high = sorted((plan.shape.box[0][axis] * sign, plan.shape.box[1][axis] * sign))
    return max(low - s["reach"][0], s["reach"][1] - high)


class Bad(Exception):
    """These sizes cannot stand on the sheet: (sizes, why)."""


def arrange(plan, look):
    """The largest preferred scale on the smallest paper that shows the part well, or Bad."""
    if not plan.lengths + plan.rounds:
        raise LeftOut("no size that a view can carry")
    reaches(plan)
    lows, highs = plan.shape.box
    longest = max(b - a for a, b in zip(lows, highs))
    far = [s for s in plan.lengths if beside(plan, s) > longest]
    if far:
        raise Bad(far, "a middle far off the part")
    sizes = [s["value"] for s in plan.lengths + plan.rounds]
    fallback, crowded = None, None
    for paper in look.papers or PAPERS:
        for of, to in SCALES:
            layout = Layout(plan, of / to, paper, look)
            crowded = layout if layout.crowded else crowded
            if layout.crowded or not layout.fits:
                continue
            layout.name, layout.paper = f"{of}:{to}", paper
            if min(sizes) * of / to >= SMALLEST and longest * of / to >= 40:
                return layout
            fallback = fallback or layout
            break
    if fallback and min(sizes) * fallback.scale >= SMALLEST:
        return fallback
    if fallback:
        raise Bad([s for s in plan.lengths + plan.rounds if s["value"] * fallback.scale < SMALLEST], "a detail too small for the paper")
    if not crowded:
        raise LeftOut("too large for the paper")
    rows = {}
    for s in plan.lengths:
        rows.setdefault((s["view"], s["across"]), []).append(s)
    full = max(rows.values(), key=lambda list_: max(s.get("row", 0) for s in list_)) if rows else plan.rounds
    raise Bad(sorted(full, key=lambda s: s["value"])[:max(1, len(full) // 5)], "too many sizes for one side of a view")


def draw(plan, title, design, pdf, look=USUAL):
    """Draws the sheet. A size that cannot stand on it leaves the part out; when gaps are allowed, only the size goes."""
    while True:
        try:
            return draw_all(plan, title, design, pdf, look)
        except Bad as bad:
            sizes, why = bad.args
            plan.miss(why)
            plan.without(sizes)


def draw_all(plan, title, design, pdf, look):
    """Draws the sheet, saves it as `design` and `pdf`. Returns the sizes that were set and what the check found."""
    layout = arrange(plan, look)
    shape = plan.shape
    direction = lambda axis, sign: [sign * c for c in shape.frame[axis]]
    camera = lambda view: {"direction": direction(VIEWS[view][2][0], -VIEWS[view][2][1]), "up": direction(*VIEWS[view][1])}
    style = "visible" if plan.spin else "visible_hidden"
    first = "left" if plan.cut else "front"
    angle = "first" if look.first else "third"
    cells = {"title": title, "identification_number": title, "mass": f"{shape.volume * DENSITY / 1e6:.4g} kg", "material": f"{DENSITY} g/cm³",
             "general_tolerances": f"All sizes in {NAMED[look.unit]}. {angle.capitalize()}-angle projection."}
    template = PAPERS[0][0] if look.papers else layout.paper[0]
    made = run([
        ("drawing.create", {"name": "Drawing", "template": template, "units": look.unit, "projection": angle, "reply": "short", **look.create}),
        *([("drawing.set", look.drawing)] if look.drawing else []),
        *([("drawing.sheet.set", {"sheet": "Sheet 1", "size": {"custom": {"sides_mm": list(layout.paper[1:])}}})] if look.papers else []),
        # The block of 180 x 61 mm that TITLE keeps free. A new drawing has a smaller one since SolidCraft 0.75.0, with fewer cells.
        ("drawing.sheet.set", {"sheet": "Sheet 1", "title_block": look.block or None}),
        ("drawing.sheet.set", {"sheet": "Sheet 1", "scale": layout.name, **look.sheet, **({"title_block_overrides": cells} if look.block else {})}),
        ("drawing.view.base", {"sheet": "Sheet 1", "view": camera(first), "position_mm": layout.centre[first], "visual_style": style}),
    ], start=shape.path, save=design)
    drawing, views = made[0]["id"], {first: made[-1]["view"]}
    steps, names = [("drawing.open", {"drawing": drawing})], [None]
    if plan.cut:
        lows, highs = shape.box
        middle = [(a + b) / 2 for a, b in zip(lows, highs)]
        reach = (highs[1] - lows[1]) / 2 + MARK / layout.scale
        line = [[middle[2], middle[1] - reach], [middle[2], middle[1] + reach]]
        steps.append(("drawing.view.section", {"parent": views[first], "line": {"kind": "full", "points": line, "arrows": "left"}, "place": {"at": layout.centre["front"]}}))
        names.append("front")
    for view in plan.views:
        if view not in (first, "front"):
            if plan.cut:
                steps.append(("drawing.view.base", {"sheet": "Sheet 1", "view": camera(view), "position_mm": layout.centre[view], "visual_style": style}))
            else:
                steps.append(("drawing.view.projected", {"parent": views["front"], "side": OTHER[view] if look.first else view, "place": {"aligned": layout.centre[view][0 if view in ("left", "right") else 1]}}))
            names.append(view)
    made = run(steps, start=design, save=design)
    views.update({name: reply["view"] for name, reply in zip(names, made) if name})
    steps = [("drawing.open", {"drawing": drawing})]
    steps += [("drawing.auto_center_mark.set", {"view": v, "enabled": True}) for v in views.values()]
    ahead = len(steps)
    sizes = plan.lengths + plan.rounds
    # A set is one command for several sizes: it stands where the first of them does.
    each = [s for s in sizes if s.get("set", {}).get("members", [s])[0] is s]
    steps += [("drawing.dimension.add", {"view": views[s["view"]], **dimension(layout, s, sizes)}) for s in each]
    steps += [("drawing.check", {}), ("drawing.scene", {"sheet": "Sheet 1"}),
              ("drawing.export", {"sheet": "Sheet 1", "format": "pdf", "path": str(pdf), "stamp": False, **look.export})]
    try:
        made = run(steps, start=design, save=design)
    except Late:
        raise
    except CadError as error:
        if error.step is None or not 0 <= error.step - ahead < len(each):
            raise
        refused = each[error.step - ahead]
        if refused.get("others"):  # some files hold one edge of a round as a free curve, and the next one as a circle
            refused["edge"] = refused["others"].pop(0)
            return draw_all(plan, title, design, pdf, look)
        if plan.shape.gaps.strict:
            raise
        raise Bad([refused], "a size that SolidCraft refuses") from error
    said_by = {id(m): r for s, reply in zip(each, made[ahead:]) for m, r in (zip(s["set"]["members"], replies(s["set"], reply)) if "set" in s else [(s, reply)])}
    out = [placed(s, said_by[id(s)], layout) for s in sizes]
    lost = [s for s, o in zip(sizes, out) if o is None]
    if lost:
        raise Bad(lost, "a size that did not come onto the sheet with its two arrows")
    if not plan.shape.gaps.strict:
        on_top = [s for i, s in enumerate(sizes) if out[i]["box"] and any(out[k]["box"] and overlap(out[i]["box"], out[k]["box"]) for k in range(i))]
        if on_top:
            raise Bad(on_top, "numbers on top of each other")
    return {"sizes": out, "slip": max(o["slip"] for o in out), "turned": plan.spin, "scale": layout.name, "paper": layout.paper[1:], "views": plan.views, "check": made[-3]["findings"], "bounds": [o for o in made[-2]["objects"] if o["kind"] in ("dimension", "view")]}


def dimension(layout, s, sizes):
    """What drawing.dimension.add takes for this size."""
    body, back = layout.plan.shape.body, layout.plan.shape.frame
    a, b, c, d = layout.box[s["view"]]
    look = layout.look
    out = look.more(s)
    grip = lambda p: {"centre": {"body": body, "index": p["edge"]}} if p["kind"] == "centre" else {"point": [sum(back[k][i] * p["point"][k] for k in range(3)) for i in range(3)]}
    if "set" in s:
        out = {k: v for k, v in out.items() if k not in ("decimals", "role")}  # a set takes no box
        return {**out, **command(layout, s["set"], grip, FIRST, ROW * look.high), **({} if look.fraction else {"decimals": max(look.decimals(m["value"]) for m in s["set"]["members"])})}
    if s["kind"] == "length":
        up = layout.is_up(s["view"]) and s["across"]
        side = max if up else min
        chosen = [side((p for p in list_ if p["hidden"] == list_[0]["hidden"]), key=lambda p: p["other"]) for list_ in s["picks"]]
        if all(p["kind"] == "face" for p in chosen):
            out["kind"] = {"faces": {k: {"body": body, "index": p["face"]} for k, p in zip("ab", chosen)}}
        else:
            out["kind"] = {"linear": {"a": grip(chosen[0]), "b": grip(chosen[1]), "direction": "horizontal" if s["across"] else "vertical"}}
        away = FIRST + ROW * look.high * (1 if s["across"] else look.side) * s["row"]
        low, high = s["reach"]
        middle = [(low + high) / 2, (d if up else c)] if s["across"] else [a, (low + high) / 2]
        x, y = layout.on_paper(s["view"], *middle)
        x, y = (x, y + away if up else y - away) if s["across"] else (x - away, y)
        if s["short"]:
            step = (high - low) * layout.scale / 2 + 4 + LETTER * len(look.text(s)) / 2
            x, y = (x + step, y) if s["across"] else (x, y + step)
        out["text_to_mm"] = [x, y]
        return out
    if s["side"]:
        mine = [t for t in sizes if t.get("side") and t["view"] == s["view"]]
        out["kind"] = {"cylinder": {"face": {"body": body, "index": s["face"]}}}
        mine.sort(key=lambda t: t["value"])
        x, y = layout.on_paper(s["view"], b, (c + d) / 2)
        out["line_through_mm"] = [x + (12 + 16 * [t is s for t in mine].index(True)) * look.side, y]
        return out
    out["kind"] = {"radial": {"edge": {"body": body, "index": s["edge"]}, "diameter": s["kind"] == "diameter"}}
    mine = sorted((t for t in sizes if t["view"] == s["view"] and "spots" in t), key=lambda t: t["spot"]["centre"][1])
    k = [t is s for t in mine].index(True)
    x, _ = layout.on_paper(s["view"], b, d)
    middle = layout.on_paper(s["view"], b, (c + d) / 2)[1]
    out["text_to_mm"] = [x + 12 + LETTER * len(look.text(s)) / 2, middle + CALL * look.high * (k - (len(mine) - 1) / 2)]
    out["override_text"] = look.typed(s)
    return out


def placed(s, reply, layout):
    """One size that was set, as the comparison needs it. Places in points from the upper left corner of the page."""
    high = layout.paper[2]
    page = lambda p: [round(p[0] * 72 / 25.4, 3), round((high - p[1]) * 72 / 25.4, 3)]
    drawn = reply.get("layout") or {}
    boxes = drawn.get("text_boxes") or []
    # SolidCraft writes ⌀ since 0.73.0, before that Ø. The page reads both as Ø (web/page/read-words.js), and so it is here.
    out = {"view": s["view"], "kind": s["kind"], "count": s["count"], "words": s["words"],
           "text": layout.look.plain(reply.get("text")), "printed": reply.get("text"), "says": reply.get("value"), "status": reply.get("status"), "hidden": s.get("hidden", False), "extra": s.get("extra", False),
           "at": page([sum(p[i] for p in boxes[0]) / 4 for i in (0, 1)]) if boxes else None,
           "box": [page(p) for p in boxes[0]] if boxes else None, "round_key": key(s["round"]) if "round" in s else None,
           "tips": [page(a["tip"]) for a in drawn.get("arrows", [])]}
    # What counts is the number that stands on the sheet: 29.5275 is 29.528 there, and 29.527 for Python's round().
    try:
        _, _, out["value"], out["depth"] = said(out)
    except LeftOut:
        if layout.plan.shape.gaps.strict:
            raise
        return None
    out["slip"] = max(abs(out["value"] - s["value"]), abs((out["depth"] or 0) - (s["depth"] or 0)))
    if "spots" not in s and "set" not in s and len(out["tips"]) != 2 and layout.look.sheet.get("terminator") != "none":
        return None
    wide, tall = (v * 72 / 25.4 for v in layout.paper[1:])
    if not all(0 <= x <= wide and 0 <= y <= tall for x, y in out["tips"] + (out["box"] or [])):
        return None
    if "spots" in s:
        out["circles"] = [[*page(layout.on_paper(s["view"], *x["centre"])), round(x["radius"] * layout.scale * 72 / 25.4, 3)] for x in s["spots"]]
    if s["kind"] == "length":
        out.update(axis=s["axis"], places=[s["from"], s["to"]])
    return out
