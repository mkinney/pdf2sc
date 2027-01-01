"""Tests of daily.py, daily_plan.py and daily_issue.py with made-up groups, one red and one cut off (#458): python3 scripts/test_daily.py
No network, nothing is built, and nothing is sent. Original code."""

import contextlib
import io
import json
import os
import pathlib
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "plugin/importer/ci")]
import daily  # noqa: E402
import daily_issue  # noqa: E402
import daily_plan  # noqa: E402
import groups  # noqa: E402
import told  # noqa: E402

EVIL = "levels 7 `x` @someone #1 <img src=x> ``` ${{ github.token }}\n::error::y [a](http://example.invalid)"


def quiet(call, *words):
    with contextlib.redirect_stdout(io.StringIO()) as said:
        got = call(*words)
    return got, said.getvalue()


def made_up(folder, some):
    """A repository with these groups."""
    root = folder / "repo"
    (root / "tests").mkdir(parents=True)
    (root / "tests/groups.json").write_text(json.dumps({"jobs": {}, "groups": [
        {"name": n, "about": f"about {n}", "needs": [], "paths": [f"{n}/**"], "daily": {"run": run, "sheets": None, "minutes": 1, **more}} for n, (run, more) in some.items()]}))
    (root / "kept.txt").write_text("as in the commit")
    for words in (("init", "-q"), ("add", "."), ("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "first")):
        daily.git(root, *words)
    (root / "kept.txt").write_text("changed after it")
    return root


def mine(folder):
    """Of a run that has ended, and not of one of another person."""
    try:
        os.kill(int((folder / "pid").read_text()), 0)
    except ProcessLookupError:
        return True
    except (OSError, ValueError):
        pass
    return False


def result(folder):
    return json.loads((folder / "out/result.json").read_text(encoding="utf-8"))


def run(folder, root, *words):
    """In a process of its own, because it keeps to some processors and takes the signals."""
    code = f"import sys; sys.path.insert(0, {str(HERE)!r}); import daily; sys.exit(daily.main({[str(folder / 'out'), *words]!r}, {str(root)!r}))"
    return subprocess.Popen([sys.executable, "-c", code], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env={**os.environ, "GH_TOKEN": "t", "MY_SECRET": "s"})


def test_daily(folder):
    """Green, red and with its parts; the commit is tested and not what lies beside it; no token gets in; nothing is left."""
    root = made_up(folder, {
        "good": ('grep -q "as in the commit" kept.txt; test -z "${GH_TOKEN:-}${MY_SECRET:-}"; echo "$SEED $PART $WORKERS"; echo x > "$HOME/y"', {"times": 2}),
        "bad": ('echo \'{"sheets": 3, "red": [{"sheet": "s 1", "again": "make s 1", "wrong_part": true}]}\' >> "$TOLD"; exit 1', {})})
    done = run(folder, root, "--cores", "2", "--seed", "7")
    said = done.communicate()[0]
    assert done.returncode == 1, said
    got = result(folder)
    assert got["format"] == daily.FORMAT and got["commit"] == daily.git(root, "rev-parse", "HEAD") and got["seed"] == 7 and got["cores"] == 2 and got["ended"]
    assert {g["name"]: g["is"] for g in got["groups"]} == {"good.1": "green", "good.2": "green", "bad": "red"}, said
    assert got["groups"][-1]["red"] == [{"sheet": "s 1", "again": "make s 1", "wrong_part": True}] and got["groups"][-1]["sheets"] == 3
    assert "7 1 2" in said and os.listdir(folder / "out") == ["result.json"]
    assert run(folder, root, "--only", "good.2").wait() == 0
    assert not [p for p in pathlib.Path(tempfile.gettempdir()).glob(f"{daily.MARK}*") if mine(p)], "a folder is left"
    assert [g["name"] for g in result(folder)["groups"]] == ["good.2"]
    assert run(folder, root, "--only", "goood").wait() == 2


def test_daily_is_cut(folder):
    """At its own limit, and when it is ended from outside: the file says it, and nothing goes on or is left."""
    root = made_up(folder, {"long": ("echo begun; sleep 77.25", {}), "after": ("true", {})})
    assert run(folder, root, "--minutes", "0.02").wait() == 1
    got = {g["name"]: g for g in result(folder)["groups"]}
    assert got["long"]["is"] == got["after"]["is"] == "cut" and "begun" in got["long"]["says"] and "no time left" in got["after"]["says"]
    (folder / "out/result.json").unlink()
    going = run(folder, root)
    for _ in range(200):
        time.sleep(0.05)
        if (folder / "out/result.json").exists() and subprocess.run(["pgrep", "-f", "sleep 77.25"], capture_output=True, check=False).returncode == 0:
            break
    going.send_signal(signal.SIGTERM)
    assert going.wait(30) == 128 + signal.SIGTERM
    got = result(folder)
    assert not got["ended"] and {g["is"] for g in got["groups"]} == {"cut"}
    assert os.listdir(folder / "out") == ["result.json"]
    assert subprocess.run(["pgrep", "-f", "sleep 77.25"], capture_output=True, check=False).returncode == 1, "it still runs"


def listed(**some):
    return {"jobs": {}, "groups": [{"name": n, "about": n, "needs": needs, "paths": [path], "daily": {"run": "true", "sheets": 1, "minutes": m}} for n, (needs, path, m) in some.items()]}


def test_plan(_):
    some = listed(a=(["open"], "a/**", 9), b=(["open"], "b/*.py", 5), c=(["rust"], "a/c.rs", 2), d=(["open"], "d.py", 3))
    assert daily_plan.jobs(some) == [{"name": "open 1", "only": "a,d"}, {"name": "open 2", "only": "b"}, {"name": "rust 1", "only": "c"}]
    assert daily_plan.touched(some, ["a/x/y.rs"]) == ["a"] and daily_plan.touched(some, ["a/c.rs"]) == ["a", "c"]
    assert daily_plan.touched(some, ["b/x/y.py", "readme"]) == [] and daily_plan.touched(some, ["b/y.py"]) == ["b"]
    assert daily_plan.touched(some, ["scripts/daily.py"]) == ["c", "d"], "the shortest of each kind"
    before = json.loads(json.dumps(some))
    before["groups"][1]["daily"]["run"] = "false"
    assert daily_plan.touched(some, ["tests/groups.json"], before) == ["b"]
    whole = groups.load()
    names = [n for job in daily_plan.jobs(whole) for n in job["only"].split(",")]
    assert sorted(names) == sorted(daily.instances(whole)), "each group is in one job"


def test_gather(_):
    """A job that was cut off by GitHub has no result: its groups are cut. A result of another commit or seed counts for nothing."""
    some = listed(a=(["open"], "a", 9), b=(["rust"], "b", 5))
    row = {"name": "a", "about": "a", "is": "green", "sheets": 4, "minutes": 1.0, "run": "true", "red": [], "found": 0, "finds": [], "says": ""}
    one = {"format": daily.FORMAT, "commit": "c", "seed": 1, "cores": 4, "began": "x", "left_out": [], "ended": True, "minutes": 2, "groups": [row]}
    plan = daily_plan.jobs(some)
    got = daily_plan.gathered(some, plan, [one], "c", 1)
    assert [g["is"] for g in got["groups"]] == ["green", "cut"] and not got["ended"] and "ended without a result" in got["groups"][1]["says"]
    got = daily_plan.gathered(some, plan, [one, {**one, "groups": [{**row, "name": "b"}]}], "c", 1)
    assert got["ended"] and {g["is"] for g in got["groups"]} == {"green"}
    got = daily_plan.gathered(some, plan, [one, {**one, "seed": 2, "groups": [{**row, "name": "b"}]}], "c", 1)
    assert got["groups"][1]["is"] == "cut"


def row(name="a", state="red", red=(), says=""):
    return {"name": name, "about": f"about {name}", "is": state, "sheets": 9, "minutes": 1.5, "run": f"run {name}", "red": list(red), "found": 0, "finds": [], "says": says}


def outside_code(text):
    """What GitHub reads as Markdown: without blocks and spans of code, by the rule that a span ends at as many ` as it began with."""
    out, fence = [], None
    for line in text.splitlines():
        ticks = line[:len(line) - len(line.lstrip("`"))]
        if fence:
            fence = None if line == fence else fence
        elif len(ticks) >= 3 and line == f"{ticks}text":
            fence = ticks
        else:
            out.append(line)
    rest, plain = "\n".join(out), ""
    while "`" in rest:
        before, rest = rest.split("`", 1)
        ticks = "`" * (1 + len(rest) - len(rest.lstrip("`")))
        rest, at = rest.lstrip("`"), 0
        while (at := rest.find(ticks, at)) >= 0 and (rest[at + len(ticks):at + len(ticks) + 1] == "`" or rest[at - 1:at] == "`"):
            at += len(ticks) + len(rest[at + len(ticks):]) - len(rest[at + len(ticks):].lstrip("`"))
        assert at >= 0, "a span of code without an end"
        plain, rest = plain + before, rest[at + len(ticks):]
    return plain + rest


def test_issue(_):
    """Red and cut off, with the sheet, how to make it again, the seed and the commits; what others wrote stands in code only."""
    case = {"sheet": EVIL, "again": EVIL, "wrong_part": True}
    head = {"commit": "a" * 40, "seed": 20818, "ended": False}
    labels, text = daily_issue.text(head, [row("levels", "red", [case] * 25, EVIL * 3), row("bars", "cut", says="begun"), row("fine", "green")], since="b" * 40, log=[EVIL, "abc1234 second"])
    assert labels == ["bug", "wrong part"]
    for words in ("seed 20818", "### `levels` is red", "### `bars` is cut off", "**25 sheets give a wrong part without a mark.**", "and 5 more", "last green run, `" + "b" * 40 + "`: 2", "did not come to its end",
                  "Of 3 groups 1 are red and 1 were cut off."):
        assert words in text, (words, text)
    left = outside_code(text)
    for sign in ("@", "#1", "<img", "](", "${{", "::error"):
        assert sign not in left, (sign, left)
    assert "`fine`" not in text
    assert daily_issue.text({"commit": "c", "ended": True}, [row(state="green")]) is None
    labels, _ = daily_issue.text({"commit": "c"}, [row(red=[{**case, "wrong_part": False}])])
    assert labels == ["bug"]


def test_issue_is_short(_):
    """GitHub takes 65536 signs, and a log can be longer."""
    many = [{"sheet": "x" * 400, "again": "y" * 400, "wrong_part": False}] * 30
    _, text = daily_issue.text({"commit": "c"}, [row(f"g{i}", red=many, says="z" * 9000) for i in range(30)])
    assert len(text) < 62000 and text.endswith("The rest is in the result file.\n")
    outside_code(text)


def test_issue_of_a_run(folder):
    """A run of a workflow without a result: the jobs that GitHub names, and the groups of their times."""
    def job(name, conclusion, steps=()):
        return {"name": name, "conclusion": conclusion, "head_sha": "a" * 40, "run_url": "https://api.github.com/repos/a/b/actions/runs/5", "started_at": "2026-12-31T10:00:00Z",
                "completed_at": "2026-12-31T10:20:30Z", "steps": [{"name": n, "conclusion": c} for n, c in steps]}
    (folder / "times/times-open-1").mkdir(parents=True)
    (folder / "times/times-open-1/times-open-1.json").write_text(json.dumps([row("import", "red", says="it is wrong")]))
    (folder / "jobs.json").write_text(json.dumps({"jobs": [job("ok", "success"), job("skip", "skipped"), job(EVIL, "cancelled", [("x", "success"), ("the tests", "cancelled")])]}))
    words = ["--jobs", str(folder / "jobs.json"), "--times", str(folder / "times")]
    code, said = quiet(daily_issue.main, [*words, "--dry"])
    assert code == 0 and said.startswith(f"Title: {daily_issue.TITLE}\nLabels: bug\n"), said
    for part in ("was cut off at its limit, or stopped by hand, after 20.5 minutes, in the step `the tests`", "https://github.com/a/b/actions/runs/5", "### `import` is red", "is not known"):
        assert part in said, (part, said)
    assert "`ok`" not in said and "`skip`" not in said and "@" not in outside_code(said)
    quiet(daily_issue.main, [*words, "--out", str(folder / "text")])
    assert sorted(p.name for p in (folder / "text").iterdir()) == ["body.md", "labels", "title"] and (folder / "text/labels").read_text() == "bug\n"
    (folder / "jobs.json").write_text(json.dumps({"jobs": [job("ok", "success")]}))
    code, said = quiet(daily_issue.main, ["--jobs", str(folder / "jobs.json"), "--out", str(folder / "none")])
    assert code == 0 and "nothing to tell" in said and not (folder / "none").exists()


def test_told(folder):
    os.environ["TOLD"] = str(folder / "told")
    try:
        told.told(3, [("a 1", "make a 1", True)])
        told.told(4, finds=[("b 2: question", "make b 2")])
    finally:
        del os.environ["TOLD"]
    assert groups.told(folder / "told") == (7, [{"sheet": "a 1", "again": "make a 1", "wrong_part": True}], [{"sheet": "b 2: question", "again": "make b 2", "wrong_part": False}])


if __name__ == "__main__":
    os.environ.pop("GITHUB_STEP_SUMMARY", None)
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
        print(f"{name}: ok")
