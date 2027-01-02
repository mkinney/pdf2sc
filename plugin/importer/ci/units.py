"""Sheets of tests/unit in the importer: a part in the right unit, a number that says so when the drawing does not name its unit, and the
unit that a person chooses, which goes before what the sheet says. Used by test_import.py. Original code."""

import collections
import pathlib

from clicks import LIST
from only_end import without_unit

ROOT = pathlib.Path(__file__).resolve().parents[3]
MEASURE = ("inspect.measure", {})
MARK = "?? check this: "
INCH = 25.4
SHOP = "drawings/15-shop-sheet.pdf"
# Only the way in which their numbers are written says the unit.
GUESSED = {"one-sign", "inch-one-text-twice", "inch-weak-sign-at-its-scale", "inch-zeros-at-the-end"}
# Too little says it, or nothing, or both units are named (docs/decisions/311-sheet-facts.md). Some are guessed wrong, and marked.
GUESSED |= {"no-sign", "inch-weak-sign", "mm-one-text-of-inches", "mm-three-decimals-inch-thread", "mm-numbers-inch-lines",
            "mm-numbers-inch-thread", "both-named", "no-sign-at-all"}
# One word names the unit, and the rest of the sheet speaks for the other one.
WORD = {"word-metric-over-threads": ("mm", "inches"), "word-metric-alone": ("mm", "inches"), "word-mm-inch-tolerance": ("mm", "inches"),
        "word-inch-numbers-mm": ("inches", "mm")}
# The title block states a unit, and its scale is that of the lines only in the other one (#421).
AGAINST = {"stated-inch-mm-lines": ("inches", "mm"), "stated-inch-mm-lines-half": ("inches", "mm"),
           "stated-mm-inch-lines": ("mm", "inches"), "stated-mm-inch-lines-half": ("mm", "inches")}
# A unit that the title block states wins, and one row tells the numbers.
STATED = "forms-stated-against-numbers"
# These say CHECK in their name for another reason than a guessed unit, and the first line gives it (#358).
WHY = {STATED: "The part is built. Check the unit: the sheet says mm, but its numbers look like inches.",
       "forms-word-alone": "The part is built, but check it: a text asks for a shape that it does not have.",
       "inch-one-size-in-mm": "The part is built, but check it. This drawing mixes inch and mm: 1 size was taken in mm."}


def volume_and_box(name, measured):
    """Its volume, and how wide, deep and high it stands."""
    assert len(measured["bodies"]) == 1, (name, measured)
    (body,) = measured["bodies"]
    return body["volume_mm3"], [b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]


def says(stem):
    """What the first line and the note of each size say about a unit that is not sure."""
    if stem in WORD:
        yes, no = WORD[stem]
        return f"one word says {yes}, and other signs say {no}", f"The drawing names {yes} only by the word "
    if stem in AGAINST:
        yes, no = AGAINST[stem]
        return f"the sheet says {yes}, and its scale fits only {no}", f"The drawing says {yes}, "
    if stem == "both-named":
        return "it names mm and inches", "names mm and inches"
    return "its unit is not named", "does not name its unit"


def near(a, b):
    return abs(a - b) <= 1e-6 * abs(b)


def unit_sheet(host, name, right):
    """A sheet of tests/unit that gives a part: in the right unit, and each number says so when the drawing does not name it."""
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    stem, times = pathlib.Path(name).stem, right.get("times", 1)
    guess, stated = stem in GUESSED or stem in WORD or stem in AGAINST, stem == STATED
    line, note = says(stem)
    mixed = name == "unit/inch-one-size-in-mm.pdf"  # that size and the lines name the unit (#301)
    first = f"Built, but {line}: it is taken as " if guess else "The part is built, but nobody has checked it yet."
    first = WHY.get(stem, first)
    assert reply["loss_report"]["summary"].startswith(first), (name, reply)
    is_plate(name, measured, right, times)
    likely = "/forms-" not in name and not mixed
    sizes = without_unit(name, listed, sure=not (likely or mixed or stated))
    left = collections.Counter(round(n * times, 6) for n in right["sizes_mm"])
    left.subtract(round(p["value"], 6) for p in sizes)
    assert min(left.values()) >= 0, (name, +left, -left)
    for p in sizes:
        assert (note in p["comment"] and p["comment"].startswith(MARK)) == likely, (name, p)
    rows = [i["title"] for i in reply["loss_report"]["items"] if i["code"] == "unit"]
    if mixed:
        assert rows == ["This drawing mixes inch and mm: 1 size was taken in mm"], (name, rows)
        rows = []
    if stated:
        assert rows == ["Check the unit: the sheet says mm, but its numbers look like inches"], (name, rows)
        rows = []
    assert len(rows) == likely and all(r.startswith("Guess: the unit is " if guess else "Check the unit: ") for r in rows), (name, rows)
    print(f"{name}: built with its volume and box, the unit {'guessed' if guess else 'likely' if likely else 'named'}", flush=True)


def is_plate(name, measured, right, times):
    got, box = volume_and_box(name, measured)
    assert near(got, right["volume_mm3"] * times**3), (name, got, right)
    assert all(near(a, b * times) for a, b in zip(sorted(box), sorted(right["box_mm"]))), (name, box, right)


def the_unit_is_chosen(host, truth):
    """What gives no part by itself gives the one of the chosen unit. A choice against the drawing is in the first line."""
    metric, thin = truth["mm-by-title"], truth["inch-by-fractions"]
    for name, unit, right, times, against in (
        ("one-sign", "Millimeters", metric, 1, False), ("one-sign", "Inches", metric, INCH, True),
        ("both-named", "Millimeters", metric, 1, True), ("both-named", "Inches", metric, INCH, True),
        ("inch-numbers-mm-lines", "Inches", thin, 1, True), ("no-sign", "Inches", None, 1, True),
        ("forms-fractions", "Inches", thin, 1, False), ("forms-fractions", "Millimeters", thin, 1 / INCH, True),
        ("mm-by-title-alone", "Inches", metric, INCH, True),
        ("inch-by-title-alone", "Millimeters", truth["inch-by-title-alone"], 1 / INCH, True),
    ):
        reply, (measured,) = host.open(ROOT / "tests/unit" / f"{name}.pdf", MEASURE, unit=unit)
        said = reply["loss_report"]["summary"]
        if right:
            is_plate(name, measured, right, times)
        assert len(measured["bodies"]) == 1 and ("You chose " in said) == against, (name, unit, said)
        told = any("You chose " in i["message"] for i in reply["loss_report"]["items"])
        assert told == (against or not name.startswith("forms-")), (name, unit, reply)
        print(f"unit/{name}, {unit}: {said}", flush=True)
    # The choice can be why there is no part.
    for name, unit in ((SHOP, "Millimeters"), ("unit/inch-one-size-in-mm.pdf", "Millimeters")):
        reply, (measured,) = host.open(ROOT / "tests" / name, MEASURE, unit=unit)
        said = reply["loss_report"]["summary"]
        assert not measured["bodies"] and said.startswith("There is no part yet") and " You chose " in said, (name, unit, reply)
        print(f"{name}, {unit}: {said}", flush=True)
