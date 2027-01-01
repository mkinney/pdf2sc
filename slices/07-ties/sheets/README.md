# How slices 6 to 8 are measured alone

The crate in this folder gets the **true answer of the slices before it**: the lines and small shapes of the page, the numbers with what they say, and the views. It comes from the made-up sheets, whose maker knows all of it. So a fault that is counted here is a fault of this slice and of no other ([#314](https://github.com/mkinney/pdf2sc/issues/314), [decision](../../../docs/decisions/314-ties-slice.md)).

| File | What it does |
|---|---|
| `true_input.py` | Listens to the pen of the maker while it draws a sheet, and writes the page, the numbers and the views as the text that `examples/ties.rs` reads. |
| `judge.py` | Compares each tie with the labels of the sheet. Shares no code with the crate. |
| `damage.py` | Puts one fault into the true input: one wrong number, one missing number, one view too many. |
| `score.py` | Makes the sheets, runs the tool, prints the table. Ends with 1 when one tie is wrong without a mark, when a size of the labels is missing from the table, or when fewer sizes were counted than `--at-least`. |
| `test_score.py` | The tests of the judge and of the gate. |
| `values_made.py`, `test_values.py`, `values.tsv` | [One value with its line](#one-value-with-its-line): made-up cases, their test, and what is not right today. |
| `values_cut.py`, `values.py`, `values_eye.py` | The same for real pages, by hand: gather the lines of one value, judge, draw the pictures (Pillow). |
| `known/` | What is known to fail, one file for each sheet, as `scripts/gather.py known` reads it. |

The makers are in `main` (`tests/sheets`, `tests/charts`):

```
cargo build --release --manifest-path slices/07-ties/Cargo.toml --example ties
python3 -I slices/07-ties/sheets/score.py
python3 -I slices/07-ties/sheets/score.py --damage wrong
python3 -I slices/07-ties/sheets/score.py --charts tests/charts
```

The workflow `ties.yml` runs it on the sheets and on the charts: as they are, with a wrong number, and with a view too many. It is red when one size is WRONG or not in the table. The run with a number taken away is **no gate yet**: it is not 0 (see below).

## What the words mean

- **right**: the size is at its own dimension line or round, and the slice is sure.
- **right, marked**: at the right place, with a doubt.
- **asked**: no place is given, and a doubt says so.
- **wrong, marked**: at another place, with a doubt.
- **WRONG**: at another place and sure, or no place and no word about it. This must be 0.
- **not judged**: a place is given, sure or with a doubt, but the labels do not say where the size is. Nobody knows whether it is right. Each size of the labels is in one of these six columns.

A depth, a thread and the angle of a countersink are no sizes in the plane. They are right when they go with their hole. The tables below leave the depths out (the row "without depths").

## The result

833 sheets: 16 parts in each of 24 styles that they can have, 3 seeds, without the styles that are pictures; 6632 sizes without the depths.

| | right | right, marked | asked | wrong, marked | WRONG | not judged | of |
|---|---|---|---|---|---|---|---|
| whole sheets | 5231 | 235 | 1162 | 4 | 0 | 0 | 6632 |
| one number made wrong (× 4/3 or × 3/4) | 4568 | 870 | 1162 | 32 | 0 | 0 | 6632 |
| one number taken away | 4581 | 201 | 1015 | 2 | 0 | 0 | 5799 |
| one view too many | 5245 | 221 | 1162 | 4 | 0 | 0 | 6632 |

- The number that was made wrong is counted as WRONG when the slice is sure of it, at whichever place: 0 of 833.
- **Nearly all that is asked is in four styles**: 1106 of the 1162. In `written`, `inked` and `crossed` the arrows are drawn by hand, in `one-pen` the lines of the sizes are as thick as the edges. The slice finds no place there at all, so each size is asked, and nothing is wrong.
- **The place of the number that was taken away** is handed on as a place without a number on 693 of 833 sheets. The other 140 are all the sheets of those four styles: where no place is found, a lost number leaves no trace in this slice. Counted alone it is WRONG; the other sizes of such a sheet are all asked, so the sheet does not pass in silence.
- The scale of each view: 1599 right, 358 asked (325 of them in the four styles, the others are detail views), 0 wrong. With a wrong number: 1591 right, 364 asked, 2 wrong and marked.
- The slowest sheet takes 0.01 s. The test with 150 numbers takes 0.1 s without optimization.

The charts of dimensions (64 large sheets, 1022 sizes without the depths and 1042 with them, each box a view of its own with one or a few sizes):

| | right | right, marked | asked | wrong, marked | WRONG | not judged | of |
|---|---|---|---|---|---|---|---|
| whole charts | 753 | 47 | 165 | 11 | 0 | 46 | 1022 |
| one number made wrong | 689 | 110 | 165 | 11 | 0 | 45 | 1020 |
| one number taken away | 699 | 47 | 161 | 10 | 0 | 42 | 959 |
| one view too many | 753 | 47 | 165 | 11 | 0 | 46 | 1022 |

- **Not judged are 47 with the depths**: 12 threads, 12 lengths, 10 chamfers, 7 diameters, 3 tapers and slopes, 2 radii and a depth, nearly all at a leader for which the labels have no line. The slice is sure of 22 of them. The table before left those 22 out, and 6 angles that are asked now, and it counted the other 25 as right and marked.
- Three charts have no number that could be made wrong or taken away. Those two runs leave them out and say so.

There is no fair count of the reader before the slices: `main` has no tool for it.

**No real drawing** went through this slice: nothing makes its input from one yet.

## One value with its line

**What does it measure?** ([#525](https://github.com/mkinney/pdf2sc/issues/525), kind B.) The crate gets one value with its true text, only the lines that hang on it, and the true scale of the view. So a case fails for one reason. What a value says is tested in [slice 2](../../02-letters/tests/VALUES.md).

The made-up cases, each way with sizes of our own:

| way | right | right, marked | asked | wrong, marked | WRONG | of |
|---|---|---|---|---|---|---|
| over its line | 5 | 0 | 0 | 0 | 0 | 5 |
| under its line | 5 | 0 | 0 | 0 | 0 | 5 |
| upright beside its line | 5 | 0 | 0 | 0 | 0 | 5 |
| in its line | 5 | 0 | 0 | 0 | 0 | 5 |
| upright in its line | 5 | 0 | 0 | 0 | 0 | 5 |
| outside, its arrows from outside | 5 | 0 | 0 | 0 | 0 | 5 |
| outside over a tail | 5 | 0 | 0 | 0 | 0 | 5 |
| outside over a tail, upright | 5 | 0 | 0 | 0 | 0 | 5 |
| over its line, its arrows from outside | 5 | 0 | 0 | 0 | 0 | 5 |
| with a tolerance | 5 | 0 | 0 | 0 | 0 | 5 |
| with a count | 5 | 0 | 0 | 0 | 0 | 5 |
| a diameter between two lines | 10 | 0 | 0 | 0 | 0 | 10 |
| from a zero | 0 | 0 | 10 | 0 | 0 | 10 |
| with slashes for arrows | 5 | 0 | 0 | 0 | 0 | 5 |
| on a sheet with one pen | 0 | 0 | 5 | 0 | 0 | 5 |
| shorter than 2.5 points | 0 | 0 | 5 | 0 | 0 | 5 |
| a long line, its arrows rounded to a tenth of a point | 0 | 0 | 5 | 0 | 0 | 5 |
| an angle | 0 | 0 | 5 | 0 | 0 | 5 |
| a chamfer at a leader | 5 | 0 | 0 | 0 | 0 | 5 |
| a diameter at a leader | 5 | 0 | 0 | 0 | 0 | 5 |
| a diameter at a leader without a shelf | 5 | 0 | 0 | 0 | 0 | 5 |
| a radius at a leader | 5 | 0 | 0 | 0 | 0 | 5 |
| a count at a leader | 5 | 0 | 0 | 0 | 0 | 5 |
| a thread at a leader | 5 | 0 | 0 | 0 | 0 | 5 |
| a small round at a leader | 3 | 0 | 0 | 3 | 0 | 6 |
| a thread of two rounds at a leader | 0 | 5 | 0 | 0 | 0 | 5 |
| a note of two rows at a leader | 3 | 2 | 0 | 0 | 0 | 5 |
| all | 106 | 7 | 30 | 3 | 0 | 146 |

The 3 right ones of "a small round at a leader" are threads: their arrow is at the hole, but its round was not found, and nothing says so ([#549](https://github.com/mkinney/pdf2sc/issues/549)).

**Private drawings, counts only.** 440 values were picked on 220 sheets. AI agents said twice, without seeing the other answer, which arrows belong to each; no person checked it. 77 are no test: 65 measure something else (a note, a table), 9 have no line, 2 were answered in two ways and 1 was unsure. The other 363:

| measured at | right | right, marked | asked | wrong, marked | WRONG | of |
|---|---|---|---|---|---|---|
| a line between two places | 177 | 0 | 16 | 6 | 0 | 199 |
| a round | 58 | 12 | 16 | 17 | 0 | 103 |
| an edge (chamfers) | 18 | 0 | 0 | 0 | 0 | 18 |
| an angle | 0 | 0 | 1 | 0 | 0 | 1 |
| from a common zero | 0 | 0 | 42 | 0 | 0 | 42 |
| all | 253 | 12 | 75 | 23 | 0 | 363 |

A thread is right when its arrow is at its hole, as in `judge.py`. It is also counted so when the round of the hole was not found, and nothing says that ([#549](https://github.com/mkinney/pdf2sc/issues/549)).

The causes: sizes from a zero ([#370](https://github.com/mkinney/pdf2sc/issues/370) has the rules), small rounds at a leader ([#549](https://github.com/mkinney/pdf2sc/issues/549)), long lines with rounded arrows ([#550](https://github.com/mkinney/pdf2sc/issues/550)), sizes drawn shorter than 2.5 points, sheets with one pen, and angles.

## What is known to fail

- **Arrows by hand and sheets with one pen**, as above: no place is found, each size is asked.
- **A number that is lost at a place which this slice does not see is lost in silence.** Beside the four styles above: on the charts the place is reported on 53 of 61 sheets. Of the other 8, four had no place with their number either (an angle, a table, a size from a zero), and four are leaders that end at no round: the slice does not get the words that are no sizes, so a leader without a number is like a leader to a note. Who connects the slice can close this with the texts of slice 3.
- 165 sizes of the charts get no place and are asked: most angles, some chamfers, half arrows, sizes from a zero, letters of a table, an arc length.
- 11 sizes of the charts and 4 of the sheets are at another place, with a mark. `known/` has the sheets. Most of the 11 are rounds that are drawn with their middle only, or more than once.
- A detail view, a broken view and a view that is not to scale give right places with a mark: nothing there is as long as its number.
- **Whether a plain number is a length or a diameter is not judged here.** The slice gets the kind with the number. #314 counts that apart.
