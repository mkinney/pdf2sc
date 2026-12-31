"""Made-up sheets of turned parts, one trouble each (#376), with the same three files as make.py:

python3 -I tests/sheets/turned.py <case> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/turned.py --list                              the cases, and what has to come out

The looks, the paper and the title block are those of make.py; the parts are in turned_*.py, crosscuts.py and sinks.py. Original code, no packages.
"""

import argparse
import dataclasses
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import crosscuts  # noqa: E402
import sinks  # noqa: E402
import turned_limits  # noqa: E402
import turned_rounds  # noqa: E402
from make import FORMAT, moved, placed, save  # noqa: E402
from paper import Paper, around, pen  # noqa: E402
from parts import Rod  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402
from turned_view import Turned  # noqa: E402

PAPER = 1191, 842  # A3
GROUPS = turned_limits, turned_rounds, crosscuts, sinks
# What has to come out: "part" is the right part, with a mark or without; "marked" is the right part with a mark; "question" is no part.
CASES = {name: case for group in GROUPS for name, case in group.cases().items()}


def views_of(s, part, k):
    side = "right" if s.look["angle"] == "third" else "left"
    named = [(side if v == "side" else v, v) for v in part.views]
    drawer = part.drawer() if hasattr(part, "drawer") else Turned
    return {n: drawer(s, part, n, [one for one in part.sizes if one.view == v], k) for n, v in named}


def with_axis(part, angle):
    """The part with a round along its axis and its cross holes, so that each view gets its middle lines. A plate has its own."""
    if hasattr(part, "for_angle"):
        part = part.for_angle(angle)
    if part.lathe is None:
        return part
    r = part.lathe.widest()
    return dataclasses.replace(part, adds=(Rod(0, (r, r), 2 * r, 0, part.lathe.long()),), cuts=tuple(h for cut in part.across for h in cut.holes()))


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    _, comes, part, why = CASES[name]
    luck = Luck(f"turned/{name}/{seed}")
    look = looks("tidy", luck)
    part = with_axis(part, look["angle"])
    k = pen.MM if part.unit == "mm" else pen.INCH
    scratch, s = Paper(*PAPER, look), Paper(*PAPER, look)
    reach = {}
    for n, one in views_of(scratch, part, k).items():
        scratch.measure()
        one.draw()
        reach[n] = scratch.reach
    at = placed(list(reach), reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in reach))
    title = Title(look, fields(part, look, "1:1", luck), s.width)
    low = MARGIN + title.high + 14
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        raise ValueError(f"{name}: the paper has no room for it")
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.9) - whole[0], low + room[1] * luck.between(0.2, 0.8) - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    for n, one in views_of(s, part, k).items():
        one.x, one.y = at[n][0] + x, at[n][1] + y
        one.draw()
    s.labels = {"format": FORMAT, "made": {"turned": name, "seed": seed, "comes": comes},
                "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    truth = part.truth()
    if why:
        truth["must_ask"] = why
    return s, truth


def write(out, name, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"turned-{name}-{seed}", *sheet(name, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet of a turned part.")
    ask.add_argument("case", nargs="?", choices=CASES)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the cases")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:28} {about}: a {comes}" for n, (about, comes, *_) in CASES.items()), sep="\n")
    elif said.case:
        print(write(said.out, said.case, said.seed))
    else:
        ask.error("name a case, or --list")


if __name__ == "__main__":
    main()
