"""Plates with one number that is a little off its line, so little that the part can still look like its drawing (#383).

python3 -I tests/sheets/slips.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/slips.py --list                              the forms, and what has to come out

The wrong number runs from a middle line, or from the left end of the plate, where the same slip has always had its mark. The truth is the
part as it is drawn. No part may come from a sheet unless this very size says "check this". `right-` in front of a form: the same sheets
without the slip, which have to give their part. All shapes and sizes are made up here. Original code, no packages.
"""

import argparse
import dataclasses
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paper import pen  # noqa: E402
from make import PAPERS, attempt, clear, save  # noqa: E402
from middles import Plate, along, named, to_hole  # noqa: E402
from styles import Luck, looks  # noqa: E402

# mm the number is off, and the scale of the sheet with how many times a small plate the part is: at most 0.2 mm on the paper.
SLIPS = ((0.2, (1, "1:1"), 1), (0.4, (0.5, "1:2"), 2), (0.5, (0.2, "1:5"), 4), (1, (0.2, "1:5"), 4))
SEEDS = range(2 * len(SLIPS))


def line_one(p):
    """One hole with a size from the middle line."""
    one = p.hole(p.x + p.b, p.c)
    return (one,), (along(0, p.x, one.at[0]), to_hole((0, 0), one, "left"), named(one))


def line_two(p):
    """Two unlike holes, left and right of the line, with a size each: the one of the right hole is off."""
    one, two = p.hole(p.x - p.a, p.c), p.hole(p.x + p.b, p.e, p.large)
    return (one, two), (along(0, p.x, two.at[0]), to_hole((p.x, 0), one, "below"), to_hole((0, 0), one, "left"),
                        to_hole((p.long, 0), two, "right"), named(one, "left"), named(two))


def line_pair(p):
    """Two equal holes with one size from the line: both are wrong by it."""
    two = [p.hole(p.x + way * p.b, p.c) for way in (-1, 1)]
    return two, (along(0, p.x, two[1].at[0]), to_hole((0, 0), two[0], "left"), named(two[1], count=2))


def line_between(p):
    """Two equal holes with one size from one to the other, which lies evenly about the line."""
    two = [p.hole(p.x + way * p.b, p.c) for way in (-1, 1)]
    return two, (along(0, two[0].at[0], two[1].at[0]), to_hole((0, 0), two[0], "left"), named(two[1], count=2))


def line_half(p):
    """One hole with a size from the line, and one from the line to the right end in place of the whole length: the hole is off."""
    one = p.hole(p.x - p.a, p.c)
    return (one,), (along(0, one.at[0], p.x), along(0, p.x, p.long, row=1), to_hole((0, 0), one, "left"), named(one))


def line_half_end(p):
    """The same sizes: the one from the line to the end is off."""
    holes, (hole, half, *more) = line_half(p)
    return holes, (half, hole, *more)


def line_whole(p):
    """One hole with a size from the line: the whole length is off."""
    holes, sizes = line_one(p)
    return holes, (p.whole()[0], *sizes)


def end_one(p):
    """One hole with a size from the left end."""
    one = p.hole(p.x + p.b, p.c)
    return (one,), (along(0, 0, one.at[0]), to_hole((0, 0), one, "left"), named(one))


def end_two(p):
    """Two unlike holes with a size from the left end each: the one of the right hole is off."""
    one, two = p.hole(p.x - p.a, p.c), p.hole(p.x + p.b, p.e, p.large)
    return (one, two), (along(0, 0, two.at[0], row=2), to_hole((0, 0), one, "below"), to_hole((0, 0), one, "left"),
                        to_hole((p.long, 0), two, "right"), named(one, "left"), named(two))


OFF = {"line-one": line_one, "line-two": line_two, "line-pair": line_pair, "line-between": line_between,
       "line-half": line_half, "line-half-end": line_half_end, "line-whole": line_whole, "end-one": end_one, "end-two": end_two}
# No size there is the whole length beside the first one.
OWN_LENGTH = ("line-half", "line-half-end", "line-whole")
# For each form: what it is, the holes and the sizes, and why it must ask. The first size is the one that is off.
FORMS = {name: (make.__doc__.split(":")[0].rstrip("."), make, "one number is not as long as its line") for name, make in OFF.items()}
FORMS |= {f"right-{name}": (about, make, None) for name, (about, make, _) in FORMS.items()}


def sheet(form, seed=0):
    """(the sheet, the truth of its part). `off` in the truth: the number that is wrong, in mm."""
    _, make, must_ask = FORMS[form]
    words, (slip, scale, times) = f"slips/{form}/{seed}", SLIPS[seed // 2 % len(SLIPS)]
    luck = Luck(words)
    look, p = looks("tidy", luck), Plate("mm", luck)
    look["sheet"], look["hidden"] = words, True
    for name in ("long", "deep", "high", "small", "large", "a", "b", "c", "e", "x", "y"):
        setattr(p, name, getattr(p, name) * times)
    holes, (one, *sizes) = make(p)
    right = abs(one.b[0] - one.a[0])
    wrong = round(right + (-slip if seed % 2 else slip), 3)
    if must_ask:
        one = dataclasses.replace(one, said=wrong)
    chains = (p.upright(),) if "line" in form else ()
    whole = p.whole()[1:] if form.removeprefix("right-") in OWN_LENGTH else p.whole()
    part = dataclasses.replace(p.part("PLATE", holes, (*whole, one, *sizes), chains), views=("front", "above"))
    truth = {**part.truth(), **({"must_ask": must_ask, "off": wrong} if must_ask else {})}
    for paper in PAPERS["mm"]:
        if (s := attempt(part, look, words, paper, scale, {"form": form, "seed": seed})) and clear(s.labels):
            return s, truth
    raise ValueError(f"{words}: no paper has room for it")


def on_paper(seed):
    """How far the number is off, in points of the page."""
    slip, (times, _), _ = SLIPS[seed // 2 % len(SLIPS)]
    return slip * times * pen.MM


def write(out, form, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"slip-{form}-{seed}", *sheet(form, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with a number that is a little off its line.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another plate; an even one has a number that is too large, an odd one one that is too small")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, (about, _, must_ask) in FORMS.items():
            print(f"{name:18} {about}: {'a question, or the part with a mark at this size' if must_ask else 'the part'}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
