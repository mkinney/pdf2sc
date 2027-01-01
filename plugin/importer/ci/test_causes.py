"""Made-up sheets on which not each shape is a view of the part (#301), through the importer: each cause with a few seeds.
python3 test_causes.py <package folder> <empty folder> [solidcraft-cli]

A sheet whose part can be known gives that part, or a question. A sheet with two parts, or with a view far out of line, gives a question:
no part of it is right by chance. How many of each cause become a part stands in LEAST, and may only grow. What was closed or doubted is
said in every outcome (SAID), a picture keeps its views (VIEWS), and a closed gap is no part with "Stop and tell me" (#360). Original code."""

import concurrent.futures
import json
import pathlib
import queue
import sys
import time
import zipfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from causes import CAUSES, write  # noqa: E402
from asked import STOP  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 4
# Of the 4 sheets of a cause, so many at least become the right part.
LEAST = {"detail": 4, "other-scale": 4, "table": 4, "one-width": 4, "broken": 4, "moved": 4, "pictured": 4, "in-pieces": 4,
         "hatched": 4, "hatched-detail": 4}
# These causes as a picture too, with so many dots for one inch. Most of them give no part yet: here only a wrong one counts.
DOTS = {"pictured": 150, "in-pieces": 150, "equal-plates": 150, "equal-steps": 150, "shortened": 150, "hatched": 150, "hatched-detail": 150}
# So many sketches of a view at least, when the picture of it gives no part. That they are as large as the views and closed is held by
# tests/every_outcome.rs.
VIEWS = {"hatched": 2, "hatched-detail": 3}
# A row that stands in the report whatever is chosen and whatever comes out.
GAP = "Assumed: a view with a gap in its edges is one view"
SAID = {"equal-steps": "Are all views of one part? That is not sure", "shortened": GAP, "in-pieces": GAP}


def rows_lack(reply, cause, how):
    """What is wrong when the report does not have the row of SAID."""
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    return [f"{how} the report does not say: {SAID[cause]}. It says: {rows}"] if cause in SAID and SAID[cause] not in rows else []


def opened(host, path, cause, dots):
    """(its state, what the report says first, what is wrong with the rows, the sketches and the choice to stop)"""
    wrong, saved = [], host.scratch / "looked.sc"
    saved.unlink(missing_ok=True)

    def look(reply, measured):
        wrong.extend(rows_lack(reply, cause, "with Build"))
        if dots and cause in VIEWS and not measured["bodies"]:
            with zipfile.ZipFile(saved) as parts:
                features = json.loads(parts.read("document.json"))["features"]
            views = [f["name"] for f in features if f["type"] == "sketch" and "view " in f["name"].lower()]
            if len(views) < VIEWS[cause]:
                wrong.append(f"there are only these sketches: {views}")

    its = one(host, path, True, [("file.save", {"path": str(saved)})], look)
    if cause in SAID:
        reply, (measured,) = host.open(path, ("inspect.measure", {}), **STOP)
        wrong += rows_lack(reply, cause, "with Stop")
        if cause == "in-pieces" and measured["bodies"]:
            wrong.append("a closed gap is a guess, and there is a part with Stop")
    return *its, wrong


def main(package, scratch, cli="solidcraft-cli"):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    kinds = [(cause, None) for cause in CAUSES] + list(DOTS.items())
    paths = {(cause, seed, dots): write(scratch / "sheets", cause, seed, dots) for cause, dots in kinds for seed in range(SEEDS)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(key):
        host, (cause, _, dots) = hosts.get(), key
        try:
            return opened(host, paths[key], cause, dots)
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths)))
    wrong = []
    red = []
    for (cause, seed, dots), (now, why, more) in results.items():
        name = f"{cause} {seed}{' as a picture' if dots else ''}"
        print(f"{name}: {now}. {why}")
        comes, before = CAUSES[cause][3], len(wrong)
        if now.startswith("wrong") or (comes == "question" and now != "question"):
            wrong.append(f"{name}: {now}, and it has to be a {comes}. {why}")
        wrong += [f"{name}: {what}" for what in more]
        if len(wrong) > before:
            red.append((name, f"python3 -I tests/sheets/causes.py {cause} --seed {seed}{f' --dots {dots}' if dots else ''}", now == "wrong"))
    for cause, least in LEAST.items():
        got = sum(now in ("right", "marked") for (c, _, dots), (now, *_) in results.items() if c == cause and not dots)
        if got != least:
            wrong.append(f"{cause}: {got} of {SEEDS} sheets are the right part, and the list says {least}")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    told(len(results), red)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/causes.py <cause> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
