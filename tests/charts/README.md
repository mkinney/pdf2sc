# Charts: one skill of the reader at a time

A real drawing asks for many skills at once, so a fault does not show where it comes from. A chart asks for one: the same words in ten real typefaces, or one simple shape with one way of giving its size ([#266](https://github.com/mkinney/pdf2sc/issues/266), [#301](https://github.com/mkinney/pdf2sc/issues/301)).

```sh
python3 -I tests/charts/make.py --list               # the kinds of letters and the families
python3 -I tests/charts/make.py text                 # target/charts/Real font, <typeface>.pdf
python3 -I tests/charts/make.py dimensions           # target/charts/<family>, sheet <n>.pdf, with their labels
cargo build --release --package pdf2sc-reader --example read --example sizes
python3 -I tests/charts/run.py                       # the small set, against known-small.json
python3 -I tests/charts/run.py --all                 # all of it, against known-all.json
python3 -I tests/charts/run_cases.py                 # each case by itself, against the folder known
```

It needs Python and nothing else, and the reader for `run.py`. The charts are not kept in the repository; the same chart has the same bytes each time. **All parts, sizes, names and numbers are made up.** Nothing is traced or copied from a drawing.

## The two kinds

**Text, A.** 104 rows in eleven groups: digits and letters that are mixed up, decimals, fractions, angles, signs, threads, tolerances, counts, tolerance frames, words of a title block, and general notes whose numbers are no sizes. There are ten real typefaces, embedded as a program does it ([FONTS.md](FONTS.md) has the source and the licence of each), and ten kinds of plain strokes of our own, named `strokes, ...`. Each is 2, 2.5 and 3.5 mm high, level, slanted by 30 degrees and upright, and in six forms: text, text in a font that names no letter, strokes, filled shapes, a clean picture and a rough scan. One small bar with its length stands beside the title block: on a page without any dimension line the reader takes no plain number for a size, and rightly so.

**Dimensions, B.** Nine sheets with 12 to 20 numbered boxes: lengths, chains, rounds, holes, angles and chamfers, tolerances, slots and sheet metal, arrows and habits, and traps that are no size. The boxes of a row stand a little higher or lower than each other, because the reader takes two dimension lines at one height for one line.

## One case, one test

A large sheet has twenty boxes, so a fault can come from the box beside it. That is why each case also stands alone, in a small PDF of its own that is made when the test runs. Its name is the same in the table, in the file, in the test and in the report.

```sh
python3 -I tests/charts/run_cases.py length-text-under-line   # one case, with all that came out
python3 -I tests/charts/run_cases.py b4-holes 'text-sign-*'   # a family, or names with a star; name@Cousine is one typeface
python3 -I tests/charts/run_cases.py --keep single            # keeps each PDF with its answer
```

All cases are lines of one table, in the folder [cases](cases): one file for each family, because a file here stays under 400 lines. **One more line is one more test.** A line is

```
name | what it shows | unit | how it is drawn | the right answer
length-unit-mm-close | 37mm | mm | bar 37 text=over say=37mm | length 37
```

**How it is drawn.** `bar`, `plate`, `corner` and all others are listed by `run_cases.py --drawers`. Behind the name stand its numbers and its settings, and last `say=` with the words. `font=` (with `_` for a space) and `letters=` (how high a capital is, in mm) go with each of them. In the words, `//` goes to the next size or row, `~` to the next piece in a row, `!` before a piece says that it is no size, `;` ends a cell, and `^` stands between the cells of a frame. `{stack +.002 ^ -.000}` is one over the other, `{bar 1 ^ 2}` and `{slant 1 ^ 2}` are fractions, `{box 1.50}` has a frame, `{under 40}` a line under it. `row` is a row of words by itself, `box` a shape that is written in Python, and `tolerance j1/A` a box of the [tolerance sheets](tolerances/README.md).

**The answer.** `diameter 0.25, +0.005/-0.005, 4 times, basic`; ` ; ` stands between two sizes; `or 0.498 +0.004/0` is another reading that is as right; `none` means that nothing may be taken for a size, `letters` that only the letters count. The drawing is made from the words and the numbers of the line, and the test stops when it does not show what the answer says.

What is right where people could differ: BOTH ENDS is 2 times. One note with leaders to three corners is 3 times. `M8 x 25` is judged as the thread M8. A table with a row for each part size, places in words, formulas with letters, and frames have the answer `none`: no number of them may be taken without a question.

**The words of the report.** **right**: as the table says, and nothing asks. **marked**: the same, with a "check this". **asked**: not right, but the reader asks, so a person looks. **missed**: nothing came out, or only a note that repeats the words, and nothing asks. **wrong**: another size, or one that is not there, and nothing asks; that is the worst. `not at its place`: the value is right, but it is not joined to the points that it measures.

What is not right today stands in the folder [known](known), a line for a case, with what comes out alone, what comes out on the large sheet, and why. A case that comes out otherwise makes the run red, also when it is better: then `--write`.

The lines `#: way = names` in the table say which way of writing a size each case shows. The fifteen most frequent ways have five cases or more, in other typefaces and at other places.

**What the drawing standards allow.** [STANDARDS.md](STANDARDS.md) lists 243 ways of writing a size, each with its paragraph and with its case. Those cases are the files `cases/s*.txt`, and their names begin with `std-`. Most of these ways say nothing about the shape: a weld, a surface, a frame. Their case is a bar with its length, and the length must come out as if nothing stood beside it. **Right means there that nothing was disturbed, and not that the sign was understood.** What is right where people could differ: a size in the other unit has its value in the unit of the sheet. Under "untoleranced dimensions are basic" a plain size is basic. The name of a profile, a pipe or a drill is no size.

**Whole parts.** Where a misread way gives a wrong part, a small box shows too little. [whole/standard_parts.py](whole/standard_parts.py) has 24 sheets with whole parts. They go through the importer and SolidCraft without a window:

```sh
python3 -I tests/charts/whole/run.py --make <folder>                    # only the sheets, each with its truth
python3 -I tests/charts/whole/run.py <package folder> left-hand-thread  # one of them; without a name, all
```

The package folder is what `plugin/importer/package.sh` makes. Right, marked and asked mean the same as above; **question** is no part, with the reason. A right shape whose meaning is lost, as of a left-hand thread, is **wrong**. So is one whose name begins with `CHECK:` without a reason in the first line of the report, or with a reason that is none. What is not right today stands in [whole/known.json](whole/known.json).

**Not in it:** a text alone has a small bar with its length far below it, because the reader refuses a page without any line. Scans, photos and pages that lean by a degree or two are read by the page's JavaScript and not by the program that is tested here. A note in Chinese is missing, because none of the typefaces has its signs.

## What the runner of the large sheets says

For each size: **right**; **marked**, which is right with a "check this"; **missed**; **wrong**; or **invented**, a size where none is. It also says whether the size is **tied** to the right two places, or to the right round.

What is not right today stands with its reason in [known-small.json](known-small.json), for the small set that is quick at the desk, and in [known-all.json](known-all.json), for all charts, which the CI runs with each pull request that touches code ([the table of the sets](../README.md#what-runs-where)). The runner fails when a chart does worse than its row, and also when it does better: then run it with `--write`, and give each new row its reason. The rows of the **filled shapes** (`A/shapes`) hold counts for all its typefaces, heights and directions, because the letters are read by a net: what has to stay 0 there is a size that is wrong or invented without a mark. A mark is not always a fault. "Of a ball" or "typical, how many is not said" is what a person should be told.

## The labels

The format is `pdf2sc chart, 1`: that of [the made-up sheets](../sheets/README.md#the-three-files), with these differences. `views` are the boxes, with their `number`. The kinds of a size are also `angle`, `thread` (`says`: its words), `chamfer`, `taper`, `slope`, and `none` for words that are no size. A size may have a `tolerance` `[upper, lower]`, `reference`, `basic`, `also` (another reading that is as right) and `drawn` (how long it is drawn, when it is not to scale). `points_per_unit` is the scale of the sheet.

## Where the ways of dimensioning come from

Looked at in published sheets that are in this repository; [tests/README.md](../README.md) has the title, the figure, the page and the licence of each:

| Way | Seen in |
|---|---|
| sizes from a zero without arrows, details | `public/handle.png` |
| notes at holes in one and more rows, numbered bubbles | `public/five-holes.png` |
| limits one over the other, counts, a tapped hole | `public/clamp.png` |
| angles with their round line | `public/v-jaw.png` |
| a turned part from its side, surface signs | `public/navy-shank.png` |

**From a list of what the standards allow:** the ways in [STANDARDS.md](STANDARDS.md), with the standard and the paragraph of each.

**Without a source that was read:** all other ways, among them the four boxes "habit: ANSI, ISO, JIS, DIN". They are usual ways of drawing as the makers of these charts know them, and no chart says that a standard asks for it.

## The files

| File | What it does |
|---|---|
| [faces.py](faces.py), [typeface.py](typeface.py), [fonts](fonts) | the real typefaces, and how a font file is read and embedded |
| [alphabet.py](alphabet.py) | ten kinds of letters as strokes of our own, and the signs that a typeface lacks |
| [ink.py](ink.py) | the paper: fractions, limits, frames, the title block, and the PDF |
| [texts.py](texts.py) | the rows of the text charts and what each of them means |
| [hand.py](hand.py) | draws in a box: shapes, dimension lines, leaders, angles |
| [families.py](families.py), [rounds.py](rounds.py), [holes.py](holes.py), [limits.py](limits.py), [habits.py](habits.py) | the nine families |
| [table.py](table.py), [single.py](single.py) | read the table of cases; draw a case alone, or twenty on a sheet |
| [mark.py](mark.py), [ways.py](ways.py) and `ways_*.py` | what a line of the table can have drawn |
| [run_cases.py](run_cases.py), [verdict.py](verdict.py), [known_cases.py](known_cases.py) | read each case alone and on its sheet, one word for each, and the list |
| [STANDARDS.md](STANDARDS.md) | what the drawing standards allow, and the case for each way |
| [whole](whole) | whole parts with one such way each: how a sheet is laid out, the sheets, the runner, the list |
| [compare.py](compare.py), [tables.py](tables.py), [run.py](run.py) | the comparison, which shares no code with the reader; the tables; the runner |
| [test_charts.py](test_charts.py), [test_cases.py](test_cases.py), [test_standards.py](test_standards.py) | check the labels against the drawings, and the comparison with wrong examples |

What was decided, and why: [266-charts.md](../../docs/decisions/266-charts.md).
