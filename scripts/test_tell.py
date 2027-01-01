"""Tests of tell.yml, and of the look for a green full run in plugin-release.yml, with a made-up `gh` (#458): python3 scripts/test_tell.py
The shell is taken out of the workflow as it stands there. Nothing is sent. Original code."""

import json
import os
import pathlib
import re
import subprocess
import tempfile
import textwrap

WORKFLOWS = pathlib.Path(__file__).resolve().parents[1] / ".github/workflows"
TELL = (WORKFLOWS / "tell.yml").read_text(encoding="utf-8")
# It writes down what it was asked, and answers what the file of this name in $ANSWERS says.
GH = """#!/usr/bin/env python3
import json, os, sys
with open(os.environ["ASKED"], "a") as out:
    out.write(json.dumps(sys.argv[1:]) + "\\n")
said = " ".join(sys.argv)
name = "create" if sys.argv[1:3] == ["issue", "create"] else "list" if "--paginate" in sys.argv else "runs" if "actions/workflows/" in said else "jobs" if "/jobs?" in said else "other"
file = os.path.join(os.environ["ANSWERS"], name)
if os.path.exists(file + ".once"):  # it fails only the first time, and says something all the same
    os.remove(file + ".once")
    sys.exit(print('{"message": "Server Error"}') or 1)
if os.path.exists(file):
    print(open(file).read(), end="")
sys.exit(1 if os.path.exists(file + ".fails") else 0)
"""
RUN = {"RUN": "5", "WORKFLOW": "7", "NAME": "CI", "CONCLUSION": "failure", "COMMIT": "a" * 40}


def shell(text, step):
    """The `run` of a step."""
    part = text.split(f"      - name: {step}\n")[1]
    return textwrap.dedent(re.split(r"(?m)^(?=      - |  \S)", part.split("        run: |\n")[1])[0])


def ran(folder, script, answers):
    """(the code, what was asked of gh, what it said), with the shell that GitHub uses."""
    (folder / "bin").mkdir(exist_ok=True)
    (folder / "bin/gh").write_text(GH)
    (folder / "bin/sleep").write_text("#!/bin/sh\n")
    for program in ("gh", "sleep"):
        (folder / "bin" / program).chmod(0o755)
    there, asked = folder / "answers", folder / "asked"
    there.mkdir(exist_ok=True)
    for old in [*there.iterdir(), *([asked] if asked.exists() else [])]:
        old.unlink()
    for name, what in answers.items():
        (there / name).write_text(what)
    env = {**os.environ, "PATH": f"{folder / 'bin'}:{os.environ['PATH']}", "ASKED": str(asked), "ANSWERS": str(there), "GH_REPO": "a/b", "GITHUB_SHA": "c" * 40, "TAG": "v1.2.3", **RUN}
    done = subprocess.run(["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", script], cwd=folder, env=env, capture_output=True, text=True, check=False)
    return done.returncode, [json.loads(line) for line in asked.read_text().splitlines()] if asked.exists() else [], done.stdout + done.stderr


def test_rights(_):
    """One job writes, and only issues; it has no code; no text of others stands in the shell; nothing of a pull request gets here."""
    text, tell = TELL.split("\n  tell:\n")
    assert TELL.count(": write") == 1 and "      issues: write\n" in tell and "permissions: {}\n" in text
    assert "checkout" not in tell and "python" not in tell and "secrets." not in TELL
    for job in (text, tell):
        for run in job.split("run: |\n")[1:]:
            assert "${{" not in run.split("\n      - ")[0]
    assert "event != 'pull_request' &&" in text and "head_repository.full_name == github.repository" in text and "branches: [main]" in text
    assert all(re.search(r"@[0-9a-f]{40}$", used) for used in re.findall(r"uses: (\S+)", TELL))
    # Each red run waits for its turn, and a green one, whose job `text` is skipped, does not stand in the queue.
    assert "concurrency:" not in text and "    concurrency: {group: tell, cancel-in-progress: false, queue: max}\n" in tell and "    needs: text\n" in tell
    names = re.search(r"workflows: \[(.*)\]", TELL)[1].split(", ")
    there = {re.search(r"^name: (.*)$", f.read_text(encoding="utf-8"), re.M)[1] for f in WORKFLOWS.glob("*.yml")}
    assert set(names) <= there, names


def test_tell(folder):
    script = shell(TELL, "Comment in the open issue, or open it")
    evil = 'levels $(touch hacked) `touch hacked` "; touch hacked; #'
    (folder / "text").mkdir()
    for name, what in (("title", "The title\n"), ("labels", "bug\nwrong part\n"), ("body.md", evil)):
        (folder / "text" / name).write_text(what)
    code, asked, said = ran(folder, script, {"create": "https://github.com/a/b/issues/12\n"})
    assert code == 0, said
    assert asked[1] == ["issue", "create", "--title", "The title", "--body-file", "text/body.md", "--label", "bug"]
    assert [a[-1] for a in asked[2:]] == ["labels[]=bug", "labels[]=wrong part"] and all("repos/a/b/issues/12/labels" in a for a in asked[2:])
    # An issue is open: a comment in the oldest, and no second issue.
    code, asked, said = ran(folder, script, {"list": "31\n9\n"})
    assert code == 0, said
    assert asked[1] == ["issue", "comment", "9", "--body-file", "text/body.md"] and not any("create" in a for a in asked)
    # When GitHub does not answer, it is asked once more, and then nothing is opened, or there would be one more each time.
    code, asked, _ = ran(folder, script, {"list": "", "list.fails": ""})
    assert code != 0 and len(asked) == 2 and not any("create" in a for a in asked)
    for what in ("list", "other"):
        code, asked, said = ran(folder, script, {"list": "9\n", f"{what}.once": ""})
        assert code == 0 and ["issue", "comment", "9", "--body-file", "text/body.md"] in asked and not any("create" in a for a in asked), said
    code, asked, said = ran(folder, script, {"create": "https://github.com/a/b/issues/12\n", "create.once": ""})
    assert code == 0 and [a[0] for a in asked].count("issue") == 2 and sum("--paginate" in a for a in asked) == 2, "it looks for an open issue again before the second try"
    assert not (folder / "hacked").exists()


def test_text(folder):
    """Each run that is not green gives a text: with the answer of GitHub, after a second try, with no job in it, and with no answer at all."""
    script = shell(TELL, "What the run says")
    (folder / "scripts").symlink_to(WORKFLOWS.parents[1] / "scripts")
    job = {"name": "open", "conclusion": "cancelled", "head_sha": "a" * 40, "run_url": "https://api.github.com/repos/a/b/actions/runs/5", "steps": []}
    jobs, none = json.dumps({"jobs": [job]}), "GitHub named no job"
    for answers, words in (({"jobs": jobs, "runs": "b" * 40}, "The job `open` was cut off"), ({"jobs": jobs, "jobs.once": ""}, "The job `open` was cut off"), ({"jobs": '{"jobs": []}'}, none),
                           ({"jobs": '{"jobs": null}'}, none), ({"jobs": ""}, none), ({"jobs": json.dumps({"jobs": [{**job, "conclusion": "success"}]})}, none),
                           ({n: "" for n in ("jobs.fails", "runs.fails", "other.fails")}, none), ({"jobs": '{"jobs": [3]}'}, none)):
        subprocess.run(["rm", "-rf", *(str(folder / made) for made in ("kept", "text", "jobs.json"))], check=True)
        code, _, said = ran(folder, script, answers)
        assert code == 0, (answers, said)
        body = (folder / "text/body.md").read_text()
        for part in (words, "The workflow `CI` is red. GitHub calls it `failure`.", "Commit `" + "a" * 40, "https://github.com/a/b/actions/runs/5"):
            assert part in body, (answers, part, body)


def test_release(folder):
    """Only with a green full run on the same commit; else it says how to start one."""
    script = shell((WORKFLOWS / "plugin-release.yml").read_text(encoding="utf-8"), "All groups of tests at their full size are green on this commit (#458)")
    code, asked, said = ran(folder, script, {"runs": "https://github.com/a/b/actions/runs/5\n"})
    assert code == 0 and "the full run: https" in said
    address = asked[0][1]
    assert "made-up-sheets.yml/runs?" in address and f"head_sha={'c' * 40}" in address and "status=success" in address and "event=workflow_dispatch" in address
    for answers in ({}, {"runs": ""}, {"runs": "", "runs.fails": ""}):
        code, _, said = ran(folder, script, answers)
        assert code == 1 and "gh workflow run made-up-sheets.yml --ref v1.2.3" in said


if __name__ == "__main__":
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
        print(f"{name}: ok")
