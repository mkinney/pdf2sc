"""Tests of judge.py with made-up callouts and parts, without the data of the set: python3 -I tools/draftforge/test_judge.py
Original code, no packages."""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from judge import differs, items, reading, said  # noqa: E402

CALLOUTS = (  # the text, and each of its numbers once with what it is; None where the text does not tell it
    ("8X Ø8 THRU", "count 8, diameter 8"), ("4 HOLES Ø5", "count 4, diameter 5"), ("Ø1 (2)", "diameter 1, count 2"), ("(53)", "length 53"),
    ("PCD 110.0", "diameter 110"), ("SR21.5", "radius 21.5"), ("4X R4", "count 4, radius 4"), ("4X 13", "count 4, length 13"),
    ("2 x 45°", "chamfer 2, angle 45"), ("2X 30°", "count 2, angle 30"), ("C1.5", "chamfer 1.5"), ("M6 x 1", "thread 6, pitch 1"),
    ("2X M6x1 - 8 DP\nTAP DRILL Ø5 - 10 DP", "count 2, thread 6, pitch 1, depth 8, diameter 5, depth 10"), ("M6 X 10 DEEP", "thread 6, depth 10"),
    ("Ø16.2 X 1.1 WIDE, 2X", "diameter 16.2, length 1.1, count 2"), ("Ø67 x 2.65", "diameter 67, None 2.65"), ("Ø10 H7", "diameter 10, letter H 7"),
    ("7X SLOT 5 x 15.5", "count 7, None 5, None 15.5"), ("M8x1.25 - 6H THRU", "thread 8, pitch 1.25, letter H 6"), ("CBORE Ø8, DEPTH 4.4", "diameter 8, depth 4.4"),
)


def size(text, kind, value, count=1, at=(50, 50), doubts=(), words=(), fits=True):
    x, y = at[0] / 100, at[1] / 100
    return {"kind": kind, "text": text, "value": value, "count": count, "words": list(words), "fits": fits, "doubts": list(doubts),
            "corners": [[x - 0.01, y - 0.01], [x + 0.01, y + 0.01]]}


def sheet(*texts):
    """One callout below the other, each in a box of 20 x 4 on a sheet of 100 x 100."""
    notes = [{"kind": "linear", "text": t, "value": v, "text_box": [40, y - 2, 60, y + 2]} for (t, v), y in zip(texts, range(10, 100, 20))]
    return {"drawing": {"image": {"width": 100, "height": 100}}, "annotations": notes}


def note(text, kind="thread", count=1, at=(50, 50), doubts=()):
    out = size(text, kind, 0, count, at, doubts)
    return {k: v for k, v in out.items() if k not in ("value", "words", "fits")}


def states(meta, *sizes, left=()):
    return [v["now"] for v in reading(meta, {"sizes": list(sizes), "notes": [], "left": list(left)})[0]]


def one(text, value, *its):
    """The state of one callout, what of it is lost, and what is made up. Each reading stands in its box."""
    its = [r | {"corners": size("", "", 0, at=(50, 10))["corners"]} for r in its]
    (found,), invented = reading(sheet((text, value)), {"sizes": its, "notes": []})
    assert not invented
    return found["now"], [tuple(x) for x in found["lost"]], [tuple(x) for x in found["made up"]]


DOUBT = {"doubts": ["?"]}
RIGHT = ("right", [], [])


def callouts():
    for text, right in CALLOUTS:
        assert ", ".join(f"{kind} {number:g}" for kind, number in items(text, "length")) == right, text


def verdicts():
    meta = sheet(("Ø8", 8), ("12", 12))
    first, second = size("Ø8", "diameter", 8, at=(50, 10)), size("12", "length", 12, at=(50, 30))
    assert states(meta, first, second) == ["right", "right"]
    assert states(meta, first) == ["right", "not found"]
    assert states(meta, first | DOUBT, second | {"fits": False}) == ["right, marked"] * 2
    # Another value, another sign or another count is wrong, and a mark is told apart from none.
    assert states(meta, first | {"value": 3}, second | {"kind": "diameter"}) == ["wrong", "wrong"]
    assert states(meta, first | {"count": 2} | DOUBT, second) == ["wrong, marked", "right"]


def invented():
    meta = sheet(("Ø8", 8))
    _, more = reading(meta, {"sizes": [size("1/1", "length", 1, at=(90, 90)), size("Ø8", "diameter", 8, at=(50, 10))], "notes": []})
    assert [(m["text"], m["marked"]) for m in more] == [("1/1", False)]


def second_line():
    """What stands below the box belongs to the callout only when it shares a number."""
    meta = sheet(("Ø5 THRU, C'BORE Ø10 X 4", 5))
    hole, bore = size("Ø5", "diameter", 5, at=(50, 10)), size("Ø10", "diameter", 10, at=(50, 16))
    (found,), more = reading(meta, {"sizes": [hole, bore], "notes": []})
    assert found["now"] == "wrong" and found["lost"] == [[None, 4, False]] and not found["made up"] and not more
    _, more = reading(meta, {"sizes": [hole, bore | {"text": "Ø11", "value": 11}], "notes": []})
    assert [m["text"] for m in more] == ["Ø11"]
    (found,), more = reading(sheet(("M12 x 1.75", 12)), {"sizes": [], "notes": [note("M12 x1.7", at=(50, 15))]})
    assert found["now"] == "wrong" and found["lost"] == [["pitch", 1.75, False]] and not more
    assert found["made up"] == [["M12 x1.7", "pitch", 1.7, False]]


def nothing_is_lost_unseen():
    """A number that equals the value, the count or 1, and one that was read as another kind. The last two are the controls."""
    five, ten = size("Ø5", "diameter", 5), size("Ø10", "diameter", 10)
    for text, value, its, lost, made_up in (
        ("M6 x 1", 6, [note("M6")], ("pitch", 1), None),
        ("Ø10 X 1 DEEP", 10, [ten], ("depth", 1), None),
        ("Ø10 X 10 DEEP", 10, [ten], ("depth", 10), None),
        ("4X Ø5 X 4 DEEP", 5, [five | {"count": 4}], ("depth", 4), None),
        ("Ø5, C'BORE Ø10", 5, [five, size("10", "length", 10)], ("diameter", 10), ("10", "length", 10)),
        ("Ø5, C'BORE Ø10", 5, [five, size("R10", "radius", 10)], ("diameter", 10), ("R10", "radius", 10)),
        ("M6 x 1.25", 6, [note("M6")], ("pitch", 1.25), None),
        ("4X Ø5 X 6 DEEP", 5, [five | {"count": 4}], ("depth", 6), None),
    ):
        assert one(text, value, *its) == ("wrong", [(*lost, False)], [(*made_up, False)] if made_up else []), text
        assert one(text, value, *(r | DOUBT for r in its)) == ("wrong, marked", [(*lost, True)], [(*made_up, True)] if made_up else []), text
    assert one("M6 x 1", 6, note("M6 x1")) == RIGHT
    assert one("4X Ø5 X 4 DEEP", 5, five | {"count": 4, "words": ["X 4 DEEP"]}) == RIGHT
    assert one("4X Ø5", 5, five) == ("wrong", [("count", 4, False)], [])


def beside_a_right_one():
    """A wrong number in the box of a right one is seen, with its own mark or none."""
    right, wrong = size("12", "length", 12), size("3", "length", 3)
    for its, marked in (((right, wrong), False), ((wrong, right), False), ((right | DOUBT, wrong), False), ((right, wrong | DOUBT), True)):
        assert one("12", 12, *its) == ("wrong, marked" if marked else "wrong", [], [("3", "length", 3, marked)])
    # Once more than the callout has it, a wrong word, a wrong count; and a word that repeats the text, and the count, are none.
    assert one("12", 12, right, right)[2] == [("12", "length", 12, False)]
    assert one("12", 12, right | {"words": ["X 4"]})[2] == [("12", None, 4, False)]
    assert one("Ø5, C'BORE Ø10", 5, size("Ø5", "diameter", 5), size("Ø10", "diameter", 10, count=3))[2] == [("Ø10", "count", 3, False)]
    assert one("4X 12", 12, right | {"count": 4, "words": ["12"]}) == RIGHT


def the_right_one_first():
    """The reading without a strange number takes its own first, in each order; of two alike the one without a mark is left over."""
    right, more = size("12", "length", 12), size("12", "length", 12, words=["X 4"]) | DOUBT
    for its in ((right, more), (more, right)):
        assert one("12", 12, *its) == ("wrong, marked", [], [("12", "length", 12, True), ("12", None, 4, True)])
    for its in ((right, right | DOUBT), (right | DOUBT, right)):
        assert one("12", 12, *its) == ("wrong", [], [("12", "length", 12, False)])


def what_a_reading_says():
    """The value counts also when the text has another number, and a size without a value has read only its words."""
    assert one("12", 12, size("12", "length", 72)) == ("wrong", [], [("12", "length", 72, False)])
    assert one("12", 12, size("?", "length", 12)) == RIGHT
    assert one("122", 122, size("?122", "length", None) | DOUBT) == ("wrong, marked", [("length", 122, True)], [])
    assert one("36", 36, size(". 36", "length", None, words=[". 36"]) | DOUBT) == ("right, marked", [], [])
    assert one("FULL R", 2.5, size("R", "radius", None))[0] == "wrong"
    # A thread and a chamfer at a line, for which the reader has no word of its own.
    assert said(size("M8", "diameter", 8)) == [("thread", 8)]
    assert said(size("2", "length", 2, words=["X 45°"])) == [("chamfer", 2), ("angle", 45)]


def kind_not_told():
    """Where the sheet does not tell the kind, the number alone is compared, and the callout says so."""
    groove = size("Ø22.4", "diameter", 22.4)
    for more in (size("1.1", "length", 1.1), note("1.1 DEEP", "depth")):
        assert one("Ø22.4 X 1.1", 22.4, groove, more) == RIGHT
    assert one("Ø22.4 X 1.1", 22.4, groove) == ("wrong", [(None, 1.1, False)], [])
    # Of two equal numbers the one of the told kind is paired off first.
    assert one("SLOT 5 x Ø5", 5, size("Ø5", "diameter", 5), size("5", "length", 5)) == RIGHT
    (slot, hole), _ = reading(sheet(("SLOT 5 x 15.5", 5), ("Ø8", 8)), {"sizes": [], "notes": []})
    assert slot["not told"] == [5, 15.5] and hole["not told"] == []


def mark_of_the_lost():
    """A lost number has the mark of the reading that should have it, not one from elsewhere in the callout."""
    hole, bore = size("Ø5", "diameter", 5), size("Ø10", "diameter", 10)
    for its, marked in (((hole | DOUBT, bore), False), ((hole, bore | DOUBT), True)):
        assert one("Ø5 THRU, C'BORE Ø10 X 4", 5, *its)[1] == [(None, 4, marked)]
        # Nothing stands before a lost first number, so the one after it tells.
        assert one("7.5 x Ø10, Ø5", 7.5, *its)[1] == [(None, 7.5, marked)]


def parts():
    meta = {"check": {"volume_mm3": 6000, "bbox_mm": [0, 0, 0, 10, 20, 30]}}
    body = {"volume": 6000, "low": [5, 5, 5], "high": [15, 25, 35]}
    assert differs(meta, {"bodies": [body]}) == ""
    assert differs(meta, {"bodies": [body | {"volume": 6005.9, "high": [15.009, 25, 35]}]}) == ""
    assert differs(meta, {"bodies": [body | {"volume": 6007}]}) == "volume +0.12 %"
    assert differs(meta, {"bodies": [body | {"high": [35, 25, 15]}]}) == "turned"
    assert differs(meta, {"bodies": [body | {"high": [15.02, 25, 35]}]}).startswith("box 10.02 x")
    assert differs(meta, {"bodies": [body, body]}) == "2 bodies"


if __name__ == "__main__":
    tests = (callouts, verdicts, invented, second_line, nothing_is_lost_unseen, beside_a_right_one, the_right_one_first, what_a_reading_says,
             kind_not_told, mark_of_the_lost, parts)
    for test in tests:
        test()
    print(f"{len(tests)} tests, all as they should be")
