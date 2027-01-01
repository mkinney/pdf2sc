"""Made-up blocks that look like a flat plate from above (#382), and real plates, through the importer and SolidCraft.
python3 test_plates.py <package folder> <empty folder> [solidcraft-cli] [--seeds 4] [--first 0] [--small]

A block with a slope, a channel or a step gives that block or a question, never a flat plate, also not one with a mark, and also not when
the person types a thickness. When a slope from end to end is all that stops the plate, the report names the view that shows it. A real
plate gives the plate. With other seeds than the first ones (--first) no part with its reason is no fault: it is told as a find, with its seed.
The volume is what SolidCraft measures in the part that it built. Original code."""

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
from plates import FORMS, NoRoom, write  # noqa: E402
from sharp import chosen, otherwise  # noqa: E402
from test_import import MEASURE  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402
from told import told  # noqa: E402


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


def sorted_out(results, new):
    """(the sheets that make the test red, those that are only told). `results`: {(form, seed): what `judged` gives}. Nobody has looked at a `new` seed
    before, so there a question is a find. A part that is wrong, a flat plate, also after a typed thickness, and a crash stay red."""
    bad = {job: f"{now}: {bad}. {why}" for job, (now, why, bad) in results.items() if bad}
    finds = {job: words for job, words in bad.items() if new and results[job][0] in ("question", "asked")}
    return {job: words for job, words in bad.items() if job not in finds}, finds


def main():
    ask = argparse.ArgumentParser(description="Opens the blocks and plates of plates.py with the importer.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--seeds", type=int, default=4, help="so many sheets of each form, half of them in inch and half without hidden lines")
    ask.add_argument("--first", type=int, default=0, help="the number of the first of them")
    ask.add_argument("--small", action="store_true", help="the sheets of sharp.json, as on each merge")
    said = ask.parse_args()
    start, scratch = time.monotonic(), pathlib.Path(said.scratch).resolve()
    jobs = {f"{form} {seed}": (form, seed) for form in FORMS for seed in range(said.first, said.first + said.seeds)}
    jobs = chosen("plates", jobs) if said.small else jobs
    paths, no_room = {}, []
    for job in jobs.values():
        try:
            paths[job] = write(scratch / "sheets", *job)
        except NoRoom as why:
            no_room.append(str(why))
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
    count = collections.defaultdict(collections.Counter)
    for (form, seed), (now, why, _) in results.items():
        count[form][now] += 1
        print(f"{form} {seed}: {now}. {why}")
    red, finds = sorted_out(results, new=bool(said.first))
    wrong = [f"{form} {seed}: {words}" for (form, seed), words in red.items()]
    if said.small:
        wrong += otherwise("plates", {f"{form} {seed}": now for (form, seed), (now, *_) in results.items()})
    # A few new seeds have sizes that fit on no paper. The known seeds all fit, and when many do not, the sheets are not what they should be.
    if no_room and (not said.first or len(no_room) > len(jobs) / 20):
        wrong.append(f"{len(no_room)} of {len(jobs)} sheets were not made")
    print("", *(f"not made: {one}" for one in no_room), sep="\n")
    for form, states in count.items():
        print(f"{form:20} " + ", ".join(f"{n} {now}" for now, n in states.items()))
    print("", *(f"only told, no part is wrong: {form} {seed}: {words}" for (form, seed), words in finds.items()), sep="\n")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    again = "python3 -I tests/sheets/plates.py {} --seed {}".format
    told(len(results), [(f"{form} {seed}", again(form, seed), now == "wrong") for (form, seed), (now, *_) in results.items()
                        if any(line.startswith(f"{form} {seed}: ") for line in wrong)],
         [(f"{form} {seed}: {words}", again(form, seed)) for (form, seed), words in finds.items()])
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/plates.py <form> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main()
