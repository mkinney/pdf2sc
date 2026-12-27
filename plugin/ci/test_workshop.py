"""Tests of workshop.py with a made-up repository and no network: python3 -I test_workshop.py

Original code."""

import copy
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import workshop  # noqa: E402
from release import Refused  # noqa: E402

PNG = b"\x89PNG\r\n\x1a\n" + b"x" * 9
GOOD = {"schema": 1, "id": "old", "name": "Old name", "kind": "plugin", "version": "0.0.1", "licence": "MIT", "min_app_version": "0.0.1",
        "summary": "Makes a part.", "description": "docs/text.md", "category": "importers", "tags": ["pdf", "2d-to-3d"], "permissions": [],
        "files": [{"asset": "old-0.0.1.zip", "role": "package"}, {"path": "docs/Cover.png", "role": "image"}]}


def made_up(root):
    """A repository, the package folder and the folder of the packed file."""
    for folder in ("docs", "plugin", "pdf2sc", "out"):
        (root / folder).mkdir()
    (root / "docs/text.md").write_text("Words.\n\n![the cover](Cover.png)\n")
    (root / "docs/Cover.png").write_bytes(PNG)
    (root / "plugin/Cargo.toml").write_text('[package]\nlicense = "Apache-2.0"\n')
    plugin = {"id": "pdf2sc", "name": "A part", "version": "1.2.3", "min_host_version": "0.75.0", "runtime": {}}
    (root / "pdf2sc/plugin.json").write_text(json.dumps(plugin))
    (root / "out/pdf2sc-1.2.3.zip").write_bytes(b"zip")
    (root / "out/SHA256SUMS").write_text(f"{hashlib.sha256(b'zip').hexdigest()}  pdf2sc-1.2.3.zip\n")
    (root / workshop.NAME).write_text(json.dumps(GOOD))
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "add", "docs", workshop.NAME], cwd=root, check=True)
    return root / "pdf2sc", root / "out"


def refused(words, package, out, root):
    try:
        workshop.check(package, out, root)
    except Refused as why:
        assert words in str(why), (words, str(why))
        return
    raise AssertionError(f"not refused: {words}")


def test_write_and_check(root):
    package, out = made_up(root)
    refused("version is '0.0.1', and the plugin says '1.2.3'", package, out, root)
    refused("min_app_version is '0.0.1', and the plugin says '0.75.0'", package, out, root)
    refused("the package is ['old-0.0.1.zip'], and the plugin is packed as pdf2sc-1.2.3.zip", package, out, root)
    workshop.write(package, root)
    assert "1.2.3, from SolidCraft 0.75.0, pdf2sc-1.2.3.zip and 1 pictures" in workshop.check(package, out, root)
    written = json.loads((root / workshop.NAME).read_text())
    assert written["summary"] == GOOD["summary"] and list(written) == list(GOOD), "what people wrote stays, in its order"
    (out / "pdf2sc-1.2.3.zip").write_bytes(b"another")
    refused("not the file that SHA256SUMS names", package, out, root)


def test_rules(root):
    package, out = made_up(root)
    workshop.write(package, root)
    good = json.loads((root / workshop.NAME).read_text())
    cover, packed = good["files"][1], good["files"][0]
    for words, change in {
        "unknown fields: cover": {"cover": "docs/Cover.png"},
        "schema is 1": {"schema": 2},
        "id: 1 to 64": {"id": "Pdf"},
        "name: 2 to 80": {"name": "x" * 81},
        "kind is plugin": {"kind": "model"},
        "version: such as": {"version": "1.2.3-rc1"},
        "licence: one that": {"licence": "Apache 2"},
        "summary: one line": {"summary": "x" * 161},
        "description: the path": {"description": 7},
        "docs/none.md: git has no file": {"description": "docs/none.md"},
        "category: one of": {"category": "cad"},
        "tags: at most 10": {"tags": [f"t{i}" for i in range(11)]},
        "tags: at most 10, each": {"tags": ["Two Words"]},
        "permissions: those": {"permissions": ["network"]},
        "files: 1 to 20 entries": {"files": [packed] + [cover] * 20},
        "two pictures have the same": {"files": [packed, cover, cover]},
        "exactly one package": {"files": [cover]},
        "no picture": {"files": [packed]},
        "files.1: a role, and either": {"files": [packed, dict(cover, asset="x.png")]},
        "files.1: only the package": {"files": [packed, dict(cover, role="preview")]},
        "docs/cover.png: git has no file": {"files": [packed, dict(cover, path="docs/cover.png")]},
        "docs/../docs/Cover.png: git has no file": {"files": [packed, dict(cover, path="docs/../docs/Cover.png")]},
    }.items():
        (root / workshop.NAME).write_text(json.dumps(copy.deepcopy(good) | change))
        refused(words, package, out, root)
    short = {k: v for k, v in good.items() if k != "summary"}
    (root / workshop.NAME).write_text(json.dumps(short))
    refused("missing fields: summary", package, out, root)
    (root / workshop.NAME).write_text("{")
    refused("is no JSON", package, out, root)


def test_pictures(root):
    package, out = made_up(root)
    workshop.write(package, root)
    (root / "docs/Cover.png").write_bytes(b"<svg/>")
    refused("not the kind of picture", package, out, root)
    (root / "docs/Cover.png").write_bytes(PNG + b"x" * workshop.MOST_PICTURE)
    refused("more than 10 MB", package, out, root)
    (root / "docs/Cover.png").write_bytes(PNG)
    (root / "docs/text.md").write_text("![one](Cover.png) and ![another](images/page.png)")
    refused("docs/text.md shows images/page.png, which is not in files", package, out, root)
    (root / "docs/text.md").write_text("x" * (workshop.MOST_TEXT + 1))
    refused("more than 200 KB", package, out, root)


def test_permissions(root):
    """The plugin asks for none today. When it does, a person decides what the Workshop is told."""
    package, out = made_up(root)
    plugin = json.loads((package / "plugin.json").read_text())
    plugin["runtime"]["permissions"] = {"input_folder": True}
    (package / "plugin.json").write_text(json.dumps(plugin))
    refused("asks for permissions now", package, out, root)


def test_ci(_):
    """Every packed file is compared, so also the one that plugin-release.yml releases."""
    ci = (workshop.ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    pack = ci.split("\n  pack:\n")[1].split("\n  plugin:\n")[0]
    assert pack.index("ci/release.py pack") < pack.index("ci/workshop.py check target/pdf2sc target/to-install")


if __name__ == "__main__":
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
        print(f"{name}: ok")
