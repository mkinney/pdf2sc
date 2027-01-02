"""Made-up sheets with one kind of line drawn, simplified or left out, through the importer: each with two seeds.
python3 test_laid.py <package folder> <empty folder> [solidcraft-cli] [--only meeting]

A sheet whose part can be known gives that part, or a question. A sheet with a really wrong or missing edge gives a question, or a part
with a mark. A wrong part without a mark always fails, and one with a mark too, but where the file says `may_be_wrong` (usual.py).
How many sheets of each file become the right part stands in COUNT. Another number is red, also a larger one, so that the list stays
true. Original code."""

import argparse
import concurrent.futures
import importlib
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 2
# File in tests/sheets: so many of its sheets become the right part.
COUNT = {"meeting": 60, "leftout": 20, "eitherway": 20, "rims": 83, "round_pictures": 49, "usual": 19}
# How the report asks for the projection. A file with `asks` says of which sheets it has to, and of no other one; None: either.
PROJECTION = "first or third angle projection"


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of some files of tests/sheets with the importer and judges each part.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--only", choices=COUNT)
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    files = [said.only] if said.only else list(COUNT)
    jobs = {}
    for file in files:
        made = importlib.import_module(file)
        jobs |= {f"{file} {name} {seed}": (made, (file, name, seed)) for name in made.SHEETS for seed in range(SEEDS)}
    paths = {key: made.write(scratch / "sheets", *key[1:]) for made, key in jobs.values()}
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
    wrong = []
    for (file, name, seed), (now, why) in results.items():
        print(f"{file} {name} {seed}: {now}. {why}")
        asks = getattr(sys.modules[file], "asks", None)
        may = getattr(sys.modules[file], "may_be_wrong", None)
        is_let = now == "wrong, marked" and may and may(name, seed)
        if now.startswith("wrong") and not is_let or asks and asks(name) not in (None, PROJECTION in why):
            wrong.append(f"{file} {name} {seed}: {now}. {why}")
    for file in files:
        got = sum(now in ("right", "marked") for (f, *_), (now, _) in results.items() if f == file)
        print(f"{file}: {got} right parts")
        if got != COUNT[file]:
            wrong.append(f"{file}: {got} sheets are the right part, and the list says {COUNT[file]}")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    told(len(results), [(f"{file} {name} {seed}", f"python3 -I tests/sheets/{file}.py {name} --seed {seed}", now == "wrong")
                        for (file, name, seed), (now, _) in results.items() if any(line.startswith(f"{file} {name} {seed}: ") for line in wrong)])
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/<file>.py <name> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
