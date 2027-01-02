"""Tests of one_slice.py with a made-up list, and of the list of this repository."""
import pathlib, tempfile

import one_slice

# As before #393, one line for many files.
LIST = """# a comment
5 plugin/src/build: page.rs views.rs
7 reader/src/sizes: join.rs finish.rs
7 plugin/src/build: places.rs
road reader/src/sizes: mod.rs read.rs
"""


def test_read():
    slices, twice = one_slice.read(LIST)
    assert slices["plugin/src/build/page.rs"] == "5" and slices["reader/src/sizes/read.rs"] == "road"
    assert len(slices) == 7 and not twice
    for other in ("6 reader/src/sizes: join.rs\n", "reader/src/sizes/join.rs\t6\n"):
        assert one_slice.read(LIST + other)[1] == ["reader/src/sizes/join.rs"]
    for wrong in ("<<<<<<< HEAD", "=======", "reader/src/new.rs", "reader/src/new.rs\t13", "reader/src: new.rs"):
        try:
            one_slice.read(LIST + wrong + "\n")
        except ValueError as said:
            assert wrong in str(said), said
        else:
            raise AssertionError(wrong)


def test_both_forms():
    """A merge that kept both lists: a line for each file, and the long lines of a branch with one file more."""
    slices = one_slice.read(LIST)[0]
    new = one_slice.written(slices)
    rows = new.splitlines()
    assert rows[:2] == ["file\tslice", "plugin/src/build/page.rs\t5"] and len(rows) == 8 and rows[1:] == sorted(rows[1:])
    assert one_slice.read(new) == (slices, [])
    both = one_slice.read(new + LIST.replace("join.rs", "join.rs more.rs"))
    assert both == ({**slices, "reader/src/sizes/more.rs": "7"}, [])


def test_write():
    with tempfile.TemporaryDirectory() as folder:
        here, root = pathlib.Path(folder), one_slice.ROOT
        files = {"slices/today.txt": LIST, "slices/today.tsv": "file\tslice\nreader/src/sizes/late.rs\t8\n"}
        for name in (*files, *(f"reader/src/sizes/{name}.rs" for name in ("join", "read", "late", "new"))):
            (here / name).parent.mkdir(parents=True, exist_ok=True)
            (here / name).write_text(files.get(name, ""), encoding="utf-8")
        one_slice.ROOT = here
        try:
            fine, said = one_slice.write()
        finally:
            one_slice.ROOT = root
        rows = [f"reader/src/sizes/{row}" for row in ("join.rs\t7", "late.rs\t8", "read.rs\troad")]
        assert (here / "slices/today.tsv").read_text(encoding="utf-8").splitlines() == ["file\tslice", *rows]
        assert not (here / "slices/today.txt").exists()
        assert not fine and "this line is missing: reader/src/sizes/new.rs <slice>" in said, said
        assert "gone, taken off the list: plugin/src/build/page.rs" in said, said


def test_slice_of():
    slices = one_slice.read(LIST)[0]
    for path, which in {
        "plugin/src/build/views.rs": "5",
        "plugin/src/build/views_tests.rs": "5",
        "plugin/src/build/views/chosen.rs": "5",
        "reader/src/sizes/join.rs": "7",
        "reader/src/sizes/mod.rs": "road",
        "sheet/src/claim.rs": "seam",
        "slices/05-views/src/lib.rs": "5",
        "slices/10b-depth/sheets/known.json": "10b",
        "slices/today.tsv": None,
        "docs/reading.md": None,
        "reader/src/sizes/new_rule.rs": None,
        "plugin/CHANGELOG.md": None,
    }.items():
        assert one_slice.slice_of(path, slices) == which, path


def test_verdict():
    slices = one_slice.read(LIST)[0]

    def says(*files, only_mods=()):
        return one_slice.verdict(one_slice.touched(files, slices, only_mods))

    assert says("docs/reading.md", "tests/README.md") == (True, "no file of a slice")
    assert says("plugin/src/build/page.rs", "plugin/src/build/views_tests.rs", "docs/reading.md") == (True, "one slice: 5")
    # A rule file of slice 7 in the builder and one in the reader are one slice.
    assert says("plugin/src/build/places.rs", "reader/src/sizes/join.rs")[0]
    fine, why = says("plugin/src/build/page.rs", "reader/src/sizes/join.rs")
    assert not fine and why.startswith("2 slices in one pull request") and "5: plugin/src/build/page.rs" in why
    # The road is no part of a slice: a change of it is a pull request of its own.
    assert not says("reader/src/sizes/read.rs", "reader/src/sizes/join.rs")[0]
    assert says("reader/src/sizes/read.rs") == (True, "one slice: road")
    # But a new module has to be named in the list of modules.
    assert says("reader/src/sizes/mod.rs", "reader/src/sizes/join.rs", only_mods=["reader/src/sizes/mod.rs"])[0]
    # A change of a seam type touches who uses it.
    assert says("sheet/src/places.rs", "plugin/src/build/page.rs", "reader/src/sizes/join.rs")[0]


def test_only_mods():
    head = "diff --git a/x/mod.rs b/x/mod.rs\n--- a/x/mod.rs\n+++ b/x/mod.rs\n@@ -3,0 +4 @@\n"
    assert one_slice.is_only_mods(head + "+mod witness;\n")
    assert one_slice.is_only_mods(head + "+#[cfg(test)]\n+mod witness_tests;\n-pub(crate) mod old;\n+\n")
    assert not one_slice.is_only_mods(head + "+mod witness;\n+pub use witness::Span;\n")
    assert not one_slice.is_only_mods(head)


def test_today():
    """Each file that the list names is there, and none stands in two slices. A new file may wait for its line."""
    slices, twice = one_slice.listed(one_slice.ROOT)
    assert not twice, twice
    gone = [path for path in slices if not (one_slice.ROOT / path).is_file()]
    assert not gone, f"gone, so take it off slices/today.tsv: {gone}"
    assert set(slices.values()) == {"1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11", "12", "road"}


if __name__ == "__main__":
    for test in (test_read, test_both_forms, test_write, test_slice_of, test_verdict, test_only_mods, test_today):
        test()
    print("test_one_slice: ok")
