"""Lays the views of one made-up part on a sheet, with a frame and a title block, and writes the three files: for the sheets whose views are
drawn in a way of their own (meeting.py, leftout.py, eitherway.py). The looks and the pen are those of make.py. Original code, no packages.
"""

import argparse
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from asides import free  # noqa: E402
from make import FORMAT, in_lines, moved, placed  # noqa: E402
from paper import Paper, around, pen  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402

PAPER = 1191, 842  # A3


def named(part, look):
    """{the name of each view on this sheet: its name in the part}: the side is seen from the right in third angle, from the left in first."""
    return {{"side": "right" if look["angle"] == "third" else "left"}.get(v, v): v for v in part.views}


def sheet(part, look, luck, made, view, scale="1:1", off=None, beside=()):
    """`view(paper, name, its sizes, points for a unit)` gives one view of the part. `scale`: what the title block says of it. `off`: {the name of
    a view: how far it stands from its place in line}. `beside`: what is no view: (its kind, what draws it on a paper from x, y on)."""
    k = {"mm": pen.MM, "inch": pen.INCH}[part.unit]
    scratch, s = Paper(*PAPER, look), Paper(*PAPER, look)
    of = lambda on: {n: view(on, n, [one for one in part.sizes if one.view == v], k) for n, v in named(part, look).items()}
    reach = {}
    for n, one in of(scratch).items():
        scratch.measure()
        one.draw()
        reach[n] = scratch.reach
    at = placed(list(reach), reach, look["space"], look["angle"])
    at |= {n: (at[n][0] + x, at[n][1] + y) for n, (x, y) in (off or {}).items()}
    whole = around(*(moved(reach[n], *at[n]) for n in reach))
    title = Title(look, fields(part, look, scale, luck), s.width)
    low = MARGIN + title.high + 24
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        raise ValueError(f"{made}: the paper has no room for it")
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.9) - whole[0], low + room[1] * luck.between(0.2, 0.8) - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    for n, one in of(s).items():
        one.x, one.y = at[n][0] + x, at[n][1] + y
        one.draw()
    taken = [moved(reach[n], at[n][0] + x, at[n][1] + y) for n in reach]
    for kind, draw in beside:
        draw(scratch.measure(), 0, 0)
        box = scratch.reach
        if not (spot := free(box, taken, (MARGIN + 8, low, s.width - MARGIN - 8, s.height - MARGIN - 8), luck)):
            raise ValueError(f"{made}: the paper has no room beside the views")
        draw(s, *spot)
        taken.append(moved(box, *spot))
        s.is_other(kind, taken[-1])
    s.labels = {"format": FORMAT, "made": made, "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    return s


def save(out, name, s, truth):
    """The three files; gives the path of the PDF."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"{name}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main(about, sheets, write):
    """The command line of a file with such sheets. `sheets`: {name: what it is}."""
    ask = argparse.ArgumentParser(description=about)
    ask.add_argument("name", nargs="?", choices=sheets)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the sheets")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:28} {words}" for n, words in sheets.items()), sep="\n")
    elif said.name:
        print(write(said.out, said.name, said.seed))
    else:
        ask.error("name a sheet, or --list")
