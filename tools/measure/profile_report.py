#!/usr/bin/env python3
"""Where the time of opening a drawing goes, by slice and by function, from the folded stacks of measure-open (#328).
python3 tools/measure/profile_report.py [--json out.json] [--top 25] <file.folded>...

Only what runs inside the importer's `open` is counted. A sample belongs to the innermost function of ours on its stack
(reader/src, plugin/src, plugin/importer/src): so the time that a function spends in the standard library or in another
crate is its own. The slice is that of the function's file (slices/today.tsv). "With what it calls" counts each stack
once in which the function is anywhere. Original code."""

import argparse
import collections
import json
import pathlib
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from cover_report import ORDER, slice_of, slices  # noqa: E402

OURS = re.compile(r"(?:^|/)((?:reader|plugin|plugin/importer)/src/.*\.rs)$")
CRATE = re.compile(r"/registry/src/[^/]+/([a-z0-9_-]+?)-\d")


def plain(name):
    """The function without its closures and without what it was made for: `<a::T<X>_as_b::U>::f::{closure#0}` is `a::T::f`."""
    name = re.sub(r"::\{closure#\d+\}", "", name)
    if name.startswith("<"):
        depth = 0
        for i, letter in enumerate(name):
            depth += (letter == "<") - (letter == ">")
            if depth == 0:
                name = name[1:i].split("_as_")[0] + name[i + 1:]
                break
    while "<" in name:
        shorter = re.sub(r"<[^<>]*>", "", name)
        if shorter == name:
            break
        name = shorter
    return re.sub(r"::+", "::", name).strip(":") or "?"


def stacks(paths):
    for path in paths:
        for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines():
            frames, _, count = line.rpartition(" ")
            frames = [f.rpartition("@")[::2] for f in frames.split(";")]
            start = next((i for i, (name, _) in enumerate(frames) if name.startswith("pdf2sc_importer::open")), None)
            # What the measuring program itself does to ask solidcraft-cli is not the importer's time.
            if start is not None and not any("measure/open/src/host.rs" in file for _, file in frames):
                yield frames[start:], int(count)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--json")
    ask.add_argument("--top", type=int, default=25)
    ask.add_argument("folded", nargs="+")
    said = ask.parse_args()
    of = slices()
    by_slice, own, whole, outside, home = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter(), {}
    total = 0
    for frames, count in stacks(said.folded):
        total += count
        ours = [(plain(name), m[1]) for name, file in frames if (m := OURS.search(file))]
        if not ours:
            continue
        function, file = ours[-1]
        by_slice[slice_of(file, of)] += count
        own[function] += count
        for name, path in set(ours):
            whole[name] += count
            home[name] = path
        leaf = frames[-1][1]
        crate = CRATE.search(leaf)
        outside["our own code" if OURS.search(leaf) else crate[1] if crate else "standard library, memory"] += count
    share = lambda n: f"{100 * n / total:.1f}" if total else "-"
    print(f"{total} samples inside `open`\n")
    print("| slice | share of the time, % |\n|---|---|")
    for where in ORDER:
        if by_slice[where]:
            print(f"| {where} | {share(by_slice[where])} |")
    print("\n| where the processor is | % |\n|---|---|")
    for name, n in outside.most_common(8):
        print(f"| {name} | {share(n)} |")
    print("\n| function | file | slice | own, % | with what it calls, % |\n|---|---|---|---|---|")
    for name, n in own.most_common(said.top):
        print(f"| `{name}` | {home[name]} | {slice_of(home[name], of)} | {share(n)} | {share(whole[name])} |")
    if said.json:
        rows = {name: {"file": home[name], "slice": slice_of(home[name], of), "own": own[name] / total, "whole": whole[name] / total} for name in whole}
        by_file = collections.Counter()
        for name, n in own.items():
            by_file[home[name]] += n / total
        pathlib.Path(said.json).write_text(json.dumps({"samples": total, "slices": {k: v / total for k, v in by_slice.items()},
                                                       "files": by_file, "functions": rows}, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
