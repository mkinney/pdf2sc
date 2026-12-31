# Made-up test sheets that are as untidy as real ones

One command makes one sheet ([#266](https://github.com/mkinney/pdf2sc/issues/266)):

```sh
python3 -I tests/sheets/make.py --list                     # the parts and the styles
python3 -I tests/sheets/make.py block marks                # block-marks-0.pdf and its two files, in target/sheets
python3 -I tests/sheets/make.py block marks --seed 7       # the same part in another look of the same style
python3 -I tests/sheets/make.py --full 14 --left-out 3     # one sheet as full as a real one: 14 ribs, 3 holes without a place
```

To try one skill of the reader and not a whole part, there are [charts](../charts/README.md).

It needs Python and nothing else. The same part, style and seed give the same bytes. The sheets are not kept in the repository: whoever needs one makes it. Only two full ones are, in [../full](../full), for the test that counts how much work the importer has with them ([#288](https://github.com/mkinney/pdf2sc/issues/288)).

**All of it is made up:** parts, sizes, names, numbers and layouts. Nothing is traced, copied or resized from a drawing. Do not make real parts from these sheets.

## The three files

| File | What it holds |
|---|---|
| `block-marks-7.pdf` | the sheet; a PNG in the style `screenshot` |
| `block-marks-7.truth.json` | the part: its unit, why the importer `must_ask` if it must, what somebody `changed` by hand (which size, what it was, what it is now, in the unit of the part: the new number counts), and in mm its volume, box (wide, deep, high as the front view stands), middle of mass and holes, from the lower left front corner. A table for three parts and an assembly have no volume: there is no one right part. A slot and a groove are not among the holes; the judge sees them by the volume and the middle of mass |
| `block-marks-7.labels.json` | what stands where on the sheet |

In the labels, places are points of 1/72 inch from the top left corner of the page, y down. A box is `[left, top, right, bottom]`. Where the sheet is a picture, `picture` has its `matrix` `[a, b, c, d, e, f]`: the place `x, y` of the labels is the dot `a x + c y + e`, `b x + d y + f`. An old scan also has `bend` `[p, q]`, because the sheet curved on the glass: before the matrix, `x` becomes `x + p sin(pi y / height)` and `y` becomes `y + q sin(pi x / width)`, both from the `x` and `y` of the label and the size of the page. Its `troubles` are the switches of its style with their strength, and `damage` says what lies where: a crease, a stain, a torn corner, a stamp or a pencil note over a size.

| In the labels | For each |
|---|---|
| `views` | its name, from where it is seen, and the box around its outline. A `detail` also has the view that it is `of`, and how many `times` larger it is |
| `sizes` | its words, value, kind (`length`, `diameter`, `radius`, `depth`), how many it counts for, its view (the number in `views`, from 0), the box and the turn of its words, the ends of its dimension line, and what it measures: two `points` or a `circle` `[x, y, radius]` of the view. `broken`: a piece of what it measures is not on the paper. `drawn`: what it measures, where another number stands. `letter`: it stands there and no number does. `crossed`: the old number beside it that is crossed out, with its words, value and box. `lost`: nobody can read this size; the word says why (`blot`, `hole`, `rubbed`) |
| `others` | what is no view and no size, with its kind and box: the frame, the title block, notes, a logo, a stamp, a small symbol (`form` says which: `surface`, `balloon`, `revision`, `datum`), a picture of the part, a `table` with its rows, the words below a view (`caption`), the letters of a section or a detail. The symbol of the projection has no words; `means` says which it is |

## The styles

| Style | Its trouble |
|---|---|
| `tidy` | none: what the others are compared with |
| `marks` | a logo, a stamp and small symbols beside the views |
| `pictures` | a picture of the part in lines, a shaded one, or both |
| `no-unit` | no word names the unit |
| `angle` | first or third angle, and only the symbol says which, or nothing does |
| `colour` | coloured sizes, and short notes that are not level |
| `hand` | a font that looks like lettering by hand; each seed is another person |
| `no-table` | a font whose letters the PDF does not name: a person reads the sheet, and a copy of its text is nonsense. In half of the sheets the font itself still has its table |
| `lines` | letters as strokes or as filled shapes, plain or by hand, and no text; sometimes only the title block is text |
| `strokes` | each dash of a hidden line or a centre line is a line of its own |
| `section` | one view is a section with hatching, and a line with two letters says where it is cut |
| `detail` | a small place stands beside the views again, larger, and only there with its size |
| `broken` | a piece of a long view is left out, so some sizes are longer than their lines |
| `filled` | the faces of the views have a light colour |
| `count` | "4 PLCS", "4 PLACES" or "TYP" behind a size and not "4X" before it |
| `missing` | one size is not on the sheet. **No part may come from this style and the next three without a question** |
| `contradicting` | two sizes do not agree: a row does not add up to the whole, or one length has two numbers |
| `table` | two sizes are the letters A and B, and a table has their numbers for three parts |
| `assembly` | several parts put together, with numbers in circles and a list. It has three sheets of its own: `collars`, `pins`, `capped` |
| `screenshot` | a clean picture of the screen, 110 to 200 dots per inch: a PNG and no PDF |
| `scan` | a rough scan of the same sheet: a PDF that holds only a picture, turned a little, grey or black and white, with noise and dust. The same part and seed give the same sheet as `screenshot` |
| `written` | sizes and notes written by hand: no sign is like the next one, fractions, inch marks, DIA., DRILL and REAM in words, R behind the number, rows that are not even |
| `inked` | the lines are by hand too: corners that do not meet or run over, a width that changes, circles that do not close quite, uneven dashes and hatching |
| `old-scan` | the sheet of `inked` as a scan or a copy after many years. Each trouble is a switch of its own: yellow paper, uneven light, ink that ran, lines that break, dust, creases, a torn corner, stains, the back that shines through, a stamp or a pencil note over a size, a bent sheet, black and white only, a copy of a copy |
| `blueprint` | the sheet of `inked` in white lines on uneven blue, with the same troubles |
| `crossed` | by hand, and one size or two are crossed out. The new number stands beside it with a letter in a triangle, and the notes say what it was. **The new number counts.** One in three is a scan. The views already have the new size |
| `unreadable` | an old scan on which a blot, a hole or rubbing took one size. **No part may come from it without a question** |
| `one-pen` | the lines of the sizes are drawn with the pen of the edges: no width tells them apart |
| `large-arrows` | arrows as long as those of a large sheet that was printed small |

## Troubles of pictures

A trouble that keeps the reader of pictures from finding the lines of real pictures, which may not be shown here, becomes a look of its own ([#163](https://github.com/mkinney/pdf2sc/issues/163)). It is made like a style, `python3 -I tests/sheets/make.py bracket slim-heads`, but it is in no table of the sheets that SolidCraft opens: [reader/tests/made_pictures.rs](../../reader/tests/made_pictures.rs) reads one sheet of each, kept in [../made-pictures](../made-pictures).

| Trouble | What it is |
|---|---|
| `slim-heads` | a small, soft picture of the screen, 110 or 130 dots per inch: the dimension lines are nearly as heavy as the edges, and the arrow heads are short and slim. In black and white such a head is a flat bump on its line |
| `dots` | a clean picture of the screen, 130 to 200 dots per inch: each dimension line ends in a small filled round on its extension line, not in an arrow head |
| `wide-heads` | a clean picture of the screen, 150 or 200 dots per inch: the arrow heads are filled, short, and as wide as 80 to 90 degrees |
| `watermark` | a clean picture of the screen, 130 to 200 dots per inch: the black drawing lies over large, pale words in wide strokes, from corner to corner |
| `worn-heads` | a clean picture of the screen, 130 to 200 dots per inch: each second arrow head is worn to a lump that has grown together with the line at its tip |

On an old scan a person must be able to read each size that the truth needs, and the title block. So [aged.py](aged.py) looks at each of them after all the damage and gives back ink where too much is gone, and `test_old.py` measures it. Only `unreadable` has a size that is gone, and its truth says `must_ask`.

Not each part can have each style: a solid pin has no section, a washer is not long enough to be broken, and one hole needs no count. The table has a `–` there.

Widths of lines, arrows, letters, gaps and the title block differ from seed to seed in every style, also in `tidy`.

## Sheets on which not each shape is a view

[causes.py](causes.py) makes sheets with one trouble each ([#301](https://github.com/mkinney/pdf2sc/issues/301)), with the same three files:

```sh
python3 -I tests/sheets/causes.py --list                   # the causes, and what has to come out
python3 -I tests/sheets/causes.py detail --seed 3          # detail-3.pdf and its two files, in target/sheets
```

| Cause | Its trouble | What has to come out |
|---|---|---|
| `detail` | a slot whose sizes stand only at an enlarged view of it | the part |
| `other-scale` | a view that stands there once more, twice as large | the part |
| `table` | a ruled table beside the views | the part |
| `one-width` | all lines have one width, and the arrow heads are drawn as lines | the part |
| `broken` | a turned part that is drawn broken | the part |
| `moved` | a view a few mm out of line | the part |
| `far-off` | a view far out of line | a question |
| `a-view-more` | one view of another part | a question |
| `two-parts` | two whole parts, in one scale or in two | a question |

[test_causes.py](../../plugin/importer/ci/test_causes.py) opens four of each with SolidCraft.

## Turned parts

[turned.py](turned.py) makes sheets of turned parts with one trouble each ([#376](https://github.com/mkinney/pdf2sc/issues/376), [#377](https://github.com/mkinney/pdf2sc/issues/377), [#378](https://github.com/mkinney/pdf2sc/issues/378), [#379](https://github.com/mkinney/pdf2sc/issues/379)), in mm and in inches, with the same three files:

```sh
python3 -I tests/sheets/turned.py --list                          # the cases, and what has to come out
python3 -I tests/sheets/turned.py limits-plain-mm --seed 3        # turned-limits-plain-mm-3.pdf and its two files, in target/sheets
```

| Cases | Their trouble | What has to come out |
|---|---|---|
| `limits-upper`, `-lower`, `-plain`, `-stack` | a diameter given as two limits, drawn at one of them or at the plain size, and another diameter without a size | the part, with a mark |
| `limits-all` | the same, and no size is missing | the part |
| `limits-wrong` | the same, and a plain size does not fit its line | a question |
| `limits-alone` | only the diameter with two limits has a size | a question |
| `round-disc`, `-shoulder`, `-end`, `-two` | an outer edge, a shoulder, an end or two of them are round; `-bare`: without the lines and circles where a round begins; `-alone`: without the view of the end | the part |
| `round-four` | four round edges of a ring, with `4X` or TYP | the part |
| `round-four-once`, `-rim` | the same, or a rim that is a half circle, and one radius without a count | the part, with a mark |
| `round-four-other`, `-missing` | a round has no size | the part, with a mark: it is measured |
| `round-wrong` | the radius is not the one that is drawn | a question |
| `cross-pin`, `-tap`, `-deep`, `-step` | a plain, a tapped and a blind hole across a pin, and one across the smaller end of a stepped shaft; `-alone`: without the view of the end | the part |
| `cross-walls`, `-wall`, `-wall-deep` | a hole through both walls of a tube, or through one; `-alone` as above | the part |
| `cross-slot` | a slot along the axis that is open at an end; `-alone` as above | the part |
| `cross-curve`, `-line`, `-gap` | a view from above, with a curve, a straight line or nothing where the hole meets the round body | the part |
| `cross-silent` | only the view of the end says that the hole goes through | the part |
| `cross-open`, `-unplaced`, `-slot-bare` | nothing says how deep the hole is, where it is, or how wide the slot is | the part, with a mark |
| `cross-wrong`, `-flat` | the place does not fit its line, or nothing says that the body is round | a question |
| `sink-plate-`, `sink-ring-` with `word`, `sign`, `angle`, `back`, `both`, `tap` | a plate or a ring with a countersink: the word or the sign, 82 degrees, at the far side, on both sides, at a tapped hole | the part |
| the same with `bare` | the outer circle is left out | the part |
| the same with `tap-bare`, `unseen`, `lines` | at a tapped hole without a size, only in the note, or without an angle in it | the part, with a mark |
| the same with `open`, `wrong` | nothing says the angle, or it does not fit its lines | a question |
| `sink-plate-four`, `-middle`, `-plain`, `-off` | four times; a sentence says that the hole is in the middle, also without a countersink, or where it is not | the part; `-off`: a question |

[test_turned.py](../../plugin/importer/ci/test_turned.py) opens four of each with SolidCraft. How many are right stands in [turned.json](../../plugin/importer/ci/turned.json); a wrong part is never right, with a mark or without.

## Blocks that look like a flat plate from above

[plates.py](plates.py) makes blocks with a slope, a channel or a step that a view from above does not show, or only in dashed lines, and real plates beside them ([#382](https://github.com/mkinney/pdf2sc/issues/382)), with the same three files:

```sh
python3 -I tests/sheets/plates.py --list                   # the forms, and what has to come out
python3 -I tests/sheets/plates.py side-slope-odd --seed 2  # side-slope-odd-2.pdf and its two files, in target/sheets
```

An even seed is in mm, an odd one in inch, and two of four seeds have no hidden lines. No sheet forbids to scale it. The forms that end with `-tall` are as high as they are deep, so that the view from the front is as large as the one from above. The importer tries a flat plate only when the views make no part, so each block is there four times: with all its sizes, without one (`-unsaid`), with one that contradicts the others (`-odd`), and with a letter for one (`-letter`). The truth has the volume of the wrong part too, as `flat_plate_mm3`. [test_plates.py](../../plugin/importer/ci/test_plates.py) opens four of each with SolidCraft, those with a trouble once more with a typed thickness. It is red when a block comes as a flat plate, also as one with a mark, and when a real plate does not come.

## Sheets whose note is easily misread

[notes.py](notes.py) makes sheets of one block whose note at the hole has one form each that was misread in silence ([#317](https://github.com/mkinney/pdf2sc/issues/317)), with the same three files:

```sh
python3 -I tests/sheets/notes.py --list                    # the forms, and what has to come out
python3 -I tests/sheets/notes.py two-mouths --seed 3       # note-two-mouths-3.pdf and its two files, in target/sheets
```

Two counterbores in one note, `1-1/2 DEEP`, `↧3/8` on a sheet in mm, `CS` and `C/BORE`, `ALL HOLES THRU EXCEPT Ø8`, two sizes at one round, and more. [unsigned.py](unsigned.py) has the same notes without the sign for diameter (`.25 DRILL C'BORE .5 X .2 DEEP`), at one hole and with `4X` at four, the words in other orders, and notes for all holes of one size (`ALL .281 HOLES THRU`). A note is one label with all its rows. A note for all holes is among the `sizes` too, with `holds`: `each`, and measures nothing. In the truth, `asks` says whether only the depth is not sure, `threads_mm` has the outsides of the threads, and a countersink is a cone: it is in the volume and not among the holes.

The judge of [slices 10 and 10b](../../slices/10b-depth/README.md) counts them. The importer is not tried with them yet.

## What the importer makes of them

[test_styles.py](../../plugin/importer/ci/test_styles.py) opens the sheets with SolidCraft and judges what comes.

| When | What |
|---|---|
| in each pull request that changes more than text | a small set: each part once and each style once, about 23 sheets |
| once a day, [made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml) | each part in each style, with a table of part by style; and the same in five looks that no day had before, where only a wrong part without a mark fails |

After a change of the reader or the builder, start the daily run for your branch too (Actions > Made-up sheets > Run workflow), or on your computer:

```sh
sh plugin/importer/package.sh target/pdf2sc-open
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up                  # all pairs, a minute or two
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up --small
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up --more 100 5     # looks 100 to 104
```

A sheet gives

- **right:** the part, as [judge.py](judge.py) compares it with the truth. It may stand another way, but not be the mirror image;
- **marked:** the right part, and a size that says "check this". A sheet that names no unit has to have that mark at the unit, else it counts as wrong: the unit was guessed in silence;
- **question:** no part, and the reason;
- **asked:** what is right for a sheet that must not give a part in silence (`must_ask` in its truth says why): no part and the reason, or the part as it was drawn with a size that says "check this". The right part without a mark is wrong here, because it was a guess. For a table and an assembly each part is wrong;
- **wrong, marked** or **wrong:** another part, with or without a size that says "check this".

What is not right today stands in [known.json](known.json) with its reason. The test is red when a sheet does worse than its row, and also when it does better: then change its row in the same pull request, or take it out when the sheet is right now. A row `*/lines` stands for each part in that style that has no row of its own, and a row `flange/*` for each other style of that part. **A wrong part without a mark is never known:** it has no row, and the test stays red until it is repaired.

A mark counts wherever it stands. The test does not know if it is at the size that is wrong, so read the line of a **wrong, marked** sheet, and of an **asked** one that gives a part.

The page reads pictures too. [made-sheets.mjs](../../web/tests/made-sheets.mjs) gives it the same screenshots and scans and counts the sizes that it reads right and wrong against the labels. It counts no parts, because the page builds none from a picture before a person has compared each size. It fails when a wrong or invented size has no mark, or when fewer sizes are right than before.

## Add a style

A new trouble of real sheets becomes a style in the pull request that repairs it. When it was seen on a private sheet, take over **the kind of trouble, in words**, and nothing else: no part, size, name, logo or layout, and nothing traced or resized.

1. Give the trouble a name and one sentence in `STYLES` of [styles.py](styles.py), and say there what it changes of `BASE`.
2. When `BASE` has no entry for it, add one **at its end**, with the value that means "as usual". The seed is taken in this order, so an entry in the middle gives every sheet another look. Then use it where it is drawn: `drawn.py` for a view and its sizes, `cuts.py` for a view of another kind, `asides.py` for what stands beside the views, `title.py` for the title block.
3. When not each part can have it, add to `NEEDS` in [make.py](make.py) what a part needs.
4. Label what is new on the sheet, and give it a row in the tables of this page.
5. Make some sheets and look at them: a person has to be able to read them, and they should look like real ones. `python3 tests/sheets/test_make.py` finds words that lie on each other.
6. Run all pairs. What is not right goes into [known.json](known.json) with what the importer says. A wrong part without a mark gets an issue with the command that makes the sheet.

A new part goes to the **end** of its list, in [more_parts.py](more_parts.py) or a file beside it, because its place there is its seed in the test. It needs its volume and box by hand in `test_make.py`, its projection in `ANGLES` of `test_styles.py`, and only the sizes that a person needs to make it.

## How it is built

| File | What it does |
|---|---|
| [parts.py](parts.py) | the parts as data: bodies that are added and cut away, and the sizes that a sheet has to show. The bodies may not share room, because the volume of the truth adds them up: `test_make.py` looks for that along many rays |
| [more_parts.py](more_parts.py), [grooves.py](grooves.py) | six more parts; a slot with round ends and a half round groove, which are round only in part |
| [unfit.py](unfit.py) | the sheets that must not give a part: what is changed in a part for them, and the assemblies |
| [solid.py](solid.py) | how a part looks from a side: which edge is seen and which is hidden follows from the bodies |
| [styles.py](styles.py) | the styles as data: `BASE` is what is usual, a style is what it changes of it. A pair is a range, a list is a choice, and the seed takes one |
| [drawn.py](drawn.py), [title.py](title.py), [paper.py](paper.py) | a view with its sizes; the frame, title block and notes; the pen and the labels |
| [cuts.py](cuts.py) | a section, a detail, a broken view |
| [raster.py](raster.py) | paints a sheet as a picture: a screenshot or a scan |
| [full.py](full.py) | the full sheet: a base with as many ribs as you say, in place of a part and a style |
| [letters.py](letters.py), [font.py](font.py) | letters of our own as strokes of a pen, plain or by hand; the TrueType font that is made of them |
| [script.py](script.py) | writing by hand: a few shapes for each sign as strokes, drawn anew each time |
| [ruler.py](ruler.py) | lines, circles, dashes and arrows as a ruling pen, a compass and a hand leave them |
| [wording.py](wording.py), [byhand.py](byhand.py) | how an old sheet says a size and what its title block says; where the words stand, and a size that is crossed out |
| [aged.py](aged.py), [wear.py](wear.py) | an old scan: what happens to the ink, the paper and the picture; folds, stains, a torn corner, a stamp over a size |
| [asides.py](asides.py) | what is no view: logos, stamps, symbols, pictures, aslant notes |
| [test_old.py](test_old.py) | checks the sheets by hand and the old scans: no two signs alike, all words in their boxes, each size still to be read, the lost one gone |
| [test_make.py](test_make.py), [test_judge.py](test_judge.py) | check the truth against arithmetic by hand, the labels against the sheet, and the judge with wrong and mirrored parts. `SEEDS=40 python3 tests/sheets/test_make.py` tries more looks than the 2 of a pull request; the daily run has 20 |
| [causes.py](causes.py), [test_causes.py](test_causes.py) | the sheets with one trouble each, and their test |
| [turned.py](turned.py), [lathe.py](lathe.py), [turned_view.py](turned_view.py), [turned_limits.py](turned_limits.py), [turned_rounds.py](turned_rounds.py), [crosscuts.py](crosscuts.py), [sinks.py](sinks.py), [test_turned.py](test_turned.py) | the turned parts: the sheets, the shape with its volume, its views, the cases, and their test |
| [notes.py](notes.py), [unsigned.py](unsigned.py), [test_notes.py](test_notes.py) | the sheets whose note is easily misread, and their test |

What was decided, and why: [266-made-up-sheets.md](../../docs/decisions/266-made-up-sheets.md).
