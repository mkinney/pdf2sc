"""Tests of step_judge.py without SolidCraft and without build123d: python3 tools/roundtrip/test_step_judge.py

A made-up plate with three holes, as SolidCraft would measure it: as it is, set down another way, in the mirror and with one thing wrong; and which
rows of a report count as a mark. Original code, no packages."""

import sys

sys.dont_write_bytecode = True
from step_judge import WAYS, differs, is_mark, judge  # noqa: E402
from test_free_sheets import hole  # noqa: E402

THREE = [hole(8, 5), hole(30, 5, 3.0), hole(8, 20, 5.0, 4)]
MASS = [18.5, 21.0, 7.1]  # not in the middle of the box, which is at (19, 20, 7)
CHECK, GUESS = {"code": "check", "title": "Check 10 mm"}, {"code": "guess", "title": "Guess: 2 sizes measured from the lines"}
ODD = {"code": "odd", "title": "One line that does not fit the others"}
ASKS = {"code": "unit", "title": "Check the unit: mm taken, but a note says inches"}
TAKEN = {"code": "unit", "title": "Guess: the unit is mm. Nothing on the drawing says it"}
STATES = {"code": "unit", "title": "This drawing mixes inch and mm: 1 size was taken in inch"}
BOTH = {"code": "unit", "title": "Not all sizes are in both units: 2 sizes were taken in inch"}
FIND, ABOUT = {"code": "find", "title": "To find the doubtful sizes: type check in Parameters' Filter"}, {"code": "drawing", "title": "Material: steel"}
NONE = {"code": "part", "title": "No part: why."}


def plate(volume=15000.0, high=10, mass=MASS):
    """It lies as hole() of test_free_sheets.py has it: 40 x 40 x 10 from (-1, 0, 2) on."""
    return {"volume_mm3": volume, "bbox": {"min": [-1, 0, 2], "max": [39, 40, 2 + high]}, "center_of_mass": mass}


def turned(body, holes, order=(2, 0, 1)):
    """The same part, set down another way: its x, y and z are the z, x and y of before."""
    to = lambda p: [p[k] for k in order]
    return {**body, "bbox": {k: to(v) for k, v in body["bbox"].items()}, "center_of_mass": to(body["center_of_mass"])}, [{**h, "center": to(h["center"]), "axis": to(h["axis"])} for h in holes]


def mirrored(body, holes):
    """Left is right: x becomes 38 - x, and the box stays."""
    flip = lambda p: [38 - p[0], *p[1:]]
    return {**body, "center_of_mass": flip(body["center_of_mass"])}, [{**h, "center": flip(h["center"])} for h in holes]


MODEL = plate(), THREE


def test_differs():
    assert len(WAYS) == 24
    assert differs(*MODEL, *MODEL) is None and differs(plate(15010), THREE[::-1], *MODEL) is None
    assert differs(*turned(*MODEL), *MODEL) is None and differs(*MODEL, *turned(*MODEL)) is None
    middle = plate(mass=[19, 20, 7])
    for body, holes, model, why in (
        (plate(15020), THREE, MODEL, "volume +0.13 %"), (plate(high=10.2), THREE, MODEL, "another box"),
        (plate(mass=[18.5, 21.0, 7.3]), THREE, MODEL, "another middle of mass"), (*mirrored(*MODEL), MODEL, "another middle of mass"),
        (*mirrored(middle, THREE), (middle, THREE), "other holes"),  # only its holes tell that it is the mirror image
        (plate(), THREE[:2], MODEL, "other holes"), (plate(), [*THREE, hole(30, 30)], MODEL, "other holes"), (plate(), [hole(8, 7), *THREE[1:]], MODEL, "other holes"),
        (plate(), [hole(8, 5, 5.2), *THREE[1:]], MODEL, "other holes"), (plate(), [*THREE[:2], hole(8, 20, 5.0, 5)], MODEL, "other holes"),
    ):
        assert differs(body, holes, *model) == why, (why, differs(body, holes, *model))


def test_marks():
    for row, yes in ((CHECK, True), (GUESS, True), (ODD, True), (ASKS, True), (TAKEN, True), (STATES, False), (BOTH, False), (FIND, False), (ABOUT, False), (NONE, False)):
        assert is_mark(row) == yes, row


def test_judge():
    said = lambda bodies, holes, *rows, **more: judge(bodies, holes, MODEL, {"items": list(rows)}, **more)[0]
    right, wrong = [plate()], [plate(16000)]
    assert said(right, THREE) == said(right, THREE, STATES, ABOUT) == "right"
    assert said(wrong, THREE) == said(right, THREE[:2]) == said([plate()] * 2, THREE) == said(right, THREE, errors=True) == "WRONG"
    assert said(*(lambda b, h: ([b], h))(*mirrored(*MODEL))) == "WRONG"
    # A plain statement about the unit beside a wrong part warns nobody.
    assert said(wrong, THREE, STATES) == said(wrong, THREE, BOTH, ABOUT, FIND) == "WRONG"
    for row in (CHECK, GUESS, ODD, ASKS, TAKEN):
        assert said(right, THREE, row) == "marked" and said(wrong, THREE, STATES, row) == "wrong marked", row
    assert said([], [], NONE) == said([], [], NONE, STATES) == said([], []) == "no part"
    assert said([], [], NONE, CHECK) == said([], [], NONE, ASKS) == "asked"
    assert judge([], [], MODEL, {"items": [ASKS, NONE]})[1] == NONE["title"] and "16000" not in judge(wrong, THREE, MODEL, {})[1]


if __name__ == "__main__":
    for test in (test_differs, test_marks, test_judge):
        test()
    print("test_step_judge: ok")
