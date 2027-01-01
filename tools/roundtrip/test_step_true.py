"""Nothing on a sheet of step_sheets.py is false (#415): python3 tools/roundtrip/test_step_true.py

Made-up parts on which THRU or ALL FILLETS is easily said and wrong: two ears with holes of two widths on one axis, a thin wall in a long part, a wall
that only the rim of the hole meets, a stepped bore, rings of two sizes, a round end whose radius nobody asks for, a fillet that is a spline, a disc
with two flats, and four chamfers. Splines whose radius is right and whose place no number says get no sheet. The maker says it right, and the check refuses the sheet on which somebody wrote it wrong. It needs build123d (Apache-2.0). Original code."""

import copy
import math
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "tests/sheets")]
from build123d import Axis, Box, Cylinder, Edge, Face, GeomType, Polyline, Pos, Rot, Solid, Vector, Wire, chamfer, export_step, fillet  # noqa: E402
from nanocct.BRepFilletAPI import BRepFilletAPI_MakeFillet  # noqa: E402
import step_free  # noqa: E402
import step_plan  # noqa: E402
from step_check import Check, NotEnough  # noqa: E402
from step_part import LeftOut, load  # noqa: E402
from step_sheets import make  # noqa: E402
from step_views import goes_astray  # noqa: E402
from test_step_sheets import goes_through, refused  # noqa: E402

PI = math.pi
HALF, QUARTER = [1, 1 / 3, 1 / 3, 1], [1, math.sqrt(0.5), 1]  # the weights with which a spline is exactly so much of a circle


def block(x, y, z, a, b, c):
    """From the corner (x, y, z) on, a x b x c."""
    return Pos(x + a / 2, y + b / 2, z + c / 2) * Box(a, b, c)


def bore(x, y, z, d, long):
    """Along x, from x on."""
    return Pos(x + long / 2, y, z) * Rot(0, 90, 0) * Cylinder(d / 2, long)


def ears(first=10, second=5):
    """Two ears on a plate, with holes on one axis."""
    part = block(0, 0, 0, 80, 40, 10) + block(0, 0, 10, 10, 40, 40) + block(65, 0, 10, 15, 40, 40)
    return part - bore(0, 20, 35, first, 10) - bore(65, 20, 35, second, 15), 80 * 40 * 10 + 25 * 40 * 40 - PI / 4 * (first**2 * 10 + second**2 * 15)


def wall(high):
    """A long plate with a hole in the wall at its end, and a wall of 1.5 mm far behind it, `high` above the plate; the hole is 25 above it."""
    part = block(0, 0, 0, 200, 40, 10) + block(0, 0, 10, 10, 40, 40) + block(101, 0, 10, 1.5, 40, high)
    return part - bore(0, 20, 35, 10, 10), 200 * 40 * 10 + 10 * 40 * 40 + 1.5 * 40 * high - PI * 5**2 * 10


def stepped():
    """A bore in three steps through a block."""
    part = block(0, 0, 0, 60, 40, 40)
    for x, d, long in ((0, 24, 12), (12, 16, 28), (40, 8, 20)):
        part -= bore(x, 20, 20, d, long)
    return part, 60 * 40 * 40 - PI / 4 * (24**2 * 12 + 16**2 * 28 + 8**2 * 20)


def ring(r, foot, way):
    """What a fillet of `foot` adds in the corner at a cylinder of radius r: outside of it (way 1) or inside (-1). Pappus."""
    square, quarter = foot**2, PI * foot**2 / 4
    return 2 * PI * (square * (r + way * foot / 2) - quarter * (r + way * (foot - 4 * foot / 3 / PI)))


def edge(part, r, z):
    return part.edges().filter_by(GeomType.CIRCLE).filter_by(lambda e: abs(e.radius - r) < 1e-6 and abs(e.center().Z - z) < 1e-6)


def rings():
    """A neck on a plate with a fillet of 5 at its foot, and a blind bore with one of 2 at its floor, which no view shows open."""
    part = Pos(0, 0, 5) * Box(90, 70, 10) + Pos(0, 0, 25) * Cylinder(18, 30)
    part = fillet(edge(part, 18, 10), 5) - Pos(0, 0, 25) * Cylinder(10, 30)
    part = fillet(edge(part, 10, 10), 2)
    return part, 90 * 70 * 10 + PI * (18**2 - 10**2) * 30 + ring(18, 5, 1) + ring(10, 2, -1)


def lug():
    """A plate with a round end as wide as itself, and a boss with a rounded rim."""
    part = block(0, 0, 0, 60, 40, 10) + Pos(60, 20, 5) * Cylinder(20, 10) + Pos(20, 20, 15) * Cylinder(10, 10)
    return fillet(edge(part, 10, 20), 2), 60 * 40 * 10 + PI * 20**2 * 10 / 2 + PI * 10**2 * 10 - ring(10, 2, -1)


def saddle(pin=0):
    """A round boss on a round bar: the fillet between them is a spline. `pin`: another fillet, a ring, at the foot of a pin on the boss. School
    arithmetic has no volume for it, so this one is by the kernel."""
    part = Rot(0, 90, 0) * Cylinder(25, 80) + Pos(0, 0, 20) * Cylinder(10, 40)
    part = fillet(part.edges().filter_by(GeomType.BSPLINE), 5)
    if pin:
        part += Pos(0, 0, 45) * Cylinder(5, 10)
        part = fillet(edge(part, 5, 40), pin)
    return part, part.volume


def swelling():
    """A block with a rounding that grows from 2 to 6 along its edge: no one number is its size."""
    part = block(0, 0, 0, 60, 40, 20)
    maker = BRepFilletAPI_MakeFillet(part.solids()[0].wrapped)
    maker.Add(2.0, 6.0, part.edges().filter_by(Axis.X)[0].wrapped)
    return Solid(maker.Shape())


def sliding():
    """A plate whose round end the file has as a spline: it bends alike everywhere, but between two parallel walls no radius says where it stands."""
    end = Edge.make_bezier((60, 0), (100, 0), (100, 40), (60, 40), weights=[1, 1 / 3, 1 / 3, 1])  # half of a circle, exactly
    return Solid.extrude(Face(Wire([*Polyline((60, 40), (0, 40), (0, 0), (60, 0)).edges(), end])), Vector(0, 0, 10))


def turned(*corners, spline, weights):
    """A body turned about z: straight from corner to corner (x, z), and from the last one back to the first along a spline."""
    at = lambda p: (p[0], 0, p[1])
    lines = Polyline(*map(at, corners)).edges()
    return Solid.revolve(Face(Wire([*lines, Edge.make_bezier(*map(at, (corners[-1], *spline, corners[0])), weights=weights)])), 360, Axis.Z)


def groove(deep=8):
    """A ring groove between 40 and 52 in a disc, with a round floor of 3: `sliding`, turned round an axis. Nothing but a number says how deep it is."""
    low = 20 - deep + 3
    tool = turned((26, low), (26, 21), (20, 21), (20, low), spline=((20, low - 6), (26, low - 6)), weights=HALF)
    return Pos(0, 0, 10) * Cylinder(40, 20) - tool, PI * 40**2 * 20 - 2 * PI * 23 * (6 * (deep - 3) + PI * 3**2 / 2)


def bent(bend, d=20, to=60):
    """A round bar with a bend, its two axes `to` long to where they cross. The bend is a spline in four pieces; it touches the rest at its ends only."""
    r, straight = d / 2, to - bend
    ways = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 0)]
    at = lambda *ps: (straight, r * sum(p[0] for p in ps), r * sum(p[1] for p in ps))
    round_ = Wire([Edge.make_bezier(at(a), at(a, b), at(b), weights=QUARTER) for a, b in zip(ways, ways[1:])])
    part = Pos(straight / 2, 0, 0) * Rot(0, 90, 0) * Cylinder(r, straight) + Solid.revolve(Face(round_), 90, Axis((straight, bend, 0), (0, 0, 1)))
    return part + Pos(to, bend + straight / 2, 0) * Rot(90, 0, 0) * Cylinder(r, straight), PI * r**2 * (2 * straight + PI / 2 * bend)


def ball_bore(deep=30):
    """A blind bore of 20 with a ball for its floor, and a slot beside its middle that goes 5 below the rim of the ball. The ball runs nowhere, and it touches
    one round in two arcs: the normals there point all ways, but none of them down. The volume is without the slot."""
    low = 40 - deep + 10
    tool = turned((10, low), (10, 41), (0, 41), (0, low - 10), spline=((10, low - 10),), weights=QUARTER)
    part = Pos(0, 0, 20) * Box(60, 50, 40) - tool
    assert abs(part.volume - (60 * 50 * 40 - PI * 10**2 * (deep - 10) - 2 / 3 * PI * 10**3)) < 0.1
    return part - block(1, -25, low - 5, 6, 50, 60), None


def strip(wide):
    """A block with a strip along one edge, a parabola across the corner: no one radius. `wide` is its way across."""
    leg = wide / (1 + math.asinh(1) / math.sqrt(2))  # so long is a parabola between two legs of 1 at a right angle
    across = Edge.make_bezier((60 - leg, 0, 20), (60, 0, 20), (60, 0, 20 - leg))
    return Solid.extrude(Face(Wire([*Polyline((60, 0, 20 - leg), (60, 0, 0), (0, 0, 0), (0, 0, 20), (60 - leg, 0, 20)).edges(), across])), Vector(0, 40, 0))


def sliver(wide, turn=0.045):
    """A block whose top begins to slope half of the way along, with a piece of a cylinder between: `wide` across, and a turn of 2.6 degrees."""
    r = wide / turn
    at = lambda t: (30 + r * math.sin(t), 0, 20 - r * (1 - math.cos(t)))
    x, _, z = at(turn)
    top = Edge.make_three_point_arc((30, 0, 20), at(turn / 2), (x, 0, z))
    return Solid.extrude(Face(Wire([*Polyline((x, 0, z), (60, 0, z - (60 - x) * math.tan(turn)), (60, 0, 0), (0, 0, 0), (0, 0, 20), (30, 0, 20)).edges(), top])), Vector(0, 40, 0))


def flats():
    """A disc of 40 with two flats, 32 apart: two arcs that are more than half of a round. On it a boss with a rounded rim."""
    part = (Cylinder(20, 10) & Box(50, 32, 10)) + Pos(0, 0, 10) * Cylinder(8, 10)
    return fillet(edge(part, 8, 15), 2), 2 * (20**2 * math.asin(0.8) + 16 * 12) * 10 + PI * 8**2 * 10 - ring(8, 2, -1)


def bevels():
    """A block with a chamfer of 3 at each of its four upright edges."""
    part = block(0, 0, 0, 60, 40, 20)
    return chamfer(part.edges().filter_by(Axis.Z), 3), 60 * 40 * 20 - 4 * 3 * 3 / 2 * 20


def free_forms(folder, labels):
    """A spline that no number tells: the maker draws nothing, and the check takes no sheet for it, whatever stands on the sheet."""
    not_drawn(folder / "swelling.step", swelling(), "a rounding without one radius", "free forms")
    not_taken(load(folder / "swelling.step")[0], labels, "a free form")


def sliding_forms(folder, labels):
    """Splines with a true radius that their neighbours do not hold. The maker draws nothing. The check has to see it by itself, so here the maker
    is made to believe that each one is held."""
    held = "a rounding that its neighbours do not hold"
    solids = {"sliding": (sliding(), None), "groove": groove(), "bent-30": bent(30), "bent-20": bent(20), "ball-bore": ball_bore()}
    for name, (solid, volume) in solids.items():
        path = folder / f"{name}.step"
        not_drawn(path, solid, held)
        assert volume is None or abs(load(path)[0].volume - volume) < 1e-6 * volume, (name, volume)
        right, step_free.is_held = step_free.is_held, lambda *_: True
        try:
            part = load(path)[0]
        finally:
            step_free.is_held = right
        assert not any(f.unread for f in part.faces), name
        not_taken(part, labels, held)


def at_the_limit(folder):
    """A strip and a sliver of a cylinder that are narrower than 0.1 mm are flaws of the file, and wider ones are not."""
    paths = {(build, wide): folder / f"{build.__name__}-{wide}.step" for build in (strip, sliver) for wide in (0.098, 0.102)}
    for (build, wide), path in paths.items():
        export_step(build(wide), str(path))
    assert len(make(paths[strip, 0.098], "plain", "mm")[0].labels["sizes"]) == 3
    not_drawn(paths[strip, 0.102], strip(0.102), "a rounding without one radius", "free forms")
    kinds = lambda path: [(f.kind, f.unread) for f in load(path)[0].faces if f.kind != "plane"]
    assert kinds(paths[sliver, 0.098]) == [("free", False)] and kinds(paths[sliver, 0.102]) == [("cylinder", False)]
    part, labels = load(paths[sliver, 0.102])[0], make(paths[sliver, 0.102], "plain", "mm")[0].labels
    assert texts(labels, "R2.267"), texts(labels)
    refused(part, {**labels, "sizes": [one for one in labels["sizes"] if "R2.267" not in one["text"]]}, "a sliver of 0.102 mm without its radius")


def astray(folder):
    """The kernel sends an outline of some splines far off the part, not on every machine; so here the lines of one view are put 3 m away by hand."""
    solid = block(0, 0, 0, 60, 40, 20)
    for name, wide, high in (("front", (0, 60), (0, 20)), ("back", (-60, 0), (0, 20)), ("below", (0, 60), (-40, 0))):
        low, top = (wide[0], high[0]), (wide[1], high[1])
        assert not goes_astray(solid.bounding_box(), name, low, top), name
        assert goes_astray(solid.bounding_box(), name, (low[0] - 3000, low[1]), top) and goes_astray(solid.bounding_box(), name, low, (top[0], top[1] + 1)), name

    class Wrong(step_plan.View):
        def __init__(self, part, name):
            super().__init__(part, name)
            self.strays = goes_astray(part.bounding_box(), name, (self.low[0] - 3000, self.low[1]), self.high)

    right, step_plan.View = step_plan.View, Wrong
    try:
        not_drawn(folder / "astray.step", solid, "a view that the kernel draws wrongly")
    finally:
        step_plan.View = right


def not_drawn(path, solid, *reasons):
    export_step(solid, str(path))
    try:
        make(path, "plain", "mm")
        raise AssertionError(f"{path.stem} got a drawing")
    except LeftOut as why:
        assert str(why) in reasons, why


def not_taken(part, labels, reason):
    try:
        Check(part, labels)
        raise AssertionError(f"the check does not see {reason}")
    except NotEnough as why:
        assert reason in str(why), why


def texts(labels, *words):
    return [one["text"] for one in labels["sizes"] if all(w in one["text"] for w in words)]


def rewritten(part, labels, old, new):
    """The sheet with another text at the size that holds `old`: it has to be refused."""
    other = copy.deepcopy(labels)
    one = next(one for one in other["sizes"] if old in one["text"])
    one["text"] = new(one["text"])
    refused(part, other, f"{old}: {one['text']}")


def main():
    drawn = 0
    with tempfile.TemporaryDirectory(prefix="step-true-") as scratch:
        folder, said = pathlib.Path(scratch), {}
        parts = {"ears": ears, "same-ears": lambda: ears(10, 10), "thin-wall": lambda: wall(40), "low-wall": lambda: wall(22), "stepped": stepped, "rings": rings, "lug": lug,
                 "saddle": saddle, "two-fillets": lambda: saddle(2), "flats": flats, "bevels": bevels}
        for name, build in parts.items():
            drawn += goes_through(folder, name, build, ("40",) if name in ("lug", "flats") else ())[0]  # as wide as their R20 and their Ø40 say
            path = folder / f"{name}.step"
            said[name] = load(path)[0], make(path, "plain", "mm")[0].labels
        blind = lambda text: text + " THRU"
        for name in ("ears", "thin-wall", "low-wall"):
            part, labels = said[name]
            assert texts(labels, "\u00d810") and not texts(labels, "\u00d810", "THRU"), (name, texts(labels, "\u00d8"))
            rewritten(part, labels, "\u00d810", blind)
        assert texts(said["ears"][1], "\u00d85", "THRU") and texts(said["same-ears"][1], "\u00d810", "THRU"), "a hole with a free way is THRU"
        part, labels = said["stepped"]
        assert texts(labels, "THRU") == texts(labels, "\u00d88", "THRU") != [], texts(labels, "\u00d8")
        part, labels = said["rings"]
        assert texts(labels, "R5") and texts(labels, "ALL FILLETS R2", "UNLESS NOTED"), texts(labels, "R")
        rewritten(part, labels, "ALL FILLETS", lambda text: text.replace(" UNLESS NOTED", ""))
        part, labels = said["lug"]
        assert texts(labels, "R20") and texts(labels, "ALL ROUNDS R2", "UNLESS NOTED"), texts(labels, "R")
        rewritten(part, labels, "ALL ROUNDS", lambda text: text.replace(" UNLESS NOTED", ""))
        part, labels = said["saddle"]
        assert texts(labels, "ALL FILLETS R5"), texts(labels, "R")
        for wrong in ("R2", "R4.9", "R5.1"):
            rewritten(part, labels, "ALL FILLETS", lambda text: text.replace("R5", wrong))
        for f in part.roundings(-1):
            f.r = 4.8  # as if it had been read wrongly
        not_taken(part, labels, "a rounding of another radius than was read")
        part, labels = said["two-fillets"]
        assert texts(labels, "ALL FILLETS R5", "UNLESS NOTED") and texts(labels, "R2"), texts(labels, "R")
        for wrong in ("ALL FILLETS R2", "ALL FILLETS R2 UNLESS NOTED", "ALL FILLETS R5"):
            rewritten(part, labels, "ALL FILLETS", lambda text: wrong)
        part, labels = said["flats"]
        assert texts(labels, "\u00d840") and texts(labels, "ALL ROUNDS R2", "UNLESS NOTED"), texts(labels, "R")
        rewritten(part, labels, "ALL ROUNDS", lambda text: text.replace(" UNLESS NOTED", ""))
        part, labels = said["bevels"]
        assert texts(labels, "4X", "45"), texts(labels)
        for wrong in ("", "2X ", "3X ", "5X "):
            rewritten(part, labels, "4X ", lambda text: text.replace("4X ", wrong))
        free_forms(folder, labels)
        sliding_forms(folder, labels)
        at_the_limit(folder)
        astray(folder)
    print(f"{drawn} sheets of {len(parts)} parts say nothing false, and a false THRU or ALL is refused")


if __name__ == "__main__":
    main()
