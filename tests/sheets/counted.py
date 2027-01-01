"""Sheets of one block with several equal holes, whose note says in one of its rows only how many there are (#534): one form each.

python3 -I tests/sheets/counted.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/counted.py --list                              the forms, and what has to come out

`2X Ø9 THRU` over `⌴ Ø14 ↧6` means two holes and two counterbores. What has to come out was worked out by hand before any reader saw the
sheets. With an even seed the leader ends at the small round of the hole, with an odd one at the large one. The parts, the numbers and the
words are made up; the drawing of a thread is that of tapped.py. Original code, no packages.
"""

import math
import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from dual import Rows  # noqa: E402
from letters import CBORE, DEEP, DEG, DIA  # noqa: E402
from notes import AT, BOX, Cone, Note  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod  # noqa: E402
from styles import Luck  # noqa: E402
from tapped import SIZES, Hole, Sizes, Tapped, laid, main, save  # noqa: E402

BORE, SINK = f"{CBORE} {DIA}14 {DEEP}6", f"CSK {DIA}16 X 90{DEG}"
# What is cut at a place, from the top down: (diameter, how deep it ends, the diameter at its lower end when it is a cone).
PLAIN, BORED, SUNK = ((9, None),), ((14, 6), (9, None)), ((16, 3.5, 9), (9, None))
SMALL, DEEPER = ((14, 6), (7, None)), ((16, 1, 14), (14, 6), (9, None))
INCHES, TAPPED = ((0.5, 0.2), (0.25, None)), ((5, None),)


@dataclass(frozen=True)
class Form:
    about: str
    holes: tuple  # what is cut at each of the places AT of notes.py
    notes: tuple  # (the rows of the note, at which place, to which side it stands)
    comes: str = "part"  # "part": the part; "mark": the part, and never without a mark; "question": no part
    unit: str = "mm"
    stray: bool = False  # a number that belongs to nothing stands at a short line beside the view
    threads: tuple = ()  # at which places the hole has a thread
    leads: int | None = None  # the second row has a leader of its own, to this place
    row: int = 0  # at which row the leader of the note ends
    thread, body = SIZES["mm"], "block"
    end, through, point, wide = "even", True, False, "wider"  # of the threads, as in tapped.py


# A thread and its drill by plugin/src/build/thread_table.rs; the other numbers of `Sizes` are not used here.
M6 = Sizes("M6X1", 6, 5, 1, 12, 16, (), BOX["mm"], AT["mm"][0], (0, 0))


class Listed(Form):
    """Rows for unlike holes, one below the other, each with a leader of its own. The thread has no counterbore."""
    thread, wide = M6, ""


def bored(about, *rows, **more):
    """Two holes with a counterbore, or what `cut` says, and one note."""
    cut, times = more.pop("cut", BORED), more.pop("times", 2)
    return Form(about, (cut,) * times, (("\n".join(rows), 0, "right"),), **more)


HEAD = f"2X {DIA}9 THRU"
FORMS = {
    # In which words and where the count stands.
    "sign": bored("the count before the hole, the counterbore by its sign", HEAD, BORE),
    "sign-stray": bored("the same, and a number beside the view that belongs to nothing", HEAD, BORE, stray=True),
    "small-x": bored("the count with a small x and a blank", f"2 x {DIA}9 THRU", BORE),
    "behind": bored("the count behind the hole", f"{DIA}9 THRU 2X", BORE),
    "places": bored("the count in words behind the hole", f"{DIA}9 THRU 2 PLACES", BORE),
    "above": bored("the count in a row of its own over the note", "2X", f"{DIA}9 THRU", BORE),
    "one-line": bored("the whole note in one line", f"{HEAD} {BORE}"),
    "four": bored("four holes", f"4X {DIA}9 THRU", BORE, times=4),
    "inch": bored("the same in inches", f"2X {DIA}.25 THRU", f"{CBORE} {DIA}.5 {DEEP}.2", cut=INCHES, unit="inch"),
    # What the second row is.
    "word": bored("the counterbore by its word", HEAD, f"C'BORE {DIA}14 X 6 DEEP"),
    "word-behind": bored("the word of the counterbore behind its size", HEAD, f"{DIA}14 C'BORE X 6 DEEP"),
    "no-word": bored("a wider hole with its depth, and no word says that it is a counterbore", HEAD, f"{DIA}14 X 6 DEEP"),
    "sink": bored("a countersink", HEAD, SINK, cut=SUNK),
    "sink-stray": bored("the same, and a number beside the view that belongs to nothing", HEAD, SINK, cut=SUNK, stray=True),
    "three": bored("three rows: the hole, its counterbore and its countersink", HEAD, BORE, SINK, cut=DEEPER),
    "thread": bored("a thread and its counterbore", "2X M10X1.5 THRU", BORE, cut=((14, 6), (8.5, None)), threads=(0, 1)),
    # Two notes: the counts of both are for the equal counterbores together.
    "two-notes": Form("two notes with the same counterbore", (BORED, BORED, SMALL, SMALL),
                      ((f"{HEAD}\n{BORE}", 1, "right"), (f"2X {DIA}7 THRU\n{BORE}", 3, "left"))),
    "two-and-one": Form("the same, and the second note is for one hole and has no count", (BORED, BORED, SMALL),
                        ((f"{HEAD}\n{BORE}", 1, "right"), (f"{DIA}7 THRU\n{BORE}", 2, "left"))),
    # A row with a count of its own keeps it.
    "both": bored("the count in both rows", HEAD, f"2X {BORE}"),
    "fewer": Form("one of the two holes has the counterbore, and its row says so", (BORED, PLAIN), ((f"{HEAD}\n1X {BORE}", 0, "right"),), "mark"),
    "low-only": bored("the count in the second row only", f"{DIA}9 THRU", f"2X {BORE}", comes="mark"),
    # Two rows for unlike holes: the count of the first one says nothing about the second one.
    "list": Listed("a list: two holes, and a thread at one place", (PLAIN, TAPPED, PLAIN), ((f"{HEAD}\nM6X1 THRU", 0, "right"),), threads=(1,), leads=1),
    "list-alike": Listed("the same, and a second hole is drawn as that of the thread", (PLAIN, TAPPED, PLAIN, TAPPED),
                         ((f"{HEAD}\nM6X1 THRU", 0, "right"),), "mark", threads=(1, 3), leads=1),
    # The sheet contradicts its note.
    "one-drawn": Form("two holes, and only one is drawn with the counterbore", (BORED, PLAIN), ((f"{HEAD}\n{BORE}", 0, "right"),), "question"),
    "one-drawn-low": Form("the same, and the leader ends at the row of the counterbore", (BORED, PLAIN), ((f"{HEAD}\n{BORE}", 0, "right"),), "question", row=1),
    "one-drawn-two-leaders": Form("the same, and each of the two rows has a leader, to another hole", (PLAIN, BORED), ((f"{HEAD}\n{BORE}", 0, "right"),), "mark", leads=1),
    "three-said": bored("three are said, and two are drawn", f"3X {DIA}9 THRU", BORE, comes="question"),
    "more-below": bored("two holes, and four counterbores are said", HEAD, f"4X {BORE}", comes="question"),
}


def cut_at(form, place):
    """(the rods at this place as they are drawn, the same as they are), from the top down."""
    at, top = AT[form.unit][place], BOX[form.unit][2]
    drawn, true, high = [], [], top
    for d, deep, *small in form.holes[place]:
        low = 0 if deep is None else top - deep
        drawn.append(Rod(2, at, d, low, high))
        true.append(Cone(at, d, small[0], low, high) if small else drawn[-1])
        high = low
    return drawn, true


def parts_of(form, outer):
    """(the part as it is drawn, the part as it is). `outer`: the leader ends at the large round."""
    wide, deep, high = BOX[form.unit]
    at, cuts = AT[form.unit], [cut_at(form, i) for i in range(len(form.holes))]
    (x, y), (x2, y2), (_, y3), (_, y4) = at
    sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
             Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (x, y, 0), "below"),
             Long("above", (wide, 0, 0), (x2, y2, 0), "right"), Long("above", (0, 0, 0), (x2, y2, 0), "below", 1)]
    sizes += [Long("above", (wide, 0, 0), (x2, y3, 0), "right", 1), Long("above", (0, 0, 0), (x, y4, 0), "left", 1)][:len(at[:len(cuts)]) - 2]
    for words, place, way in form.notes:
        rods = cuts[place][0]
        sizes.append(Note(rods[-1], words, rods[-1].d, way, wide=rods[0] if outer else None))
    block = Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep)
    part = lambda which: Part("BLOCK", form.unit, "STEEL", ("front", "side", "above"), (block,), tuple(rod for cut in cuts for rod in cut[which]), tuple(sizes), form.about)
    return part(0), part(1)


class Counted(Tapped):
    """A view with the whole note in its rows, and the number that belongs to nothing."""

    def holes(self):
        return [Hole(self.form, self.form.thread, AT["mm"][i]) for i in self.form.threads]

    def round(self, one, rows, nth):
        Rows.round(self, one, rows, nth)
        if self.form.leads is not None:
            self.lead(AT[self.form.unit][self.form.leads], self.ends, self.form.holes[self.form.leads][0][0] / 2 * self.k)

    def leader(self, one, rows, nth, half, lines):
        self.ends = x, y = super().leader(one, rows, nth, half, lines)
        return x, y + 1.5 * self.look["size"] * self.form.row

    def lead(self, at, end, r):
        """The leader of the second row, from the round at this place. `end`: of the leader of the first row."""
        s, look, (x, y) = self.s, self.look, self.flat((*at, 0))
        low = end[1] - 1.5 * look["size"]
        bend = end[0] - look["shoulder"], low
        far = math.dist(bend, (x, y))
        way = (bend[0] - x) / far, (bend[1] - y) / far
        tip = x + r * way[0], y + r * way[1]
        s.line(*tip, *bend, look["thin"])
        s.line(*bend, end[0], low, look["thin"])
        s.tip(*tip, math.degrees(math.atan2(-way[1], -way[0])))

    def draw(self):
        super().draw()
        if self.form.stray and self.name == "front":
            s, (_, low, right, _) = self.s, self.box()
            x, y = right + 40, low + 20
            s.line(x, y, x + 22, y, self.look["thin"])
            s.is_other("number", s.put(x + 4, y + 3, "53"), "53")


def views_of(s, part, k, form):
    names = [{"side": "right" if s.look["angle"] == "third" else "left"}.get(v, v) for v in part.views]
    return {n: Counted(s, part, n, [one for one in part.sizes if one.view == v], k, form) for n, v in zip(names, part.views)}


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    form = FORMS[name]
    part, true = parts_of(form, seed % 2 == 1)
    s = laid(form, {"counted": name, "seed": seed, "comes": form.comes}, part, Luck(f"counted/{name}/{seed}"), views_of)
    truth = true.truth()
    if form.comes != "part":
        truth |= {"must_ask": form.about, "asks": "part"}
    if form.threads:
        truth["threads_mm"] = [form.thread.outside] * len(form.threads)
    return s, truth


def write(out, name, seed=0):
    return save(out, f"counted-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    main("Makes one made-up test sheet whose note says in one row only how many holes there are.", FORMS, write)
