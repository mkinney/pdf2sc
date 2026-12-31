"""Puts the importer that cargo has built into a package folder, for marks.py: package.sh without its build, which has no limit of jobs.
cargo build --locked -j 4 --package pdf2sc-importer --lib --release --target wasm32-unknown-unknown
python3 -I pack.py <package folder, named pdf2sc-open>
For counting only, never to give away: the paths of this computer can stand in the file. Original code."""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
out = pathlib.Path(sys.argv[1]).resolve()
assert out.name == "pdf2sc-open", "the folder must have the name of the plugin, pdf2sc-open"
out.mkdir(parents=True, exist_ok=True)
for name in ("LICENSE", "plugin/importer/THIRD-PARTY.txt", "plugin/importer/plugin.json"):
    shutil.copy(ROOT / name, out)
built = ROOT / "target/wasm32-unknown-unknown/release/pdf2sc_importer.wasm"
subprocess.run(["wasm-tools", "component", "new", str(built), "-o", str(out / "pdf2sc-open.wasm")], check=True)
subprocess.run(["wasm-tools", "validate", str(out / "pdf2sc-open.wasm")], check=True)
