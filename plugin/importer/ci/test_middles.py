"""Made-up plates whose sizes run to a middle line (#383), or with chain lines that are no axis (#384), through the importer and SolidCraft.
python3 test_middles.py <package folder> <empty folder> [solidcraft-cli] [--of middles] [--seeds 4] [--least 0]

A sheet gives the part of its truth: volume, box, middle of mass and the place of each hole, as SolidCraft measures them in the part that it
built. One with something a little off the middle, or with a hole that is not drawn, gives a question or a part with a mark. A wrong part is a failure, also with a mark, unless
the sheet must ask. `--least`: so many of the sheets that need no question have to give the right part without one. Original code."""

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
import chains  # noqa: E402
import middles  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

MAKERS = {"middles": middles, "chains": chains}


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of middles.py or chains.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--seeds", type=int, default=4, help="so many sheets of each form, half of them in inch")
    ask.add_argument("--least", type=int, default=0, help="so many sheets have to be right without a mark")
    ask.add_argument("--of", choices=MAKERS, default="middles", help="whose sheets")
    said = ask.parse_args()
    start, scratch, maker = time.monotonic(), pathlib.Path(said.scratch).resolve(), MAKERS[said.of]
    jobs = [(form, seed) for form in maker.FORMS for seed in range(said.seeds)]
    paths = {job: maker.write(scratch / "sheets", *job) for job in jobs}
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
        results = dict(zip(jobs, pool.map(tried, jobs)))
    wrong, red, count = [], [], collections.defaultdict(collections.Counter)
    for (form, seed), (now, why) in results.items():
        count[form][now] += 1
        print(f"{form} {seed}: {now}. {why}")
        if now == "wrong" or now == "wrong, marked" and not maker.FORMS[form][2]:
            wrong.append(f"{form} {seed}: {now}. {why}")
            red.append((f"{form} {seed}", f"python3 -I tests/sheets/{said.of}.py {form} --seed {seed}", now == "wrong"))
    print()
    for form, states in count.items():
        print(f"{form:14} " + ", ".join(f"{n} {now}" for now, n in states.items()))
    free = [form for form in maker.FORMS if not maker.FORMS[form][2]]
    right = sum(count[form]["right"] for form in free)
    print(f"\n{right} of {len(free) * said.seeds} right without a mark, {len(jobs)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    told(len(jobs), red)
    if right < said.least:
        wrong.append(f"only {right} sheets are right without a mark, and {said.least} have to be")
    sys.exit("\n".join(["", *wrong, "", f"To make a sheet again: python3 -I tests/sheets/{said.of}.py <form> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
