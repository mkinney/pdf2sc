"""Tests the maker of the thin bars (#78): python3 tests/bars/test_make.py
The truth is checked against numbers that are worked out here by hand, and the stored sheets are those that it draws. Original code."""

import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import make  # noqa: E402  (before floors.py, which makes tests/drawings the first folder)
import floors  # noqa: E402
import slants  # noqa: E402

# How much of the square around it each end fills.
FILLS = {"triangle": 0.5, "trapezoid": 0.75, "L": 0.64, "chamfer": 0.995, "hexagon": 0.75, "round": math.pi / 4, "square": 1}


def main():
    count = 0
    for name in make.names():
        sheet, truth = make.bar(name)
        long, wide, high = truth["box_mm"]
        assert math.isclose(truth["volume_mm3"], FILLS[name.split("-")[0]] * long * wide * high, rel_tol=1e-9), name
        assert sheet.pdf().startswith(b"%PDF-"), name
        count += 1
    stored = sorted((HERE / "sheets").glob("*.pdf"))
    for path in stored:
        kind = path.stem.split("-")[0]
        draw = floors.block if kind in floors.KINDS else slants.bar if kind in slants.KINDS else make.bar
        sheet, _ = draw(path.stem)
        assert sheet.pdf() == path.read_bytes(), f"{path.name}: its maker draws another one"
    assert stored and count == 704, (len(stored), count)
    print(f"{count} bars, {len(stored)} of them stored")


if __name__ == "__main__":
    main()
