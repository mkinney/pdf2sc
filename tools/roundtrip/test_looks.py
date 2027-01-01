#!/usr/bin/env python3
"""SolidCraft's own drawings in all their looks, there and back (#554), against the list of what is not right yet, look-known.json:

python3 tools/roundtrip/test_looks.py <package folder pdf2sc-open> <empty folder>                    the sheets of each merge
python3 tools/roundtrip/test_looks.py <package folder pdf2sc-open> <empty folder> --chance 600 100   the sheets by chance 600 to 699, as once a day

On a merge the looks that are read in another way have a sheet each. The test fails when a sheet does worse than the list says. When it does
better, that stands among the finds: change the row then. By chance a part has a look for each row of the table of #554, both from the number
alone. There the test fails for another part that nothing says, unless one of its choices is known for that (`looks` in the list, with its
issue). Those, and a listed look that gives its parts again, stand among the finds too: they make nothing red. Original code."""

import argparse
import collections
import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "plugin/importer/ci")]
import look_parts  # noqa: E402
from look_trip import table, trips  # noqa: E402
from sheet_look import LOOKS, Look, by_chance  # noqa: E402
from told import told  # noqa: E402

KNOWN = HERE / "look-known.json"
AGAIN = "python3 tools/roundtrip/test_looks.py target/pdf2sc-open <empty folder>"
GOOD = ("right", "marked")
WORSE = (*GOOD, "asked", "no part", "wrong marked", "left out", "WRONG")  # from good to bad; a sheet that is left out tests nothing
# The looks of each part: a plate, a block and a turned part in mm, the same in inch sizes, and a plate with one hole, the smallest sheet of an issue.
SMALL = {
    0: ["usual", "slash", "zero-edge"],
    1: ["usual", "base-line", "open"],
    2: ["usual", "comma"],
    3: ["usual", "no-zero", "asme"],
    4: ["below", "exact"],
    5: ["first", "closed", "paper"],
    look_parts.PLAIN: ["dot", "circle", "no-ends", "uneven", "outlines"],
}


def words():
    """What a printed text says, by hand: the check of the sheets stands on it."""
    usual, inch = Look().on(False), Look().on(True)
    for look, text, says in (
            (usual, "4× ⌀7.5 THRU", "4× Ø7.5 THRU"), (usual, "⌀7 x 5.5 DEEP", "Ø7 x 5.5 DEEP"), (usual, "7,5", None), (inch, "1.5", "38.1"), (LOOKS["comma"].on(False), "7,5", "7.5"),
            (LOOKS["comma"].on(False), "7.5", None), (LOOKS["no-zero"].on(True), ".5", "12.7"), (usual, ".5", None), (LOOKS["fraction"].on(True), "1 1/2", "38.1"),
            (LOOKS["asme"].on(True), "2X ⌀.5", None), (LOOKS["asme"].on(True), "2X ⌀0.5 THRU", "2× Ø12.7 THRU"), (LOOKS["brackets"].on(False), "76 [2.9921 in]", "76"),
            (LOOKS["below"].on(False), "76\n2.9921 in", "76"), (LOOKS["fit"].on(False), "⌀10 H7 THRU", "Ø10 THRU"), (LOOKS["uneven"].on(False), "76 +0.2/−0.1", "76"),
            (LOOKS["plus-minus"].on(False), "76 ±0.1", "76"), (LOOKS["reference"].on(False), "(76)", "76"), (usual, "76 ±0.1", None)):
        assert look.plain(text) == says, (look.about, text, look.plain(text), says)


def against(known, found):
    """(what is worse than the list says, what is better), each as (the sheet, whether it is a wrong part that nothing says, a line)."""
    worse = [(name, False, f"{name}: in {KNOWN.name}, and no sheet of each merge") for name in known if name not in found]
    better = []
    for name, row in found.items():
        listed = known[name]["is"] if name in known else "right"
        line = f"{name}: {row['is']}, and {KNOWN.name} says {listed}. {row['why']}"
        if WORSE.index(row["is"]) > WORSE.index(listed):
            worse.append((name, row["is"] == "WRONG", line))
        elif row["is"] != listed:
            better.append((name, False, line))
    return worse, better


def lists():
    """The comparison with the list, on rows made up for it."""
    known = {name: {"is": now} for name, now in (("a", "no part"), ("b", "marked"), ("c", "no part"), ("gone", "marked"))}
    found = {name: {"is": now, "why": ""} for name, now in (("a", "right"), ("b", "no part"), ("c", "no part"), ("new", "WRONG"), ("fine", "right"))}
    worse, better = against(known, found)
    assert [(name, wrong) for name, wrong, _ in worse] == [("gone", False), ("b", False), ("new", True)], worse
    assert [name for name, *_ in better] == ["a"], better


def small(package, folder, listed):
    found = {f"{r['part']}/{r['look']}": r for r in trips(SMALL, folder, package).values()}
    worse, better = against(listed["sheets"], found)
    finds = [f"{line} It got better: change its row" for *_, line in better]
    told(len(found), [(name, AGAIN, wrong) for name, wrong, _ in worse], [(line, AGAIN) for line in finds])
    print("\n" + table(found.values()))
    print("\n".join(finds))
    return [line for *_, line in worse]


def chance(package, folder, listed, first, count):
    """New sheets. What has no sheet, because the choices do not go together or its texts would not fix the part, is counted."""
    jobs = {n: ["+".join(by_chance(n, look_parts.is_inch(n))) or "usual"] for n in range(first, first + count)}
    rows = [r for r in trips(jobs, folder, package).values() if r["is"] != "left out"]
    red, finds = [], []
    for r in (r for r in rows if r["is"] == "WRONG"):
        known = [n for n in r["look"].split("+") if listed["looks"].get(n, {}).get("wrong")]
        again = f"{AGAIN} --chance {r['number']} 1"
        name = f"{r['part']}/{r['look']}"
        if known:
            finds.append((f"{name}: wrong, as #{listed['looks'][known[0]]['issue']} says", again))
        else:
            red.append((name, again, True))
    by_look = collections.defaultdict(list)
    for r in rows:
        for name in r["look"].split("+"):
            by_look[name].append(r["is"] in GOOD)
    for name, row in listed["looks"].items():
        if len(by_look[name]) >= 5 and all(by_look[name]):
            finds.append((f"{name}: all {len(by_look[name])} sheets give their part now. Is #{row['issue']} done? Then take it out of {KNOWN.name}", f"{AGAIN} --chance {first} {count}"))
    told(len(rows), red, finds)
    good = [f"| {name} | {sum(some)} | {len(some)} |" for name, some in sorted(by_look.items(), key=lambda one: sum(one[1]) / max(1, len(one[1])))]
    print("\n".join(["", "| With this choice | give their part | sheets |", "|---|---|---|", *good]))
    print("\n" + ", ".join(f"{n} {state}" for state, n in collections.Counter(r["is"] for r in rows).most_common()) + f", {count - len(rows)} left out")
    print("\n".join(name for name, _ in finds))
    return [f"{name}: another part, and nothing says so. Again: {again}" for name, again, _ in red]


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--chance", nargs=2, type=int, metavar=("FIRST", "COUNT"))
    said = ask.parse_args()
    words()
    lists()
    package, folder, listed = said.package.resolve(), said.folder.resolve(), json.loads(KNOWN.read_text(encoding="utf-8"))
    folder.mkdir(parents=True, exist_ok=True)
    assert set(listed["looks"]) <= set(LOOKS), "a look that is none"
    for name, row in (listed["looks"] | listed["sheets"]).items():
        assert row["why"] and (row.get("issue") or row.get("is") == "marked"), f"{name}: a row without its issue or its reason"
    red = chance(package, folder, listed, *said.chance) if said.chance else small(package, folder, listed)
    if red:
        sys.exit("\n".join(["", "Not as it should be:", *red]))


if __name__ == "__main__":
    main()
