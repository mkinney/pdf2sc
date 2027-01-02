"""What a line through a number costs (#530): each new seed is drawn clean and with each kind of line of draw.CROSSED, and read both ways.

    python3 -I slices/02-letters/tests/own/crossed.py [--new 500] [--start 1] [--list]

A value that the reader does not know when it is clean says nothing about the line, so the number to look at is how many stay right of those that
are right clean. And how many are WRONG without a mark where the clean one is not: that is the doing of the line. Never red for what is read, as
`run.py --new` is not. Level values, clean or gray, so that the line is the only trouble. Original code, no packages.
"""

import argparse
import collections
import os
import pathlib
import random
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import run  # noqa: E402  first: draw.py opens tests/signs, which has a run.py too
import draw  # noqa: E402
import judge  # noqa: E402

RIGHT = (judge.RIGHT, judge.MARKED, judge.PIECES)


def group(seed):
    """The value of a seed, clean and with each line."""
    case = run.by_seed(seed)
    quality = random.Random(f"{seed}/crossed").choice(("clean", "gray")) if case.door == "picture" else "clean"
    return [case._replace(quality=quality, angle=0, done=done) for done in (draw.CLEAN, *draw.CROSSED)]


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--new", type=int, default=500)
    ask.add_argument("--start", type=int, default=1)
    ask.add_argument("--list", action="store_true", help="also each value that only its line made WRONG")
    ask.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    given = ask.parse_args()
    if given.start < 1:
        ask.error("a seed of these tests is 1 or more")
    groups = [group(s) for s in range(given.start, given.start + given.new)]
    found = {row[0]: row for row in run.asked([c for g in groups for c in g], given.jobs)}
    print(f"{given.new} values, seeds from {given.start} on. Right: with a mark or without, whole or in pieces\n")
    print("| | right | right clean, and with the line | WRONG | WRONG, and not when it is clean |\n|---|---:|---:|---:|---:|")
    by_line = []
    for i, done in enumerate((draw.CLEAN, *draw.CROSSED)):
        pairs = [(found[g[i]], found[g[0]][1]) for g in groups]
        count = collections.Counter(row[1] for row, _ in pairs)
        clean = [row[1] in RIGHT for row, twin in pairs if twin in RIGHT]
        silent = [row for row, twin in pairs if row[1] == judge.WRONG != twin]
        by_line += silent
        part = f"{sum(clean)} of {len(clean)}, {100 * sum(clean) / max(1, len(clean)):.0f} %"
        print(f"| {done} | {sum(count[v] for v in RIGHT)} | {part} | {count[judge.WRONG]} | {len(silent)} |")
    if given.list:
        print("\n" + "\n".join(map(run.fault, by_line)))


if __name__ == "__main__":
    main()
