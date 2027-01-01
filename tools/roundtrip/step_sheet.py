"""Puts the views of a STEP part on a sheet (#415): paper and scale, first or third angle, the frame, the title block and the notes of the
made-up sheets (tests/sheets), and a shaded picture of the part where the style asks for one. Original code."""

import math
import types

import numpy as np
from asides import free
from paper import Paper, apart, around
from step_draw import Drawn
from step_notes import INCH, said, value_of
from step_part import LeftOut
from styles import Luck, looks
from title import MARGIN, NOTES, Title, fields, frame, note_lines, notes

MM = 72 / 25.4
VERBOSE = False
# Points of 1/72 inch: A4 to A1, and Letter, Tabloid, C and D.
PAPERS = {"mm": ((842, 595), (1191, 842), (1684, 1191), (2384, 1684)), "inch": ((792, 612), (1224, 792), (1584, 1224), (2448, 1584))}
SCALES = {"mm": ((10, "10:1"), (5, "5:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.2, "1:5")), "inch": ((8, "8:1"), (4, "4:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.25, "1:4"))}
# A style: what it takes from the styles of the made-up sheets, and what it changes. `first_angle`, `dual`: two units; `lean`: extension lines aslant.
STYLES = {
    "plain": ("tidy", {}),
    "first": ("tidy", {"angle": "first"}),
    "dual": ("tidy", {"dual": True}),
    "colour": ("colour", {"asides": ()}),
    "lean": ("tidy", {"lean": 1.0, "upright": False}),
    "picture": ("tidy", {"picture_of_part": True}),
    "middle": ("tidy", {"symmetric": True}),
}


def look_of(style, words):
    base, more = STYLES[style]
    look = {**looks(base, Luck(words)), "sheet": words, **more}
    look["smooth"] = Luck(f"{words}/smooth").pick([True, True, False])  # does it draw where a round runs into a flat face?
    # The projection has to stand there: a symbol or words.
    if not look["names_angle"] and not look["angle_symbol"]:
        look["angle_symbol"] = True
    return look


def native_unit(part):
    """inch when most of its places are round numbers in inches, else mm."""
    at = [v for places in part.places for v in places] + [2 * f.r for f in part.faces if f.kind == "cylinder"]
    good = lambda step: sum(abs(v / step - round(v / step)) * step < 2e-3 for v in at if v > 0.01)
    return "inch" if good(INCH * 0.005) > good(0.1) else "mm"


def placed(reach, space, angle):
    """Where the lower left corner of each view goes, in line with the front view as the angle of projection has them."""
    at, front, way = {"front": (0.0, 0.0)}, reach["front"], 1 if angle == "third" else -1
    clear = lambda name, x, y: all(apart(moved(reach[name], x, y), moved(reach[n], *at[n]), space / 2) for n in at)
    for name, (dx, dy) in {"right": (way, 0), "left": (-way, 0), "above": (0, way), "below": (0, -way), "back": (2, 0)}.items():
        if name not in reach:
            continue
        r = reach[name]
        x = front[2] + space - r[0] if dx > 0 else front[0] - space - r[2] if dx < 0 else 0.0
        y = front[3] + space - r[1] if dy > 0 else front[1] - space - r[3] if dy < 0 else 0.0
        while not clear(name, x, y):
            x, y = x + 6 * dx, y + 6 * dy
        at[name] = x, y
    return at


def moved(box, x, y):
    return box[0] + x, box[1] + y, box[2] + x, box[3] + y


def picture(s, part, x, y, luck):
    """The part from a corner as a small shaded picture, as a CAD program puts it on a sheet."""
    way = np.array([luck.pick([1, -1]) * luck.between(0.6, 0.9), -1.0, luck.between(0.55, 0.8)])
    eye = way / np.linalg.norm(way)
    right = np.cross((0, 0, 1), eye)
    right = right / np.linalg.norm(right)
    up = np.cross(eye, right)
    light = np.array([eye[0] * 0.4, -0.7, 1.1])
    light = light / np.linalg.norm(light)
    tris = np.concatenate([np.stack(f.triangles, 1) for f in part.faces])
    u, v, deep = tris @ right, tris @ up, tris @ eye
    wide = luck.between(95, 145)
    n = 90
    step = max(np.ptp(u), np.ptp(v)) / n
    columns, rows = math.ceil(np.ptp(u) / step) + 1, math.ceil(np.ptp(v) / step) + 1
    far, shade = np.full((rows, columns), -1e9), np.ones((rows, columns))
    normal = np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0])
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
    normal *= np.sign(normal @ eye)[:, None]
    bright = 0.3 + 0.62 * np.clip(normal @ light, 0, 1)
    a, b = (u - u.min()) / step, (v.max() - v) / step
    for i in range(len(tris)):
        i0, i1, j0, j1 = int(a[i].min()), int(a[i].max()) + 1, int(b[i].min()), int(b[i].max()) + 1
        gx, gy = np.meshgrid(np.arange(i0, i1 + 1) + 0.5, np.arange(j0, j1 + 1) + 0.5)
        (x1, x2, x3), (y1, y2, y3) = a[i], b[i]
        area = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
        if abs(area) < 1e-9:
            continue
        p = ((x2 - gx) * (y3 - gy) - (x3 - gx) * (y2 - gy)) / area
        q = ((x3 - gx) * (y1 - gy) - (x1 - gx) * (y3 - gy)) / area
        inside = (p >= -0.01) & (q >= -0.01) & (p + q <= 1.01) & (gx < columns) & (gy < rows)
        z = p * deep[i][0] + q * deep[i][1] + (1 - p - q) * deep[i][2]
        jj, ii = gy[inside].astype(int), gx[inside].astype(int)
        front = z[inside] > far[jj, ii]
        far[jj[front], ii[front]], shade[jj[front], ii[front]] = z[inside][front], bright[i]
    tint = luck.pick([(1, 1, 1), (0.85, 0.92, 1), (1, 0.95, 0.75)])
    points = "".join("ffffff" if d < -1e8 else "".join(f"{round(255 * n * c):02x}" for c in tint) for n, d in zip(shade.flat, far.flat))
    size = wide / max(columns, rows)
    s.out.append(f"q {columns * size:.3f} 0 0 {rows * size:.3f} {x:.3f} {y:.3f} cm BI /W {columns} /H {rows} /CS /RGB /BPC 8 /F /AHx ID {points}> EI Q")
    s.reaches((x, y), (x + columns * size, y + rows * size))


def general_notes(plan, unit, look):
    """The notes of the plan as lines, each with its value. A rounding with a number of its own stands at a round or at a ring: with R, or with a
    diameter when it is more than half of a round, such as a disc with two flats."""
    own = {r.name for n in plan.notes for r in n["rounds"]}
    has = lambda one: plan.rings or any(n["words"][0][0].form == "radius" for n in plan.notes) or any(f.own["r"] in own for f in plan.part.roundings(one["out"]))
    return [(f"{one['words']} R{said(one['value'], unit, look)}{' UNLESS NOTED' if has(one) else ''}", one) for one in plan.general]


def attempt(plan, look, unit, paper, scale, title):
    """The sheet on this paper in this scale: (how many words lie on each other, the sheet), or None when it has no room."""
    times, scale_words = scale
    k, luck = times * MM, Luck(f"{look['sheet']}/sheet")
    scratch, reach, views = Paper(*paper, look), {}, {}
    for name in plan.views:
        view = views[name] = Drawn(scratch, plan, name, k, unit)
        for nth in range(6):
            view.push, view.taken = 0.8 * nth * look["step"], []
            view.draw()
            if not view.clash:
                break
        reach[name] = scratch.reach
    crossed = sum(len(v.clash) for v in views.values())
    at = placed(reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in at))
    s = Paper(*paper, look)
    about = types.SimpleNamespace(title=title, unit=unit, material=luck.pick(["ALUMINUM 6061", "PLASTIC", "STEEL"]))
    told = fields(about, look, scale_words, luck)
    if look.get("dual"):
        told = [(a, f"{b} [{'MM' if unit == 'inch' else 'INCHES'}]" if a == "UNITS" else b) for a, b in told]
    block = Title(look, told, s.width)
    general = general_notes(plan, unit, look)
    some = [words for words, _ in general] + [luck.pick(NOTES[i::2]) for i in range(int(luck.between(0, 2.99)))]
    high = note_lines(look, some)[1]
    low = MARGIN + (block.high + high if block.form == "strip" else max(block.high, high)) + 10
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        return None
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.6) - whole[0], low + room[1] * luck.between(0.3, 0.7) - whole[1]
    frame(s, look)
    block.draw(s, s.width - MARGIN, MARGIN)
    for name, view in views.items():
        view.s, view.x, view.y, view.taken = s, at[name][0] + x, at[name][1] + y, []
        view.draw()
    if high:
        left, foot = MARGIN + 10, MARGIN + 8 + (block.high if block.form == "strip" else 0)
        notes(s, some, left, foot)
        for i, (words, one) in enumerate(general):
            line = foot + 12 * (len(some) - 1 - i)
            s.is_size(words, value_of(one["value"], unit), "radius", (left, line - 2, left + s.wide(words, 8) + 10, line + 7), {"all": "fillets" if one["out"] < 0 else "rounds"}, count=0)
    if look.get("picture_of_part"):
        taken = [moved(reach[n], at[n][0] + x, at[n][1] + y) for n in at]
        taken += [(MARGIN, MARGIN, s.width - MARGIN, low - 10) if block.form == "strip" else block.box, (MARGIN, MARGIN, MARGIN + 200, MARGIN + 8 + high)]
        test = Paper(*paper, look).measure()
        picture(test, plan.part, 0, 0, Luck(f"{look['sheet']}/picture"))
        to = free(test.reach, taken, (MARGIN + 8, MARGIN + 8, s.width - MARGIN - 8, s.height - MARGIN - 8), luck)
        if not to:
            return None
        picture(s, plan.part, *to, Luck(f"{look['sheet']}/picture"))
        s.is_other("shaded picture", moved(test.reach, *to))
    s.clash = [c for v in views.values() for c in v.clash]
    s.labels = {"format": "pdf2sc sheet of a STEP part, 1", "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"}, "unit": unit,
                "projection": look["angle"], "scale": scale_words, "points_per_mm": round(k, 6), "views_at": {n: [v.x, v.y] for n, v in views.items()}, **s.labels}
    return crossed, s


def sheet(plan, look, unit, title):
    """The best sheet: the smallest paper on which the part is large enough and no two sizes lie on each other."""
    part, best = plan.part, None
    longest = float(max(part.box))
    least = 5.0 if len(plan.lengths) < 40 else 3.0  # points that the smallest size takes, so that a person sees it
    small = min([one["value"] for one in plan.lengths] or [longest])
    for paper in PAPERS[unit]:
        for scale in SCALES[unit]:
            if longest * scale[0] * MM < 130 and scale[0] < SCALES[unit][0][0]:
                break
            if small * scale[0] * MM < least and scale[0] * longest * MM < 700:
                continue
            tried = attempt(plan, look, unit, paper, scale, title)
            if tried and (best is None or tried[0] < best[0]):
                best = tried
            if best and best[0] == 0:
                return best[1]
            if tried:
                break  # a smaller scale on this paper makes it only more crowded
    if best is None:
        raise LeftOut("no paper has room for it")
    if VERBOSE:
        print(best[1].clash, best[1].labels["scale"], best[1].width)
    raise LeftOut("numbers would lie on each other")


__all__ = ["STYLES", "look_of", "native_unit", "sheet"]
