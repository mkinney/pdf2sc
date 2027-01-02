"""The sheet of tests/drawn-letters with text and with letters that are filled shapes (#492): both give the same part, and where the letters
were read from shapes, the name of the part and each size say so. Original code."""

import math

from only_end import without_unit
from units import MARK, near, volume_and_box

# A plate 98 x 52 x 10 with a hole of 12 and a slot 14 wide and 44 long, both through.
RIGHT = (98 * 52 - math.pi * 6**2 - (30 * 14 + math.pi * 7**2)) * 10
BOX = (10, 52, 98)
READ = "Check each size: they were read from drawn letters"


def drawn_letters(host, path, name, measure, listing):
    reply, (measured, listed) = host.open(path, measure, listing)
    got, box = volume_and_box(name, measured)
    assert near(got, RIGHT), (name, got, RIGHT)
    assert all(near(a, b) for a, b in zip(sorted(box), BOX)), (name, box)
    drawn, rows = ".outlines." in name, [i["title"] for i in reply["loss_report"]["items"]]
    assert rows.count(READ) == drawn, (name, rows)
    marks = [p["comment"].startswith(MARK) for p in without_unit(name, listed)]
    assert marks, (name, listed)
    if drawn:
        assert all(marks) and reply["name"].startswith("CHECK:"), (name, reply["name"], listed)
    print(f"{name}: built with its volume and box{', and each size asks' if drawn else ''}", flush=True)
