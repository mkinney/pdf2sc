"""Sheets whose numbers are rounded (tests/sheets/rounded.py, #641), through the importer and SolidCraft.
python3 test_rounded.py <package folder> <empty folder> [solidcraft-cli] [--least 0] [--slips 2,5]

Each sheet has to give the part that its numbers say, and a mark is allowed. `--least`: so many have to give it. With one size that is wrong by
two or by five of its last decimals no part may come without a mark, wherever the lines can show it. Original code."""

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
import rounded  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

GOOD = ("right", "marked", "asked")
SEEN = 1.0  # points: a wrong number that is less than this from its line is as the line, and no one can see it


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of rounded.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--least", type=int, default=0, help="so many sheets with right numbers have to give their part")
    ask.add_argument("--slips", default="2,5", help="by how many last decimals one size is wrong")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    slips = [0, *(int(n) for n in said.slips.split(",") if n)]
    jobs = [(form, numbers, seed, slip) for form in rounded.FORMS for numbers in rounded.NUMBERS for seed in rounded.SEEDS for slip in slips]
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def tried(job):
        path, host = rounded.write(scratch / "sheets", *job), hosts.get()
        try:
            now, why = one(host, path, True)
        finally:
            hosts.put(host)
        truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
        return ("unseen" if now == "wrong" and truth.get("seen", SEEN) < SEEN else now), why

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    count, red, lines = collections.defaultdict(collections.Counter), [], []
    for (form, numbers, seed, slip), (now, why) in results.items():
        count[numbers, slip][now] += 1
        name = f"{form} {numbers} {seed}" + (f", one size wrong by {slip}" if slip else "")
        if now == "wrong":
            red.append((name, f"python3 -I tests/sheets/rounded.py {form} {numbers} --seed {seed} --slip {slip}", True))
        if now not in ("right", "asked"):
            lines.append(f"{name}: {now}. {why}")
    print("\n".join(lines))
    for (numbers, slip), states in sorted(count.items(), key=lambda c: (c[0][1], c[0][0])):
        print(f"{numbers:6} {f'wrong by {slip}' if slip else 'right':10} " + ", ".join(f"{n} {now}" for now, n in states.most_common()))
    good = sum(states[now] for (_, slip), states in count.items() if not slip for now in GOOD)
    print(f"\n{good} of {len(jobs) // len(slips)} sheets with right numbers give their part, {len(jobs)} openings in {time.monotonic() - start:.0f} s", flush=True)
    told(len(jobs), red)
    if good < said.least:
        red.append((f"only {good} give their part, and {said.least} have to", "", False))
    sys.exit("\n".join(["", "Not as it should be:", *(f"{name}  {again}" for name, again, _ in red)]) if red else 0)


if __name__ == "__main__":
    main()
