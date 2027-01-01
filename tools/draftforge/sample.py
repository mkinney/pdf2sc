#!/usr/bin/env python3
"""A fixed sample of DraftForge (#115), a public set of made-up drawings with their answers: fetches the files of the test split at one
revision, checks their sums, and writes the sheets of the sample into a folder outside of the repository.
Usage: python3 -I tools/draftforge/sample.py <folder>      (needs pyarrow, Apache-2.0, to read the files of the set)

The rule of the sample: the rows of a family in the order of the SHA-256 of their `id`, the first 10; of `dirty` the first 40. Nobody
chose a sheet. The set also has programs (`script`, `script_variant`): these columns are not even read. `extra` is left out.
Data: DraftForge by Siddhartha Datta, CC BY 4.0, https://arxiv.org/abs/2612.23643. Original code."""

import hashlib
import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
COLUMNS = ["id", "family", "bucket", "split", "dirty", "clean_id", "part_id", "image", "svg", "meta"]
EACH, DIRTY = 10, 40


def order(name):
    return hashlib.sha256(name.encode()).hexdigest()


def chosen(names, count):
    """The first `count` names in the order of their sums."""
    return sorted(names, key=order)[:count]


def sum_of(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def fetched(source, folder):
    """{family: its files}. A file that is there is not fetched again; each one is checked."""
    sys.path.insert(0, str(ROOT / "scripts"))
    from download import download

    out = {}
    for name, right in source["files"].items():
        path = folder / name
        if not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(download(f"{source['address']}/resolve/{source['revision']}/{name}"))
        if sum_of(path) != right:
            sys.exit(f"{name}: not the file of revision {source['revision']}")
        out.setdefault(name.split("/")[1], []).append(path)
    return out


def rows_of(paths, count):
    import pyarrow.parquet as parquet

    names = {}
    for path in paths:
        for name in parquet.read_table(path, columns=["id"])["id"].to_pylist():
            if name in names:
                sys.exit(f"{name} stands there twice")
            names[name] = path
    wanted = chosen(names, count)
    for path in sorted({names[name] for name in wanted}):
        ids = [name for name in wanted if names[name] == path]
        yield from parquet.read_table(path, columns=COLUMNS, filters=[("id", "in", ids)]).to_pylist()


def main(folder):
    folder = pathlib.Path(folder).resolve()
    if folder.is_relative_to(ROOT) and not folder.is_relative_to(ROOT / "target"):
        sys.exit("the folder must lie outside of the repository, or in its target/")
    source = json.loads((HERE / "source.json").read_text(encoding="utf-8"))
    sheets, kept = folder / "sheets", []
    sheets.mkdir(parents=True, exist_ok=True)
    for family, paths in fetched(source, folder).items():
        for row in rows_of(paths, DIRTY if family == "dirty" else EACH):
            assert row["split"] == "test" and row["dirty"] == (family == "dirty"), row["id"]
            data = row["image"]["bytes"]
            picture = f"{row['id']}.{'png' if data[:4] == b'\x89PNG' else 'jpg'}"
            (sheets / picture).write_bytes(data)
            if not row["dirty"]:
                (sheets / f"{row['id']}.svg").write_text(row["svg"], encoding="utf-8")
            (sheets / f"{row['id']}.meta.json").write_text(row["meta"], encoding="utf-8")
            kept.append({k: row[k] for k in ("id", "family", "bucket", "dirty", "clean_id")} | {"picture": picture})
    kept.sort(key=lambda row: (row["dirty"], row["family"], order(row["id"])))
    (folder / "sample.json").write_text(json.dumps(kept, indent=1), encoding="utf-8")
    print(f"{len(kept)} sheets in {sheets}, {sum(row['dirty'] for row in kept)} of them dirty")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
