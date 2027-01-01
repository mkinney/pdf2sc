"""From a catalogue of shapes (examples/catalogue, #493) and two lists of labels to the table of what drawings use and what the
reader makes of it.

    python3 -I slices/02-letters/tests/catalogue.py table OUT [--a labels-a.tsv] [--b labels-b.tsv] [--all]
    python3 -I slices/02-letters/tests/catalogue.py differ OUT          where the two lists disagree

OUT is the folder that `catalogue` wrote, with the two lists in it: `key<TAB>label` with the key of `shapes.tsv`, a line for each shape, each made by somebody
who did not see the other. A label is the sign itself, or a name of NAMES, or `none` (no writing), `unsure`, `other` (a character that
the one who labels cannot name). Where the two disagree there is no label.

`table` prints counts by sign and by form, and no text of a drawing, so that it can be shown where the drawings are private. `--all`
adds the most frequent rows as they are written: that is for the folder OUT only. Original code, no packages; it shares no code with
the reader.
"""

import argparse
import collections
import csv
import difflib
import pathlib
import re
import sys

NAMES = {
    "diameter": "Ø", "depth": "↧", "counterbore": "⌴", "countersink": "⌵", "finish": "√", "finish-raw": "∀", "position": "⌖",
    "flatness": "⏥", "parallel": "∥", "perpendicular": "⟂", "concentric": "◎", "symmetry": "⌯", "runout": "↗", "straightness": "⏤",
    "cylindricity": "⌭", "profile": "⌓", "box": "□", "triangle": "△"}
MADE = ("right", "marked", "none", "wrong", "LOST", "WRONG")
SMALL = set(".,-:;'\"°*~")
GAPS = ("_", "~")  # between two shapes of a row: a blank, and a gap beside a narrow digit of which the tool cannot tell
INSIDE = re.compile(r"\d\d|\d[.,]\d|[.,]\d")  # two signs that follow each other inside of a number
DOUBT = ("unclear", "either")  # made up or not: nobody can tell, so it makes no row wrong
NO_LABEL = ("unsure", "other")
# Two ways to write one sign, and large and small letters that are one shape: the reader may say either.
SAME = str.maketrans({"φ": "Ø", "Φ": "Ø", "×": "x", "X": "x", "⊥": "⟂", "—": "-", "–": "-", "‚": ","})
# Words of drawings in Chinese, by what they mean. The longer ones come first: what one has taken, the next does not count again.
WORDS = (
    ("完全贯穿", "through all"), ("贯穿", "through"), ("通孔", "through hole"), ("其余", "all other surfaces"), ("全部", "all over"),
    ("未注", "not stated on the sheet"), ("技术要求", "technical requirements"), ("公差", "tolerance"), ("倒角", "chamfer"),
    ("毛刺", "burrs"), ("均布", "equally spaced"), ("螺纹", "thread"), ("剖面", "section"), ("比例", "scale"), ("材料", "material"),
    ("表面", "surface"), ("焊", "weld"), ("深", "deep"), ("孔", "hole"), ("配", "fit with"))
# What a row can be as a whole, by how it is written. `n` is a number.
NUMBER = r"\d+(?:\.\d+)?"
FORMS = (
    ("a bare number", rf"{NUMBER}"), ("a tolerance, +n or -n", rf"[+-]{NUMBER}"), ("n ± n", rf"[Øx]?{NUMBER}±{NUMBER}°?"),
    ("± n alone", rf"±{NUMBER}°?"), ("Ø n", rf"Ø{NUMBER}"), ("R n", rf"R{NUMBER}"), ("C n, a chamfer", rf"C{NUMBER}"), ("n °", rf"{NUMBER}°"),
    ("n x, a count", rf"\d+x.*"), ("n - before a sign, a count", rf"\d+-[ØMRC].*"), ("M n, a thread", rf"(?:\d+[x-])?M{NUMBER}.*"),
    ("A-A, a section", r"[A-Z]-[A-Z]"), ("one letter", r"[A-Z]"))


def table_of(path):
    with open(path, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def labels_of(out, name):
    """{shape: label}, by the keys of the shapes: their numbers change when a drawing is added."""
    said = {r["key"]: r["label"].strip() for r in table_of(out / name)}
    return {int(r["shape"]): said.get(r["key"], "unsure") for r in table_of(out / "shapes.tsv")}


def is_chinese(sign):
    return len(sign) == 1 and "\u4e00" <= sign <= "\u9fff"


def same(a, b):
    """Do two readers mean the same sign? A sign in two widths or a large and small x is one; 0 and O are two."""
    return a.translate(SAME) == b.translate(SAME)


def agreed(a, b):
    """{shape: label, or None where the two lists disagree or one has no label}"""
    out = {}
    for shape in sorted(set(a) | set(b)):
        one, two = a.get(shape, "unsure"), b.get(shape, "unsure")
        sure = one not in NO_LABEL and two not in NO_LABEL
        out[shape] = one if sure and same(one, two) else None
    return out


def signs_of(row, labels):
    """The signs of a row: [(shape, label, letter, what of GAPS stands before it, or "")] without what is no writing; the letter is
    `?` where there is no label."""
    out, gap = [], ""
    for word in row.split():
        if word in GAPS:
            gap = gap if gap == "_" else word
        elif labels[int(word)] != "none":
            label = labels[int(word)]
            out.append((int(word), label, "?" if label is None else NAMES.get(label, label).translate(SAME), gap))
            gap = ""
    return out


def text_of(signs):
    return "".join(sign[2] for sign in signs)


def split_at(signs, n):
    """A blank is read before the n-th sign of a number, at its point, and the sheet has a gap there: what is that? `0. 5` is one number,
    as none ends with a point, so the blank made two of it: `split`. So did it where the point has a gap on both sides, as in a font that
    gives each sign the same place. `4 .5`, with a gap before the point only, can be 4 and .5, and `4, 5` with a comma two numbers of a
    list: `either`."""
    mark = n - 1 if signs[n][2].isdigit() else n
    return "split" if signs[mark][2] == "." and signs[mark + 1][3] else "either"


def judged(signs, read, sure):
    """(what the reader made of each sign, what it made up).

    Of each sign: `right`, `marked` (right, but the row has a doubt), `none` (not known, or nothing handed on), `wrong` (marked), and
    without a mark: `WRONG`, or `LOST` when the sign is missing in a row that is handed on as sure.

    Made up: `added` for each sign that is read and does not stand there (`8` as `18`, `08` as `0.8`), `joined` for each gap that is gone
    between two numbers (`4   0` as `40`), and `split` for each number with a blank read inside of it (`40` as `4 0`, `0.8` as `0. 8`);
    in capitals without a mark. The line for a gap: it is a blank of the tool (wider than 0.42 of a capital, a narrow digit taken as wide
    as the others) with a digit right before and right behind it. Where only the room of that digit makes it no blank, it can be one
    number or two: `unclear`, however it is read, and never joined or split. At a point a gap of the sheet says nothing, as some fonts
    leave much room there: `0. 5` as `0.5` is right, and as `0. 5` it is split. Where such a blank can be right, it is `either`
    (`split_at`). A + or - keeps two numbers apart by itself. An added
    U+FFFD names no sign: with a mark it does not count. A mark that was moved (`0.8` as `0 8 .`) is a lost one and no added one."""
    bad = ("LOST", "WRONG") if sure else ("none", "wrong")
    good = "right" if sure else "marked"
    out, at = [bad[0]] * len(signs), {-1: -1}
    # Letters first, without the small marks: a point that comes out as a text of its own is a lost point and no lost digit.
    large = [n for n, sign in enumerate(signs) if sign[2] not in SMALL]
    got, behind, where, extra = "", {-1: []}, [], ""
    for i, c in enumerate(read.translate(SAME)):
        if c in SMALL:
            behind[len(got) - 1].append((c, i))
        elif c != " ":
            got += c
            behind[len(got) - 1] = []
            where.append(i)
    want = "".join(signs[n][2] for n in large)
    steps = difflib.SequenceMatcher(None, want, got, autojunk=False).get_opcodes()
    # As many letters as there should be: one against one, where that has no fewer right (`100` and `1O0`).
    straight = [("equal" if one == two else "replace", i, i + 1, i, i + 1) for i, (one, two) in enumerate(zip(want, got))]
    fits = lambda all_: sum(j - i for what, i, j, _, _ in all_ if what == "equal")
    if len(want) == len(got) and fits(straight) >= fits(steps):
        steps = straight
    for what, i, j, k, m in steps:
        for n in range(i, j):
            if what == "equal" or (what == "replace" and j - i == m - k):
                at[n] = k + n - i
                out[large[n]] = good if what == "equal" else bad[0] if got[at[n]] == "\ufffd" else bad[1]
        extra += got[k + j - i:m]
    # A small mark is right when it stands behind the same letter; what is left there then was read in its place.
    before, small = -1, []
    for n, sign in enumerate(signs):
        if sign[2] in SMALL:
            small.append((n, sign[2], at.get(before)))
        else:
            before += 1
    spot = {large[n]: where[k] for n, k in at.items() if n >= 0}  # where in the reading each sign stands
    for n, letter, k in small:
        mark = next((m for m in behind.get(k, ()) if m[0] == letter), None)
        if mark:
            out[n], spot[n] = good, mark[1]
            behind[k].remove(mark)
    for n, _, k in small:
        if out[n] != good and behind.get(k):
            out[n] = bad[1]
            behind[k].pop(0)
    # What is left over now was added, if it is not a small mark that was lost at its own place.
    left = "".join(c for marks in behind.values() for c, _ in marks)
    for n, letter, _ in small:
        if out[n] == bad[0]:
            left = left.replace(letter, "", 1)
    made_up = ["ADDED" if sure else "added" for c in extra + left if sure or c != "\ufffd"]
    text, counted = text_of(signs), None  # where in `made_up` the number stands that we are in: each is counted once (`0 . 8`)
    for n in range(1, len(signs)):
        gap, digits, what = signs[n][3], text[n - 1:n + 1].isdigit(), None
        inside = INSIDE.match(text, n - 1) and not (digits and gap)
        counted = counted if inside else None
        between = read[spot[n - 1] + 1:spot[n]] if n - 1 in spot and n in spot else None
        if digits and gap == "~":
            what = "unclear"
        elif digits and gap == "_" and between == "":
            what = "joined"
        elif inside and between and between.isspace():
            what = split_at(signs, n) if gap else "split"
        if what and counted is None:
            made_up.append(what.upper() if sure else what)
            counted = len(made_up) - 1 if inside else None
        elif what == "split":
            made_up[counted] = what.upper() if sure else what
    return out, made_up


def kind_of(label):
    """What a sign is counted as: Chinese characters are one kind, the rest each its own."""
    sign = label.translate(SAME)
    return "a Chinese character" if is_chinese(label) else "diameter" if sign == NAMES["diameter"] else label if label in NAMES else sign


class Count:
    """How often, on which sheets, and what the reader made of it."""

    def __init__(self):
        self.places, self.sheets, self.stopped, self.made, self.ink = 0, set(), set(), collections.Counter(), collections.Counter()

    def add(self, sheet, made, ink=None):
        self.places += 1
        self.sheets.add(sheet)
        self.made[made] += 1
        self.ink[ink] += 1
        if made not in ("right", "marked"):
            self.stopped.add(sheet)

    def verdict(self):
        """Does the reader know it? By what it made of most places."""
        good = self.made["right"] + self.made["marked"]
        bad = self.made["wrong"] + self.made["WRONG"]
        if good >= 0.95 * self.places:
            return "knows it"
        if good == 0:
            return "never" if bad < 0.5 * self.places else "never, says another sign"
        return "not each time"


def worst(made):
    """A word or a row is as good as its worst sign."""
    return max(made, key=MADE.index)


def count(out, labels):
    """(by sign, by word, by form, rows by text, sheets, places with and without a label, what is made up, the sheet of each gap between
    two digits). What is made up is {(what, whether each shape of its row is a sign with a label): [the sheet of each]}: in another row
    what is read can belong to the other shape."""
    said = {r["row"]: (r["read"] or "", r["sure"] == "true") for r in table_of(out / "rows.tsv")}
    ink = {int(r["shape"]): r["ink"] for r in table_of(out / "shapes.tsv")}
    signs, words, forms, rows = (collections.defaultdict(Count) for _ in range(4))
    sheets, places, more, gaps = set(), collections.Counter(), collections.defaultdict(list), []
    for place in table_of(out / "places.tsv"):
        sheet, row = int(place["sheet"]), signs_of(place["row"], labels)
        sheets.add(sheet)
        made, made_up = judged(row, *said[place["row"]])
        known = all(labels[int(word)] not in (None, "none") for word in place["row"].split() if word not in GAPS)
        for what in made_up:
            more[what, known].append(sheet)
        if not row:
            continue
        text = text_of(row)
        gaps += [sheet for n in range(1, len(row)) if row[n][3] == "_" and text[n - 1:n + 1].isdigit()]
        for (shape, label, _, _), how in zip(row, made):
            places["labelled" if label else "open"] += 1
            if label:
                signs[kind_of(label)].add(sheet, how, ink[shape])
        left = text
        for word, means in WORDS:
            for at in re.finditer(word, left):
                words[means].add(sheet, worst(made[at.start():at.end()]))
            left = left.replace(word, " " * len(word))
        if "?" not in text:
            whole = worst(made + ["WRONG" if what.isupper() else "wrong" for what in made_up if known and what.lower() not in DOUBT])
            rows[text].add(sheet, whole)
            for form, pattern in FORMS:
                if re.fullmatch(pattern, text):
                    forms[form].add(sheet, whole)
                    break
    return signs, words, forms, rows, sheets, places, more, gaps


def made_up_lines(more, gaps):
    """What the reader made up, as a table in Markdown."""
    yield "| made up | each shape of the row is a sign with a label | places, marked | sheets | places WITHOUT A MARK | sheets |"
    yield "|---|---|---|---|---|---|"
    for what, name in (("added", "a sign that does not stand there"), ("joined", "two numbers made one over a gap"),
                       ("split", "one number made two"), ("unclear", "a gap beside a narrow digit: cannot tell"),
                       ("either", "a blank read at a gap before a point or at a comma: cannot tell")):
        for known in (True, False):
            own = [more.get((w, known), []) for w in (what, what.upper())]
            yield f"| {name} | {'yes' if known else 'no'} | " + " | ".join(f"{len(on):,} | {len(set(on))}" for on in own) + " |"
    unclear = [sheet for (what, _), on in more.items() if what.lower() == "unclear" for sheet in on]
    yield (f"\nGaps between two digits that can be lost: {len(gaps):,}, on {len(set(gaps))} sheets. Not among them, as beside a narrow digit the "
           f"tool cannot tell one number from two: {len(unclear):,}, on {len(set(unclear))} sheets.")


def lines(counts, sheets, first, most=None):
    """A table in Markdown, the one that stands on most sheets first."""
    yield f"| {first} | places | sheets | right | right, marked | nothing or not known | wrong, marked | left out without a mark | WRONG | the reader | sheets where it is missing or wrong |"
    yield "|---|---|---|---|---|---|---|---|---|---|---|"
    order = sorted(counts.items(), key=lambda c: (-len(c[1].sheets), -c[1].places, c[0]))
    for name, c in order[:most]:
        m = c.made
        name = name.replace("|", "\\|")
        name = f"{name} {NAMES[name]}" if name in NAMES else name
        yield (f"| {name} | {c.places:,} | {len(c.sheets)} ({100 * len(c.sheets) / len(sheets):.0f} %) | {m['right']:,} | {m['marked']:,} | {m['none']:,} "
               f"| {m['wrong']:,} | {m['LOST']:,} | {m['WRONG']:,} | {c.verdict()} | {len(c.stopped)} ({100 * len(c.stopped) / len(sheets):.0f} %) |")


def table(out, a, b, whole):
    labels = agreed(a, b)
    signs, words, forms, rows, sheets, places, more, gaps = count(out, labels)
    named = [l for l in labels.values() if l]
    writing = sum(places.values())
    yield (f"{len(sheets)} sheets, {len(labels):,} shapes: {sum(l != 'none' for l in named):,} are signs with a label, {named.count('none'):,} are no writing, "
           f"{len(labels) - len(named):,} have no label. {places['labelled']:,} of {writing:,} places of signs have a label ({100 * places['labelled'] / max(1, writing):.1f} %).")
    for title, counts, first in (("By sign", signs, "sign"), ("By word", words, "word, by its meaning"), ("By form of the whole row", forms, "form")):
        yield f"\n**{title}**\n"
        yield from lines(counts, sheets, first)
    yield "\n**What the reader makes up**\n"
    yield from made_up_lines(more, gaps)
    missing = {**signs, **{f"word: {w}": c for w, c in words.items()}}
    order = sorted(missing.items(), key=lambda c: (-len(c[1].stopped), c[0]))
    yield "\n**What is missing most**\n"
    yield "| | sheets | places |\n|---|---|---|"
    for name, c in order[:25]:
        yield f"| {name} | {len(c.stopped)} ({100 * len(c.stopped) / len(sheets):.0f} %) | {sum(c.made[k] for k in MADE[2:]):,} of {c.places:,} |"
    if whole:
        yield "\n**Rows as they are written: private**\n"
        yield from lines(rows, sheets, "row", 200)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("what", choices=("table", "differ"))
    ask.add_argument("out", type=pathlib.Path)
    ask.add_argument("--a", default="labels-a.tsv")
    ask.add_argument("--b", default="labels-b.tsv")
    ask.add_argument("--all", action="store_true")
    given = ask.parse_args()
    a, b = (labels_of(given.out, name) for name in (given.a, given.b))
    if given.what == "table":
        print("\n".join(table(given.out, a, b, given.all)))
        return
    for shape, label in agreed(a, b).items():
        if label is None:
            print(shape, a.get(shape), b.get(shape), sep="\t")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
