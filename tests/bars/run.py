"""The made-up bars of make.py through the importer and SolidCraft without a window (#78).

python3 -I tests/bars/run.py <package folder> <empty folder> [solidcraft-cli]                      all bars
python3 -I tests/bars/run.py <package folder> <empty folder> [solidcraft-cli] --small              some of them, as in a pull request
python3 -I tests/bars/run.py <package folder> <empty folder> [solidcraft-cli] --only <name> ...    these, with all that the report says
python3 -I tests/bars/run.py <package folder> <empty folder> [solidcraft-cli] --floors 100         blocks by chance with a hidden floor (floors.py), so many seeds
python3 -I tests/bars/run.py <package folder> <empty folder> [solidcraft-cli] --slants             bars with one side a little aslant, also in pieces (slants.py)
--stop: with the choice "Stop and tell me", where nothing is guessed.
--out <file>: each state as JSON, to compare two packages.

A bar is right, marked, a question (no part, and the reason), "wrong, marked" or wrong. Only a row of the report that guesses or
asks is a mark: that nothing is hidden is said about nearly each bar. Red are a wrong bar without a mark, a square bar that is not
right, and one about which the report guesses or asks something. Two kinds of square bars may be asked about: those that are
thinner on the paper than two lines, and the two of ASKED. The judge is that of tests/hunt and shares no code with the reader.
Original code.
"""

import argparse
import ast
import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(ROOT / "tests/hunt"), str(HERE), str(ROOT / "plugin/importer/ci")]
import make  # noqa: E402  (before floors.py, which makes tests/drawings the first folder)
import floors  # noqa: E402
import slants  # noqa: E402
from run import one  # noqa: E402  (tests/hunt/run.py)
from asked import STOP  # noqa: E402  (plugin/importer/ci)
from test_import import Importer  # noqa: E402
from told import told  # noqa: E402

WORKERS = int(os.environ.get("WORKERS", "4"))
# At 5:1 this bar is as short on the paper as it is wide, and views that are squares can be those of a plate.
ASKED = ("square-12mm-5to1-lean", "square-0.48in-5to1-lean")
# These others were wrong with a mark before #350.
ONCE = ("trapezoid-0.2mm-2to1-lean", "trapezoid-0.008in-2to1-lean", "chamfer-0.2mm-2to1-lean", "chamfer-0.2mm-5to1-lean", "chamfer-0.4mm-2to1-lean",
        "chamfer-0.008in-2to1-lean", "chamfer-0.008in-5to1-lean", "chamfer-0.016in-2to1-lean", "chamfer-0.08in-1to2-lean")
STATES = ("right", "marked", "question", "wrong, marked", "wrong", "error")


def small():
    """Each shape at 1:1 and 1:2, mm and inch, with the widths at which a side falls below one point, and the others that were wrong once."""
    return [n for n in make.names() if n in ONCE or n.split("-")[2] in ("1to1", "1to2") and float(n.split("-")[1][:-2]) in (0.4, 0.6, 1, 2, 0.016, 0.024, 0.04)]


def written(folder, name):
    kind = name.split("-")[0]
    return next((its for its in (floors, slants) if kind in its.KINDS), make).written(folder, name)


def is_silent(lines, truth):
    """Is it another part by so little that nobody could see it in this file (slants.py)?"""
    built = next(ast.literal_eval(line.removeprefix("built: ")) for line in lines if line.startswith("built: "))
    return len(built) == 1 and abs(built[0][0] / truth["volume_mm3"] - 1) <= slants.SILENT


def run(package, scratch, cli, names, options):
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(Importer(cli, package, scratch / f"host-{i}"))

    def tried(name):
        path, truth = written(scratch / "sheets", name)
        host = hosts.get()
        try:
            now, lines = one(host, path, truth, **options)
            # Each bar without a hidden line is called "CHECK": that says nothing about a side.
            return "wrong" if now == "wrong, marked" and plain(lines) else now, lines, truth
        except AssertionError as why:
            return "error", [str(why)[:600]], truth
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return dict(zip(names, pool.map(tried, names)))


def plain(lines):
    """Nothing is guessed or asked. That the sheet has no hidden lines is said about each bar without one."""
    return not any(line.startswith(("[guess]", "[check]", "[unit]")) for line in lines)


def is_needless(name, lines, truth):
    """Is something said of a side of a straight bar? Only that a slant would not be seen may stand at a thin one whose ends are off."""
    off = slants.FILES[name.split("-")[3]][1]
    may = off > slants.SILENT * truth["wide"]
    return "-0pt-" in name and any("small slanted side" in line or "sides of a thin view" in line and not may for line in lines)


def is_red(stop, name, now, lines, truth):
    # A blind hole that comes out through is wrong with a mark as well: its floor is drawn (#201).
    if name.split("-")[0] in floors.KINDS:
        return now not in ("right", "marked", "question")
    if name.split("-")[0] in slants.KINDS:
        return now == "error" or is_needless(name, lines, truth) and not stop or now == "wrong" and not is_silent(lines, truth)
    if stop or not name.startswith("square"):
        return now in ("wrong", "error")
    free = name in ASKED or truth["wide"] < 1.2
    return now not in ("right", "marked") or not (free or plain(lines))


def table(found):
    rows = collections.defaultdict(collections.Counter)
    for name, (now, _, truth) in found.items():
        slant = truth["slant"]
        near = "no slanted side" if slant is None else "a side under 0.5 points" if slant < 0.5 else "sides of 0.5 points or more"
        rows[name.split("-")[0], near][now] += 1
    out = ["| Bars | " + " | ".join(STATES) + " |", "|---" * (len(STATES) + 1) + "|"]
    out += [f"| {shape}, {near} | " + " | ".join(str(count[s]) for s in STATES) + " |" for (shape, near), count in rows.items()]
    count = sum(rows.values(), collections.Counter())
    return "\n".join([*out, "| **all** | " + " | ".join(str(count[s]) for s in STATES) + " |"])


def main():
    ask = argparse.ArgumentParser(description="Opens the made-up bars with the importer and judges each.")
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("scratch", type=pathlib.Path)
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--only", nargs="+", default=[])
    ask.add_argument("--small", action="store_true")
    ask.add_argument("--floors", type=int, default=0)
    ask.add_argument("--slants", action="store_true")
    ask.add_argument("--stop", action="store_true")
    ask.add_argument("--out", type=pathlib.Path)
    said = ask.parse_args()
    names = said.only or floors.names(said.floors) or (slants.names() + slants.some_in_pieces() if said.slants else small() if said.small else make.names())
    found = run(said.package.resolve(), said.scratch.resolve(), said.cli, names, STOP if said.stop else {})
    red = [n for n, its in found.items() if is_red(said.stop, n, *its)]
    for name, (now, lines, _) in found.items():
        if said.only or name in red:
            print(f"{name}: {now}\n" + "\n".join(f"    {line}" for line in lines))
    print(table(found))
    if said.out:
        said.out.write_text(json.dumps({n: [now, *lines] for n, (now, lines, _) in found.items()}, indent=1), encoding="utf-8")
    again = f"python3 -I tests/bars/run.py target/pdf2sc-open <empty folder>{' --stop' * said.stop} --only "
    told(len(found), [(name, again + name, found[name][0] == "wrong") for name in red])
    if red:
        sys.exit(f"\n{len(red)} bars are wrong without a mark, or square and not plainly right")


if __name__ == "__main__":
    main()
