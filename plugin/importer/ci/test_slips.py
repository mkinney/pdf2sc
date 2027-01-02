"""Plates with one number that is a little off its line (tests/sheets/slips.py, #383), through the importer and SolidCraft, with both choices.
python3 test_slips.py <package folder> <empty folder> [solidcraft-cli] [--least 0] [--least-right 0]

A part that SolidCraft builds from a wrong number is another one than the sheet shows. Then this very size has to say that it does not fit its
line: a mark at another size, or one about something else, does not count. The same sheets with the right number have to give their part,
and no size of them may say that. `--least`: so many wrong parts have to be there with that mark, so that the count means something.
`--least-right`: so many of the sheets with the right number have to give their part. Original code."""

import argparse
import collections
import concurrent.futures
import json
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
import slips  # noqa: E402
from asked import STOP  # noqa: E402
from judge import is_the_part  # noqa: E402
from test_import import HOLES, LIST, MEASURE  # noqa: E402
from test_styles import WORKERS, ready  # noqa: E402
from told import told  # noqa: E402

SAYS = "does not fit its line"  # Finding::Off of slices/11-check, and off_line.rs
CHOICES = {"Build it": {}, "Stop": STOP}


def one(host, path, options):
    """(what came of it, the sizes that say so in mm)"""
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST, **options)
    if not measured["bodies"]:
        return "question", []
    say = [p["value"] for p in listed["parameters"] if SAYS in p["comment"]]
    is_right = not reply.get("errors") and is_the_part(measured, holes, truth)
    if "off" not in truth:
        return ("right" if is_right else "WRONG") if not say else "RIGHT NUMBER BLAMED", say
    at = any(abs(mm - truth["off"]) < 1e-6 for mm in say)
    return "right" if is_right else "wrong, marked there" if at else "WRONG, NO MARK THERE", say


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of slips.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--least", type=int, default=0, help="so many wrong parts with their mark")
    ask.add_argument("--least-right", type=int, default=0, help="so many parts from sheets with the right number")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    sheets = [(form, seed) for form in slips.FORMS for seed in slips.SEEDS]
    paths = {job: slips.write(scratch / "sheets", *job) for job in sheets}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def tried(job):
        *job, choice = job
        host = hosts.get()
        try:
            return one(host, paths[tuple(job)], CHOICES[choice])
        finally:
            hosts.put(host)

    jobs = [(*job, choice) for job in sheets for choice in CHOICES]
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    wrong, red, count = [], [], collections.defaultdict(collections.Counter)
    for (form, seed, choice), (now, say) in results.items():
        count[form, choice][now] += 1
        if now.isupper() or now.startswith("WRONG"):
            wrong.append(f"{form} {seed}, {choice}: {now}. These say it: {say}")
            red.append((f"{form} {seed}, {choice}", f"python3 -I tests/sheets/slips.py {form} --seed {seed}", now.startswith("WRONG")))
    for (form, choice), states in count.items():
        print(f"{form:18} {choice:9} " + ", ".join(f"{n} {now}" for now, n in states.items()))
    total = collections.Counter()
    for (form, _), states in count.items():
        total["marked"] += states["wrong, marked there"]
        total["right"] += states["right"] if form.startswith("right-") else 0
    print(f"\n{total['marked']} wrong parts with their mark, {total['right']} right parts from right numbers, {len(jobs)} openings in {time.monotonic() - start:.0f} s",
          flush=True)
    told(len(jobs), red)
    for what, least in (("marked", said.least), ("right", said.least_right)):
        if total[what] < least:
            wrong.append(f"only {total[what]} are {what}, and {least} have to be")
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/slips.py <form> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
