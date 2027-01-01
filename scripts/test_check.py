"""Tests of check.py with made-up files."""
import check


def test_rules():
    text = {"a.md": "x\n" * 401, "b.md": "see /Users/someone/x", "c.md": "fine", "send/package-lock.json": "x\n" * 401}
    got = check.problems([*text, "tests/new.pdf", "tests/old.pdf"], "| old.pdf | a plate |", text.get)
    assert got == ["a.md: more than 400 lines", "b.md: a private path", "tests/new.pdf: no row in tests/README.md"]


def test_base64():
    text = {"web/a.mjs": 'x = "' + "Ab+/" * 60 + '"', "web/b.mjs": 'x = "Ab+/"'}
    assert check.problems(list(text), "", text.get) == ["web/a.mjs: a picture in Base64, and no row in tests/README.md"]
    assert check.problems(list(text), "| [a](../web/a.mjs) |", text.get) == []


def test_svg():
    long = "x\n" * 401 + "Ab+/" * 60
    text = {"tests/a.svg": long, "tests/b.svg": long + " /Users/someone/x", "web/c.svg": "x\n" * 401}
    got = check.problems(list(text), "| [b](b.svg) |", text.get)
    assert got == ["tests/a.svg: no row in tests/README.md", "tests/b.svg: a private path", "web/c.svg: more than 400 lines"]


def test_table():
    text = {"docs/a.tsv": "x\ty\n" * 401, "docs/b.tsv": "see\t/Users/someone/x", "docs/c.txt": "x\n" * 401}
    assert check.problems(list(text), "", text.get) == ["docs/b.tsv: a private path", "docs/c.txt: more than 400 lines"]


def test_font():
    assert check.problems(["tests/x/A.ttf", "tests/x/A.OFL.txt", "tests/x/B.ttf"], "", lambda f: "fine") == ["tests/x/B.ttf: a font without its licence beside it"]


def test_numbers():
    text = {"a/net.bin": "\0\n" * 401, "a/text.bin": "x\n" * 401, "a/path.bin": "\0 /Users/someone/x"}
    assert check.problems(list(text), "", text.get) == ["a/text.bin: more than 400 lines", "a/path.bin: a private path"]


if __name__ == "__main__":
    test_rules()
    test_base64()
    test_svg()
    test_table()
    test_font()
    test_numbers()
    print("test_check: ok")
