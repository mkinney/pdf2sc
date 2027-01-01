"""How many rows the report of each made-up sheet has, and which red ones ("Left out") stand on a sheet whose part is right (#358):
python3 -I count_rows.py <package folder> <empty folder> <suite> [solidcraft-cli]     opens the sheets, writes <empty folder>/rows.json
python3 -I count_rows.py <package folder> <empty folder> styles:0/4                    every fourth sheet from the first one on; styles and bars only
python3 -I count_rows.py --table <rows.json> ...                                       the counts by cause, over these files
python3 -I count_rows.py --against <before> <after>                                    two folders of such files: what is no longer said, and where

The suites, each in a process of its own, because their makers have files of the same names: styles, causes, family, hunt, whole, bars.
The state of a sheet is that of its own test. Original code."""

import collections
import concurrent.futures
import importlib.util
import json
import pathlib
import queue
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE)]
if any(a.startswith("styles") for a in sys.argv):
    import test_styles  # noqa: F401  (its painters are processes that load this file again, and need its order of folders)

SUITES = ("styles", "causes", "family", "hunt", "whole", "bars")
RED = "dropped"
SEEN = {}


def keep_reports():
    """From now on, the report of each file that a test opens is kept. Called when the suite is loaded: each one has its own order of folders."""
    from test_import import Importer  # noqa: PLC0415
    before = Importer.run

    def run(self, *steps):
        replies, error = before(self, *steps)
        if steps[0][0] == "file.import" and replies and "loss_report" in replies[0]:
            path = pathlib.Path(steps[0][1]["path"])
            SEEN[path.stem] = {"name": replies[0].get("name", ""), **replies[0]["loss_report"]}
        return replies, error

    Importer.run = run


def load(path):
    spec = importlib.util.spec_from_file_location(f"suite_{path.parent.name}", path)
    module = importlib.util.module_from_spec(spec)
    sys.path.insert(0, str(path.parent))
    spec.loader.exec_module(module)
    return module


def each(package, scratch, cli, paths, judge):
    """{the name of the file: its state}, four at a time."""
    from test_styles import WORKERS, ready  # noqa: PLC0415
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(path):
        host = hosts.get()
        try:
            return judge(host, path)[0]
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return dict(zip((p.stem for p in paths), pool.map(tried, paths)))


def opened(package, scratch, suite, share, cli):
    """{the name of the file: its state}. `share`: which of the sheets, as a slice: styles and bars have many."""
    sheets = scratch / "sheets"
    if suite == "styles":
        import test_styles as t  # noqa: PLC0415
        keep_reports()
        jobs = [(p, s, t.seed_of(p, s)) for s in t.STYLES for p in t.PARTS if t.fits(p, s)]
        return {"-".join(map(str, job)): now for job, (now, _) in t.run(package, scratch, cli, jobs[share]).items()}
    if suite == "causes":
        import test_causes as t  # noqa: PLC0415
        keep_reports()
        paths = [t.write(sheets, cause, seed) for cause in t.CAUSES for seed in range(t.SEEDS)]
        return each(package, scratch, cli, paths, lambda host, path: t.one(host, path, True))
    if suite == "family":
        import test_family as t  # noqa: PLC0415
        keep_reports()
        return {name: now for name, (now, _) in t.run(package, scratch, cli, t.family.names()).items()}
    if suite == "whole":
        import test_styles  # noqa: F401, PLC0415  (first: it takes make.py of tests/sheets)
        t = load(ROOT / "tests/charts/whole/run.py")
        keep_reports()
        return each(package, scratch, cli, [t.write(sheets, name) for name in t.CASES], t.judged)
    t = load(ROOT / "tests" / suite / "run.py")
    keep_reports()
    if suite == "hunt":
        return {name: now for name, (now, *_) in t.run(package, scratch, cli, list(t.CASES)).items()}
    return {name: now for name, (now, *_) in t.run(package, scratch, cli, list(t.make.names())[share], {}).items()}


def cause(title):
    """The row without its numbers and without what it quotes: equal ones have one cause."""
    title = re.sub(r'"[^"]*"', '"…"', title)
    return re.sub(r"[\d./-]*\d", "N", title)


def rows_of(files):
    """{suite/sheet: what is known of it}"""
    return {f"{path.parent.name}/{name}": one for path in files for name, one in json.loads(path.read_text(encoding="utf-8")).items()}


def table(all_sheets):
    fine = {n: s for n, s in all_sheets.items() if s["state"] in ("right", "marked")}
    red = [(n, i) for n, s in fine.items() for i in s["items"] if i["severity"] == RED]
    quiet = sum(not s["items"] for s in fine.values())
    print(f"{len(all_sheets)} sheets; states: {dict(collections.Counter(s['state'] for s in all_sheets.values()))}")
    print(f"{len(fine)} of them have the right part: {len(red)} red rows on {len({n for n, _ in red})} sheets, "
          f"{sum(len(s['items']) for s in fine.values())} rows in all, {quiet} reports without a row\n")
    print("| Red rows | Sheets | Cause |\n|---:|---:|---|")
    count = collections.Counter((i["code"], cause(i["title"])) for _, i in red)
    for (code, what), n in count.most_common():
        print(f"| {n} | {len({s for s, i in red if (i['code'], cause(i['title'])) == (code, what)})} | {code}: {what} |")


def against(before, after):
    """Each red row that one of them has and the other has not, on any sheet, and each other state."""
    old, new = (rows_of(sorted(pathlib.Path(f).glob("*/rows.json"))) for f in (before, after))
    for name in sorted(old.keys() | new.keys()):
        a, b = old.get(name), new.get(name)
        if not a or not b:
            print(f"{name}: only in one of them")
            continue
        if a["state"] != b["state"]:
            print(f"{name}: {a['state']} -> {b['state']}")
        reds = [collections.Counter(i["title"] for i in s["items"] if i["severity"] == RED) for s in (a, b)]
        for sign, lost in (("-", reds[0] - reds[1]), ("+", reds[1] - reds[0])):
            for title in lost.elements():
                print(f"{name} ({b['state']}): {sign} {title}")


def main():
    if sys.argv[1:2] == ["--table"]:
        return table(rows_of([pathlib.Path(p) for p in sys.argv[2:]]))
    if sys.argv[1:2] == ["--against"]:
        return against(*sys.argv[2:4])
    package, scratch, (suite, _, share) = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve(), sys.argv[3].partition(":")
    first, step = map(int, (share or "0/1").split("/"))
    states = opened(package, scratch, suite, slice(first, None, step), sys.argv[4] if len(sys.argv) > 4 else "solidcraft-cli")
    # Only a file that SolidCraft did not open at all has no report.
    lost = [name for name, now in states.items() if name not in SEEN and now not in ("question", "asked")]
    assert not lost, ("no report was kept of these", lost)
    nothing = {"name": "", "summary": "", "items": []}
    out = {name: {"state": now, **SEEN.get(name, nothing)} for name, now in states.items()}
    (scratch / "rows.json").write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{suite}: {len(out)} sheets, {sum(not SEEN.get(n) for n in states)} without a report")


if __name__ == "__main__":
    main()
