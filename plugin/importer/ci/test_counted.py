"""Made-up sheets whose note says in one row only how many holes there are (#534), through the importer, as test_tapped.py does it.
python3 test_counted.py <package folder> <empty folder> [solidcraft-cli]. Original code."""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import SEEDS, built, judged  # noqa: E402, I001 (the one in this folder: counted puts the other folder first)
import counted  # noqa: E402

GUESS = "is it for all "
# The ends of the names of the forms that give no part today: no countersink is built yet (#379), and the counterbore of a note in one
# line is at no place. How many there are is not what they ask.
QUESTIONS = ("sink", "sink-stray", "three", "one-line")


def main(package, scratch, cli="solidcraft-cli"):
    results = built(package, pathlib.Path(scratch).resolve(), cli, counted.FORMS, SEEDS, counted.write)
    judged(counted.FORMS, results, QUESTIONS, "counted.py")
    # The note says how many there are, so nobody has to guess it. Where only the lower row says it, the hole is still a guess.
    guessed = [f"{form} {seed}" for (form, seed), (_, why) in results.items() if GUESS in why and form not in ("low-only", "list-alike")]
    if guessed:
        sys.exit(f"a guess how many there are, and the note says it: {', '.join(guessed)}")
    # The count of one hole of a list is not that of the next one.
    sure = [f"{form} {seed}" for (form, seed), (_, why) in results.items() if form == "list-alike" and GUESS not in why]
    if sure:
        sys.exit(f"nobody said how many threads there are, and the report does not ask: {', '.join(sure)}")


if __name__ == "__main__":
    main(*sys.argv[1:])
