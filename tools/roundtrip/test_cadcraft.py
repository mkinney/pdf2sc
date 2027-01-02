#!/usr/bin/env python3
"""The sheets by CADCraft that are kept (#566), against the list of what each gives, tests/cadcraft/known.json:

python3 -I tools/roundtrip/test_cadcraft.py <package folder pdf2sc-open> <empty folder>

CADCraft itself is not needed: the part is made again from its number, the kept PDF goes through the importer, and the two are compared as in
look_trip.py. Red when a sheet does worse than the list says; better is a find. Before that, what the scripts for CADCraft
stand on is tried without any program: the pairs of the looks, and how the texts of a DXF are read. Original code."""

import itertools
import json
import pathlib
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "plugin/importer/ci")]
import cadcraft_dxf  # noqa: E402
import cadcraft_places  # noqa: E402
from cadcraft_look import IMPOSSIBLE, ROWS, choices, look, pairs, parts, singles  # noqa: E402
from look_parts import is_inch, name_of  # noqa: E402
from look_trip import Trip  # noqa: E402
from test_looks import against  # noqa: E402
from told import told  # noqa: E402

SHEETS = ROOT / "tests/cadcraft"
AGAIN = "python3 -I tools/roundtrip/test_cadcraft.py target/pdf2sc-open <empty folder>"
DXF = ("0 SECTION 2 BLOCKS 0 BLOCK 2 *D1 0 MTEXT 10 50 20 8 40 3.5 50 90 71 5 1 76{\\H1x;\\S+0.2^-0.1;} 0 ENDBLK 0 ENDSEC 0 SECTION 2 ENTITIES "
       "0 DIMENSION 2 *D1 42 76.0 0 MTEXT 10 1 20 2 40 3.5 71 4 1 4X_%%c7.5_THRU 0 TEXT 67 1 1 TITLE 0 ENDSEC")


def without_programs():
    names = pairs()
    together = {frozenset(p) for n in names for p in itertools.combinations(choices(n).items(), 2)}
    for (r, some), (s, others) in itertools.combinations(ROWS.items(), 2):
        for a, b in itertools.product(some, others):
            pair = frozenset(((r, a), (s, b)))
            assert (pair in together) != (pair in IMPOSSIBLE), (a, b)
    assert len(names) < 45, len(names)
    assert all(len(set(parts(n))) == 15 and (not look(n).fraction or all(map(is_inch, parts(n)))) for n in names + singles())
    for name, inch, text, says in (
            ("usual", False, "4X Ø7.5 THRU", "4× Ø7.5 THRU"), ("comma", False, "7,5", "7.5"), ("comma", False, "7.5", None), ("fraction", True, "1 1/2", "38.1"),
            ("feet", True, "0'-1 1/2\"", "38.1"), ("feet", True, "1'-0\"", "304.8"), ("feet", True, "2X Ø0'-0 1/2\" THRU", "2× Ø12.7 THRU"),
            ("limits", False, "76.1 – 75.9", "76"), ("limits", False, "2X Ø22/21.8 THRU", "2× Ø21.9 THRU"), ("uneven", False, "76+ 0.2 -0.1", "76"), ("brackets", False, "76 [2.9921]", "76"), ("usual", False, "76 ±0.1", None)):
        assert look(name).on(inch).plain(text) == says, (name, text, look(name).on(inch).plain(text))
    for text, says in (("4\\S1/2;\"", "4 1/2\""), ("\\A1;%%c10{\\H0.7x;\\S10.1^9.9;}", "Ø10 10.1 – 9.9"), ("80%%p0.1", "80±0.1")):
        assert cadcraft_dxf.flat(text) == says, (text, cadcraft_dxf.flat(text))
    words = [w.replace("_", " ") for w in DXF.split(" ")]
    with tempfile.TemporaryDirectory() as folder:
        file = pathlib.Path(folder) / "made.dxf"
        file.write_text("\n".join(words), encoding="utf-8")
        (one,), (loose,) = cadcraft_dxf.sizes(file)
    assert (one["text"], one["value"], loose["text"]) == ("76 +0.2 -0.1", 76.0, "4X Ø7.5 THRU"), (one, loose)
    assert all(abs(x - 50) < 1.8 for x, _ in one["box"]), one
    cadcraft_places.main(check=True)  # the truth of two sheets is still what their DXF files say


def one_sheet(job):
    from test_import import Importer

    name, row, package, folder = job
    folder = pathlib.Path(folder) / name
    folder.mkdir(parents=True)
    trip = Trip(row["number"], folder)
    now, why, _ = trip.opened(Importer("solidcraft-cli", pathlib.Path(package), folder / "host"), SHEETS / f"{name}.pdf")
    return name, {"is": now, "why": why}


def main(package, folder):
    without_programs()
    known = json.loads((SHEETS / "known.json").read_text(encoding="utf-8"))["sheets"]
    assert set(known) == {p.stem for p in SHEETS.glob("*.pdf")}, "a sheet without its row, or a row without its sheet"
    for name, row in known.items():
        assert name.startswith(name_of(row["number"])) and row["why"] and (row["is"] in ("right", "marked") or row.get("issue")), f"{name}: its row lacks something"
    with ProcessPoolExecutor(4) as pool:
        found = dict(pool.map(one_sheet, [(n, r, str(pathlib.Path(package).resolve()), str(pathlib.Path(folder).resolve())) for n, r in known.items()]))
    print("\n".join(f"{n}: {r['is']}. {r['why']}" for n, r in found.items()))
    worse, better = against(known, found)
    told(len(found), [(n, AGAIN, wrong) for n, wrong, _ in worse], [(f"{line} It got better: change its row", AGAIN) for *_, line in better])
    print("\n".join(line for *_, line in better))
    if worse:
        sys.exit("\n".join(["", "Not as it should be:", *(line for *_, line in worse)]))


if __name__ == "__main__":
    main(*sys.argv[1:])
