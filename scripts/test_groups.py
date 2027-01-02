"""Tests of groups.py, of the list tests/groups.json and of the workflows that run it (#458): python3 scripts/test_groups.py [commit]

The commit is the one whose groups may not be lost, HEAD^1 without a word: in CI that is main without the pull request. Original code."""

import contextlib
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import daily  # noqa: E402
import daily_plan  # noqa: E402
import groups  # noqa: E402
import rust_tests  # noqa: E402

WORKFLOWS = groups.ROOT / ".github/workflows"
CALLED = "ci.yml", "open.yml", "signs.yml", "rust.yml"
LISTED = groups.load()


def steps():
    """{job of the list: (its limit in the workflow, the text of its job)}"""
    out = {}
    for file in CALLED:
        for job in re.split(r"(?m)^  (?=[\w-]+:\n)", (WORKFLOWS / file).read_text(encoding="utf-8").split("\njobs:\n")[1]):
            if not (name := re.search(r"scripts/groups\.py merge (\S+) ", job.replace("${{ matrix.part }}", "@part").replace("${{ matrix.job }}", "@job"))):
                continue
            limit = int(re.search(r"^    timeout-minutes: (\d+)$", job, re.M)[1])
            parts = re.search(r"part: \[(.*)\]", job)
            names = re.findall(r"job: ([\w-]+)\}", job) if "@job" in name[1] else [name[1].replace("@part", p) for p in parts[1].split(", ")] if "@part" in name[1] else [name[1]]
            out |= dict.fromkeys(names, (limit, job))
    return out


def test_list(_):
    """Each job of the list is in a workflow with the same limit, and comes to half of it at most."""
    there, names = steps(), [g["name"] for g in LISTED["groups"]]
    assert len(names) == len(set(names))
    assert {n: limit for n, (limit, _) in there.items()} == LISTED["jobs"]
    assert {g["job"] for g in LISTED["groups"] if "job" in g} == set(there), "a job without a group, or a group without a job"
    for job, limit in LISTED["jobs"].items():
        mine = [g["merge"] for g in LISTED["groups"] if g.get("job") == job and not g.get("beside")]
        beside = [g["merge"]["minutes"] for g in LISTED["groups"] if g.get("job") == job and g.get("beside")]
        assert sum(m["minutes"] for m in mine) + max([sum(beside) / 4, *beside]) <= limit / 2, f"{job} comes too near to its limit"
    for group in LISTED["groups"]:
        name = group["name"]
        assert ("job" in group) == ("merge" in group) and ("merge" in group or "daily" in group), name
        assert set(group["needs"]) <= set(daily.BUILDS), name
        assert all(one["minutes"] > 0 for when in ("merge", "daily") if (one := group.get(when))), f"{name}: no measured time"
        if "merge" in group:
            assert group["merge"]["minutes"] * 1.5 <= group["merge"]["most"], f"{name}: its budget is no room for a slow runner"
        if "daily" in group:
            assert group.get("paths") or group.get("workflow"), f"{name}: what runs it with a pull request?"


def test_nothing_is_lost(_):
    """Each test file of the importer, of the made-up sheets and of the round trip is run."""
    every = "\n".join(g["merge"]["run"] for g in LISTED["groups"] if "merge" in g)
    others = "".join(f.read_text(encoding="utf-8") for f in WORKFLOWS.glob("*.yml"))  # as step-sheets.yml, for its own files
    for folder in ("plugin/importer/ci", "tests/sheets", "tools/roundtrip"):
        for test in (groups.ROOT / folder).glob("test_*.py"):
            assert f"{folder}/{test.name}" in every or f"{folder}/{test.name}" in others, f"{folder}/{test.name} is run by nothing"
    for name in rust_tests.APART:
        assert re.search(rf"cargo test .*--test {name}(?!\S)", every), f"the Rust test {name} is run by nothing"
    for group in LISTED["groups"]:
        for file in re.findall(r"(?:^|\s)((?:plugin|tests|tools|web|scripts|slices)/[\w/.-]+\.(?:py|mjs))", group.get("merge", {}).get("run", "") + "\n" + group.get("daily", {}).get("run", "")):
            assert (groups.ROOT / file).exists(), (group["name"], file)
        for path in group.get("paths", ()):
            assert any(groups.ROOT.glob(path)), f"{group['name']}: nothing is at {path}"


def tried_by(commands):
    """{(the program, its choices)} of some commands. --small is left out: a group may be whole on a merge, or small there and whole once a day."""
    found = re.findall(r"((?:plugin|tests|tools|web|scripts|slices)/[\w/.-]+\.(?:py|mjs)|solidcraft-cli plugin test|cargo test)(.*)", "\n".join(commands))
    return {(program, *sorted(set(re.findall(r"(?<= )--[\w-]+", rest)) - {"--small"})) for program, rest in found}


def of_list(listed):
    return {g["name"] for g in listed["groups"]}, [g[when]["run"] for g in listed["groups"] for when in ("merge", "daily") if when in g]


def run_at(commit):
    """(the names of the groups, their commands) at a commit: of its list, or of ci_jobs.py, which main had before the list and which has no names."""
    def read(path):
        return subprocess.run(["git", "show", f"{commit}:{path}"], cwd=groups.ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    old = "plugin/importer/ci/ci_jobs.py"
    there = subprocess.run(["git", "ls-tree", "--name-only", commit, "tests/groups.json", old], cwd=groups.ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout.split()
    assert there, f"{commit} has no list of groups"
    if old not in there:
        return of_list(json.loads(read("tests/groups.json")))
    its = {"__name__": "ci_jobs", "__file__": str(groups.ROOT / old)}
    exec(read(old), its)  # a file of main, which CI ran there
    return set(), [words for part in its["PARTS"].values() for _, words in part]


def test_main_loses_nothing(_):
    """Each group that main's CI runs, and each program with each of its choices, is in the list still. What goes on purpose stands under "gone", with its reason."""
    (names, commands), (names_now, commands_now) = run_at(sys.argv[1] if len(sys.argv) > 1 else "HEAD^1"), of_list(LISTED)
    lost = (names - names_now | {" ".join(one) for one in tried_by(commands) - tried_by(commands_now)}) - set(LISTED.get("gone", {}))
    assert not lost, f"main runs this, and tests/groups.json does not: {sorted(lost)}. On purpose? Then write there: \"gone\": {{\"what this line names\": \"why\"}}"


def test_workflows(_):
    """No job with groups can be skipped or go on after a fault; the daily run knows the same Rust and the same paths."""
    for name, (_, job) in steps().items():
        found = re.findall(r"^\s+(?:- )?(?:if|continue-on-error):.*", job, re.M)
        assert all(line == "        if: always()" or "text_only != 'true'" in line for line in found), (name, found)
        assert f"times-{'${{ matrix.job }}' if name.startswith('charts') else re.sub(r'-[0-9]$', '-${{ matrix.part }}', name)}\"" in job, name
    assert "if:" not in (WORKFLOWS / "open.yml").read_text(encoding="utf-8").replace("if: always()", "").split("\njobs:\n")[1]
    jobs = (WORKFLOWS / "open.yml").read_text(encoding="utf-8")
    assert jobs.count("    runs-on:") == jobs.count("    timeout-minutes:") == 2
    for file in WORKFLOWS.glob("*.yml"):
        assert set(re.findall(r"rustup default (\S+)", file.read_text(encoding="utf-8"))) <= {daily.RUST}, file.name
    sheets = (WORKFLOWS / "made-up-sheets.yml").read_text(encoding="utf-8")
    assert re.findall(r'^      - "(.*)"$', sheets, re.M) == daily_plan.paths(LISTED), "python3 scripts/daily_plan.py paths has what belongs there"
    assert "secrets." not in sheets and ": write" not in sheets
    # Once a day, not at the start of an hour, and only on main of this repository. A release goes by the run of a person, and a pull request by its own.
    (at, hour), = re.findall(r'^  schedule: \[\{cron: "(\d+) (\d+) \* \* \*"\}\]', sheets, re.M)
    assert int(at) % 2 and 5 < int(at) < 55 and int(hour) < 24
    assert "if: github.event_name != 'schedule' || (github.repository == 'mkinney/pdf2sc' && github.ref == 'refs/heads/main')" in sheets
    assert "always() && needs.plan.result != 'skipped'" in sheets


def row(folder, run, **more):
    until = more.pop("until", None)
    with contextlib.redirect_stdout(io.StringIO()) as said:
        got = groups.run("one", "about it", {"run": run, **more}, folder, root=folder, until=until)
    return got, said.getvalue()


def test_run(folder):
    got, _ = row(folder / "a", "true", count=r"(\d+) sheets")
    assert got["is"] == "green" and got["sheets"] is None and got["says"] == ""
    got, _ = row(folder / "b", 'echo "3 sheets"; echo "4 sheets"; echo "$PWD/x"; false; echo never', count=r"(\d+) sheets")
    assert got["is"] == "red" and got["sheets"] == 7 and got["says"] == "3 sheets\n4 sheets\nx", got
    line = json.dumps({"sheets": 5, "red": [{"sheet": "plain 1", "again": "make it", "wrong_part": True}]})
    got, _ = row(folder / "c", f"echo '{line}' >> \"$TOLD\"; exit 1")
    assert got["sheets"] == 5 and got["red"][0]["sheet"] == "plain 1" and got["red"][0]["wrong_part"] is True
    got, _ = row(folder / "d", 'echo "NEW FAULT: x"; echo "    read: y"; echo "    again: z"; echo "FOUND 1"; echo "    again: q"; exit 1')
    assert [(c["sheet"], c["again"]) for c in got["red"]] == [("NEW FAULT: x", "z")] and got["found"] == 1 and got["finds"][0]["again"] == "q"


def test_too_few(folder):
    """A group that is green and had fewer sheets than the list says is red, and says why. More are no fault, and a group without a number has none."""
    count = {"count": r"(\d+) sheets"}
    got, _ = row(folder / "a", 'echo "6 sheets"', sheets=7, **count)
    assert got["is"] == "red" and got["sheets"] == 6 and "it had 6 sheets or cases, and tests/groups.json says 7." in got["says"]
    got, _ = row(folder / "b", "true", sheets=7, **count)
    assert got["is"] == "red" and "it had no sheets" in got["says"]
    for nth, (said, more) in enumerate((("7", {"sheets": 7}), ("8", {"sheets": 7}), ("6", {"sheets": 7, "least": 6}), ("6", {"sheets": None}))):
        got, _ = row(folder / f"c/{nth}", f'echo "{said} sheets"', **more, **count)
        assert got["is"] == "green" and got["says"] == "", more
    got, _ = row(folder / "d", 'echo "5 sheets"', sheets=7, least=6, **count)
    assert got["is"] == "red" and "says 6 or more" in got["says"]


def test_cut(folder):
    """A group that is ended takes all that it started with it, and a long one is named before that."""
    pid = folder / "pid"
    got, said = row(folder / "a", f"echo begun; sleep 60 & echo $! > {pid}; wait", most=0.002, until=time.monotonic() + 0.6)
    assert got["is"] == "cut" and "begun" in got["says"] and got["minutes"] < 0.2
    assert "::warning::one takes longer than its budget of 0.002 minutes" in said
    try:
        os.kill(int(pid.read_text()), 0)
        state = pathlib.Path(f"/proc/{pid.read_text().strip()}/stat")
        assert state.exists() and " Z " in state.read_text(), "it still runs"
    except ProcessLookupError:
        pass


def test_merge(folder):
    """All groups of a job run, also after a red one; the job is red, and the slowest ten are told."""
    def one(name, run, **more):
        return {"name": name, "about": "x", "needs": [], "job": "j", "merge": {"run": run, "sheets": None, "minutes": 1, "most": 1}, **more}
    groups.load = lambda: {"jobs": {"j": 10}, "groups": [one("a", "false"), one("b", "true"), one("c", "true", beside=True)]}
    os.environ["GITHUB_STEP_SUMMARY"] = str(folder / "summary")
    try:
        with contextlib.redirect_stdout(io.StringIO()) as said:
            assert groups.merge("j", folder / "out") == 1
            assert groups.main(["table", str(folder / "out")]) == 0
        rows = json.loads((folder / "out/times-j.json").read_text())
        assert {r["name"]: r["is"] for r in rows} == {"a": "red", "b": "green", "c": "green"}
        assert "::error::a is red" in said.getvalue() and "The slowest ten of 3 groups" in (folder / "summary").read_text()
        groups.load = lambda: {"jobs": {"j": groups.SPARE}, "groups": [one("a", "true")]}
        with contextlib.redirect_stdout(io.StringIO()) as said:
            assert groups.merge("j", folder / "no-time") == 1
        assert "::error::a was ended" in said.getvalue()
    finally:
        del os.environ["GITHUB_STEP_SUMMARY"]


if __name__ == "__main__":
    os.environ.pop("GITHUB_STEP_SUMMARY", None)
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        with tempfile.TemporaryDirectory() as scratch:
            for sub in "abcd":
                (pathlib.Path(scratch) / sub).mkdir()
            test(pathlib.Path(scratch))
        print(f"{name}: ok")
