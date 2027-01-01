"""The Rust tests of some packages, their programs side by side (#458): python3 scripts/rust_tests.py <what `cargo test` takes> ...

`cargo test` runs one test program after the other, and many of them use one core. Here they are built by the same command, and as many run at a time
as WORKERS says, each in the folder of its package, as cargo does. Then the tests in the documentation. Original code."""

import concurrent.futures
import json
import os
import pathlib
import re
import subprocess
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "plugin/importer/ci"))
from told import told  # noqa: E402

FIRST = ("symbol_pictures", "symbol_hidden", "limited_orders", "scans", "old_books")  # the longest, so that none is left alone at the end


def programs(words):
    """[(name, program, folder of its package, how cargo runs it alone)]"""
    done = subprocess.run(["cargo", "test", "--no-run", "--message-format=json-render-diagnostics", *words], stdout=subprocess.PIPE, text=True, check=False)
    if done.returncode:
        sys.exit(done.returncode)
    out = []
    for line in done.stdout.splitlines():
        one = json.loads(line) if line.startswith("{") else {}
        if one.get("reason") == "compiler-artifact" and one["profile"]["test"] and one.get("executable"):
            folder, (kind, *_), name = pathlib.Path(one["manifest_path"]).parent, one["target"]["kind"], one["target"]["name"]
            which = f"--test {name}" if kind == "test" else f"--example {name}" if kind == "example" else f"--bin {name}" if kind == "bin" else "--lib"
            out.append((name, one["executable"], folder, f"cargo test --locked --all-features --manifest-path {os.path.relpath(folder / 'Cargo.toml')} {which}"))
    return sorted(out, key=lambda p: FIRST.index(p[0]) if p[0] in FIRST else len(FIRST))


def tried(program):
    name, file, folder, _ = program
    start = time.monotonic()
    done = subprocess.run([file], cwd=folder, env={**os.environ, "CARGO_MANIFEST_DIR": str(folder)}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          text=True, encoding="utf-8", errors="replace", check=False)
    return done.returncode, done.stdout, time.monotonic() - start


def main(words):
    some, count, red = programs(words), 0, []
    if not some:
        sys.exit("no test program was built")
    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("WORKERS", "4"))) as pool:
        for (name, _, _, again), (code, said, seconds) in zip(some, pool.map(tried, some)):
            count += sum(int(n) for n in re.findall(r"^test result: .*? (\d+) passed", said, re.M))
            print(f"{name}: {'ok' if code == 0 else 'RED'}, {seconds:.1f} s" + (f"\n{said}" if code else ""), flush=True)
            if code:
                failed = re.findall(r"^test (\S+)(?: - .*)? \.\.\. FAILED", said, re.M)
                red += [(f"{name}: {test}", f"{again} -- {test}", False) for test in failed] or [(name, again, False)]
    print(f"{len(some)} programs, {count} tests passed", flush=True)
    told(count, red)
    code = subprocess.run(["cargo", "test", "--doc", *words], check=False).returncode
    return 1 if red else code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
