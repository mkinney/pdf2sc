"""Made-up sheets of parts whose places have different heights (#362), through the importer: steps, pads, rims, pockets.
python3 test_levels.py <package folder> <empty folder> [solidcraft-cli] [--luck 40] [--first 6] [--only luck] [--small]

Each part of tests/sheets/heights.py in some looks, and once without each of its sizes; a block with each of its 12 edges cut slanted, in two views and in
three; then parts by chance, also hollow ones, ones with only two views and ones with one slanted edge. A part is right, or has a mark, or there is a question. What two solids can be is never built in silence, and not at all with
"Stop and tell me"; what is left out is a question. How many of each part become the right one stands in LEAST, and may only grow. Original code."""

import argparse
import collections
import concurrent.futures
import pathlib
import queue
import re
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from asked import STOP  # noqa: E402
from heights import PARTS  # noqa: E402
from levels import sheet, write, write_luck, write_luck_slanted, write_slanted  # noqa: E402
from sharp import chosen, otherwise  # noqa: E402
from slants import EDGES, VIEWS  # noqa: E402
from test_styles import MEASURE, WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 4
# Of the 4 sheets of a part, so many at least become the right part. A part that is not here gives questions only.
LEAST = {"one-step": 4, "two-steps": 4, "pad": 4, "round-pad": 4, "rim": 4, "round-rim": 4, "pocket-and-step": 3, "three-heights": 3, "window": 4,
         "corners": 4, "cut-pad": 4, "holes": 4, "boss": 4, "side-hole": 3, "deep-rim": 4, "three-view-step": 4}


def jobs_of(luck, first=0):
    """{(what, seed, what is missing): how to write its sheet}"""
    out = {}
    for name, (_, make, comes) in PARTS.items():
        for seed in range(SEEDS):
            out[name, seed, ""] = lambda folder, n=name, s=seed: write(folder, n, s)
        for lost in range(len(sheet(name, make(), comes)[0].labels["sizes"])) if comes == "part" else ():
            out[name, 0, f"without size {lost}"] = lambda folder, n=name, k=lost: write(folder, n, 0, k)
    for edge in range(len(EDGES)):
        for way in VIEWS:
            for holes in (False, True):
                out[f"slanted edge {way}" + " holes" * holes, edge, ""] = lambda folder, e=edge, w=way, h=holes: write_slanted(folder, e, w, h)
    for seed in range(first, first + luck):
        for way in VIEWS:
            for voxels in (False, True):
                out["luck slanted" + " hollow" * voxels + f" {way}", seed, ""] = lambda folder, s=seed, v=voxels, w=way: write_luck_slanted(folder, s, v, w)
        for voxels, two in ((False, False), (True, False), (False, True), (True, True)):
            kind = "luck" + " hollow" * voxels + " two views" * two
            out[kind, seed, ""] = lambda folder, s=seed, v=voxels, t=two: write_luck(folder, s, v, t)
    return out


def judged(results):
    """What is not as it should be."""
    wrong = []
    for (name, seed, lost), (now, why) in results.items():
        comes = PARTS[name][2] if name in PARTS else "part"
        if now == "wrong":
            wrong.append(f"{name} {seed} {lost}: a WRONG part, and nothing says so. {why}")
        elif comes == "two" and now == "right":
            wrong.append(f"{name} {seed}: two solids give these views, and nothing says so. {why}")
        elif comes == "none" and now not in ("question", "asked"):
            wrong.append(f"{name} {seed}: {now}, and this shape is left out. {why}")
    for name, (_, _, comes) in PARTS.items():
        if not all((name, seed, "") in results for seed in range(SEEDS)):  # the small set: sharp.json says what each of its sheets gives
            continue
        got = sum(results[name, seed, ""][0] in ("right", "marked") for seed in range(SEEDS))
        if comes == "part" and got != LEAST.get(name, 0):
            wrong.append(f"{name}: {got} of {SEEDS} sheets are the right part, and the list says {LEAST.get(name, 0)}")
    return wrong


def name_of(key):
    return " ".join(str(word) for word in key if word != "")


def again(name, seed, lost):
    """The command that makes this sheet again."""
    words = [f"--seed {seed}", *([f"--lost {lost.rsplit(' ', 1)[1]}"] if lost else [])]
    if name in PARTS:
        words.insert(0, name)
    else:
        way = next((f"--slanted {way}" for way in VIEWS if name.split(" holes")[0].endswith(f" {way}")), "")
        words = [f"--edge {seed}" if name.startswith("slanted edge") else f"--luck {seed}", way,
                 *(f"--{word}" for word, has in (("holes", " holes"), ("voxels", " hollow"), ("two", " two views")) if has in name)]
    return " ".join(["python3 -I tests/sheets/levels.py", *filter(None, words)])


def is_built_after_stop(host, path):
    """Whether "Stop and tell me" gives a part all the same."""
    _, (measured, *_) = host.open(path, MEASURE, **STOP)
    return bool(measured["bodies"])


def table(results):
    """How many of each kind came out how."""
    count = collections.defaultdict(collections.Counter)
    for (name, _, lost), (now, _) in results.items():
        count[f"{name}, a size is missing" if lost else name][now] += 1
    return "\n".join(f"{name:40} " + ", ".join(f"{n} {now}" for now, n in sorted(some.items())) for name, some in count.items())


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of levels.py with the importer and judges each part.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--luck", type=int, default=6, help="so many parts by chance of each kind")
    ask.add_argument("--first", type=int, default=0, help="the number of the first of them")
    ask.add_argument("--only", default="", help="only the sheets whose name begins like this pattern: so the groups can run at the same time")
    ask.add_argument("--small", action="store_true", help="the sheets of sharp.json, as on each merge")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    jobs = {name_of(key): (key, make) for key, make in jobs_of(said.luck, said.first).items() if re.match(said.only, key[0])}
    jobs = chosen("levels", jobs) if said.small else jobs
    paths = {key: make(scratch / "sheets") for key, make in jobs.values()}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def with_host(go, *more):
        host = hosts.get()
        try:
            return go(host, *more)
        finally:
            hosts.put(host)

    either = [key for key in paths if key[0] in PARTS and PARTS[key[0]][2] == "two"]

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(lambda path: with_host(one, path, True), paths.values())))
        # With "Stop" nothing comes out that is wrong, also not with a mark, when all that is doubtful is a slanted edge.
        either += [key for key, (now, _) in results.items() if "slanted" in key[0] and now == "wrong, marked"]
        built = pool.map(lambda key: with_host(is_built_after_stop, paths[key]), either)
        wrong = [f"{name} {seed}: two solids give these views, and \"Stop\" did not ask" for (name, seed, _), is_built in zip(either, built) if is_built]
    for (name, seed, lost), (now, why) in results.items():
        print(f"{name} {seed} {lost}: {now}. {why}")
    print(f"\n{table(results)}\n\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    wrong += judged(results)
    if said.small:
        wrong += otherwise("levels", {name_of(key): now for key, (now, _) in results.items()})
    told(len(results), [(name_of((name, seed, lost)), again(name, seed, lost), now == "wrong") for (name, seed, lost), (now, _) in results.items()
                        if any(line.startswith((f"{name} {seed} {lost}: ", f"{name_of((name, seed, lost))}: ")) for line in wrong)])
    if wrong:
        sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/levels.py <part> --seed <seed>, or --luck <seed>, or --edge <number>"]))


if __name__ == "__main__":
    main()
