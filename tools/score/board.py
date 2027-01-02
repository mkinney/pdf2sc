"""The scoreboard of the thirteen slices (#301): one command, one table. It builds the tools, runs the small cases of each slice (cases.py), the
lists that some slices have already, and the whole sheets with the true answer of one slice put in (worth.py). Nothing is counted twice: a
list keeps its own judge, and is only asked for its sum here. Original code, no packages.

    python3 -I tools/score/board.py              all of it
    python3 -I tools/score/board.py --quick      without the whole sheets: the small cases and the lists
    python3 -I tools/score/board.py --jobs 6     so many jobs for building
"""

import argparse
import collections
import concurrent.futures
import pathlib
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cases  # noqa: E402
import worth  # noqa: E402

ROOT = cases.ROOT
QUESTIONS = {
    "1": "Page: what is drawn?", "2": "Letters that are only drawn", "3": "Texts: which pieces are one?", "4": "Statements: what does one text say?",
    "5": "Views: which lines are which view?", "6": "Places: what do the arrows mark?", "7": "Ties: which number where?", "8": "Settle: unit, scale, projection",
    "9": "Outline: what kind, how large?", "10": "Features: which holes, where?", "10b": "Depth: how deep?", "11": "Check: does the part show the sheet?",
    "12": "Report: what does the person hear?"}
CARGO = ["cargo", "build", "--release", "--locked"]
BUILDS = (
    [*CARGO, "--manifest-path", "tools/score/Cargo.toml"],
    [*CARGO, "-p", "pdf2sc-letters", "--example", "values", "-p", "pdf2sc-check", "--example", "measure"],
    [*CARGO, "--manifest-path", "slices/07-ties/Cargo.toml", "--example", "ties"],
    [*CARGO, "--manifest-path", "slices/10b-depth/Cargo.toml", "--example", "depth"],
    ["cargo", "test", "--locked", "-p", "pdf2sc-reader", "--test", "meaning", "--no-run"],
)


def cells(line):
    """The numbers in a row of a table: `| all | 6,236 | 5,549 (89 %) |` is 6236, 5549."""
    return [int(m.replace(",", "")) for m in re.findall(r"(?<=\| )\d[\d,]*|(?<=\s)\d+(?=\s|$)", line)]


def last(out, start):
    return cells([line for line in out.splitlines() if line.startswith(start)][-1])


def of_letters(out):
    right, marked, wrong, silent, nothing, open_ = last(out, "| all |")
    return [right, marked, nothing + open_, wrong, silent]


def of_meaning(out):
    _, right, marked, asked, lost, silent = last(out, "| all |")
    return [right, marked, asked + lost, 0, silent]


def of_ties(out):
    return last(out, "all ")[:5]


def of_depth(line):
    def read(out):
        row = next(x for x in out.splitlines() if x.startswith(line + ":"))
        by = {state.strip(): int(n) for n, state in re.findall(r"(\d+) ([^\d]+?)(?=, \d|, of)", row)}
        return [by.get(s, 0) for s in ("right", "right, marked", "asked", "wrong, marked", "WRONG WITHOUT A MARK")]
    return read


def of_check(out):
    rows = [cells(x)[1:] for x in out.splitlines() if x.startswith("| ") and len(cells(x)) == 7]
    right, marked, asked, asked_wrong, wrong, silent = map(sum, zip(*rows))
    return [right, marked, asked + asked_wrong, wrong, silent]


PY = [sys.executable, "-I"]
DEPTH = [*PY, "slices/10b-depth/sheets/score.py", "--seeds", "1"]
# What a slice has beside its small cases: its name, the command, and how its sum is read. One command can say two things.
LISTS = {
    "letters": [*PY, "slices/02-letters/tests/test_values.py"],
    "meaning": ["cargo", "test", "--locked", "-p", "pdf2sc-reader", "--test", "meaning", "--", "--nocapture"],
    "ties": [*PY, "slices/07-ties/sheets/score.py", "--seeds", "1"],
    "depth": DEPTH,
    "check": ["target/release/examples/measure", "slices/11-check/tests/cases"],
}
BESIDE = [
    ("2", "letters", "one value in strokes, filled or as a picture (the crate of slice 2)", of_letters),
    ("4", "meaning", "one text, what it means (the reader of today, slices 3 and 4; a mark there may stand at a wrong value)", of_meaning),
    ("7", "ties", "sizes of the made-up sheets (the crate of slices 6 to 8)", of_ties),
    ("10", "depth", "holes and steps of the made-up sheets (the crate of slice 10)", of_depth("features")),
    ("10b", "depth", "how deep they are (the crate of slice 10b)", of_depth("depth")),
    ("11", "check", "sheets and parts broken on purpose (the crate that runs today)", of_check),
]


def said(command):
    began = time.time()
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    return done.stdout, done.returncode, done.stderr, time.time() - began


def built(jobs):
    for command in BUILDS:
        done = subprocess.run([*command, "-j", str(jobs)], cwd=ROOT, capture_output=True, text=True)
        if done.returncode:
            raise SystemExit(f"{' '.join(command)}\n{done.stderr[-3000:]}")


def row(first, count):
    return f"| {' | '.join(map(str, first))} | {' | '.join(f'**{n}**' if i == 4 and n else str(n) for i, n in enumerate(count))} |"


def small_table(by_slice, gained):
    """One row for each slice. `gained` is None when the whole sheets did not run."""
    out = ["| slice | of | right | right, marked | asked | wrong, marked | WRONG without a mark | parts gained |", "|---|---|---|---|---|---|---|---|"]
    for number, question in QUESTIONS.items():
        count = by_slice.get(number)
        worth_ = "not run" if gained is None else gained.get(number, 0)
        out.append(row([f"{number} {question}", sum(count)], count)[:-2] + f" | {worth_} |" if count else f"| {number} {question} | no list | | | | | | {worth_} |")
    return out


def beside_table(lists):
    out = ["| slice | what else is counted | of | right | right, marked | asked | wrong, marked | WRONG without a mark |", "|---|---|---|---|---|---|---|---|"]
    return out + [row([number, what, sum(count)], count) for number, what, count in lists]


def worth_table(found, pairs):
    today = collections.Counter(found.today.values())
    best = sorted(pairs.items(), key=lambda p: -p[1])
    return [f"Whole sheets today: {len(found.sheets)}, of them " + ", ".join(f"{today[s]} {s}" for s in cases.STATES) + ".",
            "Two true answers together, parts gained: " + ", ".join(f"{a} + {b}: {n}" for (a, b), n in best) + "."]


def main():
    ask = argparse.ArgumentParser(description="The score of each slice, in one table.")
    ask.add_argument("--quick", action="store_true", help="without the whole sheets")
    ask.add_argument("--jobs", type=int, default=6, help="so many jobs for building")
    args = ask.parse_args()
    began = time.time()
    built(args.jobs)
    ready = time.time()
    with concurrent.futures.ThreadPoolExecutor() as many:
        whole = None if args.quick else many.submit(worth.measure, cases.TOOL)
        outs = dict(zip(LISTS, many.map(said, LISTS.values())))
        rows = cases.run(cases.found())
        found, alone, pairs = whole.result() if whole else (None, None, None)
    by_slice = {cases.number_of(folder): [count[s] for s in cases.STATES] for folder, count in cases.counts(rows).items()}
    lists, red = [], []
    for number, name, what, read in BESIDE:
        out, code, err, _ = outs[name]
        try:
            lists.append((number, what, read(out)))
        except (IndexError, ValueError, StopIteration):
            raise SystemExit(f"{name} gave no sum (it ended with {code}):\n{(out + err)[-2000:]}") from None
    red += [f"the list of {name} is not as its own file of known faults says" for name, (_, code, *_) in outs.items() if code]
    red += changed(rows)
    # Slices 2 and 4 have a list of single values and texts already. Those are their small cases.
    by_slice |= {number: count for number, _, count in lists if number in ("2", "4")}
    print(*small_table(by_slice, alone), "", *beside_table([x for x in lists if x[0] not in ("2", "4")]), sep="\n")
    if whole:
        print("", *worth_table(found, pairs), sep="\n")
    slow = ", ".join(f"{name} {took:.0f} s" for name, (*_, took) in outs.items())
    print(f"\nBuilt in {ready - began:.0f} s, counted in {time.time() - ready:.0f} s ({slow}).")
    print(*red, sep="\n")
    return 1 if red else 0


def changed(rows):
    """What is not as cases.tsv says: a case that got worse, and one that got better and still stands there."""
    was = set(cases.KNOWN.read_text(encoding="utf-8").splitlines()[1:]) if cases.KNOWN.exists() else set()
    now = set(cases.known_lines(rows))
    return [f"new: {line}" for line in sorted(now - was)] + [f"no more so, take it off (cases.py --write): {line}" for line in sorted(was - now)]


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main())
