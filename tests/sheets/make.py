"""Makes one untidy test sheet, with all that is true about it beside it (#266):

python3 -I tests/sheets/make.py <part> <style> [--seed 0] [--out folder]    three files: .pdf or .png, .truth.json, .labels.json
python3 -I tests/sheets/make.py --list                                      the parts and the styles
python3 -I tests/sheets/make.py --full 14 [--left-out 3]                    one sheet as full as a real one of a large part (full.py)

truth.json is the part: its unit, volume, box, middle and holes in mm. labels.json is the sheet: each view with its box and from
where it is seen, each size with its words, its value and what it measures, and all that is no view. README.md beside this file
says how to read them. The same part, style and seed give the same bytes, on each computer. Original code, no packages.
"""

import argparse
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import aged  # noqa: E402
import wording  # noqa: E402
from asides import balloons, beside, free, pressed, watermark  # noqa: E402
from byhand import crossed  # noqa: E402
from cuts import LETTERS, Broken, Cut, Detail, broken, plane, small_size, trace  # noqa: E402
from drawn import View  # noqa: E402
from full import full  # noqa: E402
from paper import Paper, apart, around, pen  # noqa: E402
from more_parts import PARTS as SINGLE  # noqa: E402
from parts import post  # noqa: E402
from raster import picture  # noqa: E402
from styles import ALL, PICTURES, STYLES, Luck, looks, sheet_name  # noqa: E402
from title import MARGIN, NOTES, Title, fields, frame, note_lines, notes  # noqa: E402
from unfit import ASSEMBLIES, CHANGES  # noqa: E402

# A new part goes to the end: the place of a part here is the seed of its sheets (test_styles.py), and the others keep their looks.
PARTS = {**SINGLE, **ASSEMBLIES, "post": post}
FORMAT = "pdf2sc made-up sheet, 1"
PAPERS = {"mm": ((842, 595), (1191, 842)), "inch": ((792, 612), (1224, 792))}  # A4 and A3, Letter and Tabloid
SCALES = {"mm": ((5, "5:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2")), "inch": ((4, "4:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.25, "1:4"))}


def moved(box, x, y):
    return box[0] + x, box[1] + y, box[2] + x, box[3] + y


def placed(views, reach, space, angle):
    """The views in line, as the angle of projection has them, so that nothing that belongs to one is in the way of another: where the
    lower left corner of each goes."""
    at = {"front": (0.0, 0.0)}
    front = reach["front"]
    side = next((n for n in views if n in ("left", "right")), None)
    if side:
        at[side] = front[2] + space - reach[side][0], 0.0
    for name in [n for n in ("above", "below") if n in views]:
        way = 1 if (angle == "third") == (name == "above") else -1
        y = front[3] + space - reach[name][1] if way > 0 else front[1] - space - reach[name][3]
        while side and not apart(moved(reach[name], 0, y), moved(reach[side], *at[side]), space / 2):
            y += way * 4
        at[name] = 0.0, y
    return at


# What a part has to have for a style with this in its look.
NEEDS = {"section": lambda part: part.section, "detail": small_size, "broken": broken,
         "count": lambda part: any(getattr(one, "count", 1) > 1 for one in part.sizes)}


def fits(part, style):
    """Can this part have this style? A solid pin has no section, and a washer is not long. An assembly has a style of its own."""
    return bool(PARTS[part]().items) == ALL[style].get("assembly", False) and all(need(PARTS[part]()) for name, need in NEEDS.items() if must(ALL[style].get(name)))


def must(said):
    """Has each sheet of the style to have it? A choice with "no" in it asks for nothing."""
    return bool(said) and not (isinstance(said, list) and not all(said))


def small_set(is_question=lambda name: False):
    """Pairs in which each part and each style is there. Where there is a choice, a sheet that gives a part goes before one that gives a
    question, because more can get worse there, and then the part that was there less often."""
    found = []
    for i, style in enumerate(STYLES):
        may = [part for part in PARTS if fits(part, style)]
        times = lambda part: sum(p == part for p, _ in found)
        found.append((min(may, key=lambda p: (is_question(f"{p}/{style}"), times(p), (may.index(p) - i) % len(may))), style))
    there = {part for part, _ in found}
    return found + [(part, next(style for style in STYLES if fits(part, style))) for part in PARTS if part not in there]


def one_view(s, part, look, name, asked, k, letter):
    """The view with this name, as the style has it."""
    if look["section"] and (at := plane(part, name)) is not None:
        return Cut(s, part, name, asked, k, at, letter)
    if look["broken"] and name in ("front", "above"):
        return Broken(s, part, name, asked, k, broken(part))
    return View(s, part, name, asked, k)


def attempt(part, look, words, paper, scale, name):
    """The sheet on this paper in this scale, or none when it has no room."""
    s, (times, scale) = Paper(*paper, look), scale
    k = times * (pen.MM if part.unit == "mm" else pen.INCH)
    luck = Luck(f"{words}/sheet")
    letter = LETTERS[int(luck.chance.random() * len(LETTERS))] if look["section"] or look["detail"] else ""
    small = small_size(part) if look["detail"] else None
    names = [{"side": "right" if look["angle"] == "third" else "left"}.get(v, v) for v in part.views]
    asked = {n: [one for one in part.sizes if one.view == v and one is not small] for n, v in zip(names, part.views)}
    scratch = Paper(*paper, look)
    views, reach = {}, {}
    for n in names:
        views[n] = one_view(scratch, part, look, n, asked[n], k, letter)
    cut = next((v for v in views.values() if isinstance(v, Cut)), None)
    host = cut and views["front" if cut.name != "front" else "above" if "above" in views else names[-1]]
    if small:
        parent = views[next(n for n, v in zip(names, part.views) if v == small.view)]
        more = look["detail"] * times
        zoom = Detail(scratch, part, parent, small, look["detail"], letter, f"{more:g}:1" if more >= 1 else f"1:{1 / more:g}")

    def draw(n):
        views[n].draw()
        if views[n] is host:
            trace(host, cut, letter)
        if part.items and n == "front":
            balloons(views[n])
        return not small or views[n] is not parent or zoom.mark(parent)

    for n in names:
        if not draw(n):
            return None
        reach[n] = scratch.reach
    at = placed(names, reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in names))
    title = Title(look, fields(part, look, scale, luck), s.width)
    some = [luck.pick((wording.NOTES if look["by_hand"] else NOTES)[i::2]) for i in range(int(luck.between(0, 2.99)))] + list(part.notes)
    changes = wording.was(sorted(c for n in names for c in views[n].changes()), look, luck)
    lines = note_lines(look, some, changes)[1]
    low = MARGIN + (title.high + lines if title.form == "strip" else max(title.high, lines)) + 10
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        return None
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.6) - whole[0], low + room[1] * luck.between(0.3, 0.7) - whole[1]
    if look["watermark"]:
        watermark(s, luck)
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    if lines:
        notes(s, some, MARGIN + 10, MARGIN + 8 + (title.high if title.form == "strip" else 0), changes)
    for n in names:
        views[n].s, views[n].x, views[n].y = s, at[n][0] + x, at[n][1] + y
        if not draw(n):
            return None
    taken = [moved(reach[n], at[n][0] + x, at[n][1] + y) for n in names]
    taken.append((MARGIN, MARGIN, s.width - MARGIN, low - 10) if title.form == "strip" else title.box)
    if lines:
        taken.append((MARGIN, MARGIN, MARGIN + 180, MARGIN + 8 + lines))
    if small:
        zoom.draw()
        if not (to := free(scratch.reach, taken, (MARGIN + 8, MARGIN + 8, s.width - MARGIN - 8, s.height - MARGIN - 8), luck)):
            return None
        taken.append(moved(scratch.reach, *to))
        zoom.s, zoom.x, zoom.y = s, *to
        zoom.draw()
    if not beside(s, part, look["asides"], taken, (MARGIN + 8, MARGIN + 8, s.width - MARGIN - 8, s.height - MARGIN - 8), words, luck):
        return None
    if look["pressed"]:
        pressed(s, views[names[0]].box(), luck)
    s.labels = {"format": FORMAT, "made": name, "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "scale": scale, "points_per_unit": round(k, 6), **s.labels}
    return s


def clear(labels):
    """Does each size stand alone, also the old one that is crossed out, and away from the views beside it?"""
    sizes = [box for one in labels["sizes"] for box in (one["box"], *([one["crossed"]["box"]] if "crossed" in one else []))]
    others = [one["box"] for one in labels["others"] if one["kind"] != "frame"]
    views = [one["box"] for one in labels["views"]]
    return all(apart(a, b) for i, a in enumerate(sizes) for b in sizes[i + 1:] + others) and all(apart(a, b) for a in views for b in others)


def sheet(part, style, seed=0, other=None):
    """(the sheet, the truth of its part). `other`: what of its look is not as the style has it (pairs.py)."""
    words = sheet_name(part, style, seed)
    look, made = {**looks(style, Luck(words)), **(other or {})}, PARTS[part]()
    look["sheet"] = words
    if not fits(part, style):
        raise ValueError(f"{part}: this part has nothing for the style {style}")
    truth, must_ask = made.truth(), "it shows several parts put together" if made.items else None
    if look["wrong"]:
        made, must_ask = CHANGES[look["wrong"]](made, Luck(f"{words}/wrong"))
    if look["lost"]:
        must_ask = "one size can not be read"
    if made.table:  # there is no one part
        truth = {name: truth[name] for name in ("title", "unit")}
    for again in range(30 if look["by_hand"] else 1):  # by hand the words are not always as long: when two sizes meet, it is written anew
        now = made
        if look["by_hand"]:
            look["sheet"] = f"{words}/{again}"
        if look["crossed"]:
            now, truth["changed"] = crossed(made, look, Luck(f"{look['sheet']}/crossed"))
        for paper in PAPERS[made.unit]:
            for scale in SCALES[made.unit]:
                if scale[0] < 1 and paper == PAPERS[made.unit][0]:
                    continue  # larger paper before a smaller scale
                if (s := attempt(now, look, words, paper, scale, {"part": part, "style": style, "seed": seed})) and (not look["by_hand"] or clear(s.labels)):
                    return s, {**truth, **({"must_ask": must_ask} if must_ask else {})}
    raise ValueError(f"{words}: no paper has room for it")


def in_lines(value, deep=2, pad=""):
    """JSON with one line for each view, size and thing, so that a person can compare it with the sheet."""
    if deep and value and isinstance(value, dict):
        rows = [f"{pad} {json.dumps(k)}: {in_lines(v, deep - 1, pad + ' ')}" for k, v in value.items()]
        return "{\n" + ",\n".join(rows) + f"\n{pad}}}"
    if deep and value and isinstance(value, list) and isinstance(value[0], dict):
        return "[\n" + ",\n".join(f"{pad} {json.dumps(v, ensure_ascii=False)}" for v in value) + f"\n{pad}]"
    return json.dumps(value, ensure_ascii=False)


def write(out, part, style, seed=0):
    """The three files; gives the path of the sheet, a PDF or a PNG."""
    return save(out, f"{part}-{style}-{seed}", *sheet(part, style, seed), f"{part}/{style}/{seed}/picture")


def save(out, name, s, truth, words=""):
    """`words`: what the luck of a picture begins with."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    if s.look["picture"]:
        data, end, s.labels["picture"] = (aged.old if s.look["picture"] == "old" else picture)(s, words, Luck(words))
    else:
        data, end = s.pdf(), ".pdf"
    path = out / f"{name}{end}"
    path.write_bytes(data)
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet, the truth of its part, and the labels of all that is on it.")
    ask.add_argument("part", nargs="?", choices=PARTS)
    ask.add_argument("style", nargs="?", choices=ALL)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same style")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--full", type=int, metavar="RIBS", help="in place of a part and a style: a full sheet, with so many ribs")
    ask.add_argument("--left-out", type=int, default=0, help="with --full: so many holes whose place has no size")
    ask.add_argument("--list", action="store_true", help="the parts and the styles")
    said = ask.parse_args()
    if said.list:
        for title, some in (("Parts", {n: p().about for n, p in PARTS.items()}), ("Styles", {n: s["about"] for n, s in STYLES.items()}),
                            ("Troubles of pictures", {n: s["about"] for n, s in PICTURES.items()})):
            print(f"{title}:", *(f"  {n:10} {about}" for n, about in some.items()), sep="\n")
    elif said.full:
        print(save(said.out, f"full-{said.full}-{said.left_out}-{said.seed}", *full(said.full, said.left_out, said.seed)))
    elif said.part and said.style:
        if not fits(said.part, said.style):
            ask.error(f"the part {said.part} has nothing for the style {said.style}")
        print(write(said.out, said.part, said.style, said.seed))
    else:
        ask.error("name a part and a style, or --list")


if __name__ == "__main__":
    main()
