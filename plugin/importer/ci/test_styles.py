"""The untidy made-up sheets (#266) through the importer: each part in each style, once.
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli]                    all pairs, as once a day
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli] --small            each part once, each style once, and each part in first angle, as in a pull request
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli] --more 100 5       all pairs in the looks 100 to 104
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli] --more 100 5 --styles one-pen,scan    the same in these styles only
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli] --write <file>  writes known.json new; the file: {"why it is so": ["part/style", ...]}

Each sheet gives the right part, the right one with something to check, a question (no part, and the reason), or a wrong part. What is
not right today stands in tests/sheets/known.json with its reason. The test fails when a sheet does worse than the list says,
and also when it does better, so that the list stays true. A wrong part without a mark always fails. Original code."""

import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import re
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "tests/sheets")]
from judge import against, row_of, rows_for, state, table  # noqa: E402
from make import PARTS, STYLES, Luck, fits, looks, sheet_name, small_set, write  # noqa: E402
from test_import import HOLES, LIST, MARK, MEASURE, Importer  # noqa: E402
from told import told  # noqa: E402

WORKERS = int(os.environ.get("WORKERS", "4"))
KNOWN = ROOT / "tests/sheets/known.json"
# Which projection each part has in the style "angle", and whether the symbol for it is there: all four are in the test.
# The step without the symbol is not its own mirror image, so a projection that is guessed in silence gives a wrong part there.
ANGLES = {"washer": ("third", True), "bushing": ("first", True), "pin": ("third", False), "plate": ("first", False), "bracket": ("first", True),
          "block": ("third", True), "shaft": ("first", True), "flange": ("first", False), "slotted": ("third", True), "step": ("first", False),
          "clamp": ("third", False), "cover": ("first", False), "post": ("third", False)}


def seed_of(part, style):
    """Another look for each part; in the style "angle" the first seed that has what is asked for above."""
    if style != "angle":
        return list(PARTS).index(part)
    for seed in range(100):
        look = looks(style, Luck(sheet_name(part, style, seed)))
        if (look["angle"], look["angle_symbol"]) == ANGLES[part]:
            return seed
    raise ValueError(f"{part}: no seed under 100 has {ANGLES[part]}")


def small(known):
    """[(part, style)] as on each merge. A mirrored part comes from first angle, so each part that has it in the style "angle" is there."""
    pairs = small_set(lambda name: row_of(known, name).get("is") == "question")
    return pairs + [(part, "angle") for part, (way, _) in ANGLES.items() if way == "first" and (part, "angle") not in pairs]


def one(host, path, names_unit, more=(), look=None):
    """(its state, what the report says first). `look` gets the whole reply of this opening, in which the steps `more` ran too."""
    if path.suffix not in host.opens:
        return "question", f"SolidCraft opens no {path.suffix} with the importer"
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    try:
        reply, (measured, holes, listed, *_) = host.open(path, MEASURE, HOLES, LIST, *more)
    except AssertionError as why:
        # A file that is not opened at all has its reason in one sentence. Everything else that goes wrong is a fault.
        refused = re.search(r"pdf2sc does not support [^:]*: ([^\\\"]+)", str(why))
        if not refused:
            raise
        return "asked" if "must_ask" in truth else "question", f"Not opened: {refused[1]}"
    if look:
        look(reply, measured)
    report = reply["loss_report"]
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    now = state(measured, holes, truth, marks, reply.get("errors"), names_unit)
    if now == "question" or not measured["bodies"]:
        rows = [i["title"] for i in report["items"] if i["title"].startswith("No part: ")]
        assert rows, (path.name, "no part and no reason", report)
        return now, rows[0]
    bodies = [(round(b.get("volume_mm3") or 0, 3), b["bbox"]) for b in measured["bodies"]]
    asks = [i["title"] for i in report["items"] if i["code"] in ("check", "unit")]
    said = f"To check: {', '.join(marks) or 'nothing'}." + (f" It asks: {' | '.join(asks)}" if asks else "")
    right = f"{truth['volume_mm3']:.3f}, {truth['box_mm']}" if "volume_mm3" in truth else "none"
    must = f" It must ask: {truth['must_ask']}." if "must_ask" in truth else ""
    return now, said if now in ("right", "marked") else f"{said}{must} Built: {bodies}, right: {right}"


def ready(cli, package, scratch):
    """An importer that knows which files it opens, from its own plugin.json."""
    host = Importer(cli, pathlib.Path(package).resolve(), scratch)
    said = json.loads((pathlib.Path(package) / "plugin.json").read_text(encoding="utf-8"))
    host.opens = {f".{end}" for entry in said["runtime"]["entries"] for end in entry.get("extensions", ())}
    return host


def run(package, scratch, cli, jobs):
    """{(part, style, seed): (its state, what the report says)}"""
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(job):
        part, style, seed = job
        path, host = painters.submit(write, scratch / "sheets", part, style, seed).result(), hosts.get()
        try:
            return one(host, path, looks(style, Luck(sheet_name(part, style, seed)))["names_unit"] is True)
        finally:
            hosts.put(host)
            path.unlink()  # 4 MB for a picture; the same command makes it again

    # An old scan takes some seconds to paint, so that is done in processes of its own.
    with concurrent.futures.ProcessPoolExecutor(WORKERS) as painters, concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return dict(zip(jobs, pool.map(tried, jobs)))


def written(known, results, reasons):
    """The list new. A row that is as it was keeps its reason. What is new needs one, for the sheet or for its whole part or style
    ("part/*", "*/style"), and no sheet may be wrong without a mark."""
    rows = dict(known)
    for why, names in reasons.items():
        for name in names:
            of_it = collections.Counter(now for sheet, (now, _) in results.items() if name in rows_for(sheet))
            rows[name] = {"is": of_it.most_common(1)[0][0], "why": why}
    # A sheet that gives nothing to say needs no row of its own, unless its part or style has one that says something else.
    for name, (now, _) in results.items():
        others = {n: row for n, row in rows.items() if n != name}
        if name in rows and row_of(others, name).get("is", "right") == ("right" if now == "asked" else now):
            if now in ("right", "asked") or name not in reasons:
                del rows[name]
    used = {next((n for n in rows_for(name) if n in rows), "") for name in results}
    rows = {name: row for name, row in rows.items() if name in used}
    if lacks := against(rows, results):
        sys.exit("\n".join(["These need a reason:", *lacks]))
    KNOWN.write_text("{\n" + ",\n".join(f" {json.dumps(n)}: {json.dumps(row, ensure_ascii=False)}" for n, row in rows.items()) + "\n}\n", encoding="utf-8")


def show(words):
    print(f"\n{words}", flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"{words}\n\n")


def main():
    ask = argparse.ArgumentParser(description="Opens the made-up sheets with the importer and judges each part.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--small", action="store_true", help="each part once, each style once and each part in first angle, not all pairs")
    ask.add_argument("--more", nargs=2, type=int, metavar=("FIRST", "COUNT"), help="all pairs in these other looks; only a wrong part without a mark fails")
    ask.add_argument("--styles", help="with --more: only these styles, as in one-pen,scan")
    ask.add_argument("--write", type=pathlib.Path, metavar="REASONS", help="write known.json new; the file has the reasons for what is new in it")
    said = ask.parse_args()
    start, known = time.monotonic(), json.loads(KNOWN.read_text(encoding="utf-8"), object_pairs_hook=once)
    pairs = [(part, style) for style in STYLES for part in PARTS if fits(part, style)]
    if said.styles:
        only = set(said.styles.split(","))
        if not said.more or not only <= set(STYLES):
            ask.error(f"--styles goes with --more, and the styles are {', '.join(STYLES)}")
        pairs = [(part, style) for part, style in pairs if style in only]
    if said.small:
        pairs = small(known)
    seeds = range(said.more[0], sum(said.more)) if said.more else [None]
    jobs = [(part, style, seed_of(part, style) if seed is None else seed) for seed in seeds for part, style in pairs]
    found = run(said.package, pathlib.Path(said.scratch).resolve(), said.cli, jobs)
    for (part, style, seed), (now, why) in found.items():
        if not said.more or now.startswith("wrong"):
            print(f"{part}/{style} --seed {seed}: {now}. {why}")
    if said.more:
        show(f"### More looks, seeds {seeds[0]} to {seeds[-1]}\n\n{table(found, (), ())[1]}, in {time.monotonic() - start:.0f} s")
        wrong = [f"{part}/{style} --seed {seed}: a WRONG part, and nothing says so. {why}" for (part, style, seed), (now, why) in found.items() if now == "wrong"]
    else:
        results = {f"{part}/{style}": what for (part, style, _), what in found.items()}
        rows, count = table(results, PARTS, STYLES)
        if said.small:
            rows = "\n".join(["| Sheet | Result |", "|---|---|", *(f"| {name} | {now} |" for name, (now, _) in results.items())])
        show(f"### Made-up sheets: {'a small set' if said.small else 'part by style'}\n\n{rows}\n\n{count}, in {time.monotonic() - start:.0f} s")
        missing = [name for name, row in known.items() if not row.get("why")]
        wrong = against(known, results, whole=not said.small) + [f"{name}: the list gives no reason" for name in missing]
    told(len(found), [(f"{part}/{style} --seed {seed}", f"python3 -I tests/sheets/make.py {part} {style} --seed {seed}", now == "wrong")
                      for (part, style, seed), (now, _) in found.items() if any(line.startswith((f"{part}/{style}:", f"{part}/{style} --seed {seed}:")) for line in wrong)])
    if said.write:
        assert not said.small and not said.more, "all pairs, or rows would be lost"
        return written(known, {f"{part}/{style}": what for (part, style, _), what in found.items()}, json.loads(said.write.read_text(encoding="utf-8")))
    if wrong:
        show("**Not as it should be:**\n\n" + "\n".join(f"- {line}" for line in wrong))
        sys.exit("To make a sheet again: python3 -I tests/sheets/make.py <part> <style> --seed <seed>")


def once(pairs):
    """A name that stands twice in the list would hide one of its rows."""
    twice = [name for name, n in collections.Counter(k for k, _ in pairs).items() if n > 1]
    assert not twice, f"known.json has these twice: {twice}"
    return dict(pairs)


if __name__ == "__main__":
    main()
