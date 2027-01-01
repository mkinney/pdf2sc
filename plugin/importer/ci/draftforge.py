"""The sheets of DraftForge in tests/draftforge that give a part, for test_import.py (#115): volume and box against what the author of
the set says of them, by the same rule as the count of docs/draftforge.md. Original code."""

import json

from sheets import ROOT, module

differs = module("tools/draftforge/judge.py").differs


def from_draftforge(host, name, measure):
    path = ROOT / "tests" / name
    known = json.loads((path.parent / "truth.json").read_text(encoding="utf-8"))[path.stem]
    reply, (measured,) = host.open(path, measure)
    bodies = [{"volume": b["volume_mm3"], "low": b["bbox"]["min"], "high": b["bbox"]["max"]} for b in measured["bodies"]]
    off = differs(known, {"bodies": bodies})
    assert off == known["today"], f"{name}: {off or 'right'}, and truth.json says {known['today'] or 'right'}"
    assert reply["name"].startswith("CHECK"), (name, reply["name"])  # each has a guess or a doubt, which must be said
    print(f"{name}: {off or 'right'}, {known['check']['volume_mm3']} mm3", flush=True)
