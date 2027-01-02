"""Made-up plates whose number stands away from its place, at the end of a bent line (#419), through the importer and SolidCraft.
python3 test_bent.py <package folder> <empty folder> [solidcraft-cli] [--seeds 4]

A number at 0.3 to 1.5 letter heights from the end of its line gives the right part, with or without something to check. A number between
two lines of which one has none gives a question or a mark, and no sheet gives a wrong part without a mark. Original code."""

import argparse
import collections
import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from bent import FORMS, GROOVES, write  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402


# Not right yet, and why. When one is right, its row goes.
MEASURED = "wrong, marked"  # the width without a number is measured (#469) and has its mark: an edge at 0.813 in is taken as 13/16, 0.0005 in off
KNOWN = {
    ("between-other", 1): MEASURED,
    ("between-same", 1): MEASURED,
    ("nearer", 3): MEASURED,
    ("under-03-units", 3): "question",  # not the bent line: an upright number in the gap of a short upright line whose ends are slanted strokes
}


def allowed(form, seed):
    """A sheet with one bent line has to give its part; two numbers near two lines may also be a question."""
    if (form, seed) in KNOWN:
        return (KNOWN[form, seed],)
    if form not in GROOVES:
        return "right", "marked"
    return ("asked",) if GROOVES[form][2] else ("right", "marked", "question")


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of bent.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--seeds", type=int, default=4, help="so many sheets of each form, half of them in inch and half with the number to the left")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    paths = {(form, seed): write(scratch / "sheets", form, seed) for form in FORMS for seed in range(said.seeds)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def tried(job):
        host = hosts.get()
        try:
            return one(host, paths[job], True)
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths)))
    wrong, red, count = [], [], collections.defaultdict(collections.Counter)
    for (form, seed), (now, why) in results.items():
        count[form][now] += 1
        print(f"{form} {seed}: {now}. {why}")
        if now not in allowed(form, seed):
            wrong.append(f"{form} {seed}: {now}, not {' or '.join(allowed(form, seed))}. {why}")
            red.append((f"{form} {seed}", f"python3 -I tests/sheets/bent.py {form} --seed {seed}", now == "wrong"))
    print()
    for form, states in count.items():
        print(f"{form:18} " + ", ".join(f"{n} {now}" for now, n in states.items()))
    whole = collections.Counter(now for now, _ in results.values())
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s: " + ", ".join(f"{n} {now}" for now, n in whole.items()), flush=True)
    told(len(results), red)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/bent.py <form> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
