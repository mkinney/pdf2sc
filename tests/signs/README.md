# One picture, one sign, one answer

Unit tests for the first skill of the reader: to know a single letter or sign ([#301](https://github.com/mkinney/pdf2sc/issues/301)).

![All signs, each once by hand](overview.png)

- **[SIGNS.tsv](SIGNS.tsv)** is the list: 238 signs that stand on drawings, each with its source, and with what it does to a number that stands at it (column `at_a_number`): Ø, □ or ↧ make another thing of a 40, Ⓜ or a weld sign leave it as it is. A spreadsheet program opens it.
- **By hand:** 236 of them are written from strokes, each in 4 to 6 ways, with 18 troubles. No font has a part in it.
- **In fonts:** the same signs in 15 open fonts and in 3 faces of single strokes. [FONTS.md](FONTS.md) names them.

All of it is made up. Nothing is traced or copied from a drawing, a standard or a font.

## Commands

The reader has to be built first:

```sh
sh web/build.sh target/web-page
cargo build --locked --release --package pdf2sc-reader --example sizes
```

```sh
python3 tests/signs/test_signs.py                                                   # the list, the hand and the judge, without a reader
python3 tests/signs/run.py target/web-page target/release/examples/sizes            # the small set: 1451 cases, about 8 s
python3 tests/signs/run.py target/web-page target/release/examples/sizes --large    # all: 78753 cases, about 3 minutes with --jobs 4
python3 tests/signs/run.py target/web-page target/release/examples/sizes --share    # one of four of all, always the same 19554
python3 tests/signs/run.py target/web-page target/release/examples/sizes --large --only depth   # one sign, case by case
python3 tests/signs/run.py target/web-page target/release/examples/sizes --case "beside: depth by hand, way 1 at 3.5 mm, plain"   # one case
python3 tests/signs/hand.py depth                                                   # target/signs/depth.png: look at one sign
python3 tests/signs/sheets.py                                                       # the three books to look at, in target/signs
```

Python and Node are needed, nothing else. The first run downloads the fonts, 4 MB at most for each. Pictures are made when the tests run and are not kept.

**In the CI:** all of it runs with each pull request that touches code, [as below](#in-the-ci).

## The doors

Each door asks the reader in the way that it really meets a sign.

| Door | What goes in | Who reads it |
|---|---|---|
| `letters` | a picture of one sign | the letter reader of scans: `readRow` in [scan-letters.js](../../web/page/scan-letters.js) |
| `words` | a picture of a sign with its number: Ø.250, R.06, 45°, ±.005, 2X | the same |
| `symbol` | a picture, as in the first cell of a tolerance frame | `symbolLike` in [symbols.js](../../web/page/symbols.js), after thinning |
| `strokes` | the same as strokes | `symbolLike` |
| `beside` | a PDF: a number as text, and the sign beside it as strokes | the shape reader in Rust: [sign.rs](../../reader/src/sizes/sign.rs) |
| `filled` | the same, the sign as a filled shape | [filled.rs](../../reader/src/sizes/filled.rs) and [guard.rs](../../reader/src/sizes/guard.rs) |

**What cannot read a single sign at all today**

- The Rust reader has no way in for a sign alone. It looks for signs only beside a number that is text.
- Nothing in Rust reads letters or digits that are drawn as strokes. Of filled shapes it knows six signs before a number: Ø ⌴ ⌵ ↧ R □.
- What the Rust reader does not know beside a number gets a mark: "Something is drawn beside this number that cannot be read". So at the doors `beside` and `filled` no sign is lost in silence, and none is taken for another one. A sheet here has only one size, so nothing confirms a sign that is known by its shape, and it stays "unsure".
- The letter reader of scans gives nothing for a row without a letter or a digit. So a Ø, ±, ° or a point alone is never read; the door `words` shows them with a number.
- No door here tries the signs that need a whole sheet: the projection signs, balloons, drawn threads, break lines, a part that is half drawn, the crossed lines of a flat face, centre holes. Here they only show whether they are taken for letters.

**What the tests give the reader:** the height of the letters, because one sign alone cannot tell it. The learning of the text recognition is switched off, so that no picture changes the answer to the next one.

## The answers

- **right:** the sign, without a mark.
- **unsure:** a question, a mark, or a sign that cannot be read. In a picture that no person can read this is the right answer; [answers.py](answers.py) lists those, after a look at each sign at 8 pixels and too thick.
- **not read:** nothing comes out.
- **WRONG:** another sign without a mark. A sign beside a number that is lost in silence is WRONG too: SØ25 is not 25.

O and 0, 1 and I, 2 and Z, 5 and S count as the same when they stand alone, and on their side also 6 and 9, M and W, N and Z, H and I, C and U. With a number they do not. A sign that is no size has to stay one: WRONG is only when a digit, Ø, R, ± or ° comes out.

A page may ask about any size from a scan, however clear its letters are. So WRONG here means that the letters came without a mark, not that a part is built from them.

## What is known

[known.json](known.json) is for the small set, [known-large.json](known-large.json) for all, [known-share.json](known-share.json) for the one of four that a pull request runs; `--large --write` writes the last two together. Each row counts the answers of one sign at one door as right, unsure, not read, WRONG, and names the reason. A sign without a row is right each time. The small set also names each case that is not right, so its red line is the case that changed. The test is red when a count changes, **also when it gets better:** then run with `--write` and look at what changed.

`--large --write` also fills the column `read_today` of the list, from the easy cases: written with care or clean, level, 2 mm or higher. **yes:** at least 8 of 10 are right at each door that was tried, and at most 1 of 20 is WRONG. **partly:** at least 2 of 10 at some door. The two projection signs are "partly" by hand: `symbol.rs` knows them on a whole sheet.

## The surface sign and its look-alikes

A second set of tiny sheets ([#311](https://github.com/mkinney/pdf2sc/issues/311)), made with the shapes, fonts and hands above: 327 tests in about 3 s. Each has one sign, at most one text beside it and one right answer, and its name says all of it: `pdf: tick as clean lines, beside 40`.

```sh
python3 tests/signs/test_finish.py                                                       # the cases and the judge, without a reader
python3 tests/signs/finish.py target/web-page target/release/examples/sizes              # all, against known-finish.json
python3 tests/signs/finish.py target/web-page target/release/examples/sizes --show tick  # the answers to some of them
python3 tests/signs/finish_look.py "tick by hand"                                        # target/signs: the sheets to look at
```

- **The sign and its text:** `3.2`, `125`, `Ra 3.2`, `Rz 25`, `63 RMS`, `N7`, `0.8/Ra 1.6`, over the short leg or under a bar, alone and with a size 40 near it. Right: the text is left out as a finish, and 40 stays 40 without a mark.
- **The sign is not a character:** three surface signs, a countersink sign, a V, a 7, a tick, a weld arrow and a square root, as clean lines, by three hands and as a letter of a font, alone and beside 40. Right: each is what it is, and 40 gets no letter or digit more.
- **Two doors:** `pdf` is the reader in Rust, on a sheet with lines and text. `picture` is the letter reader of scans, on the row of the sign alone: it cannot say what a finish is, so there only the letters are judged, and only the texts that [letters.txt](letters.txt) can write.
- **`no sign`:** the same texts and the 40 without a sign. What is red there is no fault of a sign.
- **A surface sign and a weld arrow are in no open font** of [FONTS.md](FONTS.md). A font made in the test holds our own strokes, once under a code without a meaning and once under the letter v, as fonts of signs do.

[known-finish.json](known-finish.json) has each fault of today under its cause, with what was read. The run is red when an answer changes, also when it gets better: then `--write`, and look at what changed. A fault without a cause is told, and needs one in [finish_known.py](finish_known.py) before `--write` takes it.

## All signs, one tiny sheet at a time

The same kind of test for every sign of the list, by the same run ([#311](https://github.com/mkinney/pdf2sc/issues/311)): 7040 tests in about 40 s with two processes, one of twelve of them in about 4 s. The CI runs all of them.

```sh
python3 tests/signs/test_every.py                                                                  # the cases and the judge, without a reader
python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes                    # one of twelve, always the same ones
python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes --all              # all, against known-every/
python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes --all --show "depth, pdf"
python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes --case "depth, pdf as clean lines, beside 40"   # one test
```

- **Alone:** the sign is what it is, or honestly not known. No size comes out.
- **Beside a real size 40:** it adds no letter and no digit. Ø, R, □, ↧, X, ° and the others of the column `at_a_number` change what the 40 is, and that change has to come out; with all others the 40 stays 40 without a mark.
- **With its usual text** ([usual.py](usual.py)): `⌴ Ø.50 ↧ .25`, `3X Ø.25`, `|⌖|Ø.010Ⓜ|A|B|C|`. The numbers in a frame, at a finish and at a weld are no sizes of the part.
- **Apart from its look-alikes:** each pair of the column `looks_like`, both ways round.
- **In frames:** each characteristic in a frame with one, two, three and five cells and in two frames one over the other, beside a basic 40 that stays a size.
- **Made in five ways:** clean lines, three hands, a letter of an open font, or of a font made here when none has the sign, and plain text.

A finish, a weld, a material and the like only have to do no harm ([what counts](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8201259932)): put aside in silence is right. A text of these sheets stands at no dimension line; the mark that says so (`NotJoined`) is not counted against the sign, so a WRONG answer can show that mark.

The folder [known-every](known-every) has the faults of today, one file for each cause and one line for each sign; the tool writes it. The causes are in [every_known.py](every_known.py).

## Both doors to the Rust reader

The tests above ask the example program `sizes` of `reader/`: the Rust reader itself. The page reads a PDF with the same reader as WebAssembly. [same.py](same.py) sends 459 of the tiny sheets through both, always the same ones, and holds the answers against each other: kind, text, value, count, tolerance, whether the size asks for a look, and each sentence of doubt.

```sh
python3 tests/signs/same.py target/web-page target/release/examples/sizes
```

**Pictures are another matter.** The doors `letters`, `words`, `symbol`, `strokes` and `picture`, and both kinds of fuzz, ask the reader of scans, which is JavaScript and lives in the page alone ([AGENTS.md](../../AGENTS.md): scans stay there until a decision moves them). Node runs it, no browser. When the reader of pictures in Rust is there ([#275](https://github.com/mkinney/pdf2sc/issues/275)), the door is one function to change: `by_page` in [finish.py](finish.py) and [run.py](run.py).

## The scanner fuzz

A sign, alone, beside 40 or in its usual text, or a number with a point or a comma goes through 1 to 4 kinds of damage ([#311](https://github.com/mkinney/pdf2sc/issues/311)). One seed number gives all of it, so `48213` is always the same picture, and `48213[fold 0.25, jpeg 0.5]` is the same sign with only these two damages.

```sh
python3 tests/signs/test_fuzz.py                                              # the seeds, the damages and the judge, without a reader
python3 tests/signs/fuzz.py target/web-page                                   # seeds 1 to 600 against known-fuzz.json, about 15 s
python3 tests/signs/fuzz.py target/web-page --new 5000                        # new seeds: each find with its seed and its smallest damage; on main only
python3 tests/signs/fuzz.py target/web-page --case "211[streaks 0.1]"         # one case again; its picture is target/signs/case.png
python3 tests/signs/fuzz_table.py target/web-page                             # up to which strength each sign is known, some minutes
python3 tests/signs/fuzz_look.py target/web-page                              # target/signs/fuzz-1.pdf and fuzz-2.pdf to look at
```

- **24 kinds of damage** in [damage.py](damage.py): the scanner (dots, turned, book spine, stretched, lost lines, streaks, gray paper, black border), a copy of a copy (grown, thinned, broken, holes filled, bad threshold, specks, back side), the paper (fold, stain, stamp, table line, blueprint, faded) and the file (JPEG, fax, halftone). Each has a strength from 0 to 1.
- **right, not known, or WRONG.** Another sign, letter or number without a mark is WRONG at every strength. A sign with letters needs all of them: `(LS)` read as S is WRONG, and nothing is "not known". Welds, finishes and marks of a view only have to give no digit and no sign of a size.
- **What a person can still read** was set by eye on a sheet of samples (`fuzz_look.py --kinds`), one limit for each kind. The strengths of a chain, each divided by its limit, are added; above 1 nobody can be sure, and "not known" is then the right answer. Signs with small parts (the letter in a circle, the point) reach it at two thirds. It is a judgement of one look, not a measurement.
- **The smallest damage.** For each WRONG case the tool leaves out kinds and halves strengths as long as the answer stays WRONG. `[]` means that the clean sign is WRONG already.

[known-fuzz.json](known-fuzz.json) has the faults of the fixed seeds by their cause: what it is, the smallest damage, what is read then, and what is read with all the damage. The run is red when one of them changes, also when it gets better: then `--write`.

**New seeds run on main only.** A pull request has no random choice: the same commit gives the same answer. On main the first seed comes from the commit, so that run can be made again too. A find is no fault of the commit that it ran on, so the job stays green and prints, for each find, the two lines that make it a fixed case: one in [found.txt](found.txt), one with its cause in [wrong-by-hand.txt](wrong-by-hand.txt). The same holds for the whole texts below.

## The fuzz of whole texts

184 dimension texts of 28 kinds ([#309](https://github.com/mkinney/pdf2sc/issues/309), [#310](https://github.com/mkinney/pdf2sc/issues/310), [#311](https://github.com/mkinney/pdf2sc/issues/311)) in 21 faces go through the same damage, with the same seeds, as the signs above. Each text stands on a small sheet with its dimension line, level, upright or slanted, 1.8 to 5 mm high.

```sh
python3 tests/signs/test_text.py                                   # the texts, the sheets and the judge, without a reader
python3 tests/signs/text_fuzz.py target/web-page                   # two texts of each kind against known-text.json, about 15 s
python3 tests/signs/text_fuzz.py target/web-page --new 2000        # new seeds: each find with its seed and its smallest damage
python3 tests/signs/text_fuzz.py target/web-page --all             # each text in each face once against the folder known-text-all; --part 1/4: a part
python3 tests/signs/text_fuzz.py target/web-page --case "119[bad threshold 0.45]"      # one case again; its picture is target/signs/text-case.png
python3 tests/signs/text_table.py target/web-page --clean          # the same without damage; --grid: heights and dots per inch
python3 tests/signs/text_table.py                                  # target/TEXTFUZZ.md from --all, --clean and --grid
python3 tests/signs/text_look.py target/web-page                   # target/text-fuzz-1.pdf and text-fuzz-2.pdf to look at
```

- **The texts** are in [texts.txt](texts.txt): rows of `tests/meaning` with their unit, meaning and answer. Those with a star are made up in the same form.
- **The door** is `readScan` of the page, as each scan goes, told which way is up. It is not the letter reader alone: finding the text, its line and its meaning are part of the answer.
- **A second row, `SECTION`,** stands on each sheet, with the same damage. The reader learns the height of letters from the whole sheet, and one short text alone is "no letters". This row is not judged.
- **Two places are judged.** The letters: what the rows say, in any order. The size: value, kind, count, tolerance, depth, and the unit where the text names it. The unit of the whole sheet belongs to slice 8. A lost box around a basic size is no fault, for the same number is built. A text that nobody can know, such as `2'`, is right when a question comes out of it; a note without a size is right when no size does.
- **Five answers:** right; right, marked; not known; wrong, marked; **WRONG**, without a mark, which is a fault at every strength.
- **What is a mark?** Only what makes a person doubt the letters, also when it stands at another size and names this one. Not a mark: "the scale is not known" and "not joined to a line", which stand at every size here, and how a size is meant (TYP, a fit, a second unit). The page asks for a look at each size of a scan. That is not counted as a mark either, or nothing would ever be WRONG.
- **A line that touches** runs into the side of the last letter at half its height. A line through the feet would hide the decimal point from a person too.

[known-text.json](known-text.json) and the folder [known-text-all](known-text-all) have each WRONG case under its cause, with the slice that has to repair it: the text, where it is WRONG, the smallest damage that still gives it (`[]`: the clean sheet), what is read then, and what is read with all the damage. The tool writes them. The run is red when an answer changes, also when it gets better: then `--write`.

## In the CI

Every set runs with each pull request that touches code ([signs.yml](../../.github/workflows/signs.yml), called by [ci.yml](../../.github/workflows/ci.yml)). One job builds the reader and the page ([reader.yml](../../.github/workflows/reader.yml)), the others run side by side on what it built and need no Rust. [The table of all sets](../README.md#what-runs-where) has the cases and the times.

| Job | What it runs |
|---|---|
| `signs` | the checks of the tools, the small set, the surface sign, all signs on tiny sheets, both doors |
| `large` | one of four of the 78,753 cases, always the same ones |
| `damage` | both kinds of scanner fuzz with their fixed seeds |
| `texts`, four parts | each text in each font once, with damage |
| `charts`, three parts by the form of the letters | all charts of [tests/charts](../charts/README.md) in all typefaces |
| `ways` | each box and row of the charts alone, the ways to write a tolerance, inch or mm |

Once a day all 78,753 cases run, and 1000 new seeds for signs and 900 for whole texts ([458-merge-and-daily.md](../../docs/decisions/458-merge-and-daily.md)). [tests/groups.json](../groups.json) has the command of each group.

The fonts are fetched at a fixed commit, each with its sum, and kept in the cache of the CI. A download that fails ends the job with the name of the font: no test runs without its font, and none passes without it.

## When a test is red

Each case that is not as its list says is printed with what was read, what is right, and the command that runs it alone. This one came from a reader that was broken on purpose, so that it read the counterbore sign as the countersink:

```
NEW FAULT: counterbore, pdf as clean lines, beside 40
    read:  ⌵40 (size): WRONG without a mark (sign-lost)
    right: the size ⌴40, without a mark; no other size, and no letter or digit that nobody wrote
    known: right, in no list
    again: python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes --case 'counterbore, pdf as clean lines, beside 40'
```

- **NEW FAULT, CHANGED, WORSE:** repair it, or, when it is a fault of the reader that stays for now, run with `--write`. The fault goes under its cause.
- **BETTER** is red too, so that no repair goes unseen: `--write` takes it off the list.
- **A wrong answer without a mark that is new is not taken by `--write` alone.** The tool ends and prints one line for [wrong-by-hand.txt](wrong-by-hand.txt): the set, the case, and the cause, which a person writes. Then `--write` takes it. For the large set, which is held by counts, the line names the sign at its door and how many WRONG answers it may have.
- **A fault that fits no cause** needs one in `finish_known.py` or `every_known.py` first.
- The large set names the sign and door whose counts changed, and up to six of its cases, the WRONG ones first.

## The sources of the list

Each row names the document, its year, and the paragraph, table, figure or page. No figure and no sentence of these documents is copied; the shapes are our own strokes.

- **38 signs of the first list were compared with documents** ([#301](https://github.com/mkinney/pdf2sc/issues/301)). 37 have a source now. `grain-arrow` has none: it was in nothing that was read.
- **Corrected after that:** the shapes of `old-datum`, `weld-flare-V`, `weld-flare-bevel`, `thread-outside`, `thread-inside`, `detail-circle` and `north-arrow`, the meaning of `weld-seam`, the cup of `spotface`, and the length of the bar over the seven lay signs.
- **42 signs were added** that stand in these documents and were not in the list.
- **The added signs, `old-symmetry` and `old-position` were drawn after a description in words,** not beside the page. Where the words leave something open, the row says what. A look at the page can change these.
- **58 signs were added after a second look into the table of signs of the NIST STEP File Analyzer and the STEP schema** ([#311](https://github.com/mkinney/pdf2sc/issues/311)): six letters in circles, sixteen ways to take a size (`(LP)`, `(GG)`), 22 words in a frame (`SZ`, `UF`, `SEP REQT`), four boxes behind a frame, the ends of dimension lines, the counterdrill, the thickness. That table names the signs and shows no page: where the form is open, the row says so.
- **One sign, two meanings.** The row says it where a source does: Ⓣ and `CF` mean different things in ASME and ISO, `SR` in a ring is no spherical radius, `/25` in a frame is ISO's restricted area and ASME's unit basis, `X` names no datum in ISO, concentricity and symmetry are gone from ASME Y14.5-2018, straightness was also flatness in 1963. Frames with two rows under one sign are ASME only (NIST `sfa-geotol.tcl`, line 1716). A difference that no source names is not in the list, and is not proof that there is none.
- **Not compared with Wikipedia yet.**
- **Two are listed and not drawn,** `weld-fold` and `weld-toes`: the words do not say what they look like.
- **Read through a book, not in the original:** the weld chart of the American Welding Society, ASME Y14.36M, DIN 140 and DIN 3141. SP 46 is an Indian handbook after the ISO standards; the ISO standards themselves were not read.

| In the column `source` | What it is |
|---|---|
| NIST STEP File Analyzer | [usnistgov/SFA](https://github.com/usnistgov/SFA), files of commit `67d4a82`, a work of the US government |
| STEP AP214 schema | [stepcode/stepcode](https://github.com/stepcode/stepcode), commit `24783b4` |
| Unicode 16.0 | the names of the characters |
| tests/public | drawings of this repository; [tests/README.md](../README.md) has the source of each |

## The files

| File | What it does |
|---|---|
| [letters.txt](letters.txt), [sizes.txt](sizes.txt), [marks.txt](marks.txt), [welds.txt](welds.txt), [views.txt](views.txt), [modifiers.txt](modifiers.txt) | the strokes of each sign; the head of the first one says how to read them |
| [signs.py](signs.py), [hand.py](hand.py), [paint.py](paint.py) | the list; the hand, its pens and troubles; the picture |
| [fonts.py](fonts.py), [faces.py](faces.py) | the fonts; each sign in each font |
| [cases.py](cases.py), [by_page.mjs](by_page.mjs), [by_shape.py](by_shape.py) | which cases there are; the doors to the two readers |
| [answers.py](answers.py), [tables.py](tables.py), [run.py](run.py) | the judge; the tables and reasons; the run |
| [sheets.py](sheets.py), [test_signs.py](test_signs.py) | the books to look at; the checks of all this |
| [finish.py](finish.py), [finish_cases.py](finish_cases.py), [finish_page.py](finish_page.py) | the surface sign: the run; its cases; their sheets |
| [finish_judge.py](finish_judge.py), [finish_known.py](finish_known.py) | its judge; the causes of what is wrong today |
| [every_sign.py](every_sign.py), [every_cases.py](every_cases.py), [usual.py](usual.py), [every_page.py](every_page.py) | all signs: the run, by that of finish.py; the cases; their usual texts; their sheets |
| [every_judge.py](every_judge.py), [every_known.py](every_known.py), [test_every.py](test_every.py) | their judge; the causes; the checks |
| [finish.txt](finish.txt), [finish_look.py](finish_look.py), [test_finish.py](test_finish.py) | three more shapes; the sheets to look at; the checks |
| [fuzz.py](fuzz.py), [damage.py](damage.py) | the scanner fuzz: seeds, judge, smallest damage; the kinds of damage |
| [fuzz_table.py](fuzz_table.py), [fuzz_look.py](fuzz_look.py), [test_fuzz.py](test_fuzz.py) | how strong a damage each sign stands; the books to look at; the checks |
| [texts.txt](texts.txt), [text_rows.py](text_rows.py), [text_page.py](text_page.py) | whole texts: the list, how it is read, and their small sheets |
| [text_fuzz.py](text_fuzz.py), [by_text.mjs](by_text.mjs), [text_judge.py](text_judge.py) | their seeds, runs and lists; the door to the reader; the judge and the causes |
| [text_table.py](text_table.py), [text_worst.py](text_worst.py) | the tables; the worst faults with what each needs, and how far a size can be trusted |
| [text_look.py](text_look.py), [test_text.py](test_text.py) | the books to look at; the checks |
| [red.py](red.py), [test_red.py](test_red.py) | what a red test says, what `--write` may take, lists as folders; the checks |
| [wrong-by-hand.txt](wrong-by-hand.txt), [found.txt](found.txt) | by hand: the cause of each new WRONG answer; the seeds that main found |
| [same.py](same.py), [by_reader.mjs](by_reader.mjs) | both doors to the Rust reader say the same; the door through the page |

## For the reader of pictures in Rust

The page's reader of scans stays as it is. These answers without a mark are the most dangerous ones, because each makes another size. The reader of pictures in Rust ([#275](https://github.com/mkinney/pdf2sc/issues/275)) has to get them right, or ask:

| Stands there | Is taken for | What it does | What tells them apart |
|---|---|---|---|
| `±` | `-` | a tolerance to both sides becomes one to one side | a second level stroke over the first one, and an upright one through it. A `-` before a tolerance has nothing above it up to the height of the digits |
| `⌴` | `C` | a counterbore becomes a chamfer or a letter | open at the top, not at the right; corners, no bow; wider than high |
| `⌵` | `V` | a countersink becomes a letter, and its angle a loose number | about twice as wide as high; a `V` is higher than wide |
| `↧` | `T` or `7` | a depth becomes a letter, or one more digit: ↧.25 as 7.25 | the head of an arrow at the foot, on both sides of the stem |

- **What cannot be read is told too.** Ink at the place of a sign, on the line of a number and about as high as it, that is no known sign has to make the size ask, as in guard.rs. It must not be dropped before the letters are read.
- **A second witness:** the length of the line, the round at the leader. `7.25` does not fit where `.25` is a depth.
- The doors `letters` and `words` are the test for it, with the same judge.
