# Made-up test sheets that are as untidy as real ones

One command makes one sheet ([#266](https://github.com/mkinney/pdf2sc/issues/266)):

```sh
python3 -I tests/sheets/make.py --list                     # the parts and the styles
python3 -I tests/sheets/make.py block marks                # block-marks-0.pdf and its two files, in target/sheets
python3 -I tests/sheets/make.py block marks --seed 7       # the same part in another look of the same style
python3 -I tests/sheets/make.py --full 14 --left-out 3     # one sheet as full as a real one: 14 ribs, 3 holes without a place
```

To try one skill of the reader and not a whole part, there are [charts](../charts/README.md). The sheets whose sizes go to the edge of a hole have [a page of their own](edges.md).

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
| `others` | what is no view and no size, with its kind and box: the frame, the title block, notes, a logo, a stamp, a small symbol (`form` says which: `surface`, `balloon`, `revision`, `datum`), the `zero` of a row of sizes, a picture of the part, a `table` with its rows, the words below a view (`caption`), the letters of a section or a detail. The symbol of the projection has no words; `means` says which it is |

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
| `strokes` | each dash of a hidden line or a centre line is a line of its own, and the pattern begins anywhere, in a dash or in a gap |
| `section` | one view is a section with hatching, and a line with two letters says where it is cut |
| `detail` | a small place stands beside the views again, larger, and only there with its size |
| `broken` | a piece of a long view is left out, so some sizes are longer than their lines |
| `filled` | the faces of the views have a light colour |
| `count` | "4 PLCS", "4 PLACES" or "TYP" behind a size and not "4X" before it |
| `missing` | one size is not on the sheet. **No part may come from this style and the next three without a question.** One exception: a length of `clamp` that its middle lines give ([#383](https://github.com/mkinney/pdf2sc/issues/383)). There the right part may come, and a wrong one is a fault as everywhere |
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
| `zero-edge` | each length is counted from one zero edge: a row of numbers along a side of a view, each at the end of a thin line without arrows, and one of them is `0`. Where two places are close, a line steps aside. The 0 is at the low or at the high end of the row. The part is the same as in `tidy` |
| `wrong-unit` | the title block names the other unit, with a general tolerance as that one has it: both are left over from a template. The scale beside them fits the lines only in the right unit ([#421](https://github.com/mkinney/pdf2sc/issues/421)). The unit may not be taken in silence |
| `one-pen-strokes` | `one-pen` and `strokes` at once, as simple CAD programs draw: each dash of a hidden line or a centre line is a line of its own, and its pen, which draws the sizes too, is 0.82 of the edges, 0.9 of them, or just as wide |
| `no-ends` | dimension lines and leaders with nothing at their ends: no arrow, no slash and no dot. Only the number at the line and the extension lines that go a little past it say what it is |

## Troubles of pictures

A trouble that keeps the reader of pictures from finding the lines of real pictures, which may not be shown here, becomes a look of its own ([#163](https://github.com/mkinney/pdf2sc/issues/163)). It is made like a style, `python3 -I tests/sheets/make.py bracket slim-heads`, but it is in no table of the sheets that SolidCraft opens: [reader/tests/made_pictures.rs](../../reader/tests/made_pictures.rs) reads one sheet of each, kept in [../made-pictures](../made-pictures).

| Trouble | What it is |
|---|---|
| `slim-heads` | a small, soft picture of the screen, 110 or 130 dots per inch: the dimension lines are nearly as heavy as the edges, and the arrow heads are short and slim. In black and white such a head is a flat bump on its line |
| `dots` | a clean picture of the screen, 130 to 200 dots per inch: each dimension line ends in a small filled round on its extension line, not in an arrow head |
| `wide-heads` | a clean picture of the screen, 150 or 200 dots per inch: the arrow heads are filled, short, and as wide as 80 to 90 degrees |
| `watermark` | a clean picture of the screen, 130 to 200 dots per inch: the black drawing lies over large, pale words in wide strokes, from corner to corner |
| `worn-heads` | a clean picture of the screen, 130 to 200 dots per inch: each second arrow head is worn to a lump that has grown together with the line at its tip |
| `coloured-sizes` | a picture of the screen in colors ([#361](https://github.com/mkinney/pdf2sc/issues/361)): thin black edges and sizes in one color, all lines of one width. The frame is wider |
| `coloured-edges` | the same the other way round: the edges have a color, the sizes are black |
| `one-colour` | the sheet of `coloured-sizes` with edges and sizes in one color: only the form of the lines tells them apart |
| `red-stamp` | thin black edges, blue sizes, and a red stamp that lies over the edges of a view |
| `zero-edge-seen` | a clean picture of the screen of a sheet as in `zero-edge`. The `0` is not read there, because a hole looks like one: see [zero_edge_seen.rs](../../reader/tests/zero_edge_seen.rs) |

On an old scan a person must be able to read each size that the truth needs, and the title block. So [aged.py](aged.py) looks at each of them after all the damage and gives back ink where too much is gone, and `test_old.py` measures it. Only `unreadable` has a size that is gone, and its truth says `must_ask`. Not each part can have each style: a solid pin has no section, a washer is not long enough to be broken, and one hole needs no count. The table has a `–` there. Widths of lines, arrows, letters, gaps and the title block differ from seed to seed in every style, also in `tidy`. [PAIRS.md](PAIRS.md) has the sheets that are made twice, with text and with drawn letters ([#492](https://github.com/mkinney/pdf2sc/issues/492)). [dashes.md](dashes.md) says how the lines of a picture are counted, and the edges in a row that come out as a dashed line ([#565](https://github.com/mkinney/pdf2sc/issues/565)).

## Sheets on which not each shape is a view

[causes.py](causes.py) makes sheets with one trouble each, such as a detail, a table, a gap in the edges or two parts: [the causes, and what has to come out](causes.md).

## Parts whose places have different heights

[levels.py](levels.py) makes sheets of steps, pads, rims and pockets ([#362](https://github.com/mkinney/pdf2sc/issues/362)), with the same three files:

```sh
python3 -I tests/sheets/levels.py --list                   # the parts, and what has to come out
python3 -I tests/sheets/levels.py rim --seed 3             # rim-3.pdf and its two files, in target/sheets
python3 -I tests/sheets/levels.py rim --lost 2             # the same without its third size
python3 -I tests/sheets/levels.py --luck 7 --voxels --two  # a part by chance, which can be hollow, in two views
python3 -I tests/sheets/levels.py --luck 7 --slanted front-side  # a part by chance with one slanted edge, in these views
python3 -I tests/sheets/levels.py --edge 3 --slanted front-above --holes  # a block with this one of its 12 edges cut slanted
```

The parts are in [heights.py](heights.py). Of nine sheets nobody can know the solid, and for them no part may come without a mark: two hidden walls, a step along an edge or a slanted corner there, and a floor or a pad that no line shows. [slants.py](slants.py) cuts one edge slanted: each of the 12 edges of a block, in each pair of views with the front view and in all three, and one edge of the parts by chance. Such a part may be right, marked or a question, and never wrong without a mark. Four have a shape that the builder leaves out: a slanted floor, an undercut, a hole from the side that ends inside, and a rib with round roots. There a question has to come. [areas.py](areas.py) draws the views; it shares only the rays with `solid.py`, and `test_levels.py` compares the two. [test_levels.py](../../plugin/importer/ci/test_levels.py) of the importer opens them with SolidCraft.

## Sheets with far more lines than the part has

[crowded.py](crowded.py) makes sheets of a turned part and of a plate, each with one crowd of lines that are no edges ([#367](https://github.com/mkinney/pdf2sc/issues/367)), with the same three files:

```sh
python3 -I tests/sheets/crowded.py --list                      # the crowds, and what has to come out
python3 -I tests/sheets/crowded.py turns sleeve --seed 3       # crowd-turns-sleeve-3.pdf and its two files, in target/sheets
```

| Crowd | What it is | What has to come out |
|---|---|---|
| `plain` | nothing but the views and their sizes | the part |
| `hatch` | a view is cut, with close hatching | the part |
| `turns` | the turns of a thread, drawn one by one | the part, with `CHECK:`: no note says that they are a thread |
| `noted` | the same, and a note that names the thread | the part, and the turns are no question; the note itself still gives `CHECK:`, for the part has no thread |
| `words` | a long note inside of a view, its letters in strokes | the plate; on the turned part a question that says what the lines are |
| `picture` | a picture of the part at an angle, its curves in fine steps | the part |
| `logo` | a logo of many short strokes at the title block | the part |
| `frame` | a rule along the frame, marks of its zones, a table of changes | the part |
| `steps` | each edge is written as many short pieces | the part |
| `all` | all from `hatch` to `steps`, without the two notes | the part, with `CHECK:` |
| `too-full` | a view full of strokes | a question that says what the lines are |
| `arcs` | a view full of short rounds, thousands of them | the same, in seconds |
| `circles` | a view with thousands of small circles in another width of line | the same, in seconds |

With `--hole large` or `--hole small` the plate has one more hole, without a size and in another width of line ([decision](../../docs/decisions/201-drawn-holes.md)). On each of these sheets it has to be the same question as on `plain`.

The pictures and the logo are made from our own parts. [test_crowded.py](../../plugin/importer/ci/test_crowded.py) opens two of each with SolidCraft, and one with each hole.

## Blocks that look like a flat plate from above

[plates.py](plates.py) makes blocks with a slope, a channel or a step that a view from above does not show, or only in dashed lines, and real plates beside them ([#382](https://github.com/mkinney/pdf2sc/issues/382)), with the same three files:

```sh
python3 -I tests/sheets/plates.py --list                   # the forms, and what has to come out
python3 -I tests/sheets/plates.py side-slope-odd --seed 2  # side-slope-odd-2.pdf and its two files, in target/sheets
```

An even seed is in mm, an odd one in inch, and two of four seeds have no hidden lines. No sheet forbids to scale it. The forms that end with `-tall` are as high as they are deep, so that the view from the front is as large as the one from above. The importer tries a flat plate only when the views make no part, so each block is there four times: with all its sizes, without one (`-unsaid`), with one that contradicts the others (`-odd`), and with a letter for one (`-letter`). The truth has the volume of the wrong part too, as `flat_plate_mm3`. [test_plates.py](../../plugin/importer/ci/test_plates.py) opens four of each with SolidCraft, those with a trouble once more with a typed thickness. It is red when a block comes as a flat plate, also as one with a mark, and when a real plate does not come.

## Sheets with a tapped hole from the side

[tapped.py](tapped.py) makes a turned part and a block, in mm and in inches, with one tapped hole that a view shows from the side ([#371](https://github.com/mkinney/pdf2sc/issues/371)). `python3 -I tests/sheets/tapped.py --list` names the 64 forms. Each has the same three files.

| Form | What it shows | What has to come out |
|---|---|---|
| `through-even`, `through-short`, `through-run-out` | the thread as long as the drill, shorter, or shorter with a run-out | the part |
| `blind-even`, `blind-short`, `blind-run-out` | the same in a blind hole with a flat end; the note says how deep the thread goes | the part, marked |
| the same with `-point` | the drill ends in a point | the part, marked |
| `sized`, `sized-point` | a size says how deep the drill goes | the part; the point marked |
| `said`, `said-through` | the note says it | the part |
| `behind` | the thread stands behind a real wider bore | the part |
| `stepped` | a real stepped hole without a thread | the part |
| `alike` | a real bore that is as wide as the thread behind it | the part with a mark, or a question |

[test_tapped.py](../../plugin/importer/ci/test_tapped.py) builds two of each with SolidCraft and names the forms that give a question today.

## Sheets with a thread in other words

[worded.py](worded.py) makes a block with one or two tapped holes whose note says the usual thing in other words ([#372](https://github.com/mkinney/pdf2sc/issues/372)), in mm and in inches. `python3 -I tests/sheets/worded.py --list` names the 68 forms.

| Form | The note | What has to come out |
|---|---|---|
| `usual` | `1/4-20 UNC-2B`, `M10X1.5` | the part |
| `bare`, `glued`, `limit`, `said` | `1/4-20`, `UNC2B`, `(H3 TAP)`, `Tapped Hole` | the same part |
| `loose`, `loose-words` | all texts of the sheet in a font that is set loosely | the same part |
| the same with `-deep`, `-twice` | a depth in place of THRU; `2X` and two holes, with two sizes side by side | the part; a depth marked |
| `said-open` | no word says how deep, and the lines show a floor | the part, marked |
| `said-open-thru` | no word says how deep, and the lines go from face to face | the part |
| `places-behind`, `times-behind` | `TAP THRU M10X1.5 (2 places)`, `M10X1.5 tap thru (x2)` | the same part as from `2X M10X1.5 THRU` |
| `no-pitch` | a pitch that no table has | the part with the hole as it is drawn, marked |
| `no-class`, `outside`, `other-word`, `bottom` | `UNC9B`, `UNC2A` at a hole, `(H3 PIN)`, `BOTTOM TAP` without a depth | a question |

[test_worded.py](../../plugin/importer/ci/test_worded.py) builds two of each with SolidCraft.

## Sheets whose note settles how deep a thread goes

[settled.py](settled.py) makes a turned part, an angle and a block in two or three views with one tapped hole whose note says how deep it goes ([#371](https://github.com/mkinney/pdf2sc/issues/371)). The forms with `-off` have one size with two limits, one over the other, whose line is not as long as they say. `python3 -I tests/sheets/settled.py --list` names the 178 forms.

| Form | What it shows | What has to come out |
|---|---|---|
| `once`, `twice`, `apart`, `below` | `THRU ALL`, and the thread said once more under it, away from it or over it | the part |
| `drill-thru` | a depth of the thread, and `DRILL THRU` | the part |
| the same with `-dashes`, `-pieces`, `-stop` | each dash is a line of its own, the line of the far face is in pieces, the lines of the hole end a little before it | the same part |
| the same with `-floor`, `-point` | the lines show a floor, or the point of a drill, that the note does not know | the part with the hole through, marked |
| `both`, `both-point` | a depth of the thread and one of the drill | the part; the point marked |
| `one-depth` | one depth, and the drill goes deeper | the part, marked; a question when the sheet is not in scale |

[test_settled.py](../../plugin/importer/ci/test_settled.py) builds one of each with SolidCraft and names the forms that give a question today.

## Sheets whose holes end in a curve

[meeting.py](meeting.py) makes sheets of blocks with a hole through a slanted face (`slant`), a row of holes over a V groove (`groove`), a blind hole that ends in a cross hole (`into`), and two holes that cross, one wider (`across`) or both equal (`alike`), in mm and in inch ([#373](https://github.com/mkinney/pdf2sc/issues/373)). Even seeds are in third angle, odd ones in first:

```sh
python3 -I tests/sheets/meeting.py --list                  # the sheets, and what has to come out
python3 -I tests/sheets/meeting.py slant-mm-drawn          # meeting-slant-mm-drawn-0.pdf and its two files, in target/sheets
```

| How | The curve at which the hole ends | What has to come out |
|---|---|---|
| `drawn` | is drawn as it is, as curves of the PDF or as many short lines | the part |
| `simple` | is a straight line, or a part of a circle | the part |
| `none` | is left out | the part |
| `lacks` | is left out, and one straight edge of the hole too | a question |
| `wrong` | is drawn, and one straight edge stands at another place | a question |
| `slot` | is left out, and a narrow slot without a size is drawn between the walls of the hole. The sheet is not to scale, so nobody compares the part with its lines (only `slant`) | a question |

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft.

## Sheets with a picture of a round part

[round_pictures.py](round_pictures.py) makes sheets of a disc, a washer, a cap, a shaft and a bushing that have a picture of the part beside the views ([#637](https://github.com/mkinney/pdf2sc/issues/637)). Each circle is an ellipse there. The eye stands at a corner as most programs have it (`corner`), at a corner by chance (`aside`), or above the end, so that each ellipse lies level (`level`). Each ellipse is drawn as four curves (`curves`), as many short ones (`short`), as parts of circles (`arcs`), as one line of many steps (`steps`) or as single lines (`pieces`). The part has to come out, and the picture is named as left out.

```sh
python3 -I tests/sheets/round_pictures.py --list                  # the sheets, and what has to come out
python3 -I tests/sheets/round_pictures.py cap-corner-short        # round-pictures-cap-corner-short-0.pdf and its two files, in target/sheets
```

The `shaft-round` sheets have no picture. The narrow end of the shaft is behind its flange, and its size stands at the dashed circle. That is a part when the circle has a dash pattern (`pattern`). When each dash is a line or a curve of its own in the pen of the sizes (`strokes`, `arcs`), most are still a question. In the two `-other` sheets the view from the side shows a wider step than the size says: always a question.

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each of 30 sheets with SolidCraft: each part in each kind of line, from one of the three places.

## Sheets that leave hidden lines out

[leftout.py](leftout.py) makes sheets of a turned part with a blind bore from the back (`shaft`) and of a plate with a blind threaded hole, whose outside is a dashed circle (`plate`), in mm and in inch ([#374](https://github.com/mkinney/pdf2sc/issues/374)):

```sh
python3 -I tests/sheets/leftout.py --list                  # the sheets, and what has to come out
python3 -I tests/sheets/leftout.py plate-mm-none           # leftout-plate-mm-none-0.pdf and its two files, in target/sheets
```

| How | The hidden lines | What has to come out |
|---|---|---|
| `all` | all are there | the part |
| `view` | one view has none, and another one shows the same place | the part, and which view has none |
| `none` | no view has any, and the note at the thread says how wide and how deep its hole is (only `plate`) | the part |
| `line` | a single one is missing in a view that has others | a question |

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft.

## Sheets with round bites at the rim

[rims.py](rims.py) makes sheets of a turned part with a hub (`knob`) and of a round plate (`disc`) with 3, 4, 6 or 8 equal round bites around the rim, in mm and in inch ([#475](https://github.com/mkinney/pdf2sc/issues/475)). The note stands at one bite and says how many there are. The bites are arcs and no whole circles. `python3 -I tests/sheets/rims.py --list` names the sheets, and `rims.py knob-mm-8` makes one:

| How | The sheet | What has to come out |
|---|---|---|
| none | as it is drawn | the part |
| `rows` | the note has three rows, and its leader ends at the middle of a bite, beside the part | the part |
| `behind` | one bite is not drawn in the view of the end | a question |
| `larger` | one bite is a little larger | a question |
| `off` | one bite stands a little off the circle | a question |
| `aside` | one bite stands a little aside | a question |
| `more` | the note says one more than there are | a question |
| `ring` | as many holes as wide stand on a second circle | a question |

Some `knob` sheets have as many whole holes between the bites and the hub: in one flange (`holes`, and `holes-bare` without any hidden line: the part), or before a second flange that the bites do not reach (`two`, with the walls of the holes drawn in both: the part; `two-bare`, where the holes can go through one flange or both: a question). [test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft. Of the 64 without whole holes that have to become a part, 4 are still a question: a short length between slashes, with its number in the line, is not read as one. Of the 24 with whole holes one is still a question: a round is not found where its size is marked.

## Sheets that do not name their projection

[eitherway.py](eitherway.py) makes sheets without a word or a sign for first or third angle, in mm and in inch ([#375](https://github.com/mkinney/pdf2sc/issues/375)): a block with a groove on one side (`groove`), one with a slanted end (`slanted`), one that is the same from both sides (`even`), one whose two readings are mirror images (`mirrored`), one with two holes that cross in its middle (`middle`) or 0.04 mm beside it (`beside`), and two whose view from the side is a section: one that is the same from above and from below (`cut`), and one whose mirror image is another part (`saddle`). Even seeds are drawn in third angle, odd ones in first:

```sh
python3 -I tests/sheets/eitherway.py --list                # the sheets, and what has to come out
python3 -I tests/sheets/eitherway.py groove-mm-fits        # eitherway-groove-mm-fits-0.pdf and its two files, in target/sheets
```

| How | The sheet | What has to come out |
|---|---|---|
| `fits` | as it is drawn | the part; of `cut` and `saddle`, and of `mirrored` and `beside` in mm, the question about the projection. In inches `mirrored` and `beside` become a part in third angle with a mark at its projection ([usual.md](usual.md)) |
| `neither` | one line of the view from the side is wrong, so neither projection fits | a question that says what does not fit |
| `unsized` | the hole has no size | a question about the hole |
| `behind` | the section does not show the step behind the cut (only `cut`) | the question about the projection |
| `half-…`, `larger-…`, `double-…` | the section is 0.5, 1.5 or 2 times as large as the other views (only `saddle`). It stands `beside` the front view, `elsewhere` in line with nothing, or there with a size (`sized`); with `-bare` no view has hidden lines | a question, as if the section were a view |
| `uncut` | the section is not there (only `saddle`) | the part: so it is the section that keeps the question |

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft, and looks that these sheets are asked about their projection, and no other one. Where the section in another scale has a size, or is in line with a view by chance, the question can be about the views. One sheet of `slanted` is a question because the reader does not use its 12.

## Sheets whose note is easily misread

[notes.py](notes.py) makes sheets of one block whose note at the hole has one form each that was misread in silence ([#317](https://github.com/mkinney/pdf2sc/issues/317)), with the same three files:

```sh
python3 -I tests/sheets/notes.py --list                    # the forms, and what has to come out
python3 -I tests/sheets/notes.py two-mouths --seed 3       # note-two-mouths-3.pdf and its two files, in target/sheets
```

Two counterbores in one note, `1-1/2 DEEP`, `↧3/8` on a sheet in mm, `CS` and `C/BORE`, `ALL HOLES THRU EXCEPT Ø8`, two sizes at one round, and more. [unsigned.py](unsigned.py) has the same notes without the sign for diameter (`.25 DRILL C'BORE .5 X .2 DEEP`), at one hole and with `4X` at four, the words in other orders, and notes for all holes of one size (`ALL .281 HOLES THRU`). A note is one label with all its rows. A note for all holes is among the `sizes` too, with `holds`: `each`, and measures nothing. In the truth, `asks` says whether only the depth is not sure, `threads_mm` has the outsides of the threads, and a countersink is a cone: it is in the volume and not among the holes.

The judge of [slices 10 and 10b](../../slices/10b-depth/README.md) counts them. The importer is not tried with them yet.

## Sheets whose note has mm and inches

[dual.py](dual.py) makes the same block with a note in which each size stands in both units, `Ø.35[9] THRU` over `⌴Ø.55[14] ↧.24[6]` ([#418](https://github.com/mkinney/pdf2sc/issues/418)): a hole, a depth, a counterbore and a countersink, by sign and by word, on a sheet in mm and in inches, with either number first, in square and in round brackets, in one line and in two, at one hole and with `4X`. What has a second part is there without THRU too. Each is there in one unit, to compare with; with two numbers that do not agree, where the reader has to ask; and with one number only at one size, that of the other unit, where it has to ask at this size and not at another one.

```sh
python3 -I tests/sheets/dual.py --list                                                       # the forms, and what has to come out
python3 -I tests/sheets/score_dual.py target/release/examples/sizes --seeds 3 --list         # what the reader makes of the notes
```

[score_dual.py](score_dual.py) compares what the reader says at the hole with what a person reads there. In CI it is red when a note is wrong without a mark, or does worse than the same note in one unit.

## Sheets whose note is in another language

[tongues.py](tongues.py) makes the same block with its note in English, in Chinese and in German ([#495](https://github.com/mkinney/pdf2sc/issues/495)): `Ø6.6 THRU ALL`, `Ø6.6 完全贯穿` and `Ø6,60 DURCH`, a depth, `4-Ø6.6 贯穿`, a counterbore, a countersink, and four holes with a counterbore in each face, each noted at the view of its own face. One seed gives one look in all three. Three notes are not sure in any language, and the reader has to ask: a word that is not in the table, not through, and through to the pocket. No one who speaks Chinese or German from home has looked at the words yet.

```sh
python3 -I tests/sheets/tongues.py --list                                                    # the forms, and what has to come out
python3 -I tests/sheets/score_tongues.py target/release/examples/sizes --seeds 3 --list      # what the reader makes of the notes
```

In CI [score_tongues.py](score_tongues.py) is red when a note is wrong without a mark, or does worse than the same note in English. [test_import.py](../../plugin/importer/ci/test_import.py) lets SolidCraft build seven of the notes in each language: one volume, and as many questions as in English. The three sheets with both faces are [kept](../README.md) for [a test without SolidCraft](../../plugin/importer/src/tongues_tests.rs). The words are in [languages.txt](../../reader/src/sizes/languages.txt), the Chinese signs in [a font of their own](fonts/README.md).

## What the importer makes of them

[test_styles.py](../../plugin/importer/ci/test_styles.py) opens the sheets with SolidCraft and judges what comes.

| When | What |
|---|---|
| in each pull request that changes more than text | a small set: each part once, each style once, and each part in first angle, 41 sheets |
| once a day on `main`, and by hand, [made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml) | each part in each style, with a table of part by style; and the same in five looks that no day had before, where only a wrong part without a mark fails. Of the kinds that fail most on real sheets there are more looks: 20 with one pen for all lines, and 10 of each kind of scan |
| in a pull request that changes the sheets or the test | all pairs too |

[tests/groups.json](../groups.json) has each group of tests, the job that runs it, its time and what it runs once a day ([why](../../docs/decisions/458-merge-and-daily.md)). Of plates, levels and crowded sheets a merge runs those in [sharp.json](../../plugin/importer/ci/sharp.json) (`--small`): each that was wrong once, one of each form, and one in first angle. When you repair a fault, put its sheet there and into [the list](../../docs/decisions/458-merge-and-daily.md#wrong-once); `plugin/importer/ci/test_sharp.py` checks both.

After a change of the reader or the builder, start the daily run for your branch too (Actions > Made-up sheets > Run workflow), or on your computer, all of it (`python3 scripts/daily.py <folder>`) or these sheets alone:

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
| [zero_edge.py](zero_edge.py) | the sizes of one side of a view as a row from one zero edge |
| [raster.py](raster.py) | paints a sheet as a picture: a screenshot or a scan |
| [full.py](full.py) | the full sheet: a base with as many ribs as you say, in place of a part and a style |
| [letters.py](letters.py), [font.py](font.py) | letters of our own as strokes of a pen, plain or by hand; the TrueType font that is made of them |
| [script.py](script.py) | writing by hand: a few shapes for each sign as strokes, drawn anew each time |
| [ruler.py](ruler.py) | lines, circles, dashes and arrows as a ruling pen, a compass and a hand leave them |
| [wording.py](wording.py), [byhand.py](byhand.py) | how an old sheet says a size and what its title block says; where the words stand, and a size that is crossed out |
| [aslant.py](aslant.py) | one more trouble of pictures, which no part of the styles has: a plate that stands aslant, with its numbers along its sides, where `60` from the other side is a clean `09`. Its test and those of the pictures in color are in [colored_pictures.rs](../../reader/tests/colored_pictures.rs), each as a PNG and as a JPEG |
| [aged.py](aged.py), [wear.py](wear.py) | an old scan: what happens to the ink, the paper and the picture; folds, stains, a torn corner, a stamp over a size |
| [asides.py](asides.py) | what is no view: logos, stamps, symbols, pictures, aslant notes |
| [test_old.py](test_old.py) | checks the sheets by hand and the old scans: no two signs alike, all words in their boxes, each size still to be read, the lost one gone |
| [test_make.py](test_make.py), [test_judge.py](test_judge.py) | check the truth against arithmetic by hand, the labels against the sheet, and the judge with wrong and mirrored parts. `SEEDS=40 python3 tests/sheets/test_make.py` tries more looks than the 2 of a pull request; the daily run has 20 |
| [causes.py](causes.py), [more_causes.py](more_causes.py), [test_causes.py](test_causes.py) | the sheets with one trouble each, and their test |
| [middles.py](middles.py), [slips.py](slips.py), [chains.py](chains.py), [test_middles.py](test_middles.py), [test_slips.py](test_slips.py), [test_chains.py](test_chains.py) | the sheets with sizes to a middle line, those where one number is a little off its line, those with chain lines that no hole explains, and their tests: [middle-lines.md](middle-lines.md) |
| [rounded.py](rounded.py) | the sheets whose numbers are rounded and whose lines are not: inches with 1 to 4 decimals and mm with 0 and 1, and the same with one size that is wrong by a few last decimals ([#641](https://github.com/mkinney/pdf2sc/issues/641)). The truth is the part that the numbers say. Their test is [test_rounded.py](../../plugin/importer/ci/test_rounded.py) |
| [eitherway.py](eitherway.py), [test_eitherway.py](test_eitherway.py) | the sheets that do not name their projection, and their test |
| [usual.py](usual.py), [test_usual.py](test_usual.py) | the sheets that are built in the usual projection, and their test |
| [round_pictures.py](round_pictures.py), [test_round_pictures.py](test_round_pictures.py) | the sheets with a picture of a round part, or with a size at a dashed circle, and their test |
| [leftout.py](leftout.py), [test_leftout.py](test_leftout.py) | the sheets that leave hidden lines out, and their test |
| [missing.py](missing.py), [test_missing.py](test_missing.py) | the sheets on which one size is missing ([missing.md](missing.md): which there are, and what has to come out), and their test |
| [rims.py](rims.py), [test_rims.py](test_rims.py) | the sheets with round bites at the rim, and their test |
| [laid.py](laid.py), [meeting.py](meeting.py), [test_meeting.py](test_meeting.py) | how a sheet with views of its own is laid out; the sheets whose holes end in a curve, and their test |
| [heights.py](heights.py), [areas.py](areas.py), [slants.py](slants.py), [levels.py](levels.py), [test_levels.py](test_levels.py) | parts whose places have different heights, or one slanted edge, how they look from a side, their sheets, and their test |
| [tapped.py](tapped.py), [test_tapped.py](test_tapped.py) | the sheets with a tapped hole from the side, and their test |
| [worded.py](worded.py), [test_worded.py](test_worded.py) | the sheets with a thread in other words, and their test |
| [counted.py](counted.py), [test_counted.py](test_counted.py) | the sheets whose note counts its holes once, [their forms](counted.md), and their test |
| [slant_first.py](slant_first.py), [test_slant_first.py](test_slant_first.py) | the sheets with [bent lines from a zero edge](slant-first.md), and their test |
| [settled.py](settled.py), [test_settled.py](test_settled.py) | the sheets whose note settles how deep a thread goes, and their test |
| [crowded.py](crowded.py), [test_crowded.py](test_crowded.py) | the sheets with far more lines than their part has, and their test |
| [bent.py](bent.py), [test_bent.py](test_bent.py) | the sheets with a [number at the end of a bent line](bent.md), and their test |
| [notes.py](notes.py), [unsigned.py](unsigned.py), [test_notes.py](test_notes.py) | the sheets whose note is easily misread, and their test |
| [dual.py](dual.py), [score_dual.py](score_dual.py), [test_dual.py](test_dual.py) | the sheets whose note has mm and inches, what the reader makes of them, and their test |
| [tongues.py](tongues.py), [score_tongues.py](score_tongues.py), [test_tongues.py](test_tongues.py), [cut_font.py](cut_font.py) | the sheets whose note is in another language, what the reader makes of them, their test, and how their font is cut |

What was decided, and why: [266-made-up-sheets.md](../../docs/decisions/266-made-up-sheets.md).
