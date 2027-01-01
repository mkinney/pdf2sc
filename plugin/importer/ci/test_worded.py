"""Made-up sheets whose note about a thread says the usual thing in other words (#372), through the importer, as test_tapped.py does it.
python3 test_worded.py <package folder> <empty folder> [solidcraft-cli]. Original code."""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import SEEDS, built, judged  # noqa: E402, I001 (the one in this folder: worded puts the other folder first)
import worded  # noqa: E402


def main(package, scratch, cli="solidcraft-cli"):
    results = built(package, pathlib.Path(scratch).resolve(), cli, worded.FORMS, SEEDS, worded.write)
    judged(worded.FORMS, results, (), "worded.py")


if __name__ == "__main__":
    main(*sys.argv[1:])
