# Thin bars

704 made-up bars whose end view is small on the paper ([#78](https://github.com/mkinney/pdf2sc/issues/78)). Only the end view shows what their long sides look like, so a side that is lost there makes another part.

- **Ends:** triangle, trapezoid, L, square with one cut corner (a tenth of the width), hexagon, round, square.
- **Widths:** 0.2, 0.4, 0.6, 1, 2, 3, 6 and 12 mm; .008, .016, .024, .04, .08, .12, .24 and .48 inch.
- **Scales:** 1:2, 1:1, 2:1 and 5:1.
- **Sizes:** `lean` has only the outer ones, `full` one for each corner as well.

```
python3 tests/bars/test_make.py
sh plugin/importer/package.sh target/pdf2sc-open
python3 -I tests/bars/run.py target/pdf2sc-open <empty folder>
```

`run.py` opens each bar with the importer in SolidCraft without a window and compares volume and box with school arithmetic. It is red when a bar is wrong and no row guesses or asks anything, and when a square bar is not right or gets a needless question. `--small` runs some of them, as each pull request does; all run once a day, and in a pull request that changes this folder. `--stop` runs them with the choice "Stop and tell me".

| | right | marked | question | wrong, marked | wrong |
|---|---|---|---|---|---|
| before | 48 | 419 | 170 | 63 | **4** |
| now | 48 | 583 | 8 | 65 | **0** |

- The four were bars with a cut corner of 0.085 points: they came out square, and no row said a word about the corner.
- **Marked** is nearly each bar without a dashed line: that nothing is hidden is said about all of them.
- **Wrong, marked:** in 43 a place without a number was measured and rounded to another number; each such size says "check this". In 22 a small slanted side was built straight, and a row says which one.
- **The 8 questions** are hexagons and an L of 0.2 and 0.4 mm (and their twins in inch) with a size at each corner. One of these numbers finds no line, and a hexagon with straight sides would be no fair guess.

With "Stop and tell me", all 704:

| | right | marked | question | wrong, marked | wrong |
|---|---|---|---|---|---|
| before | 48 | 435 | 180 | 39 | **2** |
| now | 48 | 427 | 190 | 39 | **0** |

The two were the bars with a cut corner of 0.085 points. **The price:** eight bars whose slanted side is 0.57 points wide came out right, and are a question now. That choice asks about each small slanted side, also about one that can be built.

## A side that is hardly aslant

`run.py ... --slants` opens 280 bars whose right side leans, or whose corner is cut off, by 0 to 0.14 points of the paper ([slants.py](slants.py)): 1, 4, 12 and 40 mm wide, in files with three, two or one digit for each place, and in files whose lines do not meet by 0.01 or 0.05 points. Such a side is built straight. It is red when the part is wrong by more than 0.25 % and no row says so, and when a bar without a slant gets a row about one, also in a loose file. Only a bar that is thin for how far its lines are off may have the row that a slant would not be seen.

| | wrong by more than 0.25 %, without a word |
|---|---|
| before | **18** |
| now | **0** |

A file can draw that side in pieces: 2, 3, 5 or 20 of one length or of unequal length, with one between leaning ones that is exactly level, or as a hollow curve of 20. `slants.py` draws 330 such bars of 4 and 12 mm, and `run.py ... --slants` opens 66 of them after the 280:

| | 330 bars with a side in pieces: wrong by more than 0.25 %, without a word |
|---|---|
| before | **61** |
| now | **0** |

One of the 110 straight ones gets a needless row about a slant: its ends are off by 0.05 points, and its side is in 20 pieces. It is not among the 66. The true rate is higher: see the next table.

[chance.py](chance.py) draws bars of 1 to 12 mm in files whose ends are off by chance, by up to 0.005, 0.01, 0.02 or 0.05 points: leaning in one line or in five pieces, with a round corner, hollow, whole rounds, and straight ones. Each name is its own seed, so the same bars come again. It is not in CI. With 20 draws of each (`--draws 20`), 10,000 bars:

| | wrong by more than 0.25 %, without a word | straight ones with a needless row about a slant |
|---|---|---|
| before | **2142** of 8000 | 1 of 2000 |
| now | **33** of 8000 | 57 of 2000, all in the 1600 whose ends are off |

No part was lost or changed, and no question is new. The worst of the 33 is 1.07 % too large. More draws of the hard ones (`--only`, `--first 1000`) found 1.19 %: the known gaps of [the decision](../../docs/decisions/78-nothing-left-out.md) say where.

These counts are from the code of the importer without SolidCraft around it. CI runs the same bars in SolidCraft, and none is wrong by more than 0.25 % without a word there either. The table that `run.py` prints has 18 others under "wrong": they are off by less than that, by 0.15 % at most in the count without SolidCraft, and nobody can tell their slant from the rounding of the file.

## A small side beside a hidden floor

`run.py ... --floors 100` draws 200 blocks by chance ([floors.py](floors.py)): a corner that is cut off by 0.05 to 0.5 points, a hole without a depth, and hidden lines that are single strokes in the file. In `blind-<seed>` the hole has a floor, in `through-<seed>` it goes through; each third block has a round in strokes as well. It is red when a part is wrong, with a mark or without: the floor is drawn.

| | blind: question | blind: comes out through | through: right, with its mark |
|---|---|---|---|
| before, 40 seeds | 0 | **40** | 40 |
| now, 100 seeds | 100 | **0** | 100 |
