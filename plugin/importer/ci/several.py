"""Sheets of tests/assembly in the importer (#293): one sign of several parts gives the part with a question at each size, and a sheet with
one part gives it without. Those that give no part are in samples.json. And the sheet as full as a
real one (#288), and the block whose note is in three languages (#495). Used by test_import.py. Original code."""

import json
import math
import pathlib
import subprocess
import sys

from clicks import LIST
from only_end import without_unit
from units import MARK, MEASURE, near, volume_and_box

ROOT = pathlib.Path(__file__).resolve().parents[3]
FOLDER = ROOT / "tests/assembly"
ASKS = "Guess: it is one part. Does the sheet show several?"


def as_drawn(scratch):
    """The sheets are those that their script draws."""
    subprocess.run([sys.executable, "-I", str(FOLDER / "make.py"), str(scratch / "assembly")], check=True)
    for path in (scratch / "assembly").iterdir():
        assert path.read_bytes() == (FOLDER / path.name).read_bytes(), f"{path.name} is not what make.py draws"


def one_part(host, name):
    """A sheet that gives a part."""
    path = ROOT / "tests" / name
    right = json.loads((FOLDER / "truth.json").read_text(encoding="utf-8"))[path.stem]
    reply, (measured, listed) = host.open(path, MEASURE, LIST)
    got, box = volume_and_box(name, measured)
    assert near(got, right["volume_mm3"]), (name, got, right)
    assert all(near(a, b) for a, b in zip(sorted(box), sorted(right["box_mm"]))), (name, box, right)
    report, asks = reply["loss_report"], right["is"] == "marked"
    marks = [p["comment"].startswith(MARK) for p in without_unit(name, listed)]
    assert marks and set(marks) == {asks}, (name, listed)
    assert any(i["title"] == ASKS for i in report["items"]) == asks, (name, report)
    assert report["summary"].startswith("Built as one part, but " if asks else "The part is built, "), (name, report)
    print(f"{name}: built with its volume and box, {'and each size asks' if asks else 'without a question'}", flush=True)


def full_sheet(host, name):
    """A base 90 deep and 20 high with ribs, 30 long for each: 14 wide, every other one 45 and 60 high, and two rows of holes, one pair for
    each rib (tests/sheets/full.py). The name says how many ribs: full-14-0-0 has 14 and is 420 long."""
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    ribs = int(pathlib.PurePath(name).stem.split("-")[1])
    assert ribs % 2 == 0, name  # as many low ribs as high ones
    right = 90 * (30 * ribs * 20 + ribs * 7 * (25 + 40)) - ribs * 20 * math.pi / 4 * (6**2 + 9**2)
    got, box = volume_and_box(name, measured)
    assert near(got, right), (name, got, right)
    assert all(near(a, b) for a, b in zip(sorted(box), sorted((60, 90, 30 * ribs)))), (name, box)
    assert any(p["comment"].startswith(MARK) for p in without_unit(name, listed)), (name, reply["loss_report"])
    print(f"{name}: built with its volume and box, and it asks", flush=True)


def in_three_languages(host, scratch):
    """The block of tests/sheets/tongues.py with its note in English, in Chinese and in German: each has the volume and the box of its
    truth, and as many questions as in English. Not the notes of which the English one gives no part either."""
    made = scratch / "tongues"
    made.mkdir()
    for what in ("through", "through-hole", "four", "blind", "blind-behind", "bore-words", "both-faces"):
        marks = []
        for tongue in ("en", "zh", "de"):
            name = f"{what}-{tongue}"
            subprocess.run([sys.executable, "-I", str(ROOT / "tests/sheets/tongues.py"), name, "--out", str(made)], check=True, stdout=subprocess.DEVNULL)
            path = made / f"tongue-{name}-0.pdf"
            right = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
            reply, (measured, listed) = host.open(path, MEASURE, LIST)
            got, box = volume_and_box(name, measured)
            assert near(got, right["volume_mm3"]), (name, got, right, reply["loss_report"])
            assert all(near(a, b) for a, b in zip(sorted(box), (30, 45, 70))), (name, box)
            marks.append(sum(p["comment"].startswith(MARK) for p in without_unit(name, listed)))
        assert len(set(marks)) == 1, (what, marks)
        print(f"the block with its note in three languages, {what}: one volume, {marks[0]} to check in each", flush=True)
