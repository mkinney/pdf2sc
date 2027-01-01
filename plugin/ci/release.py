"""The file that SolidCraft installs, and what has to be true before a release (docs/decisions/7-release.md):

python3 -I release.py pack <package folder> <out folder>      pdf2sc-<version>.zip, SHA256SUMS and NOTES.md
python3 -I release.py unpack <out folder> <package folder>    the package folder gets the files of that zip back; its tests stay
python3 -I release.py check <tag> <commit> <released tags, one in a line> <GitHub's reply about the environment>
python3 -I release.py gather <version> <date>     for the pull request of a release: the files in plugin/changes/ go into CHANGELOG.md
python3 -I release.py rows <old commit>           is each of those files right, and has CHANGELOG.md no new row that belongs there? (#600)

What SolidCraft asks of the file: its docs/plugins.md, v0.68.0, "Installing" and "Updates". The rules "the tag is on main",
"the version is newer than each released one" and "one zip with a known sum" are those of the plugin releases of
mkinney/CamCraftLabs (Apache-2.0), written again. Original code."""

import datetime
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib
import zipfile

PLUGIN = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PLUGIN.parent / "scripts"))
import gather  # noqa: E402

FILES = ("plugin.json", "LICENSE", "THIRD-PARTY.txt", "icons/pdf2sc.svg", "pdf2sc.wasm")
MOST = 16 * 1024 * 1024  # what SolidCraft's installer takes for one file
OPEN = "not released"
VERSION = r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"


class Refused(Exception):
    pass


def number(text):
    """(1, 2, 3) of 1.2.3 or v1.2.3; None for everything else, such as the tag `page`."""
    found = re.fullmatch(f"v?{VERSION}", text)
    return tuple(int(n) for n in found.groups()) if found else None


def changes(text, version):
    """(date or "not released", what stands below) of this version in the changelog."""
    parts = re.split(rf"^## ({VERSION}) - ({OPEN}|\d{{4}}-\d\d-\d\d)$", text, flags=re.M)
    found = [(parts[i + 4], parts[i + 5].strip()) for i in range(1, len(parts), 6) if parts[i] == version]
    if len(found) != 1 or not found[0][1]:
        raise Refused(f'CHANGELOG.md needs one part "## {version} - <date>" or "## {version} - {OPEN}", with text below')
    return found[0]


def waiting(root=PLUGIN):
    """(the files in changes/, their rows), in the order of their names. Anything else there would be lost without a word, so it is refused."""
    found = sorted((root / "changes").glob("*"))
    for file in found:
        if not re.fullmatch(r"\d+-[a-z0-9][a-z0-9-]*\.md", file.name):
            raise Refused(f"plugin/changes/{file.name}: the name has to be <issue>-<slug>.md, with small letters, digits and - only")
    try:
        return found, gather.changes(root / "changes")
    except gather.Wrong as why:
        raise Refused(f"plugin/changes/{why}") from None


def parts_of(text):
    """What stands before the first version, and [heading, text] of each."""
    first, *rest = re.split(r"^(## .*)$", text, flags=re.M)
    return first, [list(pair) for pair in zip(rest[::2], rest[1::2])]


def dated(heading):
    return re.search(r" - \d{4}-\d\d-\d\d$", heading) is not None


def open_rows(text):
    """The lines of the changelog that are in no released version."""
    return [line for heading, body in parts_of(text)[1] if not dated(heading) for line in body.splitlines() if line.strip()]


def no_new_row(old, root=PLUGIN):
    """A row there clashes with that of the next pull request. One that is only worded anew is no new one, so the count decides."""
    waiting(root)
    before = open_rows(subprocess.run(["git", "show", f"{old}:./CHANGELOG.md"], cwd=root, check=True, capture_output=True, encoding="utf-8").stdout)
    now = open_rows((root / "CHANGELOG.md").read_text(encoding="utf-8"))
    if len(now) > len(before):
        new = next(line for line in now if now.count(line) > before.count(line))
        raise Refused("plugin/CHANGELOG.md has a new row in its part that is not released. Move it, as it is, into a file of its own, "
                      f"plugin/changes/<issue>-<slug>.md, and take it out of CHANGELOG.md: {new[:100]}")


def collect(version, day, root=PLUGIN):
    """Writes the rows that wait under this version, with its date, and removes their files. How many files. Again, when more came in before the tag."""
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    if version != cargo:
        raise Refused(f"plugin/Cargo.toml says {cargo}, not {version}: raise the version there first")
    try:
        fine = datetime.date.fromisoformat(day).isoformat() == day
    except ValueError:
        fine = False
    if not fine:
        raise Refused(f"{day!r} is no date such as 2026-12-31")
    files, rows = waiting(root)
    first, parts = parts_of((root / "CHANGELOG.md").read_text(encoding="utf-8"))
    mine = [part for part in parts if part[0].startswith(f"## {version} - ")]
    top = [part for part in parts if not dated(part[0]) and part not in mine]
    if len(mine) + len(top) > 1:
        raise Refused(f"CHANGELOG.md has a part for {version} and another one that is not released: is the version in Cargo.toml raised?")
    if not mine + top:
        parts.insert(0, ["", ""])
    part = (mine + top or parts)[0]
    body = part[1].strip()
    between = "\n" if body.splitlines()[-1:] and body.splitlines()[-1].startswith("- ") else "\n\n"
    part[:] = f"## {version} - {day}", f"\n\n{between.join(filter(None, (body, rows.strip())))}\n\n"
    text = (first + "".join(heading + body for heading, body in parts)).rstrip() + "\n"
    changes(text, version)  # refuses a version without a word
    (root / "CHANGELOG.md").write_text(text, encoding="utf-8", newline="\n")
    for file in files:
        file.unlink()
    return len(files)


def notes(text, version, name, checksum):
    return f"""{changes(text, version)[1]}

## Install

In SolidCraft, **Preferences > Plugins > Install from URL…**, paste `mkinney/pdf2sc@v{version}`. Or download `{name}`, do not unpack it, and choose **Install plugin…** there. All steps, also for updating and removing: [docs/plugin.md](https://github.com/mkinney/pdf2sc/blob/v{version}/docs/plugin.md#install-update-remove).

SHA-256 of `{name}`: `{checksum}`
"""


def pack(package, out, root=PLUGIN):
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    data = {name: (package / name).read_bytes() for name in FILES}
    manifest = json.loads(data["plugin.json"])
    version = manifest["version"]
    if version != cargo["version"] or number(version) is None or version.startswith("v"):
        raise Refused(f"plugin.json says version {version}, Cargo.toml {cargo['version']}: both have to be the same, such as 1.2.3")
    if f"https://github.com/{manifest['updates']['github']}" != cargo["repository"]:
        raise Refused("updates.github in plugin.json is not the repository of Cargo.toml: SolidCraft would look there for updates")
    for name, content in data.items():
        if len(content) > MOST:
            raise Refused(f"{name} is larger than SolidCraft takes")
        if re.search(rb"/(home|Users)/|[A-Z]:\\Users\\", content):
            raise Refused(f"{name} has a path of the computer that built it")
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    name = f"{manifest['id']}-{version}.zip"
    with zipfile.ZipFile(out / name, "w", zipfile.ZIP_DEFLATED) as made:
        for file, content in data.items():
            entry = zipfile.ZipInfo(file, (1980, 1, 1, 0, 0, 0))  # no time of the build
            entry.external_attr = 0o100644 << 16
            made.writestr(entry, content, zipfile.ZIP_DEFLATED)
    checksum = hashlib.sha256((out / name).read_bytes()).hexdigest()
    (out / "SHA256SUMS").write_text(f"{checksum}  {name}\n", encoding="utf-8")
    (out / "NOTES.md").write_text(notes((root / "CHANGELOG.md").read_text(encoding="utf-8"), version, name, checksum), encoding="utf-8")
    return name


def the_zip(out):
    """The one zip of the folder, only with the sum that stands beside it."""
    checksum, name = (out / "SHA256SUMS").read_text(encoding="utf-8").split()
    if [f.name for f in out.glob("*.zip")] != [name] or hashlib.sha256((out / name).read_bytes()).hexdigest() != checksum:
        raise Refused(f"{name} is not the file that SHA256SUMS names")
    return out / name


def unpack(out, package):
    """Every test after this one runs on the files that a person gets. A file that the zip lacks is missing then."""
    if package.resolve().name != "pdf2sc":
        raise Refused(f"the package folder is emptied first, so it must have the name of the plugin, pdf2sc: {package}")
    file = the_zip(out)
    for old in package.iterdir():
        if old.name != "tests":
            shutil.rmtree(old) if old.is_dir() else old.unlink()
    with zipfile.ZipFile(file) as made:
        if sorted(made.namelist()) != sorted(FILES):
            raise Refused(f"{file.name} holds other files than {', '.join(FILES)}")
        made.extractall(package)


def on_main(commit, repository=PLUGIN):
    """Only what was merged is released: the workflow runs as it stands at the tag, so a tag beside main is refused."""
    if subprocess.run(["git", "merge-base", "--is-ancestor", commit, "refs/remotes/origin/main"], cwd=repository, check=False,
                      capture_output=True).returncode:
        raise Refused(f"commit {commit} is not on main")


def gate(reply):
    """GitHub makes a missing environment by itself, with no gate at all. So it has to be there and ask a person."""
    try:
        rules = json.loads(reply).get("protection_rules") or []
    except (ValueError, AttributeError):
        rules = []
    if not any(rule.get("type") == "required_reviewers" and rule.get("reviewers") for rule in rules):
        raise Refused("the environment `release` is missing or has no required reviewer (Settings > Environments)")


def version_of(tag, released, root=PLUGIN):
    """The version of the tag, when Cargo.toml and a dated part of the changelog have it and nothing newer is out."""
    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    if number(tag) is None or tag != f"v{version}":
        raise Refused(f"the tag is {tag!r}, and plugin/Cargo.toml says {version}: start this on the tag v{version}")
    if changes((root / "CHANGELOG.md").read_text(encoding="utf-8"), version)[0] == OPEN:
        raise Refused(f'plugin/CHANGELOG.md still says "{OPEN}" at {version}: write the date there before the tag')
    if files := waiting(root)[0]:
        raise Refused(f"plugin/changes/ still has {files[0].name}, which the notes would lack: python3 -I plugin/ci/release.py gather {version} <date>")
    newest = max(filter(None, map(number, released)), default=None)
    if newest and newest >= number(version):
        raise Refused(f"{version} is not newer than the released {'.'.join(map(str, newest))}")
    return version


def main(what, *args):
    if what == "pack":
        print(f"packed {pack(pathlib.Path(args[0]), pathlib.Path(args[1]))}")
    elif what == "unpack":
        unpack(pathlib.Path(args[0]), pathlib.Path(args[1]))
        print("the package folder has the files of the zip")
    elif what == "check":
        tag, commit, released, environment = args
        on_main(commit)
        version = version_of(tag, released.split())
        gate(environment)
        print(f"{version} can be built as a draft")
    elif what == "gather":
        print(f"{collect(*args)} files of plugin/changes/ are in CHANGELOG.md now, and gone")
    elif what == "rows":
        no_new_row(*args)
        print("CHANGELOG.md has no new row, and each file of plugin/changes/ is right")
    else:
        raise Refused(__doc__)


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except Refused as why:
        sys.exit(f"refused: {why}")
