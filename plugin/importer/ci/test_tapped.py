"""Made-up sheets with a tapped hole that is drawn from the side (#371), through the importer: each form with a few seeds.
python3 test_tapped.py <package folder> <empty folder> [solidcraft-cli]

Each sheet gives the right part, by its volume, box, middle and holes. One whose form leaves something open gives it with a mark, and
those of QUESTIONS give a question. A wrong part fails always, also with a mark. Original code."""

import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
import tapped  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 2
# The ends of the names of the forms that give no part today.
QUESTIONS = ("block-inch-alike", "block-mm-alike")


def built(package, scratch, cli, some, seeds, write):
    """{(form, seed): (what came: "right", "right, marked", "question", or as judge.py says it, and what the report says)}"""
    paths = {(form, seed): write(scratch / "sheets", form, seed) for form in some for seed in range(seeds)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(path):
        host = hosts.get()
        try:
            now, why = one(host, path, True)
        finally:
            hosts.put(host)
        if why.startswith(("No part: ", "Not opened: ")):
            return "question", why
        return {"marked": "right, marked", "asked": "right, marked"}.get(now, now), why

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return dict(zip(paths, pool.map(tried, paths.values())))


def judged(some, results, questions, maker):
    """Prints each sheet and the counts, and ends with what is not as it has to be."""
    wrong, red, counts = [], [], {}
    for (form, seed), (now, why) in results.items():
        print(f"{form} {seed}: {now}. {why}")
        counts[now] = counts.get(now, 0) + 1
        comes = "question" if form.endswith(questions or ("?",)) else some[form].comes
        # A drill that comes from the table of the threads has a mark of its own.
        has_to = {"part": ("right", "right, marked"), "mark": ("right, marked",), "question": ("question",)}[comes]
        if now not in has_to:
            wrong.append(f"{form} {seed}: {now}, and it has to be: {' or '.join(has_to)}. {why}")
            red.append((f"{form} {seed}", f"python3 -I tests/sheets/{maker} {form} --seed {seed}", now == "wrong"))
    print(f"\n{len(results)} sheets: {', '.join(f'{n} {now}' for now, n in sorted(counts.items()))}", flush=True)
    told(len(results), red)
    if wrong:
        sys.exit("\n".join(["", *wrong, "", f"To make a sheet again: python3 -I tests/sheets/{maker} <form> --seed <seed>"]))


def main(package, scratch, cli="solidcraft-cli"):
    start = time.monotonic()
    results = built(package, pathlib.Path(scratch).resolve(), cli, tapped.FORMS, SEEDS, tapped.write)
    print(f"{time.monotonic() - start:.0f} s")
    judged(tapped.FORMS, results, QUESTIONS, "tapped.py")


if __name__ == "__main__":
    main(*sys.argv[1:])
