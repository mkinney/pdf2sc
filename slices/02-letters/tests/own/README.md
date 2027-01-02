# Our own values in the patterns of real sheets

Real sheets write their sizes in a few hundred patterns: `##.#`, `#-M#`, `Ø## ¦ +#.## ¦ #`. Here these patterns get other values ([#529](https://github.com/mkinney/pdf2sc/issues/529)), so each test is ours, its answer is known before the reader starts, and there are as many as we want.

**These are tests, not lessons.** Whoever teaches the reader takes other seeds (below 0) and says so.

    cargo build --release -p pdf2sc-letters --examples
    python3 tests/signs/fonts.py --fetch                                            the free fonts
    python3 -I slices/02-letters/tests/own/run.py                                   the fixed set, some 20 seconds
    python3 -I slices/02-letters/tests/own/run.py --new 3000 --start 1              new seeds
    python3 -I slices/02-letters/tests/own/run.py --seed 1676                       one seed again; `--keep` takes it into the fixed set
    python3 -I slices/02-letters/tests/own/run.py --eye FOLDER                      sheets for the eye
    python3 -I slices/02-letters/tests/own/crossed.py                               what a line through a number costs, 500 seeds
    python3 -I slices/02-letters/tests/own/test_own.py                              the generator and the judge, without a reader

## The patterns

[patterns.tsv](patterns.tsv) has 374 patterns, how often each comes, and on how many sheets at least. They were counted on private sheets. Nothing else of those is here: no value, word or name, and no number of a sheet. Each digit is a `#`, ` ¦ ` parts a size from its limits, ` ⏎ ` a row from the next.

They cover 38,148 of the 50,363 places with a text that were looked at. Left out: 4,874 without a digit, 3,263 with other signs or another writing (frames, signs of a finish, Chinese), 3,056 with letters that are no sign of a size or with several values in one, and 1,022 in patterns that are not known from three sheets. So **words, frames and signs of a finish are not tested here.**

Three patterns get no value, as no thread or limit is written so; they stay in the table.

## A value

`patterns.py` fills a pattern so that it makes sense: threads, pitches and tap drills from the table of the plugin, limits smaller than their size and the upper one above the lower one, a bore wider than its hole, a drill deeper than its thread.

`draw.py` draws it. What varies:

| | |
|---|---|
| font | 27: the free fonts of `tests/signs` and five of `tests/charts` (narrow, wide, serif, typewriter, stencil, like a hand), three faces of single strokes, and strokes of an unsteady hand |
| size | a capital of 4.3 to 19 points, from the smallest to the largest of the private sheets; limits 0.5 to 0.85 as high as their size |
| quality | clean, gray, thin pen, thick pen, coarse pixels, JPEG, scan with specks, slight turn, copy of a copy. A thin pen leaves at least a third of the ink |
| done to it | underlined; a line through it; an arrow or an extension line touches it; a surface sign, a limit of 0, or another number over it. And a short, a thick, a slanted line through it, and one along it: in the fixed set and in `crossed.py`, not in the new seeds, so that each seed stays the value that it was |
| angle | each 5°, each degree from 85° to 95° on both sides, 180°, 1° to 3° |
| door | a picture; the lines and filled shapes that slice 1 hands on; a PDF whose letters are drawn |

The fixed set changes one of these at a time, and has all patterns level. A new seed mixes them all by chance; of its angles 60 in 100 are level and 25 are 90°, and the others, 2 in 100 on real sheets, come more often than there.

Some fonts were used to teach the reader (the [README of the slice](../../README.md) names them), so they say less than the others.

## Is it right?

`judge.py` has the answer from the generator, never from the reader. Each part of a value, also each limit, has to be read at its own place: a 4 with a lower limit of 0 is never a 40.

- **right**, or **right, marked**: the reader asks for a look.
- **right, in pieces**: several texts, cut where the value has a blank, each sure or not. Nothing says that they belong together, so it is counted apart. Cut elsewhere (`94.` and `8`) it is wrong.
- **wrong, marked**: each part that is wrong has a mark of its own.
- **WRONG**: one of them has none. This is the one that must not be.
- **nothing**: no text. Of two numbers over each other nobody can know the value, so there only a mark or nothing is accepted.

**A mark counts only where it stands.** `964 ¦ -2 ¦ -3` read as a sure `9641` is WRONG, whatever mark a limit has. So it is when one piece of a size has a mark and another one is a sure wrong number (`50.` with a mark and a sure `8` for `50.8`), and when a sure text stands where nothing is written. A limit that is lost has no text of its own: it is marked only when all that was read of the value is. This is the rule of [tools/draftforge/judge.py](../../../../tools/draftforge/judge.py), and stricter in one thing: there a lost number takes the mark of the number beside it.

In `fixed.tsv` and in each fault ` (?)` stands behind a text with a mark, so the run is red too when only a mark comes or goes.

A blank is not judged, nor whether an x is small.

## Counts of 2027-01-01

| | right | right, marked | right, in pieces | wrong, marked | WRONG | nothing | all |
|---|---:|---:|---:|---:|---:|---:|---:|
| each by itself | 666 | 356 | 73 | 381 | 25 | 20 | 1521 |
| all mixed, seeds 1 to 3000 | 308 | 601 | 63 | 1827 | 89 | 112 | 3000 |

The mixed ones are hard on purpose, most have several troubles at once; they are no measure of real sheets. 35 of them are in the fixed set too, those that were WRONG with no mark at any text when the set was made; 27 of these are WRONG today. So the set has 1,556 values, 52 of them WRONG. Before the repair of [#515](https://github.com/mkinney/pdf2sc/issues/515) it was 91, and 173 of the mixed ones; before that of [#530](https://github.com/mkinney/pdf2sc/issues/530) 57 and 102.

`run.py` prints a table for each font, size, quality, trouble, angle and door, and the patterns with the most faults. What they show today:

- **An extension line that touches a number is read as a minus** (`9` as `-9`), often without a mark, above all from lines.
- **Typewriter fonts are cut in the middle** (`26.84` as `26.` and `84`), one piece or both sure: 52 of the 89 are in the five fonts of this kind.
- **A limit of 0 is read as the letter o**, marked. When it is nearly as high as its size, it is pulled into it: `89` with 0 as `890`, without a mark.
- **A surface sign beside a number** is read as part of it: of 368 values five are right.
- **Angles,** in the fixed set: up to 3° all 30 are right, and from 85° to 95° 114 of 116, half of them with a mark. At all others it is 158 of 320, and on its head (180°) 6 of 11 are WRONG.
- Of 477 turned values of the fixed set 307 are read as the same value level. This needs no answer key.

None of these is repaired yet.

## When it is red

The workflow `letters-slice.yml` runs the fixed set. [fixed.tsv](fixed.tsv) has what is read today, and the run is red when any answer differs, a better one too: a list that is not true hides the next fault. Look at what changed, then `--write`, and say in the pull request what it was.

The daily run draws 3,000 new ones (`own-values-new` in `tests/groups.json`). A find is no fault of the commit, so it is not red; the result has the number of WRONG ones and names the first 20 with their seeds, the log of the job names all, and `--seed N --keep` takes it into the fixed set.

## What it cannot do

- One value stands alone on its paper. What a neighbour does to it is a matter of `tests/sheets`. In a PDF the word SECTION stands below it, as the reader learns from it how high letters are; it is not judged.
- The reader is told the height of a capital for a picture and for lines, and not for a PDF.
- The quality varies for pictures only.
