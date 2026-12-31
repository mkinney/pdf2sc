"""Made-up blocks that look like a flat plate from above (#382), and real plates, through the importer and SolidCraft.
python3 test_plates.py <package folder> <empty folder> [solidcraft-cli] [--seeds 4]

A block with a slope, a channel or a step gives that block or a question, never a flat plate, also not one with a mark, and also not when
the person types a thickness. When a slope from end to end is all that stops the plate, the report names the view that shows it. A real
plate gives the plate. The volume is what SolidCraft measures in the part that it built. Original code."""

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
from plates import FORMS, write  # noqa: E402
from test_import import MEASURE  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402


NAMED = "It is no flat plate: view "
# A line of such a slope stands in no view from above, so nothing but the view from its side says that it is there.
CLEAN = "slope", "side-slope", "slope-tall", "side-slope-tall"


def opened(host, path, **options):
    """(what SolidCraft measures, in mm3, or none without a part; the report as one text)"""
    reply, (measured,) = host.open(path, MEASURE, **options)
    items = reply["loss_report"]["items"]
    return sum(b.get("volume_mm3") or 0 for b in measured["bodies"]) or None, " ".join(f"{i['title']} {i['message']}" for i in items)


def near(a, b):
    return a is not None and abs(a - b) < 1e-4 * b


def judged(host, form, path):
    """(what came, what the report says first, what is wrong)"""
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    flat, right, is_plate = truth["flat_plate_mm3"], truth["volume_mm3"], FORMS[form][2]
    (now, why), (built, report) = one(host, path, True), opened(host, path)
    if is_plate:
        return now, why, "" if near(built, right) and now != "wrong" else "it has to be the plate"
    if near(built, flat):
        return f"a flat plate, {now}", why, "it is no plate"
    if now == "wrong" and near(built, right) and "its line was not found" in report:
        now = "the block, and the odd size is named as not used"
    if "must_ask" not in truth:
        return now, why, "another part" if "wrong" in now else ""
    typed, more = opened(host, path, how_thick=truth["box_mm"][2])
    if near(typed, flat):
        return f"{now}; with a typed thickness a flat plate", why, "it is no plate"
    if form.rsplit("-", 1)[0] in CLEAN and typed is None and NAMED not in more:
        return now, why, "the report does not name the view"
    return now, why, "another part" if "wrong" in now else ""


def main():
    ask = argparse.ArgumentParser(description="Opens the blocks and plates of plates.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--seeds", type=int, default=4, help="so many sheets of each form, half of them in inch and half without hidden lines")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    paths = {(form, seed): write(scratch / "sheets", form, seed) for form in FORMS for seed in range(said.seeds)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(said.cli, said.package, scratch / f"host-{i}"))

    def tried(job):
        host = hosts.get()
        try:
            return judged(host, job[0], paths[job])
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths)))
    wrong, count = [], collections.defaultdict(collections.Counter)
    for (form, seed), (now, why, bad) in results.items():
        count[form][now] += 1
        print(f"{form} {seed}: {now}. {why}")
        if bad:
            wrong.append(f"{form} {seed}: {now}: {bad}. {why}")
    print()
    for form, states in count.items():
        print(f"{form:20} " + ", ".join(f"{n} {now}" for now, n in states.items()))
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/plates.py <form> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
