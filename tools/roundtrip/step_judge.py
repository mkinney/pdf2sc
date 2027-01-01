#!/usr/bin/env python3
"""Opens the sheets of step_sheets.py with the importer, as SolidCraft does it, and compares each part with its STEP file (#415):

python3 tools/roundtrip/step_judge.py <package folder pdf2sc-open> <folder of the sheets> <STEP files or folders>
        [--style plain] [--shard 0/3] [--out rows.jsonl]

A line for each sheet: right, marked (right, with sizes to check), wrong marked, WRONG (nothing says so), asked (no part, but a question), or no
part; and what the report says first. It ends with an error only for a WRONG one. Same means: the volume within 0.1 %, and in one of the 24
ways to set the part down the box, the middle of mass and each hole within 0.05 mm: a mirrored part fails. Original code, no packages."""

import argparse
import collections
import json
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "plugin/importer/ci")]
from cad import run  # noqa: E402
from free_sheets import SHARE, WAYS, is_near, is_same_hole, lying  # noqa: E402

STATES = ("right", "marked", "asked", "no part", "wrong marked", "WRONG")


def middle_of_mass(body, way, signs):
    """From the middle of the box, in a body that is turned as `lying` turns it."""
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    return [s * (body["center_of_mass"][k] - (low[k] + high[k]) / 2) for k, s in zip(way, signs)]


def differs(body, holes, model, others):
    """None when it is the part of the STEP file, else what is another one, in a few words."""
    volume = model["volume_mm3"]
    if abs(body["volume_mm3"] - volume) > SHARE * volume:
        return f"volume {100 * (body['volume_mm3'] / volume - 1):+.2f} %"
    box, mine = lying(body, holes, *WAYS[0])
    mass, why = middle_of_mass(body, *WAYS[0]), "another box"
    for way in WAYS:
        long, left = lying(model, others, *way)
        if not is_near(box, long):
            continue
        if not is_near(mass, middle_of_mass(model, *way)):
            why = "another middle of mass" if why == "another box" else why
            continue
        why = "other holes"
        for hole in mine:
            k = next((k for k, o in enumerate(left) if is_same_hole(hole, o)), None)
            if k is None:
                break
            left.pop(k)
        else:
            if not left:
                return None
    return why


def is_mark(row):
    """Does this row of the report ask, or name a doubt? A row about the unit can also be a plain statement, such as "This drawing mixes inch and
    mm: 1 size was taken in inch": who reads that has no reason to look for a wrong part."""
    return row["code"] in ("check", "guess", "odd") or row["code"] == "unit" and row["title"].startswith(("Check ", "Guess: "))


def judge(bodies, holes, model, report, errors=False):
    """(its state, why): `model` is the body of the STEP file and its holes."""
    rows = report.get("items", [])
    marks = [r["title"] for r in rows if is_mark(r)]
    if not bodies:
        said = next((r["title"] for r in rows if r["title"].startswith("No part")), rows[0]["title"] if rows else "no reason is given")
        return "asked" if any(is_mark(r) and r["code"] in ("check", "unit") for r in rows) else "no part", said
    why = "an error in the part" if errors else f"{len(bodies)} bodies" if len(bodies) != 1 else differs(bodies[0], holes, *model)
    if why is None:
        return ("marked", "; ".join(marks)) if marks else ("right", "")
    return ("wrong marked", f"{why}; {'; '.join(marks)}") if marks else ("WRONG", why)


def opened(host, pdf, model):
    """One sheet through the importer: a row for the table."""
    from test_import import HOLES, LIST, MEASURE

    replies, error = host.run(("file.import", {"path": str(pdf)}), MEASURE, HOLES, LIST)
    if error:
        said = json.loads(error[: error.rindex("}") + 1])["error"] if error.startswith("{") else error
        if "pdf2sc does not support" not in said:
            raise RuntimeError(f"{pdf.name}: {said}")
        return {"is": "no part", "why": said, "doubts": [], "report": {}}
    first, measured, holes, listed = replies
    now, why = judge(measured["bodies"], holes["holes"], model, first["loss_report"], first.get("errors"))
    # The question about each size that is not sure stands in its comment, also when there is no part.
    doubts = [p["comment"] for p in listed["parameters"] if p["comment"].startswith("??")]
    return {"is": now, "why": why, "doubts": doubts, "report": first["loss_report"]}


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("sheets", type=pathlib.Path)
    ask.add_argument("models", nargs="+", type=pathlib.Path)
    ask.add_argument("--style", action="append", help="only sheets of this style; may stand there more than once")
    ask.add_argument("--shard", default="0/1", help="for runs side by side: 0/3, 1/3 and 2/3")
    ask.add_argument("--out", type=pathlib.Path, help="each row with its whole report")
    said = ask.parse_args()
    if said.out and said.out.resolve().is_relative_to(ROOT) and not said.out.resolve().is_relative_to(ROOT / "target"):
        sys.exit("the rows name the files: they must lie outside of the repository, or in its target/")
    from test_import import HOLES, MEASURE, Importer

    files = [q for p in said.models for q in (sorted(p.rglob("*")) if p.is_dir() else [p]) if q.suffix.lower() in (".step", ".stp")]
    by_name, models, count = {q.stem.replace(" ", "-"): q for q in files}, {}, collections.Counter()
    nth, of = map(int, said.shard.split("/"))
    sheets = [p for p in sorted(said.sheets.resolve().glob("*.pdf")) if not said.style or p.stem.rpartition("-")[2] in said.style]
    with tempfile.TemporaryDirectory(prefix="step-judge-") as scratch:
        host = Importer("solidcraft-cli", said.package.resolve(), pathlib.Path(scratch) / "host")
        out = said.out.open("w", encoding="utf-8") if said.out else None
        for pdf in sheets[nth::of]:
            name, _, style = pdf.stem.rpartition("-")
            if name not in models:
                measured, holes = run([MEASURE, HOLES], start=by_name[name])
                (body,) = measured["bodies"]
                models[name] = body, holes["holes"]
            row = {"part": name, "style": style, **opened(host, pdf, models[name])}
            count[row["is"]] += 1
            print(f"{name}/{style}: {row['is']}. {row['why']}", flush=True)
            if out:
                out.write(json.dumps(row, ensure_ascii=False) + "\n")
                out.flush()
    print(", ".join(f"{count[s]} {s}" for s in STATES), f"of {sum(count.values())} sheets")
    return 1 if count["WRONG"] else 0


if __name__ == "__main__":
    sys.exit(main())
