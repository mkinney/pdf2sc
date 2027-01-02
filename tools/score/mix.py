"""The fixed mix of whole sheets for the scoreboard (#301), and the truth of each in the words that tools/score/src/truth.rs knows. The
sheets come from tests/sheets/make.py, which also says what is true: nothing is drawn here. They look like those of CAD programs: true
lines and text that the file names; inch and mm; first and third angle and sheets that do not say it; two and three views; pictures of
the part beside them, details and sections; plates, blocks and turned parts. Behind them come sheets with one trouble each, as real ones
have them: from each maker of such sheets the same number, evenly spread over the list of those that one right part comes from. Original code, no packages.
"""

import importlib
import pathlib
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "sheets"))
import make  # noqa: E402

TURNED, FLAT = ("washer", "bushing", "pin", "shaft", "flange", "post"), ("plate", "slotted", "cover")
PARTS = ("washer", "bushing", "pin", "plate", "bracket", "block", "shaft", "flange", "slotted", "step", "clamp", "cover", "post")
# Each look has a name, the style of make.py, its seed, and what is not as the style has it.
LOOKS = (
    ("tidy", "tidy", 0, {}),
    ("first angle", "tidy", 1, {"angle": "first"}),
    ("no angle said", "tidy", 2, {"angle": "third", "names_angle": False, "angle_symbol": False}),
    ("first, not said", "tidy", 3, {"angle": "first", "names_angle": False, "angle_symbol": False}),
    ("no unit said", "no-unit", 0, {}),
    ("with a picture", "pictures", 0, {}),
    ("with a detail", "detail", 0, {}),
    ("with a section", "section", 0, {}),
    ("dashes as lines", "strokes", 0, {}),
    ("hidden edges left out", "tidy", 4, {"hidden": False}),
    ("letters as strokes", "tidy", 5, {"letters": "lines"}),
)
# What makes the same look one in which slice 1, or slice 2, has nothing to find out.
PLAIN = {"dashes as lines": ("1", {"strokes": False}), "letters as strokes": ("2", {"letters": "helvetica"})}
FROM = {"the front": "front", "the back": "back", "the right": "right", "the left": "left", "above": "above", "below": "below"}
# The makers of sheets with a trouble, each its file in tests/sheets, and what each makes for the mix.
MORE = {
    "levels": "one-step pad rim pocket-and-step corners holes side-hole",
    "eitherway": "groove-mm-fits groove-inch-fits slanted-mm-fits slanted-inch-fits even-inch-fits middle-mm-fits middle-inch-fits",
    "leftout": "shaft-mm-all shaft-mm-view shaft-inch-all plate-mm-all plate-mm-view plate-inch-all plate-inch-view",
    "meeting": "slant-mm-drawn slant-inch-simple groove-mm-none into-mm-drawn into-inch-none across-inch-drawn alike-mm-simple",
    "middles": "one-line in-middle to-edge between-steps between said-end said-between",
    "notes": "two-mouths deep-dash bare-mouth-and-cone four-dash-deep bare-thru-bore bare-sink-angle-size four-sink",
    "plates": "slope short-slope channel-below step-below side-channel-below slope-tall plain",
    "rims": "knob-mm-3 knob-mm-4-two knob-mm-8 knob-inch-4-holes knob-inch-6-two disc-mm-4-rows disc-inch-3-rows",
    "settled": "turned-twice turned-once-pieces angle-once angle-drill-thru-dashes three-drill-thru three-drill-thru-stop block-twice-pieces",
    "slips": "right-line-one right-line-two right-line-pair right-line-between right-line-half-end right-line-whole right-end-one",
    "tapped": "turned-inch-through-even turned-inch-said turned-mm-through-short turned-mm-said-through block-inch-through-run-out block-inch-stepped block-mm-sized",
    "worded": "inch-usual-thru inch-glued-thru inch-said-thru-twice inch-loose-words mm-bare-thru mm-limit-thru mm-loose-thru-twice",
    "causes": "detail other-scale table broken moved in-pieces hatched",
    "edges": "baseline far-edge from-edge same-size short-edge slot-far inch-chain",
}


def names():
    """(name, part, look) of each sheet of a part in a look, in a fixed order; and (name, maker, None) of those with a trouble."""
    plain = [(f"{part}, {look[0]}", part, look) for part in PARTS for look in LOOKS if make.fits(part, look[1])]
    return plain + [(f"{maker}/{name}", maker, None) for maker, some in MORE.items() for name in some.split()]


def sheet_of(maker, name):
    """(the sheet, its truth)"""
    module = importlib.import_module(maker)
    if maker == "levels":
        _, part, comes = module.PARTS[name]
        return module.sheet(name, part(), comes)[:2]
    return module.sheet(name, 0)[:2]


def true(part, labels, truth):
    """The truth in the form that the program is told it, and the judge reads."""
    views = [{"box": v["box"], "from": FROM[v["seen_from"]]} for v in labels["views"] if "of" not in v and v["seen_from"] in FROM]
    sizes = [{**{k: s.get(k) for k in ("text", "value", "kind", "count", "box", "turn")}, **(s.get("measures") or {})} for s in labels["sizes"]]
    kind = "turned" if part in TURNED else "flat" if part in FLAT else "block" if part in PARTS else None
    return {**truth, "projection": labels["projection"], "kind": kind, "views": views, "sizes": sizes,
            "thickness": min(truth["box_mm"]) if kind == "flat" else None}


def one(job):
    """(name, the job for the program: where its PDF is, its truth, and the same of its plain twins). `job`: a row of names(), and the folder."""
    (name, part, look), folder = job

    def saved(sheet, truth, end=""):
        path = pathlib.Path(folder) / f"{name.translate(str.maketrans(' ,/', '---'))}{end}.pdf"
        path.write_bytes(sheet.pdf())
        return {"pdf": str(path), "truth": true(part, sheet.labels, truth)}
    if not look:
        return name, {**saved(*sheet_of(part, name.split("/", 1)[1])), "plain": {}}
    _, style, seed, other = look
    plain = {s: saved(*make.sheet(part, style, seed, {**other, **more}), f"-{s}") for s, more in [PLAIN[look[0]]]} if look[0] in PLAIN else {}
    return name, {**saved(*make.sheet(part, style, seed, other)), "plain": plain}
