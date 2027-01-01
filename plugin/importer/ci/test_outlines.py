"""Sheets without a thickness (#359) through the importer: their sketch has the sizes of the drawing as dimensions, and follows them.
python3 test_outlines.py <package folder> <empty folder> [solidcraft-cli]

tests/outlines/make.py makes the sheets and what is true of them, each as PDF and as picture. In SolidCraft each sketch has to be solved,
with as many dimensions as the sheet has sizes. A size that the others say too, or that does not agree with the lines, only measures,
and the report names it. Each other one moves the outline when it is changed. Extruded, the outline has the area of school
arithmetic. With a thickness typed at the opening the sheet becomes a part. Original code."""

import json
import math
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE)]
from side_by_side import AT_ONCE, side_by_side  # noqa: E402
from test_import import LIST, MARK, MEASURE, Importer  # noqa: E402

SKETCH = 3  # after the picture of the sheet and its sketch
THICK = 5
# What the reader does not read in a picture yet: a size along a slope, and an angle. The sketch says that places have no size.
NOT_READ = {"slope.png": ["40 mm"], "angle.png": ["60 deg"]}
# With a typed thickness too these give no part. The first: "it has a slanted length", which the rules of a plate do not use yet.
NO_PART = {"slope.pdf", "slope.png", "contradiction.pdf", "contradiction.png"}
LENGTHS = ("distance", "distance_x", "distance_y", "diameter", "angle")


def area(truth):
    corners = truth["corners"]
    twice = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(corners, corners[1:] + corners[:1]))
    return abs(twice) / 2 - sum(math.pi * d * d / 4 for *_, d in truth["holes"])


def look(name, seen):
    assert (seen["status"], seen["failing"]) == ("solved", []), (name, seen["status"], seen["failing"])
    return [p["at"] for p in seen["points"]], [c.get("radius") for c in seen["curves"]]


def moved(before, after):
    flat = [[c for at in points for c in at] + [r or 0 for r in rounds] for points, rounds in (before, after)]
    return max(abs(a - b) for a, b in zip(*flat, strict=True)) > 0.5


def is_dimensioned(host, path, truth):
    name, see = path.name, ("sketch.inspect", {"sketch": SKETCH})
    reply, (listed, seen) = host.open(path, LIST, see)
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    base, not_read = look(name, seen), NOT_READ.get(name, [])
    dims = [c for c in seen["constraints"] if c["type"] in LENGTHS]
    drives = {c["expression"]: c for c in dims if "param" in c}
    sizes = [s[3] for s in truth["sizes"]] + truth["angles"] + [d for *_, d in truth["holes"]]
    assert len(dims) == len(sizes) - len(not_read), (name, dims)
    assert len(dims) - len(drives) == truth["over"] + len(truth["off"]), (name, "these only measure", dims)
    whole = truth["whole"] and not not_read
    assert seen["fully_constrained"], (name, seen["dof"])
    assert any("no size: " in row for row in rows) != whole, (name, rows)
    for value in truth["off"]:
        assert any(row.startswith(f"Check {value} mm: the sketch has ") for row in rows), (name, rows)
        assert any(p["value"] == value and p["comment"].startswith(MARK) for p in listed["parameters"]), (name, listed)
    assert any("moves nothing" in row for row in rows) == (truth["over"] > 0), (name, rows)
    assert not any("extrude the sketch" in row for row in rows) or dims, (name, rows)
    if whole and not truth["off"]:
        assert seen["name"] == "View 1 (no part)", (name, seen["name"])
    # Each number alone, and back again: the drawing's own number gives the drawing's own outline.
    user = {p["name"]: p for p in listed["parameters"] if p["value"] is not None}
    steps = []
    for p in user.values():
        change = lambda by, p=p: ("parameters.change", {"name": p["name"], "expression": f"{p['value'] + by} {p['unit']}"})
        steps += [change(3), see, change(0), see]
    out = ("solid.extrude", {"sketch": SKETCH, "distance": f"{THICK} mm"})
    _, replies = host.open(path, *steps, out, MEASURE)
    for i, p in enumerate(user):
        changed, back = look(name, replies[4 * i + 1]), look(name, replies[4 * i + 3])
        assert moved(base, changed) == (p in drives), (name, p, "drives" if p in drives else "only measures")
        assert not moved(base, back), (name, p, "back again")
    # Beside the outline: the arrows of a size that was not read are closed lines too.
    bodies = sorted(replies[-1]["bodies"], key=lambda b: b["volume_mm3"])
    body = bodies.pop()
    assert not bodies or not_read, (name, bodies)
    exact = 1e-6 if whole else 0.01
    assert math.isclose(body["volume_mm3"], area(truth) * THICK, rel_tol=exact), (name, body["volume_mm3"], area(truth) * THICK)
    print(f"{name}: {len(drives)} sizes drive the sketch, {len(dims) - len(drives)} only measure", flush=True)


def becomes_a_part(host, path, truth):
    reply, (measured,) = host.open(path, MEASURE, how_thick=THICK)
    if path.name in NO_PART:
        assert not measured["bodies"], (path.name, "takes a thickness now: NO_PART is too long")
        return
    (body,) = measured["bodies"]
    # Where a length was measured from the lines, or a size contradicts the others, the report says so.
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    asks = any("measured from" in row or row.startswith("Check ") and not row.startswith(f"Check {THICK} mm: ") for row in rows)
    exact = 0.05 if asks else 1e-6
    assert math.isclose(body["volume_mm3"], area(truth) * THICK, rel_tol=exact), (path.name, body["volume_mm3"], reply["loss_report"])
    print(f"{path.name}: with a thickness of {THICK} mm it is a part", flush=True)


def main(package, scratch, cli="solidcraft-cli"):
    package, scratch = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve()
    sheets = scratch / "sheets"
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/outlines/make.py"), str(sheets)], check=True)
    jobs = []
    for file in sorted(sheets.glob("*.truth.json")):
        truth = json.loads(file.read_text(encoding="utf-8"))
        for end in ("pdf", "png"):
            path = sheets / f"{file.name.removesuffix('.truth.json')}.{end}"
            for test in (is_dimensioned, becomes_a_part):
                jobs.append(lambda host, _, test=test, path=path, truth=truth: test(host, path, truth))
    hosts = [Importer(cli, package, scratch / f"host-{i}") for i in range(AT_ONCE)]
    side_by_side(hosts, scratch, jobs)


if __name__ == "__main__":
    main(*sys.argv[1:])
