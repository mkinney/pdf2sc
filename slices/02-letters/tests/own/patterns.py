"""The patterns of sizes and notes, and values of our own in them (#529).

    python3 -I slices/02-letters/tests/own/patterns.py count <answers.tsv> <cases.tsv>      writes patterns.tsv again

`count` needs the private answers of #525 and runs only where they are. Of them it keeps the pattern (each digit is a #) and how often it
comes: no value, word, name or number of a sheet. A pattern stays out when it has a letter that is no sign of a size, and when it is not
known from at least three sheets.

In a pattern ` ¦ ` parts a size from its limits, and ` ⏎ ` a row from the next. The threads, pitches and tap drills are those of
plugin/src/build/thread_table.rs, which names its sources. All other values are by chance, and `sensible` says what is asked of them.
Original code, no packages.
"""

import collections
import functools
import pathlib
import random
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TABLE = HERE / "patterns.tsv"
LEAST = 3  # sheets
SIGNS = re.compile(r"[#.,Ø↧⌴⌵°±+\-xXMRCSHhgfk(): ¦⏎]+")
SLOT = re.compile(r"#*\.#+|#+")
NUMBER = re.compile(r"\d*\.\d+|\d+")


def usable(pattern):
    """Only digits and signs of a size; and one value, not several that were cut together."""
    return "#" in pattern and SIGNS.fullmatch(pattern) is not None and all(row.count("±") < 2 for row in pattern.split(" ⏎ "))


def counted(answers, cases):
    """[(pattern, how often, on how many sheets at least)]. A value says on how many sheets it is, and names one place of itself."""
    with open(cases, encoding="utf-8") as file:
        next(file)
        sheet = [line.split("\t", 1)[0] for line in file]
    often, most, some = collections.Counter(), collections.Counter(), collections.defaultdict(set)
    with open(answers, encoding="utf-8") as file:
        next(file)
        for line in file:
            _, says, _, _, places, sheets, case = line.rstrip("\n").split("\t")
            pattern = re.sub(r"\d", "#", says)
            if usable(pattern):
                often[pattern] += int(places)
                most[pattern] = max(most[pattern], int(sheets))
                some[pattern].add(sheet[int(case)])
    known = {p: max(most[p], len(some[p])) for p in often}
    return sorted(((p, n, known[p]) for p, n in often.items() if known[p] >= LEAST), key=lambda row: (-row[1], row[0]))


@functools.cache
def table():
    """{pattern: how often}"""
    rows = (line.split("\t") for line in TABLE.read_text(encoding="utf-8").splitlines()[1:])
    return {pattern: int(places) for pattern, places, _ in rows}


@functools.cache
def threads():
    """[(size, pitch, is it the coarse one, tap drill)] in mm."""
    text = (ROOT / "plugin/src/build/thread_table.rs").read_text(encoding="utf-8").split("METRIC:")[1].split("];")[0]
    return [(float(m[1]), float(m[2]), m[3] == "true", float(m[4])) for m in re.finditer(r'\(([\d.]+), ([\d.]+), (\w+), "([\d.]+)"\)', text)]


def roles(pattern):
    """What each number of a pattern is, in their order."""
    out = []
    for row in pattern.split(" ⏎ "):
        for i, part in enumerate(row.split(" ¦ ")):
            for m in SLOT.finditer(part):
                before, after = part[:m.start()].rstrip(), part[m.end():].lstrip()
                out.append(role(i, part, before, after, m.start() == 0 or part[m.start() - 1] != " "))
    return out


def role(i, part, before, after, close):
    if i:
        return "zero" if SLOT.fullmatch(part) and "." not in part else "limit"
    if before.endswith("M"):
        return "thread"
    if re.search(r"M#+(\.#+)?[xX]$", before):
        return "pitch"
    if after.startswith("H") and "M" in before:
        return "class"
    if re.search(r"#[Hhgfk]$", before):
        return "grade"
    if before.endswith(("±", "+")) or re.search(r"(^| )-$", before) and close:
        return "limit"
    if re.search(r"#[xX]$", before.replace(" ", "")) and after.startswith("°") or after.startswith("°"):
        return "angle"
    if not before and re.match(r"([xX]|-)\s*[MØRC]|[xX] ?#+°", after):
        return "count"
    if before.endswith("↧"):
        return "depth"
    if before.endswith("⌴ Ø"):
        return "bore"
    if before.endswith("Ø"):
        return "hole"
    if re.search(r"(^|#) ?: ?$", before) or after.startswith(":") and "±" not in after:
        return "scale"
    return "size"


SCALES, ANGLES, GRADES = (1, 2, 5, 10, 20, 50), (15, 20, 30, 45, 60, 75, 82, 90, 100, 120, 135), (6, 7, 8, 9)


def filled(slot, what, luck):
    """A number for one place, as it is written there; None: nothing of that kind has this many digits."""
    whole, _, part = slot.partition(".")
    long, fine = len(whole), len(part)
    if what == "zero":
        return "0"
    if what in ("scale", "angle", "grade", "class", "count"):
        some = {"scale": SCALES, "angle": ANGLES, "grade": GRADES, "class": (6,), "count": range(2, 25)}[what]
        fit = [s for s in (written(n, fine) for n in some) if s is not None and len(s) == len(slot)]
        if fit:
            return luck.choice(sorted(set(fit)))
        if what != "angle":
            return None
    if what == "limit":  # its first digits are mostly zeros
        top = luck.choice((1, 2, 5)) if fine else 10
        number = luck.randint(1, max(1, 10**fine * top // 10 if fine else 9))
        return f"{number / 10**fine:0{long + 1 + fine}.{fine}f}" if fine and long else f".{number % 10**fine or 1:0{fine}d}" if fine else str(luck.randint(1, 3)).ljust(long, "0")
    first = luck.choice("123456789") if long > 1 or not fine or luck.random() < 0.8 else "0"
    digits = "".join(luck.choice("0123456789") for _ in range(max(0, long - 1)))
    after = "".join(luck.choice("0123456789") for _ in range(fine))
    return (first + digits if long else "") + ("." + after if fine or "." in slot else "")


def written(number, fine):
    """With so many digits behind the point, when it has no more than that."""
    text = f"{number:.{fine}f}"
    return text if abs(float(text) - number) < 1e-9 else None


def sensible(value, what):
    """Limits are smaller than their size, the upper one is the larger, a bore is wider than its hole, a thread has its pitch and its drill."""
    found = collections.defaultdict(list)
    for kind, number in zip(what, NUMBER.findall(value), strict=True):
        found[kind].append(float(number))
    if any(n == 0 for kind, some in found.items() if kind != "zero" for n in some):
        return False
    sizes = found["size"] + found["hole"] + found["thread"] + found["angle"]
    if found["limit"] and sizes and max(found["limit"]) > 0.2 * min(sizes):
        return False
    for row in value.split(" ⏎ "):
        parts = row.split(" ¦ ")
        if len(parts) == 3:
            upper, lower = (float(NUMBER.search(p)[0]) * (-1 if p.startswith("-") else 1) for p in parts[1:])
            if upper <= lower:
                return False
    if found["thread"] and not any(fits(t, found) for t in threads()):
        return False
    if len(found["depth"]) == 2:  # a drill goes deeper than its thread, and a hole deeper than its bore
        deep = found["depth"] if what.index("hole") < max(what.index(k) for k in ("thread", "bore") if k in what) else found["depth"][::-1]
        if deep[0] <= deep[1]:
            return False
    if found["bore"] and found["hole"] and not found["hole"][0] < found["bore"][0] < 4 * found["hole"][0]:
        return False
    if found["scale"] and min(found["scale"]) != 1:
        return False
    return True


def fits(thread, found):
    """Is it this thread of the table? Without a pitch it is the coarse one."""
    size, pitch, coarse, drill = thread
    return (size == found["thread"][0] and (pitch == found["pitch"][0] if found["pitch"] else coarse) and (not found["hole"] or drill == found["hole"][0]))


def of_thread(slots, what, luck):
    """{kind: its number as it is written} for a thread of the table, with its pitch and its drill; None: none of them is written so."""
    place = {"thread": 0, "pitch": 1, "hole": 3}
    wanted = {kind: slot for slot, kind in zip(slots, what) if kind in place}
    some = []
    for t in threads():
        put = {kind: written(t[place[kind]], len(slot.partition(".")[2])) for kind, slot in wanted.items()}
        if (t[2] or "pitch" in wanted) and all(s is not None and len(s) == len(wanted[kind]) for kind, s in put.items()):
            some.append(put)
    return luck.choice(some) if some else None


def value(pattern, luck):
    """A value of our own in this pattern; None when no thread or drill is written so."""
    what, slots = roles(pattern), SLOT.findall(pattern)
    for _ in range(1000):
        known = of_thread(slots, what, luck) if "thread" in what else {}
        if known is None:
            return None
        some = [known.get(kind) or filled(slot, kind, luck) for slot, kind in zip(slots, what, strict=True)]
        if None in some:
            return None
        put = iter(some)
        out = SLOT.sub(lambda _: next(put), pattern)
        if sensible(out, what):
            return out
    return None


@functools.cache
def good():
    """The patterns that have a value: a drill of the table may need more digits than a pattern has."""
    return [p for p in table() if value(p, random.Random(p)) is not None]


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] != "count":
        sys.exit(__doc__)
    rows = counted(*sys.argv[2:])
    TABLE.write_text("pattern\tplaces\tsheets, at least\n" + "".join(f"{p}\t{n}\t{k}\n" for p, n, k in rows), encoding="utf-8")
    print(f"{len(rows)} patterns, {sum(n for _, n, _ in rows)} places")
