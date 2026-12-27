"""The part of the example sheet for the pictures of the Workshop (#144): python3 -I part.py <package folder> <empty folder>

The plugin builds it from format/examples/shop-sheet.pdf2sc.json, through solidcraft-cli without a window, and `snapshot`
draws it. Writes part.png, corner.png, before.png and after.png (one parameter changed), and words.json: what the plugin
says, and the name of the changed size. Nothing in them is typed by hand. Original code."""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "plugin/ci"))
from clicks import LIST, Host, by_name, example, opened  # noqa: E402

RIBS = 10  # the place in the file of the height of the ribs over the bottom, 1.50 on the drawing
WAS, NOW = "1.50 in", "2.25 in"
# From where. The plugin builds with Y up and the front of the drawing at the greater Z.
VIEWS = {"front": (-0.55, 0.6, 1.0), "corner": (0.8, 0.75, 0.75)}
INCH = 25.4


def draw(cli, design, body, view, out, size=(1200, 900)):
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    middle = [(a + b) / 2 for a, b in zip(low, high)]
    far = 1.75 * size[1] / size[0] * max(b - a for a, b in zip(low, high)) / sum(w * w for w in VIEWS[view]) ** 0.5
    camera = {"target": middle, "eye": [m + far * w for m, w in zip(middle, VIEWS[view])], "up": [0, 1, 0]}
    done = subprocess.run([cli, "snapshot", str(design), "--out", str(out), "--width", str(size[0]), "--height", str(size[1]),
                           "--no-grid", "--no-axes", "--transparent", "--camera", json.dumps(camera)],
                          capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stderr
    reply = json.loads(done.stdout)
    assert not reply.get("failed_features"), reply
    print(f"{out.name}: drawn by {reply['renderer']}")


def main(package, out, cli="solidcraft-cli"):
    package, out = pathlib.Path(package).resolve(), pathlib.Path(out).resolve()
    (out / "host").mkdir(parents=True)
    file, build, measure = example("shop-sheet"), ("build", {}), ("inspect.measure", {})
    host = Host(cli, package, out / "host")
    first, second = out / "part.sc", out / "changed.sc"
    r, error = host.run(opened(file), build, LIST)
    assert error is None, error
    name = r[0]["rows"][RIBS]["name"]
    assert by_name(r[2])[name]["expression"] == WAS, r[0]["rows"]
    r, error = host.run(opened(file), build, measure, ("file.save", {"path": str(first)}),
                        ("parameters.change", {"name": name, "expression": NOW}), measure, ("file.save", {"path": str(second)}))
    assert error is None and not r[4].get("errors"), (error, r)
    old, new = r[2]["bodies"][0], r[5]["bodies"][0]
    high = [round((b["bbox"]["max"][1] - b["bbox"]["min"][1]) / INCH, 6) for b in (old, new)]
    assert high == [1.75, 2.5], high
    draw(cli, first, old, "front", out / "part.png", (1000, 1250))
    draw(cli, first, old, "corner", out / "corner.png")
    # Both with the camera of the higher one, so that they have the same scale.
    draw(cli, first, new, "front", out / "before.png", (1000, 1250))
    draw(cli, second, new, "front", out / "after.png", (1000, 1250))
    words = {"before": r[0]["part"]["text"], "name": name, "was": WAS, "now": NOW}
    (out / "words.json").write_text(json.dumps(words, indent=1, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:])
