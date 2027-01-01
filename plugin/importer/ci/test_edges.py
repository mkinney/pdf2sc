"""Made-up sheets whose sizes go to the edge of a hole or to its middle (#572), through the importer, as test_tapped.py does it.
python3 test_edges.py <package folder> <empty folder> [solidcraft-cli]

A size that the part does not go by is a fault here too, also when the part is right: where a form gives the part, no place may be measured
from the lines. Original code."""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import SEEDS, built, judged  # noqa: E402, I001 (the one in this folder: edges puts the other folder first)
import edges  # noqa: E402

# What the importer says when it did not use a size and took the place from the lines.
NOT_USED = ("measured from the", "does it belong to another place?")
SMALL_SHAPE = "letters of the title block are taken for a view of the part"
NO_LINE = "the size of the small hole is not joined to it"
# What a size at a very small hole asks: another mark on the sheet is not enough.
EDGE_OR_MIDDLE = "to the edge or the middle of the hole?"
# Pictures that are not right for a reason that has nothing to do with the edge of a hole: (what comes today, why).
KNOWN = {
    ("picture-chain", 1): ("question", SMALL_SHAPE),
    ("picture-mixed", 0): ("wrong, marked", f"{SMALL_SHAPE}, and 12 is read as 2: a flat plate, 2 mm thick"),
    ("picture-small-edge", 0): ("question", SMALL_SHAPE),
    ("picture-small-edge", 1): ("question", NO_LINE),
    ("picture-small-middle", 1): ("question", NO_LINE),
}


def used(name, now, why):
    """`now`, or that a size was not used, or that it has not the mark that it needs."""
    form = edges.FORMS[name]
    if name.startswith("tiny-") and now.startswith("right") and EDGE_OR_MIDDLE not in why:
        return f"{now}, without the mark for the edge or the middle"
    return f"{now}, a size not used" if form.comes == "part" and now.startswith("right") and any(words in why for words in NOT_USED) else now


def main(package, scratch, cli="solidcraft-cli"):
    results = built(package, pathlib.Path(scratch).resolve(), cli, edges.FORMS, SEEDS, edges.write)
    results = {(name, seed): (used(name, now, why), why) for (name, seed), (now, why) in results.items()}
    other = []
    for key, (listed, reason) in KNOWN.items():
        now, why = results.pop(key)
        print(f"{key[0]} {key[1]}: {now}, known: {reason}")
        if now != listed:
            other.append(f"{key[0]} {key[1]}: {now}, and KNOWN in {pathlib.Path(__file__).name} says {listed}. {why}")
    judged(edges.FORMS, results, (), "edges.py")
    if other:
        sys.exit("\n".join(["", *other]))


if __name__ == "__main__":
    main(*sys.argv[1:])
