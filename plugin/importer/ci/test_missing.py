"""Made-up sheets on which one size is missing and the lines show it (#469), through the importer, as test_tapped.py does it.
python3 test_missing.py <package folder> <empty folder> [solidcraft-cli]. Original code."""

import concurrent.futures
import pathlib
import queue
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import built, judged  # noqa: E402, I001 (first those of this folder: each of them puts another folder first)
from test_styles import WORKERS, ready  # noqa: E402
from test_import import LIST, MARK, MEASURE  # noqa: E402
from told import told  # noqa: E402
import missing  # noqa: E402

SEEDS = 2
WHOLE = 90  # letters of a text that stands whole in a mark; a longer one is cut, and its last two words have the number
LOOKS = 12  # of the sheets on which the field MATERIAL was not read in some looks
NAMES = "The sheet also says"
# What the mark of a sheet without such words has to say.
SAYS = {"other": "No size of its own view says the scale this way: that of ", "lost": "The number of a dimension line there could not be read"}
TYPED = {"mm": 20.0, "inch": 19.05}  # mm: another thickness than the lines of the sheet show


def a_typed_thickness_wins(host, scratch):
    """Over the one that the lines give by the scale of another view."""
    for unit, mm in TYPED.items():
        path = missing.write(scratch / "typed", f"plate-{unit}-other")
        part = missing.plate(unit, missing.HOWS["plate"]["other"]).truth()
        reply, (measured,) = host.open(path, MEASURE, how_thick=mm)
        right, got = part["volume_mm3"] / part["box_mm"][2] * mm, [b["volume_mm3"] for b in measured["bodies"]]
        assert len(got) == 1 and abs(got[0] / right - 1) < 1e-6, (unit, got, right, reply["loss_report"]["items"][:3])
        print(f"plate-{unit}-other with a typed thickness of {mm} mm: built so", flush=True)


def the_note_is_read(results):
    """The size of a chamfer stands on the sheet: it is not measured."""
    return [f"{form} {seed}: {why}" for (form, seed), (_, why) in results.items() if form.startswith("chamfer") and "measured" in why]


def comes_named(host, path, words, says):
    """What is wrong with a sheet that says something about its stock, or what came. Without `words` it says nothing, and its mark `says` why."""
    _, (measured, listed) = host.open(path, MEASURE, LIST)
    if not measured["bodies"]:
        return "" if words else "no part", "question"
    marks = [p["comment"] for p in listed["parameters"] if p["comment"].startswith(MARK) and "No size was read for this length" in p["comment"]]
    named = [m for m in marks if NAMES in m]
    end = f'"{words}"' if len(words or "") <= WHOLE else f' {" ".join(words.split()[-2:])}"'
    if not (any(end in m for m in named) if words else any(says in m for m in marks) and not named):
        return f"its marks: {marks}", "wrong"
    return "", "named" if words else "short"


def the_mark_names_the_words(package, scratch, cli):
    """Each sheet with words about its stock is a question, or its thickness has a mark that names them. Without such words the mark is short."""
    jobs = [(name, seed) for name in missing.NAMED for seed in range(LOOKS if name.endswith(("right", "wrong")) else SEEDS)]
    jobs += [(f"plate-{unit}-{how}", seed) for how in SAYS for unit in ("mm", "inch") for seed in range(SEEDS)]
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-named-{i}"))

    def tried(job):
        host = hosts.get()
        try:
            return comes_named(host, missing.write(scratch / "named", *job), missing.NAMED.get(job[0]), SAYS.get(job[0].split("-")[-1]))
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    counts = {}
    for (name, seed), (why, came) in results.items():
        counts[came] = counts.get(came, 0) + 1
        print(f"{name} {seed}: {came}. {missing.NAMED.get(name, 'no such words')}. {why}")
    print(f"{len(jobs)} sheets: {counts}", flush=True)
    red = [(f"{name} {seed}", f"python3 -I tests/sheets/missing.py {name} --seed {seed}", False) for (name, seed), (why, _) in results.items() if why]
    told(len(jobs), red)
    assert not red, red


def main(package, scratch, cli="solidcraft-cli"):
    forms = {name: missing.HOWS[part][how] for name, (part, _, how) in missing.SHEETS.items()}
    scratch = pathlib.Path(scratch).resolve()
    a_typed_thickness_wins(ready(cli, package, scratch / "host-typed"), scratch)
    results = built(package, scratch, cli, forms, SEEDS, missing.write)
    assert not (lost := the_note_is_read(results)), lost
    the_mark_names_the_words(package, scratch, cli)
    judged(forms, results, (), "missing.py")


if __name__ == "__main__":
    main(*sys.argv[1:])
