#!/usr/bin/env python3
"""The round trip with SolidCraft's own drawings in all their looks (#554): a part of look_parts.py, its sheet by SolidCraft's drawing commands in a
look of sheet_look.py, the PDF through the importer as a person drops it ("Build it, and mark each guess"), and the part that comes compared
with the one it was drawn from.

python3 tools/roundtrip/look_trip.py <package folder pdf2sc-open> <folder> [--parts 0-29|3,5|plain] [--looks usual,comma]    the table, a row for each look

The folder keeps the parts, the PDFs and a line for each sheet (rows.jsonl); what stands there is not done again. right: no mark. marked: right, with something to check. wrong marked. WRONG: another part, and
nothing says so. asked: no part, but a question. no part: with the reason. left out: the texts on the sheet do not fix the part, or SolidCraft
does not draw it so; nobody could build from it. Original code."""

import argparse
import collections
import json
import os
import pathlib
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "plugin/importer/ci")]
import look_parts  # noqa: E402
from cad import CadError, found, limit, run  # noqa: E402
from fixed import check  # noqa: E402
from look_sets import one_more, regroup  # noqa: E402
from needs import Needs  # noqa: E402
from plan import Plan  # noqa: E402
from shape import LeftOut, load  # noqa: E402
from sheet import draw  # noqa: E402
from sheet_look import LOOKS, mixed  # noqa: E402
from step_judge import judge  # noqa: E402

STATES = ("right", "marked", "wrong marked", "WRONG", "asked", "no part", "left out")
WORKERS = min(4, int(os.environ.get("WORKERS", "4")))  # SolidCraft programs at once


class Trip:
    """One part: what it is made of is looked up once, for all of its looks."""

    def __init__(self, number, folder):
        self.number, self.folder, self.name = number, pathlib.Path(folder), look_parts.name_of(number)
        with limit():
            self.step = look_parts.write(self.folder, number)
            self.shape, self.spin = load(self.step)
            self.needs = Needs(self.shape)
            measured, holes = run([("inspect.measure", {}), ("inspect.holes", {})], start=self.step)
        self.model = measured["bodies"][0], holes["holes"]

    def sheet(self, name, look):
        """(the PDF, what stands on it), or LeftOut."""
        look, pdf = look.on(look_parts.is_inch(self.number)), self.folder / f"{self.name}-{name}.pdf"
        design = self.folder / f"{self.name}-{name}.sc"
        with limit():
            plan = Plan(self.needs, self.spin)
            if look.sets:
                regroup(plan, look.sets)
            if look.role == "auxiliary":
                one_more(plan)
            if look.fraction and any(abs(s["value"] / 25.4 * 64 - round(s["value"] / 25.4 * 64)) > 1e-4 for s in plan.lengths + plan.rounds):
                raise LeftOut("sizes that no fraction of an inch says")
            if look.tolerance == "fit" and not any(s["kind"] == "diameter" for s in plan.rounds):
                raise LeftOut("no diameter that takes a fit")
            try:
                sheet = draw(plan, f"Part {self.number}", design, pdf, look)
                check(self.needs, sheet)
            finally:
                for old in self.folder.glob(f"{design.name}*"):
                    old.unlink()
        return pdf, sheet

    def opened(self, host, pdf):
        """(its state, why, what the report says and what was built): what the importer makes of the sheet when nobody answers."""
        from test_import import HOLES, LIST, MARK, MEASURE

        replies, error = host.run(("file.import", {"path": str(pdf)}), MEASURE, HOLES, LIST, ("component.list", {}))
        if error:
            said = json.loads(error[: error.rindex("}") + 1])["error"] if error.startswith("{") else error
            if "pdf2sc does not support" not in said:
                raise RuntimeError(f"{pdf.name}: {said}")
            return "no part", said, []
        reply, measured, holes, listed, tree = replies
        now, why = judge(measured["bodies"], holes["holes"], self.model, reply["loss_report"], reply.get("errors"))
        # A size or the name of the part can say it too; the report names both, but a mark that only stands there is still one.
        marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
        names = [c.get("name", "") for c in (tree.get("components") or [])[:1] + measured["bodies"]]
        if (marks or any(n.startswith("CHECK") for n in names)) and now in ("right", "WRONG"):
            now, why = {"right": "marked", "WRONG": "wrong marked"}[now], "; ".join(filter(None, [why, f"to check: {', '.join(marks) or 'the name'}"]))
        built = [(round(b.get("volume_mm3") or 0, 3), [round(q - p, 3) for p, q in zip(b["bbox"]["min"], b["bbox"]["max"])]) for b in measured["bodies"]]
        return now, why, [reply["loss_report"]["summary"], *(f"[{i['code']}] {i['title']}" for i in reply["loss_report"]["items"]), f"built: {built}"]


def look_of(name):
    return LOOKS.get(name) or mixed(name.split("+"))


def one_part(job, kind=Trip, look_of=look_of):
    """The rows of one part, in each of these looks. Another program that draws (#566) has a Trip and looks of its own."""
    from test_import import Importer

    number, names, folder, package = job
    rows = []
    with tempfile.TemporaryDirectory(prefix="look-trip-") as scratch:
        try:
            trip = kind(number, folder)
        except (LeftOut, CadError) as why:
            return [{"part": look_parts.name_of(number), "number": number, "look": n, "is": "left out", "why": str(why)} for n in names]
        host = Importer("solidcraft-cli", pathlib.Path(package), pathlib.Path(scratch) / "host")
        for name in names:
            row = {"part": trip.name, "number": number, "look": name}
            try:
                pdf, sheet = trip.sheet(name, look_of(name))
            except (LeftOut, CadError) as why:
                rows.append({**row, "is": "left out", "why": str(why)})
                continue
            now, why, says = trip.opened(host, pdf)
            rows.append({**row, "is": now, "why": why, "sizes": len(sheet["sizes"]), "views": len(sheet["views"]), "printed": [s["printed"] for s in sheet["sizes"]], "says": says})
    return rows


def trips(jobs, folder, package, tell=print, one_part=one_part, more=()):
    """{(number, look): row}. `jobs`: {number: [look]}; `more`: what else one_part needs."""
    out = {}
    with ProcessPoolExecutor(WORKERS) as pool:
        for rows in pool.map(one_part, [(n, names, str(folder), str(package), *more) for n, names in jobs.items()]):
            for row in rows:
                out[row["number"], row["look"]] = row
                tell(f"{row['part']}/{row['look']}: {row['is']}. {row['why']}")
    return out


def table(rows):
    """A row for each look, the usual one first."""
    out = ["| Look | " + " | ".join(STATES) + " |", "|---|" + "---|" * len(STATES)]
    for name in LOOKS:
        mine = collections.Counter(r["is"] for r in rows if r["look"] == name)
        if mine:
            out.append(f"| {name}: {LOOKS[name].about} | " + " | ".join(str(mine[s] or "") for s in STATES) + " |")
    return "\n".join(out)


def numbers(text):
    """0-29, or 3,5,8, or plain"""
    if text == "plain":
        return [look_parts.PLAIN]
    low, dash, high = text.partition("-")
    return list(range(int(low), int(high) + 1)) if dash else [int(n) for n in text.split(",")]


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--parts", type=numbers, default=list(range(30)))
    ask.add_argument("--looks", default=",".join(LOOKS))
    said = ask.parse_args()
    names = said.looks.split(",")
    if lost := set(names) - set(LOOKS):
        ask.error(f"no such look: {', '.join(sorted(lost))}")
    folder = said.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    print(found())
    file = folder / "rows.jsonl"
    there = {(r["number"], r["look"]): r for r in map(json.loads, file.read_text(encoding="utf-8").splitlines())} if file.exists() else {}
    jobs = {n: left for n in said.parts if (left := [k for k in names if (n, k) not in there])}
    there.update(trips(jobs, folder, said.package.resolve(), lambda line: print(line, flush=True)))
    file.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in there.values()), encoding="utf-8")
    print(table([r for (n, k), r in there.items() if n in said.parts and k in names]))


if __name__ == "__main__":
    main()
