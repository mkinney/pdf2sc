#!/usr/bin/env python3
"""Writes tests/draftforge/sizes.json: for each sheet in tests/draftforge the sizes that DraftForge says stand on it, where their text
stands and where their arrows end (#501). Nothing in it comes from a reader: web/tests/tip.mjs believes it for that reason.
Usage: python3 -I tools/draftforge/places.py <folder of sample.py>

The set gives places in the pixels of its picture, y down. Here they are points of the PDF that topdf.py makes, y down: its longer
side is that of the paper, and a sheet that names no paper has 96 units of its SVG to the inch.
Data: DraftForge by Siddhartha Datta, CC BY 4.0, https://arxiv.org/abs/2612.23643. Original code."""

import json
import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from judge import is_size  # noqa: E402
from topdf import PAPERS  # noqa: E402

SHEETS = pathlib.Path(__file__).resolve().parents[2] / "tests/draftforge"


def sizes(meta, svg):
    """[{kind, value, text, at, tips}] of one sheet."""
    image, sheet = meta["drawing"]["image"], meta["drawing"]["sheet"]
    wide = float(re.search(r'viewBox="([^"]+)"', svg)[1].split()[2])
    k = PAPERS[sheet["paper"]] / 25.4 * 72 / max(image["width"], image["height"]) if sheet else 0.75 * wide / image["width"]
    place = lambda x, y: [round(x * k, 2), round(y * k, 2)]
    out = []
    for a in filter(is_size, meta["annotations"]):
        left, top, right, low = a["text_box"]
        kind = "length" if a["kind"] in ("linear", "aligned") else a["kind"]
        out.append({"kind": kind, "value": a["value"], "text": a["text"], "at": place((left + right) / 2, (top + low) / 2),
                    "tips": [place(*tip) for tip in a.get("arrows") or ()]})
    return out


def main(folder):
    truth = json.loads((SHEETS / "truth.json").read_text(encoding="utf-8"))
    rows = []
    for name in sorted(path.stem for path in SHEETS.glob("*.pdf")):
        meta, svg = ((pathlib.Path(folder) / "sheets" / f"{name}.{end}").read_text(encoding="utf-8") for end in ("meta.json", "svg"))
        lines = ",\n".join("  " + json.dumps(size, ensure_ascii=False) for size in sizes(json.loads(meta), svg))
        rows.append(f' "{name}": {{"sizes": [\n{lines}\n ]}}')
    rows.append(f' "canary": {json.dumps(truth["canary"])}')
    (SHEETS / "sizes.json").write_text("{\n" + ",\n".join(rows) + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
