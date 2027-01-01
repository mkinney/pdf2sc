"""Made-up sheets whose note settles how deep a thread and its drill go (#371), through the importer, as test_tapped.py does it.
python3 test_settled.py <package folder> <empty folder> [solidcraft-cli]. Original code."""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import built, judged  # noqa: E402, I001 (the one in this folder: settled puts the other folder first)
import settled  # noqa: E402

# The ends of the names of the forms that give no part today. The first ones have one depth, the drill goes deeper, and the lines are
# in no sure scale: that has to be asked. Two views of a plain bar do not say what its side looks like, so no block with only a floor or
# with dashes in pieces is sure. The last ones are about no depth: the size with two limits is not joined to its line.
QUESTIONS = (
    *("turned-off-one-depth", "angle-off-one-depth"),
    *(f"block{off}-{kind}" for off in ("", "-off") for kind in ("both", "both-point", "one-depth", "drill-thru-dashes")),
    *("angle-off-apart", "angle-off-drill-thru", "angle-off-drill-thru-dashes", "block-twice-pieces", "block-twice-floor", "three-off-drill-thru-floor"),
)


def main(package, scratch, cli="solidcraft-cli"):
    results = built(package, pathlib.Path(scratch).resolve(), cli, settled.FORMS, 1, settled.write)
    judged(settled.FORMS, results, QUESTIONS, "settled.py")


if __name__ == "__main__":
    main(*sys.argv[1:])
