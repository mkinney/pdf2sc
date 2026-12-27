"""solidcraft-workshop.json, by which the SolidCraft Workshop lists the plugin (#144, docs/decisions/7-release.md):

python3 -I workshop.py write <package folder>                 takes over what the plugin says itself
python3 -I workshop.py check <package folder> <out folder>    refuses what the Workshop would refuse, and each difference

<package folder> is that of package.sh, <out folder> that of `release.py pack`. The Workshop reads the file from `main` before it
looks at a release, so it stands in the repository, and no release can fill it in later. The rules are those of the
Workshop's page of 2026-12-27, https://github.com/tangency-labs/workshop-docs/blob/main/docs/manifest.md. Original code."""

import json
import pathlib
import re
import subprocess
import sys
import tomllib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from release import Refused, number, the_zip  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAME = "solidcraft-workshop.json"
NEEDED = {"schema", "id", "name", "kind", "version", "licence", "min_app_version", "summary", "permissions", "files"}
FIELDS = NEEDED | {"description", "category", "tags"}
LICENCES = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense", "MPL-2.0", "GPL-3.0"}
CATEGORIES = {"brackets", "enclosures", "tools", "organizers", "mechanical", "home", "hobby", "electronics", "generators",
              "parts", "importers", "productivity", "other"}
PERMISSION = r"files:read|files:write|input_folder|clock|settings|commands:[a-z_]+"
START = {".png": rb"\x89PNG\r\n\x1a\n", ".jpg": rb"\xff\xd8\xff", ".jpeg": rb"\xff\xd8\xff", ".gif": rb"GIF8[79]a", ".webp": rb"RIFF....WEBP"}
MB = 1024 * 1024
MOST_FILES, MOST_PICTURE, MOST_PACKAGE, MOST_TEXT = 20, 10 * MB, 100 * MB, 200 * 1024


def of_the_plugin(package, root=ROOT):
    """What nobody writes a second time: each comes from the plugin.json that SolidCraft reads, the licence from Cargo.toml."""
    plugin = json.loads((package / "plugin.json").read_text(encoding="utf-8"))
    if plugin["runtime"].get("permissions"):
        raise Refused(f"the plugin asks for permissions now: say here which of them {NAME} has to name")
    cargo = tomllib.loads((root / "plugin/Cargo.toml").read_text(encoding="utf-8"))["package"]
    return {"id": plugin["id"], "name": plugin["name"], "version": plugin["version"], "licence": cargo["license"],
            "min_app_version": plugin["min_host_version"], "permissions": []}, f"{plugin['id']}-{plugin['version']}.zip"


def fields(m):
    """Each field by itself."""
    def text(key, low, high):
        value = m.get(key)
        return isinstance(value, str) and low <= len(value) <= high and "\n" not in value
    tags, permissions = m.get("tags", []), m.get("permissions")
    rules = {
        f"unknown fields: {', '.join(sorted(m.keys() - FIELDS))}": m.keys() <= FIELDS,
        f"missing fields: {', '.join(sorted(NEEDED - m.keys()))}": NEEDED <= m.keys(),
        "schema is 1": m.get("schema") == 1 and m.get("schema") is not True,
        "id: 1 to 64 small letters, digits and dashes": text("id", 1, 64) and re.fullmatch(r"[a-z0-9-]+", m["id"]),
        "name: 2 to 80 characters": text("name", 2, 80),
        "kind is plugin": m.get("kind") == "plugin",
        "version: such as 1.2.3": text("version", 5, 40) and number(m["version"]) and m["version"][0] != "v",
        "min_app_version: such as 1.2.3": text("min_app_version", 5, 40) and number(m["min_app_version"]) and m["min_app_version"][0] != "v",
        "licence: one that the Workshop takes for code": m.get("licence") in LICENCES,
        "summary: one line of 4 to 160 characters": text("summary", 4, 160),
        "description: the path of a Markdown file": "description" not in m or text("description", 4, 200) and m["description"].endswith(".md"),
        "category: one of the Workshop's": m.get("category", "other") in CATEGORIES,
        "tags: at most 10, each of 1 to 30 small letters, digits and dashes, none twice": isinstance(tags, list) and len(tags) <= 10
        and all(isinstance(t, str) and re.fullmatch(r"[a-z0-9-]{1,30}", t) for t in tags) and len(set(tags)) == len(tags),
        "permissions: those that the Workshop knows": isinstance(permissions, list)
        and all(isinstance(p, str) and re.fullmatch(PERMISSION, p) for p in permissions),
    }
    return [words for words, right in rules.items() if not right]


def inside(path, kept):
    """A file that git has under exactly this name: a tag holds nothing else, and a Mac does not see a wrong capital."""
    return isinstance(path, str) and not path.startswith("/") and ".." not in path.split("/") and path in kept


def files(m, kept, root):
    """(what is wrong, the pictures, the packages) of the list of files."""
    listed = m.get("files")
    if not isinstance(listed, list) or not 1 <= len(listed) <= MOST_FILES:
        return [f"files: 1 to {MOST_FILES} entries"], [], []
    wrong, pictures, packages = [], [], []
    for i, entry in enumerate(listed):
        if not isinstance(entry, dict) or set(entry) not in ({"path", "role"}, {"asset", "role"}):
            wrong.append(f"files.{i}: a role, and either a path or an asset")
        elif entry["role"] == "package":
            packages.append(entry.get("asset"))
        elif entry["role"] != "image" or "path" not in entry:
            wrong.append(f"files.{i}: only the package, from the release, and pictures, from the repository")
        elif not inside(entry["path"], kept):
            wrong.append(f"{entry['path']}: git has no file with exactly this name")
        else:
            pictures.append(entry["path"])
            data = (root / entry["path"]).read_bytes()
            start = START.get(pathlib.PurePosixPath(entry["path"]).suffix)
            if start is None or not re.match(start, data, flags=re.S):
                wrong.append(f"{entry['path']}: not the kind of picture that its name says, or none that the Workshop takes")
            if len(data) > MOST_PICTURE:
                wrong.append(f"{entry['path']}: more than 10 MB")
    names = [pathlib.PurePosixPath(p).name for p in pictures]
    if not pictures:
        wrong.append("no picture: a plugin without one has no cover")
    if len(set(names)) != len(names):
        wrong.append("two pictures have the same file name: the Workshop finds those of the text by it")
    if len(packages) != 1:
        wrong.append("exactly one package")
    return wrong, pictures, packages


def text_of(m, kept, pictures, root):
    """The long text: it is there, and each picture in it is one of the list, else the Workshop leaves it out."""
    path = m.get("description", "README.md")
    if not inside(path, kept):
        return [f"{path}: git has no file with exactly this name"]
    data = (root / path).read_bytes()
    wrong = [f"{path}: more than 200 KB"] if len(data) > MOST_TEXT else []
    listed = {(root / p).resolve() for p in pictures}
    for shown in re.findall(r"!\[[^\]]*\]\(([^)\s]+)", data.decode("utf-8")):
        if (root / path).parent.joinpath(shown).resolve() not in listed:
            wrong.append(f"{path} shows {shown}, which is not in files")
    return wrong


def problems(m, own, asset, kept, root=ROOT):
    if not isinstance(m, dict):
        return ["no JSON object"]
    wrong, pictures, packages = files(m, kept, root)
    wrong = fields(m) + wrong + text_of(m, kept, pictures, root)
    wrong += [f"{key} is {m.get(key)!r}, and the plugin says {value!r}" for key, value in own.items() if m.get(key) != value]
    if packages != [asset]:
        wrong.append(f"the package is {packages}, and the plugin is packed as {asset}")
    return wrong


def write(package, root=ROOT):
    own, asset = of_the_plugin(package, root)
    m = json.loads((root / NAME).read_text(encoding="utf-8"))
    m.update(own)
    for entry in m["files"]:
        if entry["role"] == "package":
            entry["asset"] = asset
    (root / NAME).write_text(json.dumps(m, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def check(package, out, root=ROOT):
    own, asset = of_the_plugin(package, root)
    kept = set(subprocess.run(["git", "ls-files", "-z"], cwd=root, capture_output=True, text=True, check=True).stdout.split("\0"))
    try:
        m = json.loads((root / NAME).read_text(encoding="utf-8"))
    except ValueError as why:
        raise Refused(f"{NAME} is no JSON: {why}") from why
    wrong = problems(m, own, asset, kept, root)
    packed = the_zip(out)  # with the sum that stands beside it; the draft is compared with the same sum
    if packed.name != asset:
        wrong.append(f"{packed.name} was packed, not {asset}")
    if packed.stat().st_size > MOST_PACKAGE:
        wrong.append(f"{packed.name}: more than 100 MB")
    if wrong:
        raise Refused(f"{NAME}:\n  " + "\n  ".join(wrong) + "\nVersion, SolidCraft's version and names: `workshop.py write` takes them over.")
    return f"{NAME}: {own['version']}, from SolidCraft {own['min_app_version']}, {asset} and {len(m['files']) - 1} pictures"


if __name__ == "__main__":
    try:
        what, *folders = sys.argv[1:] or [""]
        if (what, len(folders)) == ("write", 1):
            write(pathlib.Path(folders[0]))
        elif (what, len(folders)) == ("check", 2):
            print(check(*map(pathlib.Path, folders)))
        else:
            raise Refused(__doc__)
    except Refused as why:
        sys.exit(f"refused: {why}")
