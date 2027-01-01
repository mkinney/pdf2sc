"""The text of the issue for a run that is red or was cut off (#458). It sends nothing: it has no network and no token.

python3 scripts/daily_issue.py <result.json> [--since <the last green commit>] (--dry | --out <folder>)
python3 scripts/daily_issue.py [<result.json>] [--jobs <jobs.json>] [--times <folder>] [--since <commit>] [--conclusion failure --name CI
    --commit <commit> --run <address>] (--dry | --out <folder>)

The first is for scripts/daily.py. The second is for a run of a workflow: `jobs.json` is the answer of GitHub on the jobs of the run, and the folder
has the times-*.json of scripts/groups.py, when there are some. With --conclusion, what GitHub said about the run itself, a run that is not green is
told also when that answer is empty or names no job, as of a workflow with a mistake in its file. --dry prints the title, the labels and the text. --out writes them as `title`, `labels`
(one in each line) and `body.md`. When all is green there is nothing to tell: nothing is written.

One issue is open at a time. Who sends the text looks for an open issue with this title, and comments there when there is one.
Names, sheets and lines of a log are text of others: they stand in code only, so that they are no link, no mention and no HTML. Original code."""

import argparse
import datetime
import json
import pathlib
import re
import subprocess
import sys

TITLE = "The tests of main are red, or were cut off"
ROOT = pathlib.Path(__file__).resolve().parents[1]
SHEETS, LINES, COMMITS = 20, 25, 40  # the most of a group, of its log and of main
WIDE, MOST = 300, 60000  # signs of a line and of a text; GitHub takes 65536
IS = {"red": "red", "cut": "cut off"}
GREEN = "success", "skipped"
HOW = {"cancelled": "was cut off at its limit, or stopped by hand", "timed_out": "was cut off at its limit", "failure": "is red"}


def clean(text):
    """One line without signs that are not seen."""
    line = "".join(c if c.isprintable() else " " for c in str(text))
    return line if len(line) <= WIDE else line[:WIDE] + " ..."


def longest(text):
    return max([len(run) for run in re.findall("`+", text)], default=0)


def code(text):
    """A text of others within a line."""
    line = clean(text).strip() or "-"
    fence = "`" * (longest(line) + 1)
    return f"{fence} {line} {fence}" if "`" in line else f"{fence}{line}{fence}"


def block(lines):
    """Lines of others as a block."""
    text = "\n".join(clean(line) for line in lines)
    fence = "`" * max(3, longest(text) + 1)
    return f"{fence}text\n{text}\n{fence}"


def commits(since, until):
    """Lines "abc1234 what it says", the newest first, or None when git does not know them."""
    if not all(re.fullmatch(r"[0-9a-f]{7,40}", c or "") for c in (since, until)):
        return None
    done = subprocess.run(["git", "-C", str(ROOT), "log", "--first-parent", "--format=%h %s", f"{since}..{until}"], capture_output=True, text=True, check=False)
    return done.stdout.splitlines() if done.returncode == 0 else None


def of_group(row, short):
    """A red or cut-off group."""
    count = "" if row["sheets"] is None else f" It had {row['sheets']} sheets or cases."
    out = [f"### {code(row['name'])} is {IS[row['is']]}", "", f"{code(row['about'])}, after {row['minutes']:.1f} minutes.{count}", ""]
    for case in row["red"][:SHEETS]:
        out.append(f"- {code(case['sheet'])}" + (": **a wrong part without a mark**" if case["wrong_part"] else "") + f". Again: {code(case['again'])}")
    if len(row["red"]) > SHEETS:
        out.append(f"- and {len(row['red']) - SHEETS} more; the result file has all of them")
    out += ["", f"The whole group: {code(row['run'])}"]
    if row["says"] and not short:
        out += ["", "<details><summary>The last lines of its log</summary>", "", block(row["says"].splitlines()[-LINES:]), "", "</details>"]
    return [*out, ""]


def minutes(job):
    try:
        began, ended = (datetime.datetime.fromisoformat(job[k].replace("Z", "+00:00")) for k in ("started_at", "completed_at"))
    except (AttributeError, KeyError, TypeError, ValueError):
        return ""
    return f", after {(ended - began).total_seconds() / 60:.1f} minutes"


def of_job(job):
    steps = [s["name"] for s in job.get("steps") or () if s.get("conclusion") in HOW]
    return f"- The job {code(job['name'])} {HOW.get(job['conclusion'], 'did not pass')}{minutes(job)}" + (f", in the step {code(steps[0])}" if steps else "")


def body(head, rows, lost, since, log, short):
    """`lost`: the jobs that did not pass. `log`: the commits since `since`, or None."""
    bad = [r for r in rows if r["is"] != "green"]
    wrong = sum(case["wrong_part"] for r in bad for case in r["red"])
    seed = "" if head.get("seed") is None else f", seed {head['seed']}"
    out = [f"Commit {code(head['commit'])}{seed}."]
    if head.get("conclusion"):
        out.append(f"The workflow {code(head.get('name'))} {HOW.get(head['conclusion'], 'did not pass')}. GitHub calls it {code(head['conclusion'])}.")
        if not lost and not bad:
            out.append("GitHub named no job that did not pass: the page of the run says more.")
    if head.get("run"):
        out.append(f"The run: {head['run']}")
    if wrong:
        out.append(f"**{wrong} {'sheet gives' if wrong == 1 else 'sheets give'} a wrong part without a mark.**")
    if not head.get("ended", True):
        out.append("The run did not come to its end.")
    if rows:
        out.append(f"Of {len(rows)} groups {sum(r['is'] == 'red' for r in rows)} are red and {sum(r['is'] == 'cut' for r in rows)} were cut off.")
    out += ["", *(of_job(job) for job in lost[:COMMITS]), ""]
    for row in bad:
        out += of_group(row, short)
    if log is None:
        out.append("Which commits are new since the last green run is not known.")
    else:
        out += [f"### Commits on main since the last green run, {code(since)}: {len(log)}", "", block(log[:COMMITS]) if log else "None: this commit was green before."]
        out += [f"and {len(log) - COMMITS} more"] if len(log) > COMMITS else []
    return re.sub(r"\n{3,}", "\n\n", "\n".join(out)).strip() + "\n"


def text(head, rows, jobs=(), since=None, log=None):
    """(the labels, the text), or None when all is green. `head`: commit, seed, run (an address of GitHub), ended, name and conclusion of the run."""
    lost = [j for j in jobs if j.get("conclusion") not in GREEN]
    if not lost and head.get("conclusion") in (None, *GREEN) and head.get("ended", True) and all(r["is"] == "green" for r in rows):
        return None
    made = body(head, rows, lost, since, log, False)
    if len(made) > MOST:
        made = body(head, rows, lost, since, log, True)
    if len(made) > MOST:  # without the logs only lists are left, so a cut before a point of a list is not within a block
        made = made[:MOST].rpartition("\n- ")[0] + "\n\nThe rest is in the result file.\n"
    wrong = any(case["wrong_part"] for r in rows if r["is"] != "green" for case in r["red"])
    return ["bug", *(["wrong part"] if wrong else [])], made


def load(said):
    """(head, rows, jobs)"""
    head, rows, jobs = {"commit": said.commit or "unknown", "run": said.run, "name": said.name, "conclusion": said.conclusion}, [], []
    if said.jobs:
        try:
            jobs = json.loads(said.jobs.read_text(encoding="utf-8"))["jobs"] or []
        except (KeyError, TypeError, ValueError):
            if not said.conclusion:
                raise
    if jobs:
        first = jobs[0]
        run = re.fullmatch(r"https://api\.github\.com/repos/([\w.-]+/[\w.-]+/actions/runs/\d+)", first.get("run_url", ""))
        head |= {"commit": said.commit or first.get("head_sha", "unknown"), "run": said.run or run and f"https://github.com/{run[1]}"}
    if said.times:
        rows = [row for file in sorted(said.times.rglob("times-*.json")) for row in json.loads(file.read_text(encoding="utf-8"))]
    if said.result:
        result = json.loads(said.result.read_text(encoding="utf-8"))
        if result.get("format") != "pdf2sc daily, 1":
            sys.exit(f"{said.result} is no result of scripts/daily.py that this script knows")
        head, rows = head | {k: result[k] for k in ("commit", "seed", "ended")}, result["groups"]
    return head, rows, jobs


def main(words=None):
    ask = argparse.ArgumentParser(description="Makes the text of the issue for a run that is red or was cut off. It sends nothing.")
    ask.add_argument("result", nargs="?", type=pathlib.Path, help="the result.json of scripts/daily.py")
    ask.add_argument("--jobs", type=pathlib.Path, help="beside it or in its place: the answer of GitHub on the jobs of a run")
    ask.add_argument("--times", type=pathlib.Path, help="with --jobs: the folder with its times-*.json")
    ask.add_argument("--conclusion", help="what GitHub says about the whole run, as in failure; it is enough alone")
    ask.add_argument("--name", help="with --conclusion: the name of the workflow")
    ask.add_argument("--commit", help="with --conclusion: the commit of the run")
    ask.add_argument("--run", help="with --conclusion: the address of the run")
    ask.add_argument("--since", help="the commit of the last green run")
    how = ask.add_mutually_exclusive_group(required=True)
    how.add_argument("--dry", action="store_true", help="only print it")
    how.add_argument("--out", type=pathlib.Path, help="write title, labels and body.md there")
    said = ask.parse_args(words)
    if not (said.result or said.jobs or said.conclusion):
        ask.error("give a result.json, --jobs or --conclusion")
    head, rows, jobs = load(said)
    made = text(head, rows, jobs, said.since, commits(said.since, head["commit"]))
    if made is None:
        print("all is green: there is nothing to tell")
        return 0
    labels, words_of_it = made
    if said.dry:
        print(f"Title: {TITLE}\nLabels: {', '.join(labels)}\n\n{words_of_it}")
        return 0
    said.out.mkdir(parents=True, exist_ok=True)
    for name, what in (("title", TITLE + "\n"), ("labels", "\n".join(labels) + "\n"), ("body.md", words_of_it)):
        (said.out / name).write_text(what, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
