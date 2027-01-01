"""Made-up sheets with bent lines from a zero edge whose slant begins at the part (#533), through the importer and SolidCraft.
python3 test_slant_first.py <package folder> <empty folder> [solidcraft-cli]

What each form has to give stands in slant_first.py, and it is worked out from the sheet alone. A wrong part fails always, also with a
mark. Original code."""

import pathlib
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import built  # noqa: E402, I001 (the one in this folder: slant_first puts the other folder first)
from told import told  # noqa: E402
import slant_first  # noqa: E402

# No form with a right number may lose its part, or get a mark, which would say that the place is in doubt.
HAS_TO = {"part": ("right",), "mark": ("right, marked", "question"), "open": ("right", "right, marked", "question")}


def main(package, scratch, cli="solidcraft-cli"):
    start = time.monotonic()
    results = built(package, pathlib.Path(scratch).resolve(), cli, slant_first.FORMS, slant_first.SEEDS, slant_first.write)
    wrong, red, counts = [], [], {}
    for (form, seed), (now, why) in results.items():
        counts.setdefault(form, []).append(now)
        if now not in HAS_TO[slant_first.FORMS[form].comes]:
            wrong.append(f"{form} {seed}: {now}. {why}")
            red.append((f"{form} {seed}", f"python3 -I tests/sheets/slant_first.py {form} --seed {seed}", now == "wrong"))
    for form, states in counts.items():
        print(f"{form:16} " + ", ".join(f"{states.count(now)} {now}" for now in sorted(set(states))))
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    told(len(results), red)
    if wrong:
        sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/slant_first.py <form> --seed <seed>"]))


if __name__ == "__main__":
    main(*sys.argv[1:])
