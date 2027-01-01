"""The groups of tests: runs those of one job, says how long each took and how many sheets it had (#458).
python3 scripts/groups.py merge <job> <empty folder>     the groups of a job of ci.yml, as on each merge; the times go to <folder>/times-<job>.json
python3 scripts/groups.py table <folder>                 the slowest ten of all times-*.json in it, as Markdown
python3 scripts/groups.py list                           each group, on each merge and once a day, with its sheets and minutes

tests/groups.json has the groups. A command in it is for bash, starts in the top folder and gets its places as variables (`places`). A group that
takes longer than its budget gets a warning at that moment. One that would take the job to its limit is ended here, so that the job is red and names
it: GitHub calls a job that it cuts off "cancelled", and tells nobody. One that had fewer sheets than the list says is red too. scripts/daily.py runs the groups once a day. Original code."""

import collections
import concurrent.futures
import json
import os
import pathlib
import re
import signal
import subprocess
import sys
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
LIST = ROOT / "tests/groups.json"
SPARE = 3  # minutes of a job that are left for what is before and after the groups
KEPT = 60  # lines at the end of a red group that are kept
FINDS = 20
RUNNING = set()


def load(file=LIST):
    return json.loads(file.read_text(encoding="utf-8"))


def places(root=ROOT):
    """The variables of the commands. A path that is set already stays."""
    there = {"PACKAGE": "target/pdf2sc-open", "PAGE": "target/web-page", "SIZES": "target/release/examples/sizes", "PLUGIN": "plugin/target/pdf2sc"}
    return {name: os.environ.get(name) or str(root / path) for name, path in there.items()}


def end(process):
    """Ends a group with all that it started: it is the first of a session of its own."""
    for how, wait in ((signal.SIGTERM, 5), (signal.SIGKILL, 5)):
        try:
            os.killpg(process.pid, how)
            process.wait(wait)
        except ProcessLookupError:
            break
        except subprocess.TimeoutExpired:
            continue


def end_all():
    for process in list(RUNNING):
        end(process)


class Heard:
    """What a group says: its last lines, and the cases with the command that makes them again."""

    def __init__(self, count, loud):
        self.count, self.loud = re.compile(count) if count else None, loud
        self.sheets, self.head, self.last, self.red, self.finds, self.found = None, "", collections.deque(maxlen=KEPT), [], [], 0

    def line(self, line):
        line = line.rstrip("\n")
        if self.loud:
            print(line, flush=True)
        self.last.append(line)
        if self.count and (m := self.count.search(line)):
            self.sheets = (self.sheets or 0) + sum(map(int, m.groups()))
        if line.startswith("    again: "):  # tests/signs/red.py
            case = {"sheet": self.head, "again": line.removeprefix("    again: "), "wrong_part": False}
            if self.head.startswith("FOUND"):
                self.found += 1
                self.finds += [case] if len(self.finds) < FINDS else []
            else:
                self.red.append(case)
        elif line.strip() and not line.startswith(" "):
            self.head = line


def plain(value, root):
    """Without the paths of this computer."""
    if isinstance(value, str):
        return value.replace(f"{root}/", "").replace(str(root), ".")
    if isinstance(value, dict):
        return {k: plain(v, root) for k, v in value.items()}
    return [plain(v, root) for v in value] if isinstance(value, list) else value


def told(file):
    """(the sheets, the red ones, the finds) of what the tests wrote by told.py, or nothing."""
    rows = [json.loads(line) for line in file.read_text(encoding="utf-8").splitlines()] if file.exists() else []
    return (sum(r["sheets"] for r in rows) if rows else None), [one for r in rows for one in r["red"]], [one for r in rows for one in r.get("finds", ())]


def too_few(what, sheets):
    """A sentence when a group had fewer sheets than the list says, or told no number any more. `least`: new seeds can leave out a few."""
    least = what.get("least", what.get("sheets"))
    if least is None or (sheets or 0) >= least:
        return ""
    return (f"It is red because it had {'no' if sheets is None else sheets} sheets or cases, and tests/groups.json says {least}{' or more' if 'least' in what else ''}. "
            "Were some taken away on purpose? Then change the number there, in this pull request")


def run(name, about, what, scratch, *, root=ROOT, env=None, until=None, loud=True):
    """One group, as a row of the result. `what`: its "merge" or "daily" in the list. `env`: all of its variables. `until`: when it is ended, by time.monotonic()."""
    folder = pathlib.Path(scratch) / re.sub(r"[^\w-]", "-", name)
    folder.mkdir(parents=True)
    heard, file, start = Heard(what.get("count"), loud), folder / "told", time.monotonic()
    (folder / "scratch").mkdir()
    env = {**(env or {**os.environ, **places(root), "WORKERS": "4"}), "SCRATCH": str(folder / "scratch"), "TOLD": str(file)}
    process = subprocess.Popen(["bash", "-euo", "pipefail", "-c", what["run"]], cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace", start_new_session=True)
    RUNNING.add(process)
    reader = threading.Thread(target=lambda: [heard.line(line) for line in process.stdout], daemon=True)
    reader.start()
    most, state = what.get("most"), None
    try:
        if most:
            try:
                process.wait(max(0.0, min(most * 60, (until or float("inf")) - start)))
            except subprocess.TimeoutExpired:
                if until is None or time.monotonic() < until:
                    print(f"::warning::{name} takes longer than its budget of {most} minutes (tests/groups.json): is the program slower, or has the group "
                          "too many sheets for each merge?", flush=True)
        process.wait(None if until is None else max(0.1, until - time.monotonic()))
    except subprocess.TimeoutExpired:
        state = "cut"
    finally:
        end(process)
        RUNNING.discard(process)
    reader.join(10)
    state = state or ("green" if process.returncode == 0 else "red")
    sheets, red, finds = told(file)
    sheets = heard.sheets if sheets is None else sheets
    if state == "green" and (why := too_few(what, sheets)):
        state = "red"
        heard.line(why)
    red = (red + heard.red) if state != "green" else []
    row = {"name": name, "about": about, "is": state, "sheets": sheets, "minutes": round((time.monotonic() - start) / 60, 2), "most": most,
           "run": what["run"], "red": red, "found": heard.found + len(finds), "finds": (heard.finds + finds)[:FINDS], "says": "" if state == "green" else "\n".join(heard.last)}
    return plain(plain(row, folder / "scratch"), root)


def not_run(name, about, what, why):
    return {"name": name, "about": about, "is": "cut", "sheets": None, "minutes": 0.0, "most": what.get("most"), "run": what["run"], "red": [], "found": 0, "finds": [], "says": why}


def table(rows, most=10):
    """The slowest ones as Markdown."""
    some = sorted(rows, key=lambda r: -r["minutes"])[:most]
    out = ["| Minutes | At most | Sheets | | Group |", "|---|---|---|---|---|"]
    return "\n".join([*out, *(f"| {r['minutes']:.1f} | {r['most'] or ''} | {'' if r['sheets'] is None else r['sheets']} | {r['is']} | {r['name']}: {r['about']} |" for r in some)])


def show(words):
    print(f"\n{words}", flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"{words}\n\n")


def merge(job, scratch):
    """All groups of a job, also after a red one. Those that say "beside" run side by side before the others."""
    listed, scratch = load(), pathlib.Path(scratch).resolve()
    mine = [g for g in listed["groups"] if g.get("job") == job]
    if not mine:
        sys.exit(f"{LIST.name} has no group for the job {job}")
    scratch.mkdir(parents=True, exist_ok=True)
    until, rows = time.monotonic() + (listed["jobs"][job] - SPARE) * 60, []

    def one(group, loud):
        if time.monotonic() > until:
            return not_run(group["name"], group["about"], group["merge"], "the job had no time left for it")
        return run(group["name"], group["about"], group["merge"], scratch, until=until, loud=loud)

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for row in pool.map(lambda g: one(g, False), [g for g in mine if g.get("beside")]):
            print(f"{row['is']}, {row['minutes'] * 60:.0f} s: {row['name']}: {row['about']}\n{row['says']}", flush=True)
            rows.append(row)
    for group in (g for g in mine if not g.get("beside")):
        print(f"::group::{group['name']}: {group['about']}\n{group['merge']['run']}", flush=True)
        rows.append(one(group, True))
        print(f"::endgroup::\n{rows[-1]['is']}, {rows[-1]['minutes'] * 60:.0f} s: {group['name']}", flush=True)
    (scratch / f"times-{job}.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
    for row in rows:
        if row["is"] == "cut":
            print(f"::error::{row['name']} was ended after {row['minutes']:.1f} minutes, because the job {job} comes to its limit of {listed['jobs'][job]}")
        elif row["is"] == "red":
            print(f"::error::{row['name']} is red, and its lines are above: {row['run']}")
    show(f"### {job}\n\n{table(rows, 99)}")
    return 0 if all(row["is"] == "green" for row in rows) else 1


def listing():
    sums = collections.Counter()
    print(f"{'group':20} {'job':12} {'on a merge':>20} {'once a day':>20}")
    for g in load()["groups"]:
        cells = []
        for when in ("merge", "daily"):
            one = g.get(when) or (g["merge"] if when == "daily" and not g.get("only_merge") else None)
            times = one.get("times", 1) if one else 0
            cells.append(f"{(one['sheets'] or 0) * times:7} {one['minutes'] * times:6.1f} min" if one else "-")
            sums[when, "sheets"] += (one["sheets"] or 0) * times if one else 0
            sums[when, "minutes"] += one["minutes"] * times if one else 0
        print(f"{g['name']:20} {g.get('job', '-'):12} {cells[0]:>20} {cells[1]:>20}")
    print(f"{'all':33} {sums['merge', 'sheets']:8} {sums['merge', 'minutes']:6.1f} min {sums['daily', 'sheets']:9} {sums['daily', 'minutes']:6.1f} min")


def main(words):
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    try:
        if len(words) == 3 and words[0] == "merge":
            return merge(*words[1:])
        if len(words) == 2 and words[0] == "table":
            rows = [row for file in sorted(pathlib.Path(words[1]).rglob("times-*.json")) for row in json.loads(file.read_text(encoding="utf-8"))]
            show(f"### The slowest ten of {len(rows)} groups, {sum(r['sheets'] or 0 for r in rows)} sheets and cases\n\n{table(rows)}")
            return 0
        if words == ["list"]:
            return listing()
    finally:
        end_all()
    return __doc__


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
