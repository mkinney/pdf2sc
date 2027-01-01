"""What makes test_plates.py red with new seeds, and what with the fixed ones (#531), without SolidCraft: python3 plugin/importer/ci/test_new_seeds.py

The sheets are real ones of plates.py; what SolidCraft would say of them is made up here. Original code."""

import contextlib
import io
import os
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "scripts")]
import groups  # noqa: E402
import test_plates  # noqa: E402

NEW = 20820 * 4
WHY = "No part: one length stands at no view of the part."
FORMS = {form: test_plates.FORMS[form] for form in ("plain", "slope", "slope-odd")}


def tried(first, form, now, built=None, typed=None):
    """(is it red, what it tells groups.py) when the first sheet of this form gives that, and each other one what is right.
    `built`, `typed`: the name of a volume in the truth, for the part of the first drop and the one after a typed thickness."""
    def truth(path):
        return test_plates.json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))

    def one(_, path, __):
        if path.stem != f"{form}-{first}":
            return ("asked" if "must_ask" in truth(path) else "right"), "To check: nothing."
        if now == "crash":
            raise AssertionError("SolidCraft ended")
        return now, WHY

    def opened(_, path, how_thick=None):
        if path.stem != f"{form}-{first}":
            return (truth(path)["volume_mm3"] if how_thick is None else None), test_plates.NAMED
        name = built if how_thick is None else typed
        return (truth(path)[name] if name else None), WHY

    with tempfile.TemporaryDirectory() as folder:
        file = pathlib.Path(folder) / "told"
        test_plates.one, test_plates.opened, test_plates.ready, test_plates.FORMS = one, opened, lambda *_: None, FORMS
        sys.argv, os.environ["TOLD"] = ["test_plates.py", "package", folder, "--seeds", "2", "--first", str(first)], str(file)
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                test_plates.main()
            red = False
        except SystemExit as end:
            red = bool(end.code)
        finally:
            del os.environ["TOLD"]
        return red, groups.told(file)


def test_question():
    """A new seed: green and a find, with its seed and its reason. A fixed seed: red."""
    for form, bad in (("plain", "it has to be the plate"), ("slope-odd", "the report does not name the view")):
        now = "asked" if form == "slope-odd" else "question"
        again = f"python3 -I tests/sheets/plates.py {form} --seed "
        red, (sheets, rows, finds) = tried(NEW, form, now)
        assert not red and sheets == 6 and not rows, (form, rows)
        assert finds == [{"sheet": f"{form} {NEW}: {now}: {bad}. {WHY}", "again": f"{again}{NEW}", "wrong_part": False}], finds
        red, (_, rows, finds) = tried(0, form, now)
        assert red and [r["again"] for r in rows] == [f"{again}0"] and not finds, (form, rows, finds)


def test_wrong():
    """A wrong part, marked or not, and a flat plate, at once or after a typed thickness: red, also with a new seed."""
    flat = "flat_plate_mm3"
    for first in (NEW, 0):
        for form, now, built, typed in (("plain", "wrong", "volume_mm3", None), ("plain", "wrong, marked", None, None), ("slope", "wrong", None, None),
                                        ("slope-odd", "wrong", None, None), ("slope-odd", "wrong, marked", None, None),
                                        ("slope", "marked", flat, None), ("slope-odd", "wrong, marked", flat, None), ("slope-odd", "asked", None, flat)):
            red, (_, rows, finds) = tried(first, form, now, built, typed)
            assert red and [r["sheet"] for r in rows] == [f"{form} {first}"] and not finds, (first, form, now, built, typed, rows, finds)
            assert rows[0]["wrong_part"] == (now == "wrong"), rows


def test_crash():
    for first in (NEW, 0):
        try:
            tried(first, "plain", "crash")
        except AssertionError as why:
            assert str(why) == "SolidCraft ended"
        else:
            raise AssertionError("a crash has to end the test")


if __name__ == "__main__":
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_") and callable(t)]:
        test()
        print(f"{name}: ok")
