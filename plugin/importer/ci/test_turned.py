"""Made-up sheets of turned parts (#376) through the importer: each case with a few seeds.
python3 test_turned.py <package folder> <empty folder> [solidcraft-cli] [--only <begin of a name>]

A sheet gives the right part, or a question. A wrong part fails, with a mark or without one, and so does a part without a mark where
the sheet leaves something open. How many sheets of each case become the right part stands in turned.json, and may only grow. Original code."""

import argparse
import concurrent.futures
import json
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_styles import WORKERS, one, ready  # noqa: E402
from turned import CASES, write  # noqa: E402

SEEDS = 4
LIST = HERE / "turned.json"


def main(*args):
    ask = argparse.ArgumentParser(description="Opens the made-up sheets of turned parts with the importer and judges each part.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--only", default="", help="only the cases whose name begins so")
    ask.add_argument("--first", type=int, default=0, help="the first seed; with another one than 0 only a wrong part fails")
    ask.add_argument("--seeds", type=int, default=SEEDS)
    ask.add_argument("--write", action="store_true", help="write the list new")
    said = ask.parse_args(args)
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    cases = [name for name in CASES if name.startswith(said.only)]
    paths = {(name, seed): write(scratch / "sheets", name, seed) for name in cases for seed in range(said.first, said.first + said.seeds)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def tried(path):
        host = hosts.get()
        try:
            return one(host, path, True)
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths.values())))
    wrong, got = [], dict.fromkeys(cases, 0)
    for (name, seed), (now, why) in results.items():
        built = now in ("right", "marked", "asked") and "No part: " not in why
        got[name] += built
        print(f"{name} {seed}: {'part, ' if built else ''}{now}. {why}")
        if now.startswith("wrong") or CASES[name][1] == "question" and built:
            wrong.append(f"{name} {seed}: {now}, and it has to be a {CASES[name][1]}. {why}")
    known = json.loads(LIST.read_text(encoding="utf-8")) if LIST.exists() else {}
    if said.write:
        rows = [f" {json.dumps(n)}: {got.get(n, known.get(n, 0))}" for n in CASES]
        LIST.write_text("{\n" + ",\n".join(rows) + "\n}\n", encoding="utf-8")
    elif (said.first, said.seeds) == (0, SEEDS):
        wrong += [f"{name}: {n} of {SEEDS} sheets are the right part, and the list says {known.get(name)}" for name, n in got.items() if n != known.get(name)]
    print(f"\n{sum(got.values())} of {len(results)} sheets are the right part, {time.monotonic() - start:.0f} s", flush=True)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/turned.py <case> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
