#!/usr/bin/env python3
"""The round trip with a second program (#566): ten plates and five turned parts of look_parts.py, drawn by CADCraft in the looks of cadcraft_look.py, each PDF
through the importer as in look_trip.py, and the part that comes compared with the one it was drawn from.

python3 -I tools/roundtrip/cadcraft_trip.py <package folder pdf2sc-open> <folder> --in <folder> --out <folder> --box "<command>" [--looks pairs,singles,usual,dot+comma] [--parts 0,2]

CADCraft (Apache-2.0, v0.22.1) is an outside program. `--box` is the command that runs its command line in a closed box without a network, where the folder
--in is /in and can only be read, and --out is /out; `run` and its arguments come behind it. --in gets scripts of our own numbers, and
what comes out is read by our own readers only. <folder> keeps the STEP files and rows.jsonl; what stands there is not done again. Original code."""

import argparse
import itertools
import json
import pathlib
import shlex
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
import cadcraft_sheet  # noqa: E402
import look_trip  # noqa: E402
from cad import found, limit  # noqa: E402
from cadcraft_look import ABOUT, IMPOSSIBLE, ROWS, choices, look, pairs, parts, singles  # noqa: E402
from fixed import check  # noqa: E402
from look_parts import is_inch  # noqa: E402
from plan import Plan  # noqa: E402

GOOD = ("right", "marked")


class CadTrip(look_trip.Trip):
    """As Trip, and the sheet comes from CADCraft."""

    box = None  # (the folder of the scripts, that of the files, the command)

    def sheet(self, name, drawn):
        with limit():
            pdf, sheet = cadcraft_sheet.draw(Plan(self.needs, self.spin), f"Part {self.number}", f"{self.name}-{name}", drawn.on(is_inch(self.number)), self.box)
            check(self.needs, sheet)
        return pdf, sheet


def one_part(job):
    *job, box = job
    CadTrip.box = box
    return look_trip.one_part(job, CadTrip, look)


def table(rows):
    """A row for each look, and the sheets of each choice together."""
    rows = [r for r in rows]
    names = list(dict.fromkeys(r["look"] for r in rows))
    head = ["| " + " | ".join(look_trip.STATES) + " |", "---|" * len(look_trip.STATES)]
    count = lambda some: " | ".join(str(sum(r["is"] == s for r in some) or "") for s in look_trip.STATES)
    out = [f"| Look {head[0]}", f"|---|{head[1]}", *(f"| {n} | {count([r for r in rows if r['look'] == n])} |" for n in names)]
    out += ["", f"| Choice | gives its part | of {head[0]}", f"|---|---|---|{head[1]}"]
    for row, some in ROWS.items():
        for choice in dict.fromkeys([*some, *(choices(n)[row] for n in names)]):
            mine = [r for r in rows if choices(r["look"])[row] == choice]
            sheets = [r for r in mine if r["is"] != "left out"]
            if sheets:
                out.append(f"| {row}: {ABOUT[choice]} | {sum(r['is'] in GOOD for r in sheets)} | {len(sheets)} | {count(mine)} |")
    return "\n".join(out)


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--in", dest="inside", type=pathlib.Path, required=True)
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--box", type=shlex.split, required=True)
    ask.add_argument("--looks", default="pairs")
    ask.add_argument("--parts", type=look_trip.numbers)
    said = ask.parse_args()
    impossible = lambda name: any(frozenset(p) in IMPOSSIBLE for p in itertools.combinations(choices(name).items(), 2))
    names = list(dict.fromkeys(n for some in said.looks.split(",") for n in {"pairs": pairs, "singles": singles}.get(some, lambda: [some])()))
    if bad := [n for n in names if impossible(n)]:
        ask.error(f"CADCraft prints this wrongly (cadcraft_look.py, IMPOSSIBLE): {', '.join(bad)}")
    folder = said.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    print(found(), flush=True)
    file = folder / "rows.jsonl"
    there = {(r["number"], r["look"]): r for r in map(json.loads, file.read_text(encoding="utf-8").splitlines())} if file.exists() else {}
    wanted = [(n, name) for name in names for n in said.parts or parts(name)]
    jobs = {}
    for n, name in wanted:
        if (n, name) not in there:
            jobs.setdefault(n, []).append(name)
    box = said.inside.resolve(), said.out.resolve(), said.box
    tell = lambda line: print(line, flush=True)
    there.update(look_trip.trips(jobs, folder, said.package.resolve(), tell, one_part, (box,)))
    file.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in there.values()), encoding="utf-8")
    print(table([there[w] for w in wanted]))


if __name__ == "__main__":
    main()
