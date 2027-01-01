"""Tests of release.py, notices.py and the release workflow, with made-up files and no network: python3 -I test_release.py

Original code."""

import json
import pathlib
import re
import subprocess
import sys
import tempfile
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import notices  # noqa: E402
import release  # noqa: E402

WORKFLOWS = pathlib.Path(__file__).resolve().parents[2] / ".github/workflows"
GATE = json.dumps({"protection_rules": [{"type": "required_reviewers", "reviewers": [{"type": "User"}]}]})


def refused(words, call, *args):
    try:
        call(*args)
    except release.Refused as why:
        assert words in str(why), why
        return
    raise AssertionError(f"not refused: {words}")


def made_up(folder, version="1.2.3", day="2026-12-31"):
    """A plugin's root and its package folder."""
    root, package = folder / "plugin", folder / "pdf2sc"
    (package / "icons").mkdir(parents=True)
    (package / "tests").mkdir()
    root.mkdir()
    (root / "Cargo.toml").write_text(f'[package]\nversion = "{version}"\nrepository = "https://github.com/a/b"\n')
    (root / "CHANGELOG.md").write_text(f"# Changes\n\n## {version} - {day}\n\nIt is new.\n\n## 1.0.0 - 2026-01-01\n\nOld.\n")
    for name in release.FILES:
        (package / name).write_text(name)
    (package / "plugin.json").write_text(json.dumps({"id": "pdf2sc", "version": version, "updates": {"github": "a/b"}}))
    (package / "tests/case.json").write_text("{}")
    return root, package


def test_pack(folder):
    root, package = made_up(folder)
    out = folder / "out"
    assert release.pack(package, out, root) == "pdf2sc-1.2.3.zip"
    first = (out / "pdf2sc-1.2.3.zip").read_bytes()
    release.pack(package, out, root)
    assert (out / "pdf2sc-1.2.3.zip").read_bytes() == first, "the same files give the same zip"
    text = (out / "NOTES.md").read_text()
    assert text.startswith("It is new.") and "Old." not in text and (out / "SHA256SUMS").read_text().split()[0] in text
    (package / "left-over.txt").write_text("not in the zip")
    (package / "pdf2sc.wasm").write_text("another build")
    release.unpack(out, package)
    assert (package / "pdf2sc.wasm").read_text() == "pdf2sc.wasm" and not (package / "left-over.txt").exists()
    assert (package / "tests/case.json").exists()
    other = folder / "mine"
    other.mkdir()
    (other / "notes.txt").write_text("not ours")
    refused("must have the name of the plugin", release.unpack, out, other)
    assert (other / "notes.txt").exists()
    with zipfile.ZipFile(out / "pdf2sc-1.2.3.zip", "a") as made:
        made.writestr("more.txt", "x")
    refused("not the file that SHA256SUMS names", release.unpack, out, package)


def test_pack_refuses(folder):
    root, package = made_up(folder)
    (package / "pdf2sc.wasm").write_text("x /home/" + "someone/.cargo x")
    refused("a path of the computer", release.pack, package, folder / "out", root)
    (package / "pdf2sc.wasm").write_text("x")
    manifest = json.loads((package / "plugin.json").read_text())
    for change, words in (({"version": "1.2.4"}, "both have to be the same"), ({"updates": {"github": "a/c"}}, "not the repository")):
        (package / "plugin.json").write_text(json.dumps(manifest | change))
        refused(words, release.pack, package, folder / "out", root)


def test_version(folder):
    root, _ = made_up(folder)
    assert release.version_of("v1.2.3", ["page", "v1.2.2", "v0.10.0"], root) == "1.2.3"
    assert release.version_of("v1.2.3", [], root) == "1.2.3"
    for tag in ("page", "1.2.3", "v1.2.4", "v1.2.3-rc1", "main", ""):
        refused("start this on the tag v1.2.3", release.version_of, tag, [], root)
    for newest in ("v1.2.3", "v1.10.0", "2.0.0"):
        refused("is not newer than the released", release.version_of, "v1.2.3", ["v1.0.0", newest], root)
    open_root, _ = made_up(folder / "open", day=release.OPEN)
    refused("write the date there", release.version_of, "v1.2.3", [], open_root)
    refused("needs one part", release.changes, "## 1.2.3 - soon\n\nx\n", "1.2.3")
    refused("needs one part", release.changes, "## 1.2.3 - 2026-12-31\n\n", "1.2.3")


def test_gather(folder):
    """The rows that wait go under the new version, after those that the changelog has; the files go, and the notes have them all."""
    root, package = made_up(folder)
    log, old = root / "CHANGELOG.md", "\n## 1.0.0 - 2026-01-01\n\nOld.\n"
    log.write_text(f"# Changes\n\nAbout.\n\n## The next version - {release.OPEN}\n\n- One.\n{old}")
    (root / "changes").mkdir()
    (root / "changes/20-b.md").write_text("- Three.\n")
    (root / "changes/10-a.md").write_text("- Two.\n")
    refused("raise the version there first", release.collect, "1.2.4", "2026-12-31", root)
    for day in ("soon", "31.12.2026", "20261231", "2026-13-01"):
        refused("is no date", release.collect, "1.2.3", day, root)
    assert release.collect("1.2.3", "2026-12-31", root) == 2
    assert log.read_text() == f"# Changes\n\nAbout.\n\n## 1.2.3 - 2026-12-31\n\n- One.\n- Two.\n- Three.\n{old}"
    assert not list((root / "changes").glob("*"))
    release.pack(package, folder / "out", root)
    assert (folder / "out/NOTES.md").read_text().startswith("- One.\n- Two.\n- Three.\n\n## Install")
    # One that came in after that: the tag is refused, and the same command takes it too, with the new date.
    (root / "changes/30-c.md").write_text("- Four.\n")
    refused("still has 30-c.md", release.version_of, "v1.2.3", [], root)
    assert release.collect("1.2.3", "2027-01-01", root) == 1 and release.version_of("v1.2.3", [], root) == "1.2.3"
    assert "## 1.2.3 - 2027-01-01\n\n- One.\n- Two.\n- Three.\n- Four.\n\n## 1.0.0" in log.read_text()
    # The next version finds no part of its own, and the one after a forgotten version finds two.
    (root / "Cargo.toml").write_text('[package]\nversion = "1.3.0"\n')
    refused("needs one part", release.collect, "1.3.0", "2027-02-01", root)
    (root / "changes/40-d.md").write_text("- Five.\n")
    assert release.collect("1.3.0", "2027-02-01", root) == 1
    assert log.read_text().startswith("# Changes\n\nAbout.\n\n## 1.3.0 - 2027-02-01\n\n- Five.\n\n## 1.2.3 - 2027-01-01\n")
    log.write_text(log.read_text().replace("## 1.3.0", f"## The next version - {release.OPEN}\n\n- x\n\n## 1.3.0"))
    refused("is the version in Cargo.toml raised", release.collect, "1.3.0", "2027-02-01", root)


def test_rows(folder):
    """A new row in the changelog is red and says where it goes. One that is worded anew, one that moves out and a release are not."""
    root, _ = made_up(folder)
    log, start = root / "CHANGELOG.md", f"# Changes\n\nAbout.\n\n## The next version - {release.OPEN}\n\n- One.\n- Two.\n\n## 1.0.0 - 2026-01-01\n\n- Old.\n"
    log.write_text(start)
    git = ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    for words in (["init", "-q"], ["add", "."], ["commit", "-q", "-m", "x"]):
        subprocess.run([*git, *words], cwd=root, check=True)
    for text in (start, start.replace("- Two.", "- Two, and why."), start.replace("- Two.\n", ""), start.replace("About.", "About.\n\nMore."),
                 start.replace("- Old.", "- Old.\n- Forgotten."), start.replace(f"The next version - {release.OPEN}", "1.2.3 - 2026-12-31").replace("- Two.", "- Two.\n- Three.")):
        log.write_text(text)
        release.no_new_row("HEAD", root)
    for text in (start.replace("- One.", "- New.\n- One."), start.replace("- Two.", "- Two.\n- New."), start.replace("## 1.0.0", f"## 1.2.3 - {release.OPEN}\n\n- New.\n\n## 1.0.0")):
        log.write_text(text)
        refused("plugin/changes/<issue>-<slug>.md, and take it out of CHANGELOG.md: - New.", release.no_new_row, "HEAD", root)
    log.write_text(start)
    (root / "changes").mkdir()
    for name, text, words in (("slot.md", "- x\n", "<issue>-<slug>.md"), ("7-Slot.md", "- x\n", "<issue>-<slug>.md"), ("7-slot.txt", "- x\n", "<issue>-<slug>.md"),
                              ("7-slot.md", "x\n", "begins with '- '"), ("7-slot.md", "\n", "begins with '- '")):
        (root / "changes" / name).write_text(text)
        refused(words, release.no_new_row, "HEAD", root)
        (root / "changes" / name).unlink()
    (root / "changes/7-slot.md").write_text("- Builds a slot.\n")
    release.no_new_row("HEAD", root)


def test_gate(_):
    release.gate(GATE)
    for reply in ("", '{"message": "Not Found"}', '{"protection_rules": []}', "[]",
                  '{"protection_rules": [{"type": "branch_policy"}]}', '{"protection_rules": [{"type": "required_reviewers", "reviewers": []}]}'):
        refused("no required reviewer", release.gate, reply)


def test_on_main(folder):
    def git(*args):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *args], cwd=folder, check=True,
                              capture_output=True, text=True).stdout.strip()
    git("init", "-q", "-b", "main")
    for name in ("old", "new"):
        git("commit", "-q", "--allow-empty", "-m", name)
    old, new = git("rev-parse", "HEAD~"), git("rev-parse", "HEAD")
    refused("not on main", release.on_main, new, folder)  # no main was fetched
    git("update-ref", "refs/remotes/origin/main", new)
    release.on_main(old, folder)
    release.on_main(new, folder)
    git("commit", "-q", "--allow-empty", "-m", "beside")
    refused("not on main", release.on_main, git("rev-parse", "HEAD"), folder)


def test_notices(_):
    def package(name, licence, kind="lib"):
        return {"id": name, "name": name, "version": "1.0.0", "license": licence, "targets": [{"kind": [kind]}]}

    def needs(name, *others, kind=None):
        return {"id": name, "deps": [{"pkg": o, "dep_kinds": [{"kind": kind}]} for o in others]}
    metadata = {"packages": [package("ours", "Apache-2.0"), package("a", "MIT OR Apache-2.0"), package("b", "MIT"),
                             package("macro", "MIT", "proc-macro"), package("only-in-macro", "MIT")],
                "resolve": {"root": "ours", "nodes": [needs("ours", "a", "macro"), needs("a", "b"), needs("b"),
                                                      needs("macro", "only-in-macro"), needs("only-in-macro")]}}
    crates = notices.built_in(metadata)
    assert crates == {("a", "1.0.0", "MIT OR Apache-2.0"), ("b", "1.0.0", "MIT")}
    text = "x\n\nCrates\n\n- a 1.0.0 (MIT OR Apache-2.0)\n- b 1.0.0 (MIT)\n\nRust\n\n- Rust 1.99.1: x\n- c 1.0.0 (MIT)\n"
    text += "\n".join(notices.UNICODE).replace("{rust}", "1.99.1")
    assert notices.problems(crates, text, "1.99.1") == []
    assert len(notices.problems(crates, text, "1.99.2")) == 2, "Rust, and its Unicode tables"
    for words in notices.UNICODE:
        assert len(notices.problems(crates, text.replace(words.replace("{rust}", "1.99.1"), ""), "1.99.1")) == 1, words
    assert len(notices.problems(crates, text.replace("- b 1.0.0", "- b 1.0.1"), "1.99.1")) == 2
    copyleft = {("g", "1.0.0", "LGPL-3.0")}
    assert notices.problems(copyleft, text.replace("Crates\n", "Crates\n\n- g 1.0.0 (LGPL-3.0)\n"), "1.99.1")[-1] == "g: the licence LGPL-3.0 needs a look"
    for licence, fine in (("MIT/Apache-2.0", True), ("BSD-3-Clause AND MIT", True), ("GPL-3.0 AND MIT", False), ("GPL-3.0 OR Zlib", True), (None, False)):
        assert notices.allowed(licence) is fine, licence


def test_workflows(_):
    """By hand only, one job that can write, and that one behind the gate; each action by its commit."""
    text = (WORKFLOWS / "plugin-release.yml").read_text(encoding="utf-8")
    assert re.search(r"^on:\n  workflow_dispatch:\npermissions: \{\}\n", text, flags=re.M)
    jobs = dict(re.findall(r"^  (\w+):\n((?:(?:    .*|  #.*)?\n)+)", text.split("\njobs:\n")[1], flags=re.M))
    assert list(jobs) == ["check", "plugin", "page", "draft"], list(jobs)
    assert [name for name, job in jobs.items() if ": write" in job] == ["draft"]
    assert "\n    environment: release\n" in jobs["draft"] and "actions/checkout" not in jobs["draft"]
    assert all("    needs: check\n" in jobs[name] for name in ("plugin", "page")) and "    needs: [plugin, page]\n" in jobs["draft"]
    # What ci.yml gives to the release has passed on Linux, Windows and macOS.
    ci = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
    before, tested = ci.split("\n  tested:\n")
    assert all(f"system: {name}-latest" in before for name in ("windows", "macos")) and "name: plugin-release\n" not in before
    assert "    needs: [changes, rules, code, pack, plugin, roundtrip, rust, reader, signs, compare, open, systems]\n" in tested and "name: plugin-release\n" in tested
    assert tested.count("success") == 12  # one for each of them
    named = re.search(r"^    needs: \[(.*)\]$", tested, flags=re.M)[1].split(", ")
    every = re.findall(r"^  ([\w-]+):$", before.split("\njobs:\n")[1], flags=re.M)
    assert sorted([*named, "send"]) == sorted(every), "a job that nobody waits for"  # `send` has no part in the plugin
    # A newer push stops the older run of the same pull request, and no other run (#328).
    assert "'ci-pull-{0}', github.event.pull_request.number) || format('ci-run-{0}', github.run_id) }}\n" in before
    assert before.count("cancel-in-progress:") == 1 and "\n  cancel-in-progress: ${{ github.event_name == 'pull_request' }}\n" in before
    # A full run of all groups of tests, green on the same commit, comes before anything else (#458); scripts/test_tell.py tries the step.
    assert "made-up-sheets.yml/runs?head_sha=$GITHUB_SHA&event=workflow_dispatch&status=success" in jobs["check"]
    assert "--draft" in jobs["draft"] and "--verify-tag" in jobs["draft"]
    assert not re.search(r"secrets\.|gh release (edit|delete|upload)|git (tag|push)", text)
    for file in ("plugin-release.yml", "ci.yml", "changes.yml", "made-up-sheets.yml", "open.yml", "page-tests.yml", "reader.yml", "rust.yml", "signs.yml", "tell.yml"):
        for used in re.findall(r"uses: (\S+)", (WORKFLOWS / file).read_text(encoding="utf-8")):
            assert used.startswith("./") or re.search(r"@[0-9a-f]{40}$", used), (file, used)


if __name__ == "__main__":
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
        print(f"{name}: ok")
