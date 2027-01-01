# 25 ways that give a wrong part in silence

Worst first. The order is our judgement: first what makes the whole part wrong, then a wrong or missing feature, then a wrong depth or thickness, then a wrong tolerance or check. Higher stands what is common and what no other size on the sheet contradicts. All numbers are made up. The ids are those of the `WAYS` lists, the rule numbers those of RULES.md.

## 1. View order without a sign

way-280, way-281; rules 107, 108, 109; in the tests

- Example: An L-shaped block 60 × 40 × 25 with a hole Ø8 near one end. The second view stands at the right of the front view. The sheet has no cone sign.
- Wrong, and nobody sees it: The view is taken as seen from the right although it is seen from the left. The hole sits at the wrong end: the mirrored part, and every size agrees.
- Must come out: Test both angles with the full and dashed lines. One fits: this part, marked "projection angle assumed". Both fit and the parts differ: no part, a question.

## 2. One part shown, the other opposite

way-273; rules 129, 194; not in the tests

- Example: `-1 SHOWN, -2 OPPOSITE` at a bent bracket with one lug.
- Wrong, and nobody sees it: The part as drawn is given for number -2 too.
- Must come out: -1 is the part as drawn, -2 its mirror image. If nobody said which one is wanted: build -1 and say so.

## 3. Left-hand thread

way-184; rule 74; not in the tests

- Example: `M14 x 1.5 LH` on a spindle end.
- Wrong, and nobody sees it: LH is dropped, and a right-hand thread is built or named.
- Must come out: Thread M14, pitch 1.5, left-hand, in the model and in the report. If the program cannot build it: marked, never dropped.

## 4. The unit stands only in a note

way-010; rules 46, 47, 14; partly in the tests

- Example: Sizes `6`, `14` and `3`, and far away the line `ALL DIMENSIONS ARE IN INCHES`.
- Wrong, and nobody sees it: Whole numbers look like mm: a part 25.4 times too small.
- Must come out: 6 is 152.4 mm. The note beats the look of the numbers. No note at all: the unit is marked.

## 5. One size in the other unit

way-009, way-008; rules 49, 178; not in the tests

- Example: An inch sheet with `2.50`, `1.75` and at one hole `Ø9 mm`.
- Wrong, and nobody sees it: The hole is made 9 inches wide, or `mm` is dropped and the size fails without a word.
- Must come out: Hole 9 mm, that is .354 in; the other sizes stay inches. The other way round: `1.125 IN` on a mm sheet is 28.575 mm.

## 6. Half view with two short strokes

way-271; rules 115, 116; not in the tests

- Example: A flange, only its right half drawn, two short strokes over each end of the upright middle line, holes `2X Ø7`.
- Wrong, and nobody sees it: Half a flange is built with a flat side at the middle line.
- Must come out: The whole flange, mirrored, with two holes in all.

## 7. Half view without strokes

way-302; rule 115; not in the tests

- Example: The same half flange; its outlines only run 2 mm past the middle line.
- Wrong, and nobody sees it: Half a part, 2 mm too wide.
- Must come out: The whole part, marked, because the sign is so small.

## 8. Do not break through

way-346; rule 79; not in the tests

- Example: `Ø5 ↧ 11, DO NOT BREAK THRU` in a floor 12 thick.
- Wrong, and nobody sees it: The word THRU is found and the hole goes through: the housing leaks.
- Must come out: A blind hole 11 deep, 1 mm of floor stays. With no depth in the note: a question, never THRU.

## 9. Two depths in one ISO hole note

way-401; rules 183, 171; not in the tests

- Example: First row `Ø5 ↧ 16`, second row `⌴ Ø9 ↧ 6`.
- Wrong, and nobody sees it: 6 + 16 = 22 deep.
- Must come out: The small hole ends 16 under the top face, the wide one 6 under it.

## 10. Thread depth and hole depth behind a stroke

way-192; rules 73, 184; not in the tests

- Example: `M6 x 11/15` at a blind hole.
- Wrong, and nobody sees it: 11/15 is read as a fraction, or as a pitch, or the hole ends at 11.
- Must come out: Full thread 11 deep, drilled hole 15 deep.

## 11. Decimal point at half height

way-020; rule 55; not in the tests

- Example: `23·4` at a length.
- Wrong, and nobody sees it: The point is lost (234), or it is a times sign (23 × 4).
- Must come out: 23.4. If the dot is hard to see, compare with the drawing and mark.

## 12. Thread, then the drill

way-185; rules 73, 72; not in the tests

- Example: `M10 x 18/Ø8,5 x 23`.
- Wrong, and nobody sees it: A second hole Ø8.5 beside the thread, or pitch 18.
- Must come out: One hole: Ø8.5, 23 deep, thread M10 in the upper 18.

## 13. The other side

way-144, way-145; rules 171, 80; not in the tests

- Example: `Ø.22 THRU, CSK Ø.43 X 82° FAR SIDE`; the same as `CSKO`.
- Wrong, and nobody sees it: The countersink is cut in the face at which the leader points.
- Must come out: The countersink is in the far face. `FS` alone can also mean full size: a question.

## 14. Hole turned into the cut

way-298; rule 124; not in the tests

- Example: A flange with 3 holes on Ø66. The section shows one hole above and one below the middle, each 33 away.
- Wrong, and nobody sees it: Holes at 0° and 180°, or a fourth hole.
- Must come out: Three holes 120° apart, as the round view shows them.

## 15. Counterbore by what is left

way-130; rule 173; not in the tests

- Example: A plate 20 thick, `⌴ Ø17`, and in the side view a 7 from the floor of the counterbore to the lower face.
- Wrong, and nobody sees it: Counterbore 7 deep.
- Must come out: 13 deep, so that 7 stay. The ends of the size line decide.

## 16. Short stroke beside thin sheet

way-418; rule 137; not in the tests

- Example: A U of sheet 1.5 thick, drawn as one thick line, width 82, the short stroke at the inner side.
- Wrong, and nobody sees it: 82 is taken as the inside width, so the U is 85 wide outside.
- Must come out: The stroke stands at the face that is not meant: 82 outside, 79 inside.

## 17. Thread size as a decimal

way-338; rules 71, 176; partly in the tests

- Example: `.190-32 UNF-2B` at a blind hole.
- Wrong, and nobody sees it: A plain hole .190 wide, or 32 is taken for a depth or a count.
- Must come out: A thread number 10 with 32 threads per inch. The core hole is smaller and comes from a table.

## 18. Count with blanks round the cross

way-404; rule 7; not in the tests

- Example: `4 × Ø11` on an ISO sheet of 2004.
- Wrong, and nobody sees it: One hole, because blanks mean "by" on other sheets.
- Must come out: Four holes Ø11. A Ø behind the cross makes it a count on every sheet.

## 19. Spaces, not holes

way-061; rules 63, 162; in the tests

- Example: A row of holes with `6X 15 (=90)`, a hole drawn at each end.
- Wrong, and nobody sees it: Six holes, or one more length of 90.
- Must come out: Seven holes, 15 apart, 90 from the first to the last.

## 20. Count on a half view

way-407; rules 19, 115; not in the tests

- Example: Half a cover on an ISO sheet of 2018, three holes on it, note `6× Ø5`.
- Wrong, and nobody sees it: Six holes in the drawn half, or 12 after mirroring.
- Must come out: Six holes in all, three in each half.

## 21. Counterbore sign without a depth

way-345; rules 26, 175; not in the tests

- Example: `⌴ Ø.90` around a hole `Ø.41 THRU` on a rough casting, sheet of 1994.
- Wrong, and nobody sees it: The row is dropped, or a depth is invented without a word.
- Must come out: A spotface: the face is only made clean, a very shallow cut, marked. On a sheet of 2009 or later the depth is missing: look in the side view, else a question.

## 22. One-sided tolerance in the row

way-204; rules 65, 66; in the tests

- Example: `.875-.006` at a shaft step.
- Wrong, and nobody sees it: A step .869 long, limits .006 and .875, or ±.006.
- Must come out: Size .875, nothing above it, .006 below it. The same on an mm sheet: marked.

## 23. Blank between thousands

way-006; rule 56; not in the tests

- Example: `1 640` along a frame.
- Wrong, and nobody sees it: Two sizes, 1 and 640, or 640 alone.
- Must come out: One size of 1640 mm.

## 24. Plain sizes are exact targets

way-221; rules 83, 45; in the tests

- Example: The note `UNTOLERANCED DIMENSIONS ARE BASIC` and a title block with `.XX ±.02`.
- Wrong, and nobody sees it: Each plain size gets ±.02; the shape is right, but the check passes bad parts and stops good ones.
- Must come out: The plain sizes have no ± at all; the frames give the zones.

## 25. Datum sign on the edge of a round

way-375; rule 24; not in the tests

- Example: A triangle with B on the outline of a pin Ø24, away from its size, on an ASME sheet.
- Wrong, and nobody sees it: The wall of the pin becomes the datum, and the holes are checked from the wrong place.
- Must come out: The middle line of the pin is datum B. On an ISO sheet of 1983 it is the face; unknown standard: marked.

## Found later

Not among the 25 and not ranked with them. A review of the depth slice found them by reading its code ([#347](https://github.com/mkinney/pdf2sc/pull/347)). The sheets are in [tests/sheets/notes.py](../../tests/sheets/notes.py).

### Two mouths in one note

rules 171, 174, 183; in the tests

- Example: `Ø.25 THRU ⌴ Ø.5 ↧.5 ⌴ Ø.75 ↧.25`, no view that shows the inside.
- Wrong, and nobody sees it: Both counterbores get the first depth, .5. The same with a countersink behind a counterbore: its angle is not used.
- Must come out: Each mouth has its own row: Ø.5 is .5 deep, Ø.75 is .25 deep.

### A stroke in the name of a mouth

rule 171; in the tests

- Example: `Ø.25 C/BORE Ø.5 X .2 DEEP`, and the counterbore is not drawn.
- Wrong, and nobody sees it: The short words are passed over, and the hole Ø.25 is .2 deep.
- Must come out: A counterbore Ø.5, .2 deep; what is not drawn is marked, and so is each short word that is not known, as `CS`.

### A size without the sign for diameter

rule 171; in the tests

- Example: `.25 C/BORE .5 X .2 DEEP`, and the counterbore is not drawn. `ALL .281 HOLES THRU` on a sheet with other holes too.
- Wrong, and nobody sees it: The .25 is not kept, so the hole itself is taken for the counterbore and is .2 deep. Each hole goes through, also those of another size.
- Must come out: The hole .25 and a counterbore .5, .2 deep; what is not drawn is marked. A note for all holes that names a size is marked at each hole.
