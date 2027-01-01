"""Made-up sheets of a simple part with far more lines than the part has (#367), through the importer: each crowd with a few seeds.
python3 test_crowded.py <package folder> <empty folder> [solidcraft-cli] [--small]     --small: the sheets of sharp.json, as on each merge

The part has to come out whatever stands beside it or is drawn on it, right or with something to check. A view that is full of strokes is
a question, with the reason that names its lines, and in time. A hole that has no size and is drawn in another width of line is the same
question on each sheet. Turns of a thread that no note names can be a shape of the part, so such a part is never without a mark. Original
code."""

import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from crowded import CROWDS, HOLES, PARTS, comes, write  # noqa: E402
from sharp import chosen, otherwise  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402

SEEDS = 2
TOO_FULL = "No part: it has more lines than a simple part"
NO_SIZE = "No part: the size of one circle was not found"
# What the question about such a sheet says that most of its lines are.
MOST_ARE = {"too-full": "short strokes", "arcs": "most of them are rounds", "circles": "most of them are rounds"}
# Whether the report asks about the turns of a thread, and the name says CHECK: only a note makes them sure.
TURNS = {"turns": True, "all": True, "noted": False}
ASKS = "like turns of a thread: are they edges of the part?"
LONGEST = 60  # seconds for one sheet, on a computer that does other work too


def name_of(job):
    return " ".join(str(word) for word in job if word is not None)


def jobs_of():
    """[(crowd, part, seed, a hole without a size)]"""
    jobs = [(crowd, part, seed, None) for crowd in CROWDS for part in PARTS for seed in range(SEEDS)]
    return jobs + [(crowd, "cover", 0, hole) for crowd in CROWDS if comes(crowd, "cover") == "part" for hole in HOLES]


def main(package, scratch, cli="solidcraft-cli", small=False):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    jobs = jobs_of()
    if small:
        jobs = list(chosen("crowded", {name_of(job): job for job in jobs}).values())
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(job):
        path = write(scratch / "sheets", *job)
        host, began = hosts.get(), time.monotonic()
        try:
            now, why = one(host, path, True)
            seconds = time.monotonic() - began
            if job[0] in MOST_ARE and why.startswith(TOO_FULL):
                rows = host.open(path)[0]["loss_report"]["items"]
                words = next(i["message"] for i in rows if i["title"].startswith(TOO_FULL))
                if MOST_ARE[job[0]] not in words or " stand " not in words:
                    why = f"Its lines are not named: {words}"
            if job[0] in TURNS and now in ("right", "marked"):
                reply = host.open(path)[0]
                asks = any(i["title"].endswith(ASKS) for i in reply["loss_report"]["items"])
                if asks != TURNS[job[0]] or asks and not reply["name"].startswith("CHECK: "):
                    now, why = "wrong", f"asks about the turns: {asks}, its name: {reply['name']}. {why}"
            print(f"{name_of(job)}: {now}, {seconds:.1f} s. {why}", flush=True)
            return now, why, seconds
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    wrong, red = otherwise("crowded", {name_of(job): now for job, (now, *_) in results.items()}) if small else [], []
    for (crowd, part, seed, hole), (now, why, seconds) in results.items():
        name = f"{crowd} {part} --seed {seed}" + (f" --hole {hole}" if hole else "")
        has_to, asks = ("question", NO_SIZE) if hole else (comes(crowd, part), TOO_FULL)
        if has_to == "part" and now not in ("right", "marked") or has_to == "question" and not (now in ("question", "asked") and why.startswith(asks)):
            wrong.append(f"{name}: {now}, and it has to be a {has_to}. {why}")
        if seconds > LONGEST:
            wrong.append(f"{name}: {seconds:.0f} seconds")
        if any(line.startswith((f"{name}: ", f"{name_of((crowd, part, seed, hole))}: ")) for line in wrong):
            red.append((name, f"python3 -I tests/sheets/crowded.py {name}", now == "wrong"))
    told(len(results), red)
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/crowded.py <crowd> <part> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*(word for word in sys.argv[1:] if word != "--small"), small="--small" in sys.argv)
