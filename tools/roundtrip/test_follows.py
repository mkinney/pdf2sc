"""What a sheet says without a number of its own, built in SolidCraft (#74, #90 to #93): python3 test_follows.py <package folder>
<scratch folder>

The made-up shop sheet is changed: thread holes in pieces, 2X at one of two equal ribs or feet, CENTERED, no height of the middle of a
round, a depth only at its dimension line, a cut beside the middle of the hole, no hidden lines. It is the same part each
time, so it has to have the volume of shop.py, its box and its holes. A block with three equal steps has one size for all of them. What is not shown anywhere builds nothing,
and neither does a word or a count that the drawing contradicts. Original code. The same changes without SolidCraft: plugin/tests/follows.rs."""

import concurrent.futures
import copy
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(HERE)]
from clicks import Host, example, opened  # noqa: E402
from test_sheet import BUILD, HOLES, INCH, LISTED, MEASURE, has_its_holes, is_the_part, shop, the_one  # noqa: E402


# The sizes of the sheet by where their dimension line begins: the page numbers them in the order in which it reads them, and
# that can change.
LENGTHS = {"total height": (594, 516), "middle height": (136, 534), "first gap": (690, 670), "rib": (744, 670), "slot": (780, 670), "other rib": (816, 670), "foot": (505.36, 670), "left foot": (190, 670)}
OTHERS = {"wide end": ("text", "Ø.750"), "bore": ("text", "Ø.406"), "depth": ("about", "depth")}


def named(d, name):
    if name in OTHERS:
        key, value = OTHERS[name]
        return d[key] == value
    return d["kind"] == "length" and math.dist(d["points"][0], LENGTHS[name]) < 1


def by(file, name):
    return next(d for d in file["dimensions"] if named(d, name))


def without(file, *names):
    gone = [by(file, name) for name in names]
    file["dimensions"] = [d for d in file["dimensions"] if d not in gone]


def edges(file):
    return next(g for g in file["drawing"]["lines"] if g["width"] == 1 and g["dash"] == "none")


def holes_in_pieces(file):
    """Each small hole as three arcs and six strokes, whose places are rounded."""
    group = edges(file)
    small = [a for a in group["arcs"] if a[2] < 4]
    assert len(small) == 4
    group["arcs"] = [a for a in group["arcs"] if a[2] >= 4]
    for x, y, r, *_ in small:
        group["arcs"] += [[x, y, r, math.radians(a), math.pi / 2] for a in (0, 180, 270)]
        ring = [(x + r * math.cos(t), y + r * math.sin(t)) for t in (math.radians(90 + 15 * k) for k in range(7))]
        ring[1:-1] = [tuple(round(v / 0.12) * 0.12 for v in p) for p in ring[1:-1]]
        group["lines"] += [[*p, *q] for p, q in zip(ring, ring[1:])]


def one_count(file):
    by(file, "rib")["count"] = 2
    without(file, "other rib")


def one_foot(file):
    """The rib slopes beside the foot, so only one end of this size has a line across."""
    by(file, "left foot")["count"] = 2
    without(file, "foot")


def centered(file):
    by(file, "slot")["words"] = "CENTERED AS SHOWN"
    without(file, "first gap")


def no_middle(file):
    """The total height is no longer for reference, and the height of the middle of the rounds is gone."""
    total = by(file, "total height")
    total["words"] = None
    total.pop("role", None)
    without(file, "middle height")


def depth_at_its_line(file):
    by(file, "wide end")["words"] = None
    deep = copy.deepcopy(by(file, "rib"))
    deep.update(id="deep", key="00000000000000de", text=".25", value=0.25, words=None, count=1, points=[[930, 606], [930, 624]])
    without(file, "depth")
    file["dimensions"].append(deep)


def cut_beside(file, off=6):
    """The walls of the hole in the section, as a cut so many points beside its middle has them."""
    moved = 0
    for line in edges(file)["lines"]:
        for i in (0, 2):
            for r in (27, 14.616):
                if abs(abs(line[i] - 798) - r) < 0.01 and line[i + 1] > 600:
                    line[i] = 798 + math.copysign(math.sqrt(r * r - off * off), line[i] - 798)
                    moved += 1
    assert moved == 10, moved


def no_hidden_lines(file):
    file["drawing"]["lines"] = [g for g in file["drawing"]["lines"] if g["dash"] != "dash"]


CHANGES = (holes_in_pieces, one_count, one_foot, centered, no_middle, depth_at_its_line, cut_beside, no_hidden_lines)
SAID = {one_count: "counts for 2 equal places of the view from the right", one_foot: "counts for 2 equal places of the front view", centered: "is CENTERED", no_middle: "lies one radius", no_hidden_lines: "the drawing shows no hidden lines"}


def same_part(host, changes):
    file = example("shop-sheet")
    for change in changes:
        change(file)
    r, error = host.run(opened(file), BUILD, MEASURE, HOLES)
    names = ", ".join(c.__name__ for c in changes)
    assert error is None, (names, error)
    said = r[1]["status"]
    body = the_one(r[2], (names, said))
    is_the_part(body, LISTED)
    has_its_holes(r[3], body, LISTED)
    for change in changes:
        for text in (r[0]["part"]["text"], said):
            assert SAID.get(change, "") in text, (names, text)
    return names


def nothing_built(host, name, change, words):
    file = example(name)
    change(file)
    r, error = host.run(opened(file), BUILD, MEASURE)
    said = error or r[1]["status"]
    assert words in said and (error or not r[2]["bodies"]), (words, said)
    return f"nothing is built: {words}"


def a_floor_that_only_its_note_says(file):
    """One more hole, .5 wide and .2 deep, on a sheet without hidden lines."""
    no_hidden_lines(file)
    edges(file)["arcs"].append([406, 212, 18, 0, 2 * math.pi])

    def add(name, like, **fields):
        new = copy.deepcopy(by(file, like))
        new.update(id=name, key=name * 4, **fields)
        file["dimensions"].append(new)

    add("aaa1", "bore", text="Ø.5", value=0.5, words=None, points=[[424, 212], [406, 230], [388, 212]])
    add("aaa2", "depth", text="↧.2", belongs_to="aaa1", points=[[440, 212]])
    add("aaa3", "foot", text="3.00", value=3, points=[[190, 160], [406, 160]])
    add("aaa4", "foot", text=".5", value=0.5, points=[[570, 176], [570, 212]])


def built_by_its_note(host):
    """No view shows how deep the blind hole is, neither the section, which is cut beside it, nor a hidden line. Its note says it (#374):
    the hole is as deep as that, and what the sheet leaves out is said."""
    file = example("shop-sheet")
    a_floor_that_only_its_note_says(file)
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    said = r[1]["status"]
    volume = the_one(r[2], said)["volume_mm3"] / INCH**3
    right = shop.volume(LISTED) - math.pi / 4 * 0.5**2 * 0.2
    assert abs(volume - right) < 1e-6 * right, (volume, right)
    assert "the drawing shows no hidden lines" in said, said
    return "a floor that only its note says"


def some_hidden_lines(file):
    """Only the front view lacks them: then a hidden line that is missing there means something."""
    for g in file["drawing"]["lines"]:
        if g["dash"] == "dash":
            g["lines"] = [[0, 0, 1, 0]] if not g["lines"] else [ln for ln in g["lines"] if abs(ln[0] - 343) > 0.01]


def rib_centered(file):
    """All sizes are there, and the drawing contradicts the word."""
    by(file, "rib")["words"] = "CENTERED"


def five_ribs(file):
    by(file, "rib")["count"] = 5


def stairs(host):
    """Three steps of 20 x 10 mm, 15 deep, 5 points for a mm: 3X 20 at the first one or at the tallest, and the total width. The
    second and the third step share an end that has no size yet, which stopped the whole plugin."""
    for at, what in ((200, "places"), (400, "straight sides of the outline")):
        three_steps(host, at, what)
    return "three equal steps with one size"


def three_steps(host, at, what):
    file = example("plate-with-lines")
    like, lines = file["dimensions"][0], [[200, y, 500, y] for y in (200, 275, 500)]
    lines += [[x, 200, x, 275] for x in (200, 300, 400, 500)] + [[500, 500, 500, 350]]
    for i in range(3):
        x, y = 200 + 100 * i, 450 - 50 * i
        lines += [[x, y, x + 100, y], [x, y + 50, x, y]]
    file["drawing"].update(lines=[{"width": 1.4, "dash": "none", "lines": lines, "arcs": []}], scale=None)
    sizes = [(20, 3, [[at, 520], [at + 100, 520]]), (60, 1, [[200, 540], [500, 540]]), (15, 1, [[520, 200], [520, 275]])]
    sizes += [(10 * i, 1, [[500 + 20 * i, 500], [500 + 20 * i, 500 - 50 * i]]) for i in (1, 2, 3)]
    file["dimensions"] = [
        {**like, "id": f"d{n}", "key": f"{n:016x}", "kind": "length", "text": str(mm), "value": mm, "count": count, "words": None, "points": points}
        for n, (mm, count, points) in enumerate(sizes, 1)
    ]
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    said = r[1]["status"]
    body = the_one(r[2], said)
    assert f"counts for 3 equal {what} of the front view" in said, said
    box = [b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]
    assert max(abs(a - b) for a, b in zip(box, (60, 15, 30))) < 1e-6, box
    assert abs(body["volume_mm3"] - 20 * (10 + 20 + 30) * 15) < 1e-3, body


JOBS = [lambda h, c=c: same_part(h, (c,)) for c in CHANGES]
JOBS.append(lambda h: same_part(h, CHANGES))
JOBS.append(stairs)
JOBS.append(built_by_its_note)
JOBS.append(lambda h: nothing_built(h, "shop-sheet", some_hidden_lines, "lacks a hidden line of the part"))
JOBS.append(lambda h: nothing_built(h, "shop-sheet", rib_centered, "a size that is CENTERED"))
JOBS.append(lambda h: nothing_built(h, "shop-sheet", five_ribs, "5 times, and 2 in the view from the right"))


def main(package, scratch, workers=4):
    package, scratch = (pathlib.Path(p).resolve() for p in (package, scratch))

    def work(n):
        folder = scratch / f"host-{n}"
        folder.mkdir(parents=True)
        host = Host("solidcraft-cli", package, folder)
        return [job(host) for job in JOBS[n::workers]]

    with concurrent.futures.ThreadPoolExecutor(workers) as pool:
        for said in pool.map(work, range(workers)):
            print(*(f"{s}: ok" for s in said), sep="\n", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
