"""Counts the marks that a person sees: each sheet through the importer in SolidCraft, and of each size what is asked about it (#319).
python3 -I marks.py run <package folder> <empty folder> <solidcraft-cli> <out.json> [--seeds 0 1]        the made-up sheets, all pairs
python3 -I marks.py run <package folder> <empty folder> <solidcraft-cli> <out.json> --wrong tidy broken   these styles, one number wrong on each
python3 -I marks.py run <package folder> <empty folder> <solidcraft-cli> <out.json> --folder <folder> ...   drawings of one's own
python3 -I marks.py show <before.json> [<after.json>]                                                    the tables

Of drawings of one's own only counts are printed, and the file has no names: a number for each. Never commit that file.
Original code. It judges with tests/sheets/judge.py and shares nothing with the check."""

import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import re
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "tests/sheets")]
MARK = "?? check this: "
WORKERS = int(os.environ.get("WORKERS", "3"))
# The importer opens no sheet of these: they are slow to paint, and are tried with the first seed only.
SCANS = ("scan", "old-scan", "blueprint", "unreadable")
MOST = 20 * 2**20  # bytes of a file of one's own

# The kinds of doubt, by the words of their sentences (reader/src/sizes/doubt*.rs, plugin/importer/src).
KINDS = [
    ("number: off its line", r"does not fit the length of its line|does not fit its line"),
    ("number: no scale", r"agree on no scale"),
    ("number: narrow", r"hardly longer than a line is wide"),
    ("number: a sign not clear", r"on the picture its "),
    ("number: also read as", r"can also be read as"),
    ("number: taken by its line", r"because it fits its line"),
    ("number: no line shows it", r"Nothing but its number says"),
    ("number: rounded", r"can be rounded|fit together only"),
    ("not to scale", r"not to scale"),
    ("from a picture", r"read from a picture"),
    ("arrow head hard to see", r"hard to see in the picture"),
    ("lines left out", r"the shortest were left out|may hide some lines"),
    ("no size was read, taken from the lines", r"No size was read|The lines measure|by the lines|from the lines"),
    ("it stands in a table", r"as in a table|stands in a table"),
    ("something drawn before or beside it", r"is drawn (before|beside) this number"),
    ("unit", r"unit|taken as (mm|inch)"),
    ("which line", r"dimension line|another one, which|at this line too|On the same line|Not joined|fits this line|another place|place of the other"),
    ("which circle", r"[Cc]ircle"),
    ("diameter or length", r"diameter|length or"),
    ("depth", r"through|deep|depth"),
    ("measured or assumed", r"[Mm]easured|No text|no text|middle|taken as|taken for all|as drawn"),
    ("words beside it", r"stands? (near|beside|close|a little|behind)|Near it|Not read|Other words|not read"),
    ("several parts", r"several"),
]


def kinds(comment):
    """The kinds of doubt in the comment of a parameter; none when it is not marked."""
    if not comment.startswith(MARK):
        return []
    said = comment[len(MARK):].split("[pdf2sc")[0]
    found, rest = [], said
    for name, words in KINDS:
        if re.search(words, rest):
            found.append(name)
            rest = " ".join(s for s in re.split(r"(?<=\.) ", rest) if not re.search(words, s))
    return found or ["other"]


def right_values(labels):
    """Each number of the sheet, in mm."""
    by = 25.4 if labels["unit"] == "inch" else 1
    return [one["value"] * by for one in labels["sizes"] if isinstance(one.get("value"), (int, float))]


def read(host, path, names_unit, private):
    from judge import state
    from test_import import HOLES, LIST, MEASURE
    try:
        reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST)
    except (AssertionError, KeyError, ValueError):
        return {"state": "no file"}
    its = [p for p in listed["parameters"] if p["name"] != "drawing_unit"]
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    out = {"sizes": [{"kinds": kinds(p["comment"]), "answered": p["comment"].count("Answered: ")} for p in its],
           "check": any(b["name"].startswith("CHECK: ") for b in measured["bodies"])}
    if private:
        return {**out, "state": "a part" if measured["bodies"] else "no part"}
    truth, labels = (json.loads(path.with_suffix(f".{what}.json").read_text(encoding="utf-8")) for what in ("truth", "labels"))
    now = state(measured, holes, truth, marks, reply.get("errors"), names_unit)
    values = right_values(labels)
    for p, one in zip(its, out["sizes"]):
        one["right"] = now in ("right", "marked") or any(abs(p["value"] - v) < 1e-4 for v in values)
        one["comment"] = p["comment"]
    return {**out, "state": now if measured["bodies"] else "no part"}


def ready(cli, package, scratch):
    from test_import import Importer
    return Importer(cli, package, scratch)


def painted(folder, part, style, seed):
    """In a process of its own, where another folder with a `make` can come first."""
    sys.path.insert(0, str(ROOT / "tests/sheets"))
    from make import write
    return write(folder, part, style, seed)


LIKE = "8778168138"  # what each digit is most easily taken for, 0 to 9


def misread(folder, part, style, seed, nth, digit):
    """The sheet with one number of it wrong, and all lines and the truth as they were: its last digit, or its first one. None when
    it has no such number."""
    sys.path.insert(0, str(ROOT / "tests/sheets"))
    import drawn
    import make
    values = sorted({one["value"] for one in make.sheet(part, style, seed)[0].labels["sizes"] if one.get("value")})
    if nth >= len(values):
        return None
    right = drawn.number

    def wrong(value, unit, look):
        words = right(value, unit, look)
        if abs(value - values[nth]) > 1e-9:
            return words
        at = [i for i, c in enumerate(words) if c.isdigit()][digit]
        return words[:at] + LIKE[int(words[at])] + words[at + 1:]
    drawn.number = wrong
    try:
        return make.save(folder, f"{part}-{style}-{seed}-{nth}{digit}", *make.sheet(part, style, seed))
    except ValueError:  # no paper has room for it
        return None
    finally:
        drawn.number = right


def files_of(folders):
    """Each drawing once, also when it lies there twice. A folder named `engines` is never opened."""
    found = []
    for top, inner, names in (step for folder in folders for step in os.walk(folder)):
        inner[:] = sorted(name for name in inner if name != "engines")
        found += [pathlib.Path(top) / n for n in sorted(names) if n.lower().endswith((".pdf", ".png", ".jpg", ".jpeg", ".webp"))]
    seen = {}
    for path in found:
        if path.is_file() and path.stat().st_size <= MOST:
            seen.setdefault(path.read_bytes(), path)
    return list(seen.values())


def run(package, scratch, cli, out, *more):
    from make import PARTS, STYLES, Luck, fits, looks, sheet_name
    package, scratch, hosts = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve(), queue.SimpleQueue()
    scratch.mkdir(parents=True)
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))
    folders = more[1:] if more[:1] == ("--folder",) else None
    seeds = [int(n) for n in more[1:]] if more[:1] == ("--seeds",) else [0]
    if more[:1] == ("--wrong",):
        jobs = [(f"{p}/{s}/0/{nth}{digit}", (p, s, 0, nth, digit), False) for s in more[1:] for p in PARTS if fits(p, s) for nth in range(9) for digit in (-1, 0)]
    elif folders:
        jobs = [(str(n), path, True) for n, path in enumerate(files_of(folders))]
    else:
        jobs = [(f"{p}/{s}/{seed}", (p, s, seed), False) for seed in seeds for s in STYLES for p in PARTS
                if fits(p, s) and (seed == seeds[0] or s not in SCANS)]

    def one(job):
        name, what, private = job
        path = what if private else painters.submit(painted if len(what) == 3 else misread, scratch / "sheets", *what).result()
        if path is None:
            return name, None
        host = hosts.get()
        try:
            unit = private or looks(what[1], Luck(sheet_name(*what[:3])))["names_unit"]
            return name, read(host, path, unit, private)
        finally:
            hosts.put(host)
            if not private:
                path.unlink()

    with concurrent.futures.ProcessPoolExecutor(WORKERS) as painters, concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        found = {name: its for name, its in pool.map(one, jobs) if its}
    pathlib.Path(out).write_text(json.dumps(found, ensure_ascii=False, indent=0), encoding="utf-8")
    show(out)


def count(found):
    """The numbers of one run."""
    n, by = collections.Counter(), collections.Counter()
    for its in found.values():
        n[f"sheet: {its['state']}"] += 1
        if its["state"] in ("no part", "no file"):
            continue
        n["name says CHECK"] += its["check"]
        for size in its["sizes"]:
            whose = "" if "right" not in size else "right " if size["right"] else "wrong "
            n[f"{whose}sizes"] += 1
            n[f"{whose}sizes marked"] += bool(size["kinds"])
            n["doubts answered"] += size["answered"]
            for kind in size["kinds"]:
                by[f"{whose}| {kind}"] += 1
            if len(size["kinds"]) == 1:
                by[f"{whose}| {size['kinds'][0]} (alone)"] += 1
    return n, by


def show(*files):
    all_of = [count(json.loads(pathlib.Path(f).read_text(encoding="utf-8"))) for f in files]
    for part in (0, 1):
        names = sorted({name for one in all_of for name in one[part]})
        for name in names:
            print(f"{name:55}", *(f"{one[part][name]:6}" for one in all_of))
        print()


if __name__ == "__main__":
    {"run": run, "show": show}[sys.argv[1]](*sys.argv[2:])
