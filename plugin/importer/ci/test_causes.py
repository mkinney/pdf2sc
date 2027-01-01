"""Made-up sheets on which not each shape is a view of the part (#301), through the importer: each cause with a few seeds.
python3 test_causes.py <package folder> <empty folder> [solidcraft-cli]

A sheet whose part can be known gives that part, or a question. A sheet with two parts, or with a view far out of line, gives a question:
no part of it is right by chance. How many of each cause become a part stands in LEAST, and may only grow. Original code."""

import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from causes import CAUSES, write  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 4
# Of the 4 sheets of a cause, so many at least become the right part.
LEAST = {"detail": 4, "other-scale": 4, "table": 4, "one-width": 4, "broken": 4, "moved": 4}


def main(package, scratch, cli="solidcraft-cli"):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    paths = {(cause, seed): write(scratch / "sheets", cause, seed) for cause in CAUSES for seed in range(SEEDS)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(path):
        host = hosts.get()
        try:
            return one(host, path, True)
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths.values())))
    wrong = []
    for (cause, seed), (now, why) in results.items():
        print(f"{cause} {seed}: {now}. {why}")
        comes = CAUSES[cause][3]
        if now.startswith("wrong") or (comes == "question" and now != "question"):
            wrong.append(f"{cause} {seed}: {now}, and it has to be a {comes}. {why}")
    for cause, least in LEAST.items():
        got = sum(now in ("right", "marked") for (c, _), (now, _) in results.items() if c == cause)
        if got != least:
            wrong.append(f"{cause}: {got} of {SEEDS} sheets are the right part, and the list says {least}")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    told(len(results), [(f"{cause} {seed}", f"python3 -I tests/sheets/causes.py {cause} --seed {seed}", now == "wrong")
                        for (cause, seed), (now, _) in results.items() if any(line.startswith(f"{cause} {seed}: ") for line in wrong)])
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/causes.py <cause> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
