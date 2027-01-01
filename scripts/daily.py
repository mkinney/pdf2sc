"""All groups of tests at their full size, with new made-up sheets each day (#458), the same on any computer and in made-up-sheets.yml:

python3 scripts/daily.py <folder> [--cores 4] [--seed 20818] [--only levels,looks.2] [--without chrome] [--minutes 40]

It tests the commit that is checked out here, in a copy of its own below <folder>, and writes <folder>/result.json: the commit, the seed, and each
group with its sheets, its minutes, "green", "red" or "cut", and each red sheet with the command that makes it again. The file is there from the
start, with every group as "cut", so it is true also when the run is killed. scripts/daily_issue.py makes the text of an issue from it.

It needs git, python3, node, rustup, a C compiler, bash, and google-chrome for three groups; the net, for packages of Rust, fonts and solidcraft-cli, each
checked by its sum; no token and no root. At its end it ends all that it started and removes its copy, and its folder for small files in the
temporary folder of the system (Chrome makes a socket there, and its path may not be long). What stays are the caches of cargo and the
version of Rust that the tests are built with. --seed is the days since 1970 when it is left out: the same seed makes the same sheets.
Ends with 0 when all is green. Original code."""

import argparse
import concurrent.futures
import datetime
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import groups  # noqa: E402

FORMAT = "pdf2sc daily, 1"
RUST = "1.99.1"  # as in the workflows
MARK = "pdf2sc-daily-"
LONGEST, TIMES = 20, 8  # a group that hangs is cut off after so many minutes, or so many times its own
COMPILE = 'python3 -I plugin/ci/precompile.py "$%s" "$SCRATCH/compiled"'
# What a group needs, and what that needs before it.
BUILDS = {
    "rust": ((), f"rustup toolchain install {RUST} --no-self-update --profile minimal --target wasm32-unknown-unknown"),
    "tools": ((), 'sh plugin/ci/install-tools.sh "$TOOLS"'),
    "fonts": ((), "python3 tests/signs/fonts.py --fetch"),
    "page": (("rust",), 'sh web/build.sh "$PAGE"'),
    "reader": (("rust", "page"), "cargo build --locked --release --package pdf2sc-reader --example read --example sizes\n"
               "cargo build --locked --release --manifest-path tests/charts/tolerances/probe/Cargo.toml --target-dir target/charts-probe\n"
               "cargo build --locked --manifest-path tests/charts/units/probe/Cargo.toml --target-dir target/unit-probe"),
    "open": (("rust", "tools"), 'sh plugin/importer/package.sh "$PACKAGE"\n' + COMPILE % "PACKAGE"),
    "plugin": (("rust", "tools"), '(cd plugin && sh package.sh target/pdf2sc)\nmkdir -p "$PLUGIN/tests"\npython3 -I plugin/ci/cases.py plugin/ci/cases.json "$PLUGIN/tests"\n' + COMPILE % "PLUGIN"),
    "chrome": ((), "google-chrome --version"),
}


def instances(listed):
    """{name: (group, its daily form, PART)}. A group that runs more than once has a name with a number for each time."""
    out = {}
    for group in listed["groups"]:
        form = group.get("daily") or group["merge"]
        times = form.get("times", 1)
        for part in range(times):
            out[f"{group['name']}.{part + 1}" if times > 1 else group["name"]] = group, form, part
    return out


def chosen(listed, only="", without=""):
    """The instances that run. `only`: names, with or without the number."""
    every, names = instances(listed), set(filter(None, only.split(",")))
    some = {n: one for n, one in every.items() if not names or n in names or n.rpartition(".")[0] in names}
    if lost := names - set(some) - {n.rpartition(".")[0] for n in some}:
        raise ValueError(f"no such group: {', '.join(sorted(lost))}")
    if unknown := set(filter(None, without.split(","))) - set(BUILDS):
        raise ValueError(f"--without takes {', '.join(BUILDS)}, not {', '.join(sorted(unknown))}")
    return {n: one for n, one in some.items() if not set(one[0]["needs"]) & set(without.split(","))}


def order(needs):
    """The builds in their order, each once."""
    out = []
    for need in needs:
        out += [n for n in (*order(BUILDS[need][0]), need) if n not in out]
    return out


def environment(work, tmp, cores, seed):
    """Nothing of a token, the folders of the person only for the caches of Rust, and all else in our own folder."""
    home, repo = pathlib.Path.home(), work / "repo"
    env = {k: v for k, v in os.environ.items() if not re.match(r"GITHUB_|GH_|ACTIONS_|CLAUDE|ANTHROPIC", k) and not re.search(r"TOKEN|SECRET|PASSWORD|_KEY$", k)}
    (work / "home").mkdir()
    for name in ("PACKAGE", "PAGE", "SIZES", "PLUGIN", "CARGO_TARGET_DIR"):
        env.pop(name, None)
    env |= {"CARGO_HOME": os.environ.get("CARGO_HOME") or str(home / ".cargo"), "RUSTUP_HOME": os.environ.get("RUSTUP_HOME") or str(home / ".rustup"),
            "HOME": str(work / "home"), "TMPDIR": str(tmp), "TOOLS": str(work / "tools"), "RUSTUP_TOOLCHAIN": RUST, "CARGO_BUILD_JOBS": str(cores),
            "WORKERS": str(cores), "SEED": str(seed), "PART": "0", "PYTHONDONTWRITEBYTECODE": "1", "CARGO_PROFILE_DEV_DEBUG": "0"}
    return env | {"PACKAGE": str(repo / "target/pdf2sc-open"), "PAGE": str(repo / "target/web-page"), "SIZES": str(repo / "target/release/examples/sizes"), "PLUGIN": str(repo / "plugin/target/pdf2sc")}


def git(folder, *words):
    return subprocess.run(["git", "-C", str(folder), *words], check=True, capture_output=True, text=True).stdout.strip()


def copied(root, work):
    """The commit that is checked out, without what is changed beside it, in a repository of its own."""
    commit, repo = git(root, "rev-parse", "HEAD"), work / "repo"
    repo.mkdir()
    git(repo, "init", "-q")
    git(repo, "fetch", "-q", "--depth", "1", pathlib.Path(root).resolve().as_uri(), "HEAD")
    git(repo, "checkout", "-q", "--detach", "FETCH_HEAD")
    if git(repo, "rev-parse", "HEAD") != commit:
        raise RuntimeError("another commit was checked out while this began")
    return commit


def left_over(folder):
    """Folders of runs that were killed, so that they could not remove them."""
    for old in folder.glob(f"{MARK}*"):
        try:
            os.kill(int((old / "pid").read_text()), 0)
        except ProcessLookupError:
            shutil.rmtree(old, ignore_errors=True)
        except (OSError, ValueError):
            pass  # of another person, or just being made


def own_folder(where):
    """A new folder that says whose it is."""
    left_over(where)
    made = pathlib.Path(tempfile.mkdtemp(prefix=MARK, dir=where))
    (made / "pid").write_text(str(os.getpid()))
    return made


class Result:
    """The file, written anew after each group."""

    def __init__(self, file, head, some):
        self.file, self.head, self.start = file, head, time.monotonic()
        self.rows = {n: groups.not_run(n, g["about"], form, "the run ended before this group") for n, (g, form, _) in some.items()}
        self.save()

    def put(self, row):
        self.rows[row["name"]] = {k: v for k, v in row.items() if k != "most"}
        self.save()

    def save(self, ended=False):
        said = {**self.head, "ended": ended, "minutes": round((time.monotonic() - self.start) / 60, 1), "groups": list(self.rows.values())}
        new = self.file.with_suffix(".new")
        new.write_text(json.dumps(said, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        new.replace(self.file)


def build(need, work, env, until):
    print(f"::group::build: {need}", flush=True)
    row = groups.run(f"build {need}", f"what the groups need: {need}", {"run": BUILDS[need][1]}, work / "builds", root=work / "repo", env=env, until=until)
    print(f"::endgroup::\n{row['is']}, {row['minutes']:.1f} min: build {need}", flush=True)
    for program in ("solidcraft-cli", "wasm-tools") if need == "tools" else ():
        for file in (work / "tools").rglob(program):
            if file.is_file():
                env["PATH"] = f"{file.parent}{os.pathsep}{env['PATH']}"
    return row


def go(work, tmp, said, some, result):
    env, begin = environment(work, tmp, said.cores, said.seed), time.monotonic()
    last = begin + said.minutes * 60 if said.minutes else float("inf")
    failed = {}
    for need in order([n for g, *_ in some.values() for n in g["needs"]]):
        before = next((failed[n] for n in BUILDS[need][0] if n in failed), None)
        row = before or build(need, work, env, min(last, time.monotonic() + 60 * 60))
        if row["is"] != "green":
            failed[need] = row

    def one(name, loud):
        group, form, part = some[name]
        if why := next((failed[n] for n in group["needs"] if n in failed), None):
            return {**groups.not_run(name, group["about"], form, f"{why['name']} did not work\n{why['says']}"), "is": why["is"]}
        if time.monotonic() > last:
            return groups.not_run(name, group["about"], form, "the run had no time left for it")
        until = min(last, time.monotonic() + 60 * max(LONGEST, TIMES * form["minutes"]))
        return groups.run(name, group["about"], {k: v for k, v in form.items() if k != "most"}, work / "groups", root=work / "repo", env={**env, "PART": str(part)}, until=until, loud=loud)

    def tell(row):
        result.put(row)
        print(f"{row['is']}, {row['minutes']:.1f} min, {row['sheets'] or '-'} sheets: {row['name']}" + (f"\n{row['says']}" if row["is"] != "green" else ""), flush=True)

    with concurrent.futures.ThreadPoolExecutor(said.cores) as pool:
        for done in concurrent.futures.as_completed([pool.submit(one, n, False) for n, (g, *_) in some.items() if g.get("beside")]):
            tell(done.result())
    for name in (n for n, (g, *_) in some.items() if not g.get("beside")):
        print(f"::group::{name}", flush=True)
        row = one(name, True)
        print("::endgroup::", flush=True)
        tell(row)


def main(words=None, root=groups.ROOT):
    ask = argparse.ArgumentParser(description="Runs all groups of tests at their full size and writes result.json.")
    ask.add_argument("folder", type=pathlib.Path, help="result.json goes there, and for the time of the run all else")
    ask.add_argument("--cores", type=int, default=4, help="so many processors are used, and not more")
    ask.add_argument("--seed", type=int, default=int(time.time() // 86400), help="the made-up sheets of this day; by default the days since 1970")
    ask.add_argument("--only", default="", help="only these groups of tests/groups.json, as in levels,looks.2")
    ask.add_argument("--without", default="", help="leave out the groups that need this, as in chrome; the result says so")
    ask.add_argument("--minutes", type=float, default=0, help="what is not done then is cut off")
    said = ask.parse_args(words)
    if said.cores < 1 or not 0 <= said.seed <= 900000:
        ask.error("--cores is 1 or more, and --seed is 0 to 900000")
    listed = groups.load(pathlib.Path(root) / "tests/groups.json")
    try:
        some = chosen(listed, said.only, said.without)
    except ValueError as why:
        ask.error(str(why))
    folder = said.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    for what in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(what, lambda number, _: sys.exit(128 + number))
    if hasattr(os, "sched_setaffinity"):
        os.sched_setaffinity(0, sorted(os.sched_getaffinity(0))[:said.cores])
    made, result = [], None
    try:
        for where in (folder, pathlib.Path(tempfile.gettempdir())):
            made.append(own_folder(where))
        work, tmp = made
        head = {"format": FORMAT, "commit": git(root, "rev-parse", "HEAD"), "seed": said.seed, "cores": said.cores,
                "began": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                "left_out": sorted(set(chosen(listed, said.only)) - set(some))}
        result = Result(folder / "result.json", head, some)
        copied(root, work)
        go(work, tmp, said, some, result)
        result.save(ended=True)
    finally:
        groups.end_all()
        for _ in range(3):  # a program that is just ending can still write a file
            for one in made:
                shutil.rmtree(one, ignore_errors=True)
    rows = list(result.rows.values())
    groups.show(f"### {len(rows)} groups, {sum(r['sheets'] or 0 for r in rows)} sheets and cases, seed {said.seed}\n\n" + groups.table([{**r, "most": None} for r in rows]))
    return 0 if all(r["is"] == "green" for r in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
