"""Divides the daily run into jobs side by side, and puts their results together again (#458), for made-up-sheets.yml:

python3 scripts/daily_plan.py plan [--changed HEAD^1]        prints jobs=[{"name": ..., "only": ...}, ...], for the matrix of the workflow
python3 scripts/daily_plan.py gather <jobs> <folder> <seed>  one <folder>/result.json from the result.json of each job below it
python3 scripts/daily_plan.py paths                          the paths that stand in made-up-sheets.yml

With --changed only the groups that run on no merge, or not at full size there, and that a file changed since that commit belongs to ("paths" in
tests/groups.json), and those whose lines in that list changed. When what runs them changed, the shortest group of each kind runs. A group without a result is "cut": a job that GitHub cut off is told too. `gather` ends with 0 when all is green.
Original code."""

import datetime
import json
import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import daily  # noqa: E402
import groups  # noqa: E402

ABOUT = 12  # minutes of groups in one job; with what it builds first it stays below half of its limit
LIST = "tests/groups.json"
RUNS_THEM = ".github/workflows/made-up-sheets.yml", "scripts/daily.py", "scripts/daily_plan.py", "scripts/groups.py"


def meant(path, pattern):
    """As `paths` of a workflow: * stays in its folder, ** does not."""
    known = {"**": ".*", "*": "[^/]*"}
    return re.fullmatch("".join(known.get(p) or re.escape(p) for p in re.split(r"(\*\*|\*)", pattern)), path) is not None


def paths(listed):
    return sorted({LIST, *RUNS_THEM, *(p for g in listed["groups"] if "daily" in g for p in g.get("paths", ()))})


def family(group):
    """What takes long to build decides which groups share a job."""
    return next((n for n in ("open", "plugin", "reader", "rust") if n in group["needs"]), "no build")


def touched(listed, files, before=None):
    """The names of the groups that these files belong to. `before`: the list as it was, when there was one."""
    some = {g["name"]: g for g in listed["groups"] if "daily" in g}
    names = {n for n, g in some.items() if any(meant(f, p) for f in files for p in g.get("paths", ()))}
    if before is not None:
        old = {g["name"]: g for g in before["groups"]}
        names |= {n for n, g in some.items() if g != old.get(n)}
    if set(files) & set(RUNS_THEM):
        kinds = {family(g): n for n, g in sorted(some.items(), key=lambda one: -one[1]["daily"]["minutes"])}
        names |= set(kinds.values())
    return [n for n in some if n in names]


def jobs(listed, only=""):
    """[{"name", "only"}]: the longest group first, each into the first job of its family that has room."""
    out, count = [], {}
    for name, (group, form, _) in sorted(daily.chosen(listed, only).items(), key=lambda one: -one[1][1]["minutes"]):
        kind, minutes = family(group), form["minutes"]
        job = next((j for j in out if j["kind"] == kind and j["minutes"] + minutes <= ABOUT), None)
        if job is None:
            count[kind] = count.get(kind, 0) + 1
            job = {"kind": kind, "name": f"{kind} {count[kind]}", "minutes": 0, "names": []}
            out.append(job)
        job["minutes"] += minutes
        job["names"].append(name)
    return [{"name": j["name"], "only": ",".join(j["names"])} for j in out]


def gathered(listed, some, results, commit, seed):
    """One result of those of the jobs. Only what was asked for counts, and only of this commit and this seed."""
    fitting = [r for r in results if (r.get("format"), r.get("commit"), r.get("seed")) == (daily.FORMAT, commit, seed)]
    found, rows = {row["name"]: row for r in fitting for row in r["groups"]}, []
    for job in some:
        for name, (group, form, _) in daily.chosen(listed, job["only"]).items():
            row = found.get(name) or groups.not_run(name, group["about"], form, f"the job {job['name']} ended without a result")
            rows.append({k: v for k, v in row.items() if k != "most"})
    now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
    return {"format": daily.FORMAT, "commit": commit, "seed": seed, "cores": max([r["cores"] for r in fitting], default=0),
            "began": min([r["began"] for r in fitting], default=now), "left_out": sorted({n for r in fitting for n in r["left_out"]}),
            "ended": len(fitting) == len(some) and all(r["ended"] for r in fitting), "minutes": max([r["minutes"] for r in fitting], default=0), "groups": rows}


def gather(some, folder, seed):
    results = [json.loads(file.read_text(encoding="utf-8")) for file in sorted(folder.rglob("result.json"))]
    said = gathered(groups.load(), some, results, daily.git(groups.ROOT, "rev-parse", "HEAD"), seed)
    (folder / "result.json").write_text(json.dumps(said, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    rows = said["groups"]
    groups.show(f"### {len(rows)} groups, {sum(r['sheets'] or 0 for r in rows)} sheets and cases, {sum(r['minutes'] for r in rows):.0f} minutes, seed {seed}"
                "\n\nThe slowest ten:\n\n" + groups.table([{**r, "most": None} for r in rows]))
    return 0 if said["ended"] and rows and all(r["is"] == "green" for r in rows) else 1


def main(words):
    listed = groups.load()
    if words == ["paths"]:
        print("\n".join(paths(listed)))
    elif words == ["plan"]:
        print("jobs=" + json.dumps(jobs(listed)))
    elif words[:2] == ["plan", "--changed"] and len(words) == 3:
        files = daily.git(groups.ROOT, "diff", "--name-only", "--no-renames", words[2], "HEAD").splitlines()
        there = daily.git(groups.ROOT, "ls-tree", "--name-only", words[2], LIST)
        names = touched(listed, files, json.loads(daily.git(groups.ROOT, "show", f"{words[2]}:{LIST}")) if there else None)
        print("jobs=" + json.dumps(jobs(listed, ",".join(names)) if names else []))
    elif words[:1] == ["gather"] and len(words) == 4:
        return gather(json.loads(words[1]), pathlib.Path(words[2]), int(words[3]))
    else:
        return __doc__
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
