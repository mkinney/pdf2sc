# One value, one test: what does it say?

A whole sheet that fails does not say why. So each value is cut out and read alone ([#525](https://github.com/mkinney/pdf2sc/issues/525), kind A). What it measures (kind B) is tested in [slice 7](../../07-ties/sheets/README.md#one-value-with-its-line). One feature with all its sizes (kind C) is still to come.

**What is one value:** a size with its limits above each other (size, upper, lower), a note with all its rows, a sign with its number (a surface finish sign and which of the three it is, a datum letter in its box, a number in a ring, a weld sign), a frame with all its cells.

**A gap counts.** `4` with a lower limit of 0 is never `40`, where the 0 is told from its size: it is set in a smaller font, or it is smaller and off the foot line of the size, or it stands far off. Any other 0 near the size looks like a digit of it. Where such a gap is wider than 0.42 of a capital, the value is counted as "cannot tell"; a closer one is taken for one number. A sign of which only the number is read is wrong.

| File | What it does |
|---|---|
| `examples/values` | `cut` (also says [what it leaves out](#what-is-left-out)) takes the values out of PDFs that draw their letters as outlines or strokes, with the groups of the [catalogue](../README.md#the-catalogue-what-real-sheets-use-each-shape-labelled-once); `ask` reads each alone; `lines` writes all ink of a page, for kind B. |
| `values.py` | The judge. What a value is comes from two lists of labels for its shapes, by two readers who did not see each other's list. |
| `values_eye.py` | Draws pages of 80 values with what each is and what was read, for the eye. Needs Pillow, runs by hand. |
| `values_made.py` | 302 values of our own in free fonts, in 25 ways to write one. |
| `draftforge/` | 50 sizes cut out of free drawings ([source and licence](draftforge/README.md)). |
| `test_values.py`, `values.tsv` | The test, and what is not right today. It is red when a value does worse, and when one does better, so that the list stays true. |

Real lettering by hand, cut out of old public-domain plates, has its own test: [hand](hand/README.md).

## The words

- **right**: read as it is, and sure. **right, marked**: read as it is, with a doubt.
- **wrong, marked**: read as something else or only in part, with a doubt.
- **WRONG**: the same without a doubt. One piece of writing that comes out as several sure texts is WRONG, wherever it is cut (`1.` and `6`, `Ø` and `5`, `-` and `0.2`): nothing says that they belong together, and a loose `5` can be taken for a length. Limits and the rows of a note stand apart on the sheet, so each may be a text of its own.
- **nothing**: no text at all.
- **cannot tell**: two digits stand more than 0.42 of a capital apart, so the sheet can say one number (`40`) or two (`4` and `0`), and the reader said one of these. It is never counted as right. Beside a narrow digit, as in `15`, the gap can be only the room of the 1. What is right in neither way is wrong.

A gap at a decimal point is no such doubt: `1.` with room behind it and then `6` is 1.6, also when it is read as one text with a blank. A doubt at one text of a value marks the whole value.

## Our own values, and those of DraftForge

| way | right | right, marked | wrong, marked | WRONG | nothing | cannot tell |
|---|---|---|---|---|---|---|
| whole number | 8 | 4 | 0 | 0 | 0 | 0 |
| with a point | 8 | 2 | 2 | 0 | 0 | 0 |
| diameter | 9 | 2 | 1 | 0 | 0 | 0 |
| radius | 8 | 2 | 2 | 0 | 0 | 0 |
| chamfer | 9 | 1 | 2 | 0 | 0 | 0 |
| angle | 8 | 4 | 0 | 0 | 0 | 0 |
| thread | 6 | 3 | 3 | 0 | 0 | 0 |
| count | 9 | 3 | 0 | 0 | 0 | 0 |
| depth | 8 | 3 | 1 | 0 | 0 | 0 |
| hole note of two rows | 0 | 1 | 11 | 0 | 0 | 0 |
| plus and minus | 6 | 3 | 3 | 0 | 0 | 0 |
| two limits | 0 | 2 | 12 | 0 | 0 | 0 |
| a lower limit of 0 beside the size | 0 | 6 | 4 | 2 | 0 | 0 |
| fit | 6 | 3 | 3 | 0 | 0 | 0 |
| finish, machined | 0 | 0 | 3 | 9 | 0 | 0 |
| finish, not machined | 0 | 0 | 3 | 9 | 0 | 0 |
| finish, any way | 0 | 0 | 2 | 10 | 0 | 0 |
| frame of a tolerance | 0 | 0 | 10 | 2 | 0 | 0 |
| datum letter in its box | 0 | 0 | 12 | 0 | 0 | 0 |
| basic size in its box | 0 | 0 | 12 | 0 | 0 | 0 |
| number in a ring | 0 | 0 | 12 | 0 | 0 | 0 |
| weld | 0 | 0 | 12 | 0 | 0 | 0 |
| note in Chinese | 0 | 0 | 12 | 0 | 0 | 0 |
| two letters of a section | 10 | 1 | 1 | 0 | 0 | 0 |
| a wide gap behind the point | 1 | 0 | 4 | 7 | 0 | 0 |
| sizes of DraftForge | 45 | 5 | 0 | 0 | 0 | 0 |
| all | 141 | 45 | 127 | 39 | 0 | 0 |

## Private drawings, counts only

Counted before the repair of [#515](https://github.com/mkinney/pdf2sc/issues/515), and not again after it.

2,495 sheets, none refused, 52,148 values. Of these 50,360 have an answer: 12,231 different ones, each judged once and counted as often as it comes.

| kind | right | right, marked | wrong, marked | WRONG | nothing | cannot tell | of | different |
|---|---|---|---|---|---|---|---|---|
| plain sizes | 21,330 | 5,440 | 1,921 | 751 | 5 | 445 | 29,892 | 4,354 |
| radii and chamfers | 748 | 255 | 89 | 29 | 0 | 9 | 1,130 | 277 |
| holes and threads | 1,971 | 1,594 | 609 | 132 | 0 | 111 | 4,417 | 2,236 |
| tolerances | 1,009 | 730 | 1,600 | 206 | 0 | 34 | 3,579 | 2,076 |
| signs | 0 | 0 | 2,513 | 61 | 183 | 0 | 2,757 | 279 |
| Chinese notes | 0 | 0 | 5,367 | 6 | 241 | 0 | 5,614 | 2,452 |
| the rest | 1,565 | 454 | 893 | 41 | 10 | 8 | 2,971 | 557 |
| all | 26,623 | 8,473 | 12,992 | 1,226 | 439 | 607 | 50,360 | 12,231 |

Of the 607 that nobody can tell, 600 have the gap beside a narrow digit only, and 7 between two digits of full width.

### What is left out

`values cut` prints these counts and lists each place in `left.tsv`. They are in no row of the table. **The counts of arrows and of other pieces are lower bounds:** each filled shape of four corners or fewer that is not in units of a font, and each bare upright stroke, is taken for a line of the drawing and dropped earlier, without a row in `left.tsv`. Such a shape can be a thick line, a square, an arrow whose hollow back has two straight sides, and also a minus or a decimal point ([#618](https://github.com/mkinney/pdf2sc/issues/618)). Only filled triangles close to a value are counted, in the last row.

| left out | places | sheets |
|---|---|---|
| a row whose digits lie over each other, as two sizes printed on one place: no value is cut. The right answer there is to ask; what the reader says to it is not tested yet | 36 | 24 |
| an arrow in the row of a value, drawn as strokes or filled with a hollow back (but not one of four corners): its label says that it is no writing, and the value is cut without it | at least 951 | 493 |
| a line drawn as a stroke that is not upright, a ring or another piece of the drawing in the row of a value (but no filled shape of four corners or fewer), left out in the same way | at least 1,001 | 332 |
| a filled arrow tip that stands closer to a value than 0.42 of a capital: a filled triangle is never taken for a letter | at least 1,724 | 705 |

So these counts do not say what the reader makes of an arrow tip or of the end of a line that stands at a number. A tip that is one shape with a letter is not left out.

**How sure these counts are:**

- A minus or a square point that is drawn as a filled shape of four corners, not in units of a font, is missing from its value, and nothing says so. The value can then be counted as right though its true answer is another one: `-25` is cut as `25`, read as `25`, and right. How many values this touches is not known ([#618](https://github.com/mkinney/pdf2sc/issues/618)).
- They were made before the last small repair of the judge: a limit behind a number with a loose point (`2.5 0`) was WRONG also when it was read right, and a blank at another place of such a number was let pass. They were not made again.
- The labels were given by AI agents in two readings that did not see each other, not by a person. Where the two differ there is no answer.
- 1,363 values have a shape without a sure label, most of them shapes that come only once. 425 more are a piece of a value, or two values in one cut. None of these 1,788 is in the table.
- Agents looked at all pages of the run before the last repairs of the cutter. They found 16 faulty cells among 4,270 of the plain sizes, and about 560 in the other kinds, nearly all from the cutting and not from a label. The faults that came often were then repaired. The pages of the last run were only looked at in samples, so some faulty cuts are still in the counts.
- Of what is left out an agent looked at all 36 rows, and at the 144 most frequent shapes of the arrows and of the other pieces each. Which of them is an arrow is told by its form; one of those 144 is none.

The drawings, the cut values, the answers and the pages are private and stay outside of this repository.

## What is wrong most often

| cause | issue |
|---|---|
| a wide gap behind the decimal point: one number comes out as two sure texts (876 of the 1,226) | [#546](https://github.com/mkinney/pdf2sc/issues/546) |
| a value is cut into sure texts at another place, as at `±`, `↧`, `-` or behind a count (279 of the 1,226) | [#515](https://github.com/mkinney/pdf2sc/issues/515) has the dash; the others have no issue yet |
| the limits beside a size are read into its number | [#547](https://github.com/mkinney/pdf2sc/issues/547) |
| the box, ring or frame around a text is not handed on | [#548](https://github.com/mkinney/pdf2sc/issues/548) |
| the sign of a surface finish | [#514](https://github.com/mkinney/pdf2sc/issues/514) |
| Chinese notes | [#495](https://github.com/mkinney/pdf2sc/issues/495) |
| the point or dash as a text of its own, the counterbore sign, 0 as O, ± | [#515](https://github.com/mkinney/pdf2sc/issues/515), [#516](https://github.com/mkinney/pdf2sc/issues/516), [#517](https://github.com/mkinney/pdf2sc/issues/517), [#519](https://github.com/mkinney/pdf2sc/issues/519) |

## What remains of #525

Asked for in the issue or its comments, and not there:

- kind C: one feature with all its sizes;
- small made-up tests for the end of an extension line that touches a number and looks like a minus;
- for two ordinate sizes printed over each other: ask, never guess;
- for an arrow tip that touches a number and is read as `A`;
- for hatching that is read as `/ / /`;
- for a number in a triangle, the mark of a change;
- for the centerline sign, which is not the letters CL;
- for two to four surface finish signs side by side, each with its own number;
- for `0.00 : ±0.01` in a table of general tolerances, which never becomes a size;
- for the name of a company, which is no value.

## By hand

    cargo build --release -p pdf2sc-letters --example values
    python3 -I slices/02-letters/tests/test_values.py [--write]
    target/release/examples/values cut OUT [--labels LIST] FILE.pdf ...
    python3 -I slices/02-letters/tests/values.py judge CASES ANSWERS --a A.tsv --b B.tsv
    python3 -I slices/02-letters/tests/values_eye.py sheets CASES ANSWERS OUT
