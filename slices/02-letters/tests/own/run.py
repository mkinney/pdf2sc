"""Our own values in the patterns of real sheets, read by this slice (#529). Build the examples first: cargo build --release -p pdf2sc-letters --examples

    python3 -I slices/02-letters/tests/own/run.py                     the fixed set, against the answers in fixed.tsv: red when one differs
    python3 -I slices/02-letters/tests/own/run.py --write             writes the answers of today into fixed.tsv; look at what changed
    python3 -I slices/02-letters/tests/own/run.py --new 3000 [--start N]    new seeds: each one a pattern, value, font, size, quality, trouble and
                                                                      angle by chance. Never red for what is read: a find is no fault of the commit
    python3 -I slices/02-letters/tests/own/run.py --seed 48213 [--keep]     one seed again; `--keep` takes it into the fixed set, and with --new
                                                                      each value that is WRONG without a mark
    ... --eye FOLDER                                                  also the sheets for the eye, about 100 values on each
    ... --list                                                        also each fault as a row

The right answer comes from the generator, never from the reader. These values are tests: whoever teaches the reader takes other seeds (below 0)
and says so. Original code, no packages.
"""

import argparse
import collections
import json
import multiprocessing
import os
import pathlib
import random
import re
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(HERE))
import draw  # noqa: E402
import judge  # noqa: E402
import patterns  # noqa: E402

FIXED = HERE / "fixed.tsv"
BUILT = ROOT / "target/release/examples"
FIELDS = ("pattern", "value", "font", "size", "quality", "done", "angle", "door", "seed")
Case = collections.namedtuple("Case", FIELDS)
DOORS = ("picture", "lines", "pdf")  # pixels; the lines and filled shapes that slice 1 hands on; a PDF with drawn letters
SIZES = ("4.3", "5.8", "6.5", "8.3", "11.9", "15.3", "19")  # points, a capital: of 52,140 private values 1 in 100 is lower than 4.3, and 1 in 1,000 higher than 19
LOW = ("0.5", "0.6", "0.7", "0.8")  # how high a limit is beside its size
PLAIN = {"font": "plain", "size": "8.3", "quality": "clean", "done": draw.CLEAN, "angle": 0, "door": "picture", "seed": 0}
FLIPS = (*(side * a for side in (1, -1) for a in range(85, 96)), 180, 1, 2, 3, -1, -2, -3)  # read from the other side, on its head, a crooked scan
CHUNK = 20
AGAIN = "python3 -I slices/02-letters/tests/own/run.py"


def one(pattern, value=None, **more):
    """A case of the fixed set: all is plain but what is named."""
    return Case(**{**PLAIN, "pattern": pattern, "value": value or patterns.value(pattern, random.Random(f"{pattern}/fixed")), **more})


def first_set():
    """Each kind of trouble by itself: the patterns, then a few values in each font, size, quality, trouble and angle."""
    every, few = patterns.good(), [one("##.#"), one("Ø##.##"), one("#-M#"), one("##±#.#"), one("###")]
    fine = lambda c, face: not (face in draw.faces.CAD or face == draw.HAND) or not draw.LOW & set(c.value)
    out = [one(p) for p in every] + [one(p, door=door) for door in DOORS[1:] for p in every[:80]]
    out += [c._replace(font=face, door=door) for face in draw.FACES for door in DOORS[:2] for c in few if fine(c, face)]
    out += [c._replace(size=size) for size in SIZES for c in few]
    out += [one("## ¦ +#.## ¦ #", size=f"8.3/{8.3 * float(k):.1f}", door=door) for k in LOW for door in DOORS]
    out += [c._replace(quality=quality) for quality in draw.QUALITY for c in few]
    numbers = [one(p) for p in ("##", "#", "##.#", "Ø##", "#.##")]
    out += [c._replace(done=done, door=door) for done in draw.DONE for door in DOORS for c in numbers]
    out += [c._replace(done=done, door=door) for done in draw.CROSSED for door in DOORS for c in numbers]  # those of DONE are there once
    out += [c._replace(angle=a) for a in (*range(-175, 181, 5), *FLIPS) for c in few]
    out += [one("#" * len(v), v, angle=a) for v in ("6", "9", "66", "99", "68", "86") for a in (0, 90, 180)]
    return list(dict.fromkeys(out))


def by_seed(seed):
    """All by chance. Half of the patterns come as often as on real sheets, the others all alike, so that the rare ones come too."""
    luck = random.Random(f"{seed}/own values")
    every, often = patterns.good(), patterns.table()
    pattern = luck.choice(every) if luck.random() < 0.5 else luck.choices(every, [often[p] for p in every])[0]
    font = luck.choice([f for f in draw.FACES if not draw.LOW & set(pattern) or f not in draw.faces.CAD and f != draw.HAND])
    door = luck.choices(DOORS, (5, 2, 1))[0]
    size = luck.choice(SIZES)
    if "¦" in pattern:
        size += f"/{float(size) * luck.uniform(0.5, 0.85):.1f}"
    quality = luck.choice(list(draw.QUALITY)) if door == "picture" else "clean"
    done = luck.choice([draw.CLEAN, *(d for d in draw.DONE if draw.can(pattern, d))])
    angle = luck.choices((0, 90, luck.choice(FLIPS), luck.choice(range(-175, 181, 5))), (60, 25, 8, 7))[0]  # on real sheets 66, 32 and 2 for all others
    return Case(pattern, patterns.value(pattern, luck), font, size, quality, done, angle, door, seed)


def page_of(case):
    """(the value, its page, its picture or none)"""
    other = patterns.value(case.pattern, random.Random(f"{case.value}/other")) if case.done == draw.TWO else None
    value, luck = draw.made(case, other)
    if case.door == "pdf":
        value.below()
    page = draw.Page(value, float(case.size.split("/")[0]), case.angle)
    return value, page, page.picture(case.quality, luck) if case.door == "picture" else None


def looked_up(words, folder):
    done = subprocess.run(words, capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        raise RuntimeError(f"{pathlib.Path(words[0]).name}: {done.stderr.strip() or done.stdout.strip()}")
    return [json.loads(line) for line in done.stdout.splitlines()]


def part(some):
    """[(case, verdict, what was read, degrees that the reader found or none)]"""
    lines, pixels, pages, out = [], bytearray(), [page_of(c) for c in some], {}
    with tempfile.TemporaryDirectory() as folder:
        pack = pathlib.Path(folder) / "own.pack"
        for i, (case, (_, page, p)) in enumerate(zip(some, pages)):
            if case.door == "pdf":
                file = pathlib.Path(folder) / f"{i}.pdf"
                file.write_bytes(page.pdf())
                said, = looked_up([BUILT / "read_file", file], folder)
                out[i] = [(t["letters"], t["sure"], t["place"], t["angle"]) for t in said["texts"]]
                continue
            lines += [f"case {i}", f"size {page.wide:.3f} {page.high:.3f}", f"cap {page.size:g}"]
            if p:
                x, y = page.wide / p["w"], page.high / p["h"]
                lines.append(f"p {p['w']} {p['h']} {len(pixels)} {x:.6f} 0 0 {y:.6f} {x / 2:.6f} {y / 2:.6f}")
                pixels += p["grey"]
            else:
                lines += page.vectors()
            lines.append("end")
        pack.write_text("\n".join(lines) + "\n", encoding="utf-8")
        pathlib.Path(f"{pack}.bin").write_bytes(pixels)
        for said in looked_up([BUILT / "ask", pack], folder):
            if said["refused"]:
                raise RuntimeError(f"{some[int(said['name'])]}: refused, {said['refused']}")
            out[int(said["name"])] = [(t["letters"], t["margin"] != "narrow" and not t["doubts"], t["area"], t["turn"]) for t in said["texts"]]
    return [(case, *answer(case, value, page, out[i])) for i, (case, (value, page, _)) in enumerate(zip(some, pages))]


def answer(case, value, page, texts):
    middle = lambda a: page.level((a[0] + a[2]) / 2, (a[1] + a[3]) / 2)
    texts = [(" ".join(letters.split()), sure, middle(area), turn) for letters, sure, area, turn in texts]
    verdict, read = judge.judged(value.parts, value.asks, value.floor, [t[:3] for t in texts])
    main = max((t for t in texts if t[2][1] > value.floor), key=lambda t: len(t[0]), default=None)
    return verdict, read, main and main[3]


def asked(some, jobs):
    """In the order of the cases, and the slow pictures of large letters well mixed among the processes."""
    chunks = [some[i::-(-len(some) // CHUNK)] for i in range(-(-len(some) // CHUNK))]
    with multiprocessing.Pool(jobs) as pool:
        found = {row[0]: row for rows in pool.imap_unordered(part, chunks) for row in rows}
    return [found[c] for c in some]


def says(case):
    """What is right, for a person."""
    value, _ = draw.made(case, "0")
    return "two numbers over each other: ask" if value.asks else " ¦ ".join(text for text, _ in value.parts)


def turned(angle):
    a = abs(angle)
    return "level" if a == 0 else "1° to 3°" if a <= 3 else "85° to 95°" if 85 <= a <= 95 else "180°" if a == 180 else "any other angle"


GROUPS = {"door": lambda c: c.door, "font": lambda c: c.font, "size": lambda c: c.size.split("/")[0] + " pt", "size of the limits": lambda c: limits(c),
          "quality": lambda c: c.quality, "done to it": lambda c: c.done, "angle": lambda c: turned(c.angle)}


def limits(case):
    if "/" not in case.size:
        return None
    large, low = map(float, case.size.split("/"))
    return f"{min(8, int(low / large * 10 + 0.05)) / 10:g} of the size"


def table(rows, name, of, worst=None):
    counts = collections.defaultdict(collections.Counter)
    for case, verdict, *_ in rows:
        if (key := of(case)) is not None:
            counts[key][verdict] += 1
    order = list(counts) if worst is None else sorted(counts, key=lambda k: (-counts[k][judge.WRONG], -counts[k][judge.WRONG_MARKED], k))[:worst]
    lines = [f"| {name} | {' | '.join(judge.VERDICTS)} | all |", "|---|" + "---:|" * (len(judge.VERDICTS) + 1)]
    return "\n".join(lines + [f"| {k} | {' | '.join(str(counts[k][v]) for v in judge.VERDICTS)} | {counts[k].total()} |" for k in order])


def angles(rows):
    """Is the angle found, and does a value read the same turned and level? The second needs no answer key."""
    bare = lambda read: read.replace(judge.MARK, "")  # the same letters are the same, with a mark or without
    off = lambda a, b: abs((a - b + 180) % 360 - 180)
    there = [(c, turn) for c, _, _, turn in rows if c.angle and turn is not None]
    level = {(c.pattern, c.value, c.font, c.size, c.quality, c.done, c.door): bare(read) for c, _, read, _ in rows if c.angle == 0}
    pairs = [(c, bare(read) == level[key]) for c, _, read, _ in rows if c.angle and (key := (c.pattern, c.value, c.font, c.size, c.quality, c.done, c.door)) in level]
    lines = [f"Of {len(there)} turned values with a reading the angle is right within 3° for {sum(off(a, c.angle) <= 3 for c, a in there)}."]
    if pairs:
        lines.append(f"Of {len(pairs)} values that are there level too {sum(same for _, same in pairs)} are read the same.")
    return "\n".join(lines)


def report(rows, title):
    total = collections.Counter(v for _, v, *_ in rows)
    print(f"{len(rows)} values, {title}: " + ", ".join(f"{total[v]} {v}" for v in judge.VERDICTS))
    for name, of in GROUPS.items():
        print("\n" + table(rows, name, of))
    print("\n" + table(rows, "the patterns with the most faults", lambda c: f"`{c.pattern}`", 20))
    print("\n" + angles(rows))


def fault(row):
    case, verdict, read, _ = row
    turn = f", turned by {case.angle}°" if case.angle else ""
    return f"{verdict}: `{case.pattern}`, {case.font}, {case.size} pt, {case.quality}, {case.done}{turn}, {case.door}: {says(case)} => {read or 'nothing'}"


def fixed():
    """[(case, verdict, what was read)] of fixed.tsv"""
    rows = [line.split("\t") for line in FIXED.read_text(encoding="utf-8").splitlines()[1:]]
    return [(Case(*r[:6], int(r[6]), r[7], int(r[8])), r[9], r[10]) for r in rows]


def write(rows):
    lines = ["\t".join((*FIELDS, "verdict", "read"))] + ["\t".join(map(str, (*case, verdict, read))) for case, verdict, read, *_ in rows]
    FIXED.write_text("\n".join(lines) + "\n", encoding="utf-8")


def keep(known, rows):
    there = {row[0] for row in known}
    if new := [row for row in rows if row[0] not in there]:
        write([*known, *new])


def compared(rows, known):
    """[what differs from the list], better answers too: a list that is not true hides the next fault."""
    out = []
    for row, (_, verdict, read) in zip(rows, known, strict=True):
        if (row[1], row[2]) != (verdict, read):
            out.append((fault(row), f"{verdict}, read {read or 'nothing'}"))
    return out


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--first", action="store_true", help="make the fixed set anew; what was kept of other seeds stays")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--new", type=int, default=0)
    ask.add_argument("--start", type=int, default=1)
    ask.add_argument("--seed", type=int)
    ask.add_argument("--keep", action="store_true")
    ask.add_argument("--eye", type=pathlib.Path)
    ask.add_argument("--list", action="store_true")
    ask.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    given, start = ask.parse_args(), time.monotonic()
    if given.start < 1 or given.seed is not None and given.seed < 1:
        ask.error("a seed of these tests is 1 or more")
    if not (BUILT / "ask").exists() or not (BUILT / "read_file").exists():
        sys.exit("build the examples first: cargo build --release -p pdf2sc-letters --examples")
    known = fixed() if FIXED.exists() else []
    if given.seed is not None:
        cases_, title = [by_seed(given.seed)], f"the seed {given.seed}"
    elif given.new:
        cases_, title = [by_seed(s) for s in range(given.start, given.start + given.new)], f"new seeds from {given.start} on"
    else:
        if given.first:
            known = [(c, "", "") for c in first_set()] + [row for row in known if row[0].seed]
        cases_, title = [row[0] for row in known], "the fixed set"
    rows = asked(cases_, given.jobs)
    if given.seed is not None:
        print(fault(rows[0]))
        keep(known, rows if given.keep else [])
    else:
        report(rows, title)
    faults = [r for r in rows if r[1] in (judge.WRONG, judge.WRONG_MARKED, judge.NOTHING)]
    if given.list:
        print("\n" + "\n".join(map(fault, faults)))
    if given.eye:
        import eye
        eye.sheets(rows, given.eye, title, page_of, says, given.jobs)
    print(f"\n{time.monotonic() - start:.1f} seconds")
    if given.new:
        silent = [r for r in rows if r[1] == judge.WRONG]
        for r in silent:  # scripts/groups.py takes these two lines into the result of the day
            print(f"FOUND {fault(r)}\n    again: {AGAIN} --seed {r[0].seed}")
        keep(known, silent if given.keep else [])
        print(f"{len(silent)} are WRONG without a mark. To keep one in the fixed set: {AGAIN} --seed N --keep")
    elif given.seed is None and (given.write or given.first):
        write(rows)
    elif given.seed is None:
        differs = compared(rows, known)
        for name, was in differs:
            print(f"\nDIFFERS: {name}\n    fixed.tsv: {was}\n    again: {AGAIN}")
        if differs:
            sys.exit(f"\n{len(differs)} answers differ from fixed.tsv. When all of them are meant: --write, and say in the pull request what changed")


if __name__ == "__main__":
    main()
