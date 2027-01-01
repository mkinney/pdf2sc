"""The second maker of drawings (#415) on four made-up parts of our own: python3 tools/roundtrip/test_step_sheets.py

Each part goes through a STEP file into each style that fits it. The sizes of the sheet have to give the volume of school arithmetic; without
any one of its sizes, or with one wrong number, the sheet has to be refused. The views stand as the angle of projection says. A bore from both sides is not THRU, a form that no size can
tell gets no drawing, and the same command gives the same bytes. It needs build123d (Apache-2.0). Original code."""

import copy
import math
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "tests/sheets")]
from build123d import Axis, Box, Cone, Cylinder, Ellipse, GeomType, Plane, Pos, Rot, chamfer, export_step, extrude, fillet  # noqa: E402
from step_check import NotEnough, enough  # noqa: E402
from step_part import LeftOut, load  # noqa: E402
from step_sheet import STYLES  # noqa: E402
from step_sheets import make  # noqa: E402

PI = math.pi


def bracket():
    """An angle with round corners, four holes with counterbores, one blind hole and a chamfer."""
    part = Pos(40, 25, 5) * Box(80, 50, 10) + Pos(5, 25, 25) * Box(10, 50, 50)
    part = fillet(part.edges().filter_by(Axis.Z).group_by(Axis.X)[-1], 8)
    part = chamfer(part.edges().filter_by(Axis.Y).group_by(Axis.Z)[-1].sort_by(Axis.X)[-1], 3)
    for x in (30, 65):
        for y in (12, 38):
            part -= Pos(x, y, 5) * Cylinder(3, 10) + Pos(x, y, 8) * Cylinder(5.5, 4)
    part -= Pos(3, 25, 35) * Rot(0, 90, 0) * Cylinder(6, 6)
    volume = 80 * 50 * 10 + 10 * 50 * 40 - 2 * (1 - PI / 4) * 8**2 * 10 - 3 * 3 / 2 * 50 - 4 * PI * (3**2 * 6 + 5.5**2 * 4) - PI * 6**2 * 6
    return part, volume


def pin():
    """A turned pin with a cone at its end and a bore."""
    part = Pos(0, 0, 10) * Cylinder(15, 20) + Pos(0, 0, 40) * Cylinder(9, 40) + Pos(0, 0, 65) * Cone(9, 5, 10) - Pos(0, 0, 12) * Cylinder(4, 24)
    return part, PI * (15**2 * 20 + 9**2 * 40 + 10 / 3 * (81 + 45 + 25) - 4**2 * 24)


def bearing():
    """A block with a bore of one width from both sides, and a smaller hole between them."""
    part = Pos(30, 20, 20) * Box(60, 40, 40) - Pos(30, 20, 20) * Rot(0, 90, 0) * Cylinder(10, 60)
    for x in (6, 54):
        part -= Pos(x, 20, 20) * Rot(0, 90, 0) * Cylinder(14, 12)
    return part, 60 * 40 * 40 - PI * (10**2 * 36 + 14**2 * 24)


def flange():
    """A turned flange with six holes on a circle, a bore, and a fillet at the foot of its neck."""
    part = Pos(0, 0, 5) * Cylinder(30, 10) + Pos(0, 0, 20) * Cylinder(15, 20)
    foot = part.edges().filter_by(GeomType.CIRCLE).filter_by(lambda e: abs(e.radius - 15) < 1e-6 and abs(e.center().Z - 10) < 1e-6)
    part = fillet(foot, 3) - Pos(0, 0, 15) * Cylinder(6, 30)
    for k in range(6):
        part -= Pos(23 * math.cos(k * PI / 3), 23 * math.sin(k * PI / 3), 5) * Cylinder(2.5, 10)
    # Pappus: the square at the foot less the quarter of a circle, each times the way of its middle.
    ring = 2 * PI * (9 * 16.5 - PI * 9 / 4 * (18 - 4 / PI))
    return part, PI * (30**2 * 10 + 15**2 * 20 - 6**2 * 30 - 6 * 2.5**2 * 10) + ring


PARTS = {"bracket": bracket, "pin": pin, "bearing": bearing, "flange": flange}


def refused(part, labels, said):
    try:
        enough(part, labels)
    except NotEnough:
        return
    raise AssertionError(f"{said}, and the sheet is called enough")


def stands_as_said(labels, which):
    """In third angle a view lies on the side of the front view from which it looks at the part, in first angle on the other side."""
    boxes = {v["name"]: v["box"] for v in labels["views"]}  # left, top, right, bottom, from the top of the page down
    left, top, right, bottom = boxes["front"]
    beside = {"right": lambda b: b[0] >= right, "left": lambda b: b[2] <= left, "above": lambda b: b[3] <= top, "below": lambda b: b[1] >= bottom}
    other = {"right": "left", "left": "right", "above": "below", "below": "above"}
    found = [beside[name if labels["projection"] == "third" else other[name]](box) for name, box in boxes.items() if name in beside]
    assert found and all(found), (which, labels["projection"], boxes)


def goes_through(folder, name, build, spare=()):
    """`spare`: the numbers that stand there although they follow from another one."""
    solid, volume = build()
    path = folder / f"{name}.step"
    assert export_step(solid, str(path))
    part, _ = load(path)
    assert abs(part.volume - volume) < 1e-6 * volume, (name, part.volume, volume)
    drawn = 0
    for style in STYLES:
        s, truth = make(path, style, "mm")
        drawn += 1
        assert abs(truth["volume_by_the_sizes_mm3"] - volume) < 1e-3 * volume, (name, style, truth)
        assert s.pdf().startswith(b"%PDF-") and s.pdf() == make(path, style, "mm")[0].pdf(), (name, style)
        labels, sizes = s.labels, s.labels["sizes"]
        assert labels["projection"] == ("first" if style == "first" else "third"), (name, style, labels["projection"])
        stands_as_said(labels, (name, style))
        assert style != "dual" or all("[" in one["text"] for one in sizes if one["kind"] in ("length", "diameter")), [one["text"] for one in sizes]
        for i, one in enumerate(sizes):
            if one["text"].split()[0] in spare:
                continue
            less = {**labels, "sizes": sizes[:i] + sizes[i + 1 :]}
            refused(part, less, f"{name}/{style}: without {one['text']}")
        if style == "plain":
            other = copy.deepcopy(labels)
            size = max((o for o in other["sizes"] if o["kind"] == "length"), key=lambda o: o["value"])
            size["text"] = f"{size['value'] * 1.1:g}"
            refused(part, other, f"{name}: {size['text']} and not {size['value']}")
    return drawn, [one["text"] for one in make(path, "plain", "mm")[0].labels["sizes"]]


def main():
    with tempfile.TemporaryDirectory(prefix="step-sheets-") as scratch:
        folder, drawn, said = pathlib.Path(scratch), 0, {}
        for name in PARTS:
            n, said[name] = goes_through(folder, name, PARTS[name])
            drawn += n
        assert any(text.startswith("4X \u00d86 ") for text in said["bracket"]), said["bracket"]
        (wide,) = [text for text in said["bearing"] if "\u00d828" in text]
        assert "THRU" not in wide and any("\u00d820" in text and "THRU" in text for text in said["bearing"]), said["bearing"]
        assert any("EQ SP ON \u00d846 B.C." in text for text in said["flange"]) and any(text.startswith("ALL FILLETS R3") for text in said["flange"]), said["flange"]
        bent = folder / "bent.step"
        export_step(extrude(Plane.XY * Ellipse(20, 12), 10), str(bent))
        try:
            make(bent)
            raise AssertionError("an ellipse has no size on these sheets, and it got a drawing")
        except LeftOut as why:
            assert str(why) == "free forms", why
    print(f"{drawn} sheets of {len(PARTS)} parts of our own are right, and each size of them is needed")


if __name__ == "__main__":
    main()
