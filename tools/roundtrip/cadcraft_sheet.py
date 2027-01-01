"""Draws a plan (plan.py) as a sheet with CADCraft (#566), an outside program (Apache-2.0) that runs in a closed box and gets a script of ours with
numbers only. Where the views and the rows of sizes stand is the work of sheet.py. The lines of a view are drawn here one by one, in the true size
of the part; CADCraft makes the dimensions, their texts and the PDF. Original code; the commands are those that CADCraft v0.22.1 prints itself."""

import json
import math
import subprocess

from cad import CadError, left
from cadcraft_dxf import sizes as read_sizes
from cadcraft_look import FONTS
from fixed import key, said
from shape import LeftOut, VIEWS
from sheet import CALL, DENSITY, EDGE, FIRST, LETTER, ROW, Bad, arrange

PAPER = {420: "A3", 594: "A2", 841: "A1"}
LAYERS = {"VISIBLE": ("Continuous", 0.5, 7), "HIDDEN": ("HIDDEN", 0.25, 3), "CENTER": ("CENTER", 0.25, 1), "DIM": ("Continuous", 0.25, 5), "FRAME": ("Continuous", 0.35, 4)}
NEAR = 2e-3  # mm of the part: lines nearer than this are one line on the sheet


class Script:
    """The lines of a script. Each thing that is drawn gets the next handle, from 100 on, in hexadecimal digits: so a later command can name it."""

    def __init__(self):
        self.lines, self.drawn, self.handle = [], 0, {}

    def do(self, command, **params):
        self.lines.append(f"{command} {json.dumps(params, ensure_ascii=False)}")

    def draw(self, command, **params):
        self.do(command, **params)
        self.drawn += 1
        return f"{0x100 + self.drawn - 1:X}"


def lines_of(shape, view, box):
    """The lines of a view, each once: (layer, ("line", a, b) or ("arc", centre, radius, start, sweep)). A hidden one under a seen one is left out, and so is
    the line where a round runs smoothly into a flat face, but not at the outside of the view: there it is the outline. `box`: (left, right, below, above)."""
    seen, hidden, rounds = [], [], {}
    for item in shape.views[view]:
        if item["tangent"] and not ("line" in item and any(all(abs(p[k // 2] - box[k]) < NEAR for p in item["line"]) for k in range(4))):
            continue
        if "line" in item:
            (seen if item["seen"] else hidden).append(item["line"])
        else:
            place = tuple(round(v / NEAR) for v in (*item["centre"], item["radius"]))
            rounds.setdefault(place, {}).setdefault(item["seen"], []).append(item)
    on = lambda p, a, b: abs(math.dist(a, p) + math.dist(p, b) - math.dist(a, b)) < NEAR / 10
    out, kept = [], []
    for layer, some in (("VISIBLE", seen), ("HIDDEN", hidden)):
        for a, b in sorted(some, key=lambda s: -math.dist(*s)):
            if math.dist(a, b) > NEAR and not any(on(a, *k) and on(b, *k) for k in kept):
                kept.append((a, b))
                out.append((layer, ("line", a, b)))
    for by_sight in rounds.values():
        arcs = by_sight.get(True) or by_sight[False]
        layer = "VISIBLE" if True in by_sight else "HIDDEN"
        if sum(abs(a["sweep"]) for a in arcs) > 2 * math.pi - 0.01:
            arcs = [{**arcs[0], "start": 0.0, "sweep": 2 * math.pi}]
        different = {(round(min(a["start"], a["start"] + a["sweep"]), 4), round(abs(a["sweep"]), 4)): a for a in arcs}
        out += [(layer, ("arc", a["centre"], a["radius"], a["start"], a["sweep"])) for a in different.values()]
    return out


class Drawing:
    """One sheet. `k`: millimetres on the paper for one unit of the model."""

    def __init__(self, plan, title, look):
        self.plan, self.look, self.title = plan, look, title
        self.layout = arrange(plan, look)
        self.k = self.layout.scale * look.scale
        self.script, self.circles, self.calls = Script(), {}, []
        self.sizes = []  # in the order of the dimensions on the sheet, then those with a leader
        self._styles()
        for view in plan.views:
            self._view(view)
        self.script.do("layer.current", name="DIM")
        for s in sorted(plan.lengths, key=lambda s: plan.views.index(s["view"])):
            self._length(s)
        for s in plan.rounds:
            self._side(s) if s["side"] else self._call(s)
        for s in self.calls:
            self._leader(s)
        self.sizes += self.calls

    def at(self, view, u, v):
        """A point of a view in the units of the model, which is the paper made larger: 1:1 for the sizes."""
        return self.back(self.layout.on_paper(view, u, v))

    def back(self, paper):
        return [round(c / self.k, 9) for c in paper]

    def _styles(self):
        do, look = self.script.do, self.look
        do("linetype", load="*")
        do("ltscale", scale=round(0.35 / (self.k if look.fitted else 1), 9))  # in a layout the dashes are counted in millimetres of the paper
        for name, (line, width, colour) in LAYERS.items():
            do("layer.new", name=name, linetype=line, lineweight=0.25 if look.pen == "one-pen" else width, color=colour if look.pen == "colour" else 7)
        do("style", name="NOTES", font=FONTS[look.font][0], current=True)
        do("dimstyle", name="LOOK", current=True, **look.style(1 / self.k))

    def _view(self, view):
        draw, now = self.script.draw, None
        for layer, what in lines_of(self.plan.shape, view, self.layout.box[view]):
            if layer != now:
                self.script.do("layer.current", name=layer)
                now = layer
            if what[0] == "line":
                draw("line", points=[self.at(view, *what[1]), self.at(view, *what[2])])
                continue
            _, centre, radius, start, sweep = what
            middle, size = self.at(view, *centre), round(radius / self.look.scale, 9)
            if abs(sweep) > 2 * math.pi - 0.01:
                handle = draw("circle", center=middle, radius=size)
            else:
                low, high = sorted((start, start + sweep))
                handle = draw("arc", center=middle, radius=size, start=round(math.degrees(low), 6), end=round(math.degrees(high), 6))
            self.circles.setdefault(view, []).append((centre, radius, start, sweep, handle))
        self.script.do("layer.current", name="CENTER")
        for a, b in self._middles(view):
            draw("line", points=[self.at(view, *a), self.at(view, *b)])

    def _middles(self, view):
        """Centre lines: a cross in each round, a line along each hole that is seen from its side."""
        (ra, rs), (ua, us), (eye, _) = VIEWS[view]
        beyond, out = 3 / self.layout.scale, {}
        for r in self.plan.needs.rounds:
            if r.sweep < 3.1:
                continue
            if r.axis == eye:
                u, v, far = r.centre[ra] * rs, r.centre[ua] * us, r.radius + beyond
                for a, b in (((u - far, v), (u + far, v)), ((u, v - far), (u, v + far))):
                    line = tuple(round(c, 3) for c in (u, v, a[0] == b[0]))
                    out[line] = max(out.get(line, (0, None)), (far, (a, b)))
            elif r.full:
                across = r.axis == ra
                level, sign = (r.centre[ua] * us, rs) if across else (r.centre[ra] * rs, us)
                low, high = sorted((r.low * sign, r.high * sign))
                line = ("along", across, round(level, 3))
                _, old = out.get(line, (0, None))
                if old:
                    k = 0 if across else 1
                    low, high = min(low, old[0][k] + beyond), max(high, old[1][k] - beyond)
                ends = (low - beyond, high + beyond)
                out[line] = (1, tuple((e, level) if across else (level, e) for e in ends))
        return [line for _, line in out.values()]

    # --- sizes

    def _length(self, s):
        """As `dimension` of sheet.py does it. From the left or from below: beside a short size CADCraft puts the number behind the second point."""
        layout, view = self.layout, s["view"]
        a, _, c, d = layout.box[view]
        up = layout.is_up(view) and s["across"]
        side = max if up else min
        held = [side((p for p in some if p["hidden"] == some[0]["hidden"]), key=lambda p: p["other"]) for some in s["picks"]]
        sign = VIEWS[view][0 if s["across"] else 1][1]
        places = [self.plan.needs.places[s["axis"]].at[p] * sign for p in (s["from"], s["to"])]
        points = sorted((((x, p["other"]) if s["across"] else (p["other"], x)) for x, p in zip(places, held)), key=lambda p: p[0 if s["across"] else 1])
        step, middle = ROW * self.look.high * (1 if s["across"] else self.look.side), sum(places) / 2
        half = 0.5 if self.look.in_line and self.look.side > 1 and not s["across"] else 0  # a level text in the line needs room on both sides of it
        away = FIRST + step * (s["row"] + half)
        x, y = layout.on_paper(view, *((middle, d if up else c) if s["across"] else (a, middle)))
        line = (x, y + away if up else y - away) if s["across"] else (x - away, y)
        self.script.draw("dimlinear", p1=self.at(view, *points[0]), p2=self.at(view, *points[1]), at=self.back(line), rotation=0 if s["across"] else 90)
        self.sizes.append(s)

    def _side(self, s):
        """The diameter of a turned part, at its side."""
        r, view = s["round"], s["view"]
        mine = sorted((t for t in self.plan.rounds if t["side"] and t["view"] == view), key=lambda t: t["value"])
        _, b, c, d = self.layout.box[view]
        x, y = self.layout.on_paper(view, b, (c + d) / 2)
        line = (x + (12 + 16 * [t is s for t in mine].index(True)) * self.look.side, y)
        ends = [self.at(view, r.high, r.centre[1] + way * r.radius) for way in (-1, 1)]
        self.script.draw("dimlinear", p1=ends[0], p2=ends[1], at=self.back(line), rotation=90, text="%%c<>")
        self.sizes.append(s)

    def _spot(self, s):
        """(the middle of the round that the text points at, its radius, where the text stands on the paper)"""
        layout, view = self.layout, s["view"]
        _, b, c, d = layout.box[view]
        mine = sorted((t for t in self.plan.rounds if t["view"] == view and "spots" in t), key=lambda t: t["spot"]["centre"][1])
        x, y = layout.on_paper(view, b, (c + d) / 2)
        y += CALL * (1.7 if self.look.turn == "along" else self.look.high) * ([t is s for t in mine].index(True) - (len(mine) - 1) / 2)
        return s["spot"]["centre"], s["spot"]["radius"], (x + 12, y)

    def _call(self, s):
        if self.look.leader:
            self.calls.append(s)
            return
        centre, radius, (x, y) = self._spot(s)
        handle = next(h for c, r, *_, h in self.circles[s["view"]] if math.dist(c, centre) < NEAR and abs(r - radius) < NEAR)
        command = "dimdiameter" if s["kind"] == "diameter" else "dimradius"
        half = LETTER * len(self.look.text(s)) / 2
        self.script.do(command, handle=handle, at=self.back((x + half, y)))
        made = f"{0x100 + self.script.drawn:X}"
        self.script.drawn += 1
        sign = ("%%c" if s["kind"] == "diameter" else "R") if self.look.tolerance == "limits" else ""  # with limits CADCraft leaves its own sign out
        typed = self.look.typed(s).replace("{value}", f"{sign}<>")
        if typed != "<>":
            self.script.do("dimedit", handles=[made], mode="new", text=typed)
        self.sizes.append(s)

    def _leader(self, s):
        centre, radius, (x, y) = self._spot(s)
        mid = self.layout.on_paper(s["view"], *centre)
        turn = math.atan2(y - mid[1], x - mid[0])
        if s["kind"] == "radius":  # only a piece of the circle is there
            low, high = sorted((s["spot"]["start"], s["spot"]["start"] + s["spot"]["sweep"]))
            turn = min((low + (high - low) * k / 8 for k in range(1, 8)), key=lambda t: abs(math.remainder(t - turn, 2 * math.pi)))
        tip = [mid[0] + radius * self.layout.scale * math.cos(turn), mid[1] + radius * self.layout.scale * math.sin(turn)]
        text = f"{s['count']}{self.look.times}" if s["count"] > 1 else ""
        sign = "%%c" if s["kind"] == "diameter" else "R"
        text += sign + self.look.number(s["value"]) + (f" {s['words']}" if s["words"] else "") + (f" x {self.look.number(s['depth'])} DEEP" if s["depth"] else "")
        self.script.do("qleader", points=[self.back(tip), self.back((x - 4, y)), self.back((x, y))], text=text)

    # --- the page

    def page(self, pdf):
        """The frame, the title block and the page itself. `pdf`: the file of the layout, as the closed box sees it."""
        do, look, (_, wide, high) = self.script.do, self.look, self.layout.paper
        size = 1 / self.k if look.fitted else 1.0
        if not look.fitted:
            do("layout.new", name="SHEET", viewport=False)
            do("pagesetup", layout="SHEET", device="CADCraft PDF", paper=PAPER[wide], landscape=True, paperUnits="mm", margins=[0, 0, 0, 0], lineweights=True,
               plotStyleTable="None" if look.pen == "colour" else "monochrome.ctb", plotArea="layout", scale=1)
            do("layout.set", name="SHEET")
            do("mview", p1=[0, 0], p2=[wide, high])
            do("select", at=[0, high / 3])
            do("viewport.set", scale=self.k, center=self.back((wide / 2, high / 2)))
            do("select", clear=True)
        do("layer.current", name="FRAME")
        put = lambda *points: do("line", points=[[round(c * size, 9) for c in p] for p in points], closed=len(points) > 2)
        edge, (a, b) = EDGE[1], (wide - EDGE[1] - 180, EDGE[1])
        put((EDGE[0], edge), (wide - edge, edge), (wide - edge, high - edge), (EDGE[0], high - edge))
        put((a, b), (wide - edge, b), (wide - edge, b + 48), (a, b + 48))
        unit = "MILLIMETERS" if look.unit == "mm" else "INCHES"
        rows = [("TITLE", self.title.upper()), ("MATERIAL", "STEEL"), ("SCALE", "NONE" if look.fitted else self.layout.name), ("UNITS", f"ALL DIMENSIONS IN {unit}"),
                ("PROJECTION", "THIRD ANGLE"), ("WEIGHT", f"{self.plan.shape.volume * DENSITY / 1e6:.4g} KG")]
        for i, (head, text) in enumerate(rows):
            y = b + 48 - 8 * (i + 1)
            if i < len(rows) - 1:
                put((a, y), (wide - edge, y))
            for x, words in ((a + 3, head), (a + 43, text)):
                do("text", at=[round(x * size, 9), round((y + 2.5) * size, 9)], text=words, height=round(2.8 * size, 9))
        put((a + 40, b), (a + 40, b + 48))
        if not look.fitted:
            do("exportpdf", path=pdf, layout="SHEET", lineweights=True)
        return "\n".join(self.script.lines) + "\n"


def draw(plan, title, name, look, box):
    """(the PDF, what stands on the sheet). `box`: (the folder of the scripts, the folder of what comes out, the command that runs CADCraft in its closed box)."""
    inside, outside, command = box
    while True:
        try:
            sheet = Drawing(plan, title, look)
            break
        except Bad as bad:  # nothing is left out of these sheets: then there is no sheet
            raise LeftOut(bad.args[1]) from bad
    (inside / f"{name}.scr").write_text(sheet.page(f"/out/{name}-sheet.pdf"), encoding="utf-8")
    asked = [*command, "run", "--metric", "--script-file", f"/in/{name}.scr", "--save", f"/out/{name}.dxf", "--export", f"/out/{name}.pdf"]
    done = subprocess.run(asked, capture_output=True, text=True, errors="replace", timeout=left())
    if done.returncode:
        raise CadError("CADCraft: " + (done.stderr.strip() or "no reply").splitlines()[-1][:300])
    return outside / (f"{name}.pdf" if look.fitted else f"{name}-sheet.pdf"), stands(sheet, outside / f"{name}.dxf")


def stands(sheet, dxf):
    """What the DXF says at each size, as `fixed.check` needs it: the printed text, and where it stands in points from the upper left corner."""
    look, high = sheet.look, sheet.layout.paper[2]
    found, loose = read_sizes(dxf)
    dims = len(sheet.sizes) - len(sheet.calls)
    if len(found) != dims:
        raise CadError(f"{len(found)} dimensions on the sheet, and {dims} were asked for")
    texts = [t for t in loose if look.plain(t["text"]) is not None][:len(sheet.calls)]
    if len(texts) != len(sheet.calls):
        raise CadError("a text at a leader is not as it was written")
    out = []
    for s, one in zip(sheet.sizes, found + texts):
        if abs(one.get("value", s["value"] / look.scale) * look.scale - s["value"]) > 2e-3:
            raise CadError(f"a size that CADCraft measures as {one['value']}, and it is {s['value'] / look.scale}")
        corners = [[round(x * sheet.k * 72 / 25.4, 2), round((high - y * sheet.k) * 72 / 25.4, 2)] for x, y in ([p for p in one["box"]])]
        row = {"view": s["view"], "kind": s["kind"], "text": look.plain(one["text"]), "printed": one["text"], "status": "ok", "box": corners, "round_key": key(s["round"]) if "round" in s else None}
        if s["kind"] == "length":
            row.update(axis=s["axis"], places=[s["from"], s["to"]])
        if row["text"] is None:
            raise LeftOut(f"a text that is not written in this look: {one['text']}")
        said(row)
        out.append(row)
    return {"sizes": out, "turned": sheet.plan.spin, "views": sheet.plan.views, "scale": sheet.layout.name}
