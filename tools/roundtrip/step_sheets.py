"""Makes a shop drawing (PDF with real text) from any STEP file of one body, in a second look beside sheet.py, or says why not (#415):

python3 tools/roundtrip/step_sheets.py <STEP files or folders> --out <folder outside of the repository, or below target/>
        [--style plain] [--unit inch|mm] [--seed 0] [--shard 0/3]

For each part: <name>-<style>.pdf, .labels.json (what stands where) and .truth.json (volume, box, middle of mass, by the kernel). A line per part
goes to standard output. A part whose sizes on the finished sheet do not give its volume gets no sheet, and the reason. It needs
build123d (Apache-2.0, `pip install build123d`). Original code."""

import argparse
import json
import pathlib
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tests/sheets")]
from step_check import NotEnough, enough  # noqa: E402
from step_part import LeftOut, load  # noqa: E402
from step_plan import Plan  # noqa: E402
from step_sheet import STYLES, look_of, native_unit, sheet  # noqa: E402


def files_in(paths):
    out = []
    for p in map(pathlib.Path, paths):
        out += sorted(q for q in p.rglob("*") if q.suffix.lower() in (".step", ".stp")) if p.is_dir() else [p]
    return out


def make(path, style="plain", unit=None, seed=0, name=None):
    """(the sheet, its truth) of a STEP file, or LeftOut with the reason."""
    name = name or path.stem
    part, turned = load(path)
    unit = unit or native_unit(part)
    look = look_of(style, f"{name}/{style}/{seed}")
    plan = Plan(part, turned, look.get("symmetric", False))
    if look.get("lean") and not any(one for one in plan.lengths):
        raise LeftOut("nothing that can lean")
    s = sheet(plan, look, unit, name.replace("-", " ").replace("_", " ").upper())
    s.labels["middle_lines"] = plan.mirrors
    try:
        by_sizes = enough(part, s.labels)
    except NotEnough as why:
        raise LeftOut(f"the sheet is not enough: {why}") from why
    truth = {"title": name, "unit": unit, "style": style, "volume_mm3": round(part.volume, 6), "volume_by_the_sizes_mm3": round(by_sizes, 3),
             "box_mm": [round(float(n), 6) for n in part.box], "center_of_mass_mm": [round(float(n), 6) for n in part.middle]}
    return s, truth


def write(out, stem, s, truth):
    pdf = out / f"{stem}.pdf"
    pdf.write_bytes(s.pdf())
    for what, said in (("labels", s.labels), ("truth", truth)):
        pdf.with_suffix(f".{what}.json").write_text(json.dumps(said, ensure_ascii=False, indent=1, default=float) + "\n", encoding="utf-8")
    return pdf


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("files", nargs="+")
    ask.add_argument("--out", required=True, type=pathlib.Path)
    ask.add_argument("--style", choices=STYLES, action="append", help="may stand there more than once; without it: plain")
    ask.add_argument("--unit", choices=("mm", "inch"), help="without it, the unit in which most places of the part are round numbers")
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same style")
    ask.add_argument("--shard", default="0/1", help="for runs side by side: 0/3, 1/3 and 2/3")
    said = ask.parse_args()
    out = said.out.resolve()
    if out.is_relative_to(ROOT) and not out.is_relative_to(ROOT / "target"):
        sys.exit("the folder must lie outside of the repository, or in its target/")
    out.mkdir(parents=True, exist_ok=True)
    nth, of = map(int, said.shard.split("/"))
    for path in files_in(said.files)[nth::of]:
        for style in said.style or ["plain"]:
            start, name = time.monotonic(), path.stem.replace(" ", "-")
            try:
                s, truth = make(path, style, said.unit, said.seed, name)
                write(out, f"{name}-{style}", s, truth)
                row = {"part": name, "style": style, "made": True, "unit": truth["unit"], "views": [v["name"] for v in s.labels["views"]], "sizes": len(s.labels["sizes"]), "scale": s.labels["scale"]}
            except LeftOut as why:
                row = {"part": name, "style": style, "made": False, "why": str(why)}
            print(json.dumps({**row, "seconds": round(time.monotonic() - start, 1)}, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
