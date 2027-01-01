"""Sheets of one block whose note at the hole has each size in mm and in inches, `Ø.55[14]` (#418): the hole, its counterbore or its
countersink, their depths, in one line and in two.

python3 -I tests/sheets/dual.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/dual.py --list                              the forms, and what has to come out

A form is named by what the note says, the unit of the sheet, which of the two numbers stands first (`own` is the one in that unit), the
brackets, and how many lines it has; `alone` is the same note in one unit. `-wrong-low`: the two numbers of this size do not agree;
`-single-low`: it has one number only, that of the other unit, and the reader has to ask at this size. The truth also has `note`: what a person reads in it, in the
unit of the sheet, which the title block names. The looks and the pen are those of notes.py; parts, numbers and words are made up.
Original code, no packages.
"""

import argparse
import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from letters import CBORE, DEEP, DEG, DIA  # noqa: E402
from make import in_lines  # noqa: E402
from notes import Form, Noted  # noqa: E402
from notes import sheet as noted  # noqa: E402
from paper import CAP, around  # noqa: E402

# The sizes of the part in the unit of its sheet, and how they are written there. The other number is converted and rounded.
SIZES = {"mm": {"hole": 9, "bore": 14, "low": 6, "sink": 18, "deep": 12.5},
         "inch": {"hole": 0.25, "bore": 0.5, "low": 0.2, "sink": 0.55, "deep": 0.75}}
ROUND, DEPTHS = ("hole", "bore", "sink"), ("deep", "low")
# What the note says: its lines, with a name of SIZES between < and > in the place of each number.
WORDS = {
    "hole": ["<hole> THRU"],
    "blind": [f"<hole> {DEEP}<deep>"],
    "blind-words": ["<hole> X <deep> DEEP"],
    "bore": ["<hole> THRU", f"{CBORE} <bore> {DEEP}<low>"],
    "bore-words": ["<hole> THRU", "C'BORE <bore> X <low> DEEP"],
    "bore-behind": ["<hole> THRU", "<bore> C'BORE X <low> DEEP"],
    "sink": ["<hole> THRU", f"CSK <sink> X 90{DEG}"],
    "sink-angle": ["<hole> THRU", f"CSK 90{DEG} X <sink>"],
    # The same without THRU: only its place says that the first number is the hole.
    "bore-bare": ["<hole>", f"{CBORE} <bore> {DEEP}<low>"],
    "bore-words-bare": ["<hole>", "C'BORE <bore> X <low> DEEP"],
    "bore-behind-bare": ["<hole>", "<bore> C'BORE X <low> DEEP"],
    "sink-bare": ["<hole>", f"CSK <sink> X 90{DEG}"],
    "sink-angle-bare": ["<hole>", f"CSK 90{DEG} X <sink>"],
}


class Rows(Noted):
    """The note in as many rows as it has, each a text of its own."""

    def round(self, one, rows, nth):
        s, size, lines = self.s, self.look["size"], one.text.split("\n")
        x, y = self.leader(one, rows, nth, False, len(lines))
        x += 3 if one.way == "right" else -3 - max(map(s.wide, lines))
        put = around(*(s.put(x, y - CAP / 2 * size - 1.5 * size * i, line) for i, line in enumerate(lines)))
        circle = [*s.shown(*self.flat(one.rod.point(one.rod.a))), round(one.rod.d / 2 * self.k, 2)]
        s.is_size(" ".join(lines), one.value, one.kind, put, {"circle": circle}, count=one.count)


def pair(name, unit, first, brackets, tight, wrong, single=None):
    """One size with both its numbers: Ø14 [.551], or Ø.55[14] when it is `tight`."""
    value = SIZES[unit][name]
    own = f"{value:g}" if unit == "mm" else f"{value:.3f}".removeprefix("0")
    if brackets == "()" and "." not in own:
        own += ".0"  # a whole number in round brackets can be a count
    off = value * (1.15 if name == wrong else 1)
    if unit == "mm":
        other = f"{off / 25.4:.{2 if tight else 3}f}".removeprefix("0")
    else:
        other = f"{off * 25.4:.{1 if tight else 2}f}"
    a, b = (own, other) if first == "own" else (other, own)
    if name == single:
        return (DIA if name in ROUND else "") + other
    if first == "alone":
        return (DIA if name in ROUND else "") + own
    return (DIA if name in ROUND else "") + a + ("" if tight else " ") + brackets[0] + b + brackets[1]


def form_of(what, unit, first, brackets, lines, times, wrong=None, single=None):
    size, kind, tight = SIZES[unit], what.split("-")[0], (first == "other") == (times == 1)
    said = ("\n" if lines == 2 else " ").join(WORDS[what])
    for name in size:
        said = said.replace(f"<{name}>", pair(name, unit, first, brackets, tight, wrong, single))
    said = "4X " * (times == 4) + said
    hole = size["hole"], None
    cut = {"hole": (hole,), "blind": ((size["hole"], size["deep"]),), "bore": ((size["bore"], size["low"]), hole),
           "sink": ((size["sink"], (size["sink"] - size["hole"]) / 2), hole)}[kind]
    return Form(said.replace("\n", " / "), "mark" if wrong or single else "part", unit, cut, ((said, size["hole"], len(cut) - 1),), hidden=True,
                cone=(0, size["hole"]) if kind == "sink" else (), times=times)


def single(name, how, unit, first):
    """The number that a size has alone, in the other unit."""
    if "-single-" not in name:
        return None
    said = pair(how[-1], unit, first, "[]", (first == "other") == (how[2] == 1), None, how[-1])
    return float(said.removeprefix(DIA))


def forms():
    """The forms by name, and what a person reads in the note of each: its rounds, its depths, its angle, and at how many holes."""
    out, notes = {}, {}
    for unit, size in SIZES.items():
        for what, rows in WORDS.items():
            there = " ".join(rows)
            has = lambda names: [size[n] for n in names if f"<{n}>" in there]
            for lines in range(1, len(rows) + 1):
                tail = f"-{lines}" if len(rows) > 1 else ""
                for first in ("own", "other"):
                    begins = f"{what}-{unit}-{first}"
                    some = [(f"{begins}-{form}{tail}{more}", (brackets, lines, times)) for form, brackets in (("square", "[]"), ("round", "()"))
                            for times, more in ((1, ""), (4, "-four"))]
                    # One of its sizes has two numbers that do not agree.
                    some += [(f"{begins}{tail}-wrong-{name}", ("[]", lines, 1, name)) for name in size if f"<{name}>" in there]
                    # One of its sizes has the number of the other unit only, and a size beside it has both.
                    some += [(f"{begins}{tail}-single-{name}", ("[]", lines, 1, None, name)) for name in size
                             if any(f"<{name}>" in row and row.count("<") > 1 for row in rows)]
                    if first == "own":  # the same note in one unit, to compare with
                        some += [(f"{what}-{unit}-alone{tail}{more}", ("[]", lines, times)) for times, more in ((1, ""), (4, "-four"))]
                    for name, how in some:
                        out[name] = form_of(what, unit, "alone" if "-alone" in name else first, *how)
                        notes[name] = {"diameters": has(ROUND), "depths": has(DEPTHS), "angle": 90 if DEG in there else None, "count": out[name].times,
                                       "not_sure": size.get(name.split("-wrong-")[-1]), "single": single(name, how, unit, first)}
    return out, notes


FORMS, READ = forms()
LOOK = re.compile("-(own|other|alone)|-(square|round)|-(wrong|single)-.*")


def sheet(name, seed=0):
    """(the sheet, the truth of its part, the part as it is drawn)"""
    # The same look for the note in one unit and in both, so that they can be compared.
    s, truth, part = noted(LOOK.sub("", name), seed, FORMS[name], Rows)
    s.labels["made"]["note"] = name
    return s, truth | {"note": READ[name]}, part


def write(out, name, seed=0):
    """The three files; gives the path of the PDF."""
    s, truth, _ = sheet(name, seed)
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"dual-{name}-{seed}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet whose note at the hole has mm and inches.")
    ask.add_argument("form", nargs="?", choices=FORMS, metavar="form")
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:40} {form.about}: a {form.comes}" for n, form in FORMS.items()), sep="\n")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
