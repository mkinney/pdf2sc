# The hunt for a wrong part without a mark

223 made-up sheets that an honest draftsman could draw, each with the part that it means ([#301](https://github.com/mkinney/pdf2sc/issues/301)). They were made to find the worst fault: a wrong part, and nothing says "check this". No PDF is kept here; the command draws them. **Do not make parts from these sheets.**

```sh
sh plugin/importer/package.sh target/pdf2sc-open
python3 -I tests/hunt/run.py target/pdf2sc-open <empty folder> [solidcraft-cli]                  # all sheets, with each pull request
python3 -I tests/hunt/run.py target/pdf2sc-open <empty folder> [solidcraft-cli] --small          # the faults that were found
python3 -I tests/hunt/run.py target/pdf2sc-open <empty folder> [solidcraft-cli] --only bar @c    # one sheet or a batch, with all that the report says
python3 -I tests/hunt/run.py target/pdf2sc-open <empty folder> [solidcraft-cli] --write          # writes known.json new
```

A sheet comes out **right**, **marked** (right, with something to check), as a **question** (no part, and the reason), **wrong, marked**, or **wrong**. A mark is "check this" at a size, or `CHECK: ` before the name of the part. A row of the report that only lists a text is no mark. The judge shares no code with the reader.

[known.json](known.json) has each wrong part without a mark, with its reason. The run is red for one that is not there, and also when one of them does better: then run it with `--write`.

| File | What it holds |
|---|---|
| [cases1.py](cases1.py) to [cases5.py](cases5.py), [first.md](first.md) | the first hunt: 74 sheets, and what it found: the unit, and sizes that are crossed out. Nine more came with [#46](https://github.com/mkinney/pdf2sc/issues/46) |
| [cases_a.py](cases_a.py) to [cases_c.py](cases_c.py), [second.md](second.md) | the second hunt: 64 sheets, and what it found: other pages of the file, and flat patterns |
| [cases_d.py](cases_d.py) | 76 sheets of a part with a round hole across it ([#378](https://github.com/mkinney/pdf2sc/issues/378)): 30 kinds of a turned part and 8 of a square tube, each in mm and in inches. 15 of these kinds have a hole just narrower than the hollow, as wide, or just wider. The truth of each names what has to come out, and for a hollow part at how many sizes "one wall or both?" has to stand |
| [run.py](run.py) | the runner and the judge for both |
