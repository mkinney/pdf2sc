"""Opens each sheet of the sample (#115) and writes down what comes out, without a judgement: that is count.py's.
Usage: python3 run.py <folder of sample.py> read <draftforge-read> [name]...                 writes <folder>/read.json
       python3 run.py <folder of sample.py> parts <importer package> [solidcraft-cli] [name]...    writes <folder>/parts.json

A clean sheet is opened twice, as the PDF of topdf.py and as the picture of the set, one of `dirty` as its picture. The reader is
tools/draftforge/read, the part is made by the importer in solidcraft-cli, as when the file is dropped on SolidCraft. Five at once.
With names only these are opened, and the other results stay. Nothing of the set is run. Original code, no packages."""

import concurrent.futures
import json
import os
import pathlib
import queue
import re
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
AT_ONCE, LONG = 5, 300  # seconds for one sheet
MEASURE, LIST = ("inspect.measure", {}), ("parameters.list", {"filter": "user"})


def sheets(folder, names):
    """{"name/way": its file}"""
    out = {}
    for s in json.loads((folder / "sample.json").read_text(encoding="utf-8")):
        if names and s["id"] not in names:
            continue
        out[f"{s['id']}/picture"] = folder / "sheets" / s["picture"]
        if not s["dirty"]:
            out[f"{s['id']}/pdf"] = folder / "pdf" / f"{s['id']}.pdf"
    return out


def read(program, path):
    try:
        done = subprocess.run(["nice", str(program), str(path)], capture_output=True, text=True, timeout=LONG)
    except subprocess.TimeoutExpired:
        return {"broke": f"no end in {LONG} s"}
    return json.loads(done.stdout) if done.returncode == 0 else {"broke": done.stderr[-400:]}


def part(host, path):
    """What the report says, the bodies, and what the parameters say."""
    try:
        reply, (measured, listed) = host.open(path, MEASURE, LIST)
    except AssertionError as why:
        refused = re.search(r"pdf2sc does not support [^:]*: ([^\\\"]+)", str(why))
        return {"refused": refused[1]} if refused else {"broke": str(why)[:600]}
    report = reply["loss_report"]
    return {
        "name": reply.get("name"), "errors": reply.get("errors"), "summary": report["summary"],
        "rows": [{k: i.get(k) for k in ("code", "severity", "title", "message")} for i in report["items"]],
        "bodies": [{"volume": b.get("volume_mm3"), "low": b["bbox"]["min"], "high": b["bbox"]["max"]} for b in measured["bodies"]],
        "sizes": [[p["name"], p["value"], p["comment"]] for p in listed["parameters"]],
    }


def hosts(package, cli, scratch):
    """Importers, each with a folder of its own."""
    sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "plugin/ci")]
    from test_import import Importer
    free = queue.SimpleQueue()
    for i in range(AT_ONCE):
        free.put(Importer(cli, pathlib.Path(package).resolve(), scratch / f"host-{i}"))
    return free


def main(folder, what, program, *names):
    folder, start = pathlib.Path(folder).resolve(), time.monotonic()
    cli = names[0] if names and "solidcraft-cli" in names[0] else None
    todo, file = sheets(folder, names[1:] if cli else names), folder / f"{what}.json"
    found = json.loads(file.read_text(encoding="utf-8")) if len(names) > bool(cli) and file.exists() else {}
    os.nice(5)
    with tempfile.TemporaryDirectory(dir=folder) as scratch, concurrent.futures.ThreadPoolExecutor(AT_ONCE) as pool:
        free = hosts(program, cli or "solidcraft-cli", pathlib.Path(scratch)) if what == "parts" else None

        def one(path):
            began = time.monotonic()
            if what == "read":
                out = read(program, path)
            else:
                host = free.get()
                try:
                    out = part(host, path)
                finally:
                    free.put(host)
            return out | {"seconds": round(time.monotonic() - began, 1)}

        found |= dict(zip(todo, pool.map(one, todo.values())))
    file.write_text(json.dumps(found, ensure_ascii=False, indent=0), encoding="utf-8")
    broke = [name for name in todo if "broke" in found[name]]
    print(f"{what}: {len(todo)} files in {time.monotonic() - start:.0f} s, {len(broke)} broke: {broke[:9]}")


if __name__ == "__main__":
    if len(sys.argv) < 4 or sys.argv[2] not in ("read", "parts"):
        sys.exit(__doc__)
    main(*sys.argv[1:])
