# How the page reads a drawing

A PDF from a CAD program holds its text with places and its lines as lines. A library in Rust takes both and joins them by geometry. It runs in the browser as WebAssembly, and it is the one that [opens a PDF in SolidCraft](decisions/167-sizes-in-rust.md) too. There is no AI in it, nothing is learned, and nothing leaves the browser. A scan holds only a picture: [another part of the page](#scans-photos-and-screenshots) finds its lines and letters first, and then the same rules join them, which stand in JavaScript for this (`web/page/read.js`).

Everything that is read is a **proposal**. Only a person confirms.

The rules for a PDF stand in `reader/src/sizes/`. Where a file of `web/page/` is named below, it is the one for scans; the Rust file has nearly the same name.

## What it looks for

| On the drawing | Read as |
|---|---|
| `120`, `12,5`, `.375`, `3 7/16`, a fraction with its bar, as one letter (`1½`), or in small digits with a slanted line | length |
| `Ø9`, `9 DIA`, a drawn Ø | diameter; the Ø can stand up to two letter heights before its number, with nothing between |
| `n9`, as a file says it whose font has the sign Ø at the letter n | diameter, and the page says why. When it does not fit a circle, it asks for a look. A whole number so with another number near it, `30 n6`, is a fit, also with its limits, `n6 (+0.028/+0.015)`. Both limits of such a fit are more than 0, so `n20 ±0.1` and `n20 +0.1 0` are diameters |
| `R5` | radius |
| `45°`, `36° 52'` | angle |
| `4X Ø9`, `4 x 9` | the same size four times |
| `±0.1`, `+0.1` over `-0.05`, `+0.021 0` | tolerance |
| `.500 -.001` with `+.002` right above its end, or the size on the upper row | the tolerance, as when the size stands between the two rows. A `0` or `.000` in such a place is never a size of its own |
| `1.21-.02`, `Ø.750+.001` | the size with one limit; the page takes 0 for the other one and says so. In inches, with as many digits in both numbers, it asks for no look because of that; else it does ([decision](decisions/141-one-sided-tolerances.md)). `1.01-1.03` is no such tolerance and stays in doubt |
| `.01+.01 X 45°` | a chamfer with its tolerance: the size is .01. Its angle stays beside it as words, so it asks for a look |
| `25.00` over `24.98` | the upper limit, and the lower one as its tolerance; the page says so, and that the part is built with the upper one |
| `(40)`, `40 REF` | only for reference; never confirmed together with others |
| `(40)` whose brackets are drawn as curves | the same: only for reference. They can be as high as the number or as both its limits. When only one of the two brackets is found, when they stand at the row of a limit only, or when both stand farther away than 0.8 letter heights (up to 2.8), the size asks for a look |
| `±0.1` or `4X` a little away from a number | the tolerance or the count of the only size near it, and the page says that it stood apart |
| `Ø20 h7`, `60 MAX`, `60 TYP`, `Ø40 B.C.`, `4X Ø9 EQ SP`, `60 BSC`, `Ø20 THRU` | the size, with the words as they stand on the drawing |
| `10 x 60` | ten times 60, in doubt: it can also be 10 by 60 |
| `2X 60` at its dimension line | two times 60, without a doubt when the sheet shows it, see [below](#a-count-before-a-length) |
| `5.00 [127.0]`, `5.00 (127.0)` | the size in the drawing's unit; the other one is told beside it |
| `0.63in [15.9mm]`, `0.63in (15.9mm)` | the number in the drawing's unit, 15.9 on a drawing in millimeters; the other one is told beside it. When the two are not the same size, each rounded to its last digit, or are more than 1 % apart, it asks for a look |
| `51 (2)`, `76 (3)` | the size, in doubt: a whole number in round brackets can be a count. It asks for a look and keeps `(2)` as its words |
| `M20 x 1.5`, `2 x 45°`, a depth | a note |
| `↧12` or `↧12 ±0.1` at a dimension line of its own, as in a section | the length of that line, with its limits; the page says that it was written as a depth. In the callout of a hole a depth stays its note |
| `3/8-16 threads 5x`, `4X 1/4-20 UNC`, `1/4 NPT 2X` | a thread, as a note with its count. A count that is not clear, as in `4X 3/8-16 UNC 2 PLACES`, `2X 4X M6`, `3/8-16 THREADS, 5 REQD` or `3/8-16 threads five`, asks for a look |
| `M6 X 1 - 6H` and `4 PLCS` in the row below, also below `2 X 45°` | one note with this count, when no other number is as near. Not on a scan |
| `G 1/2-14 HOLES`, `M12-2 HOLES` | a thread, once: the number behind the dash can be its pitch or a count, so it asks for a look |
| `TAPPED 10-32 UNF DRILL .159`, `1/4-20 UNC COUNTERBORE .5` | a thread. The drill or counterbore behind it is not read as a size, so it asks for a look |
| `10-32 THREADS`, `10 - 32 TAP`, `20 - 25 THREADED` | a thread that can also be a range, so it asks for a look; with spaces around the line only a usual pair is one, and `20 - 25` is a length of 20, in doubt |
| `TAP 6-32`, `DRILL AND TAP M6`, `7BA`, `TAPPED` over `8-32 THRU` | a thread too. `6-32` alone can be a range, so it asks for a look |
| `1/4-20 THRU`, `1/4-20 UNC2B`, `1/4-20 UNC-2B (H3 TAP)`, `1/4-20 Tapped Hole` | the same thread as `1/4-20 UNC-2B`, without a doubt. Without the letters of its series only a usual pair is one: `1/4-22 THRU` asks for a look. Glued to its series only the class of a hole counts, `1B` to `3B`. The limit number of the tap changes no shape and stays in the text of the note. Only the Rust library does this |
| `TAP THRU M6 (2 places)`, `M6 tap thru (x2)` | the same as `2X M6 THRU`. `(x2)` is a count only at the end, behind THRU, ALL or HOLES or when a pitch that this size has stands there, as in `M10X1.5-6H (x2)`: in `M12 (x2)` it can be the pitch, and in `M12-6H (x2)` too, because 6H is a class. Behind DEEP it is one as well, but `M10X1.5 14 DEEP (x2)` stays a question for another reason: the depth of a metric thread is read only with its sign, `M10X1.5 ↧14 (x2)`, or with a count before it. Only the Rust library does this |
| `T HR U`, `1/ 4-20`: a font that is set so loosely that its gaps look like blanks | `THRU`, `1/4-20`, when the gaps between the letters of a row are all alike and those between its words are clearly larger. The gaps decide, no list of words. A row of two or three letters goes by the other loose rows of its size. Two sizes side by side stay two. Only the Rust library does this |
| `CLEARANCE 8-32`, `4X M6 CLEARANCE` | a note with its count: a hole that this screw goes through. Its size is not said, so it asks for a look |
| `.375 DRILL`, `REAMED .375 THRU`, `BORE .875`, `REAMED` over `.375` | a diameter, because of the word. The page always asks for a look. The Rust library asks only for a whole number on a sheet that is not in mm, which can be the number of a drill ([decision](decisions/311-statements.md)). Not for a rod, a depth or a count, as in `DRILL ROD` or `DRILL 4 HOLES`. What stands before and behind the word is never one number: `2 DRILL 3/8` is not 2 3/8 |
| `Ra 3.2`, `58 HRC`, `CASE HARDEN .03 DEEP`, `ZINC PLATE .0002`, `TORQUE 25 Nm`, `WEIGHT 3.5 LB` | a finish, a hardness, a treatment, a coat, a torque, a weight: named as what it is, and no size, also at a line. Only the Rust library does this |
| `12/05/2026` | a date, no size. Only the Rust library knows it |
| `C'BORE .500`, `CSK 82° X .500`, `.500 DIAMETER`, `RADIUS 3`, `THROUGH`, `TWO HOLES`, `DEPTH 12` | the same as `⌴`, `⌵`, `DIA`, `R`, `THRU`, `2 HOLES`, `↧12`. Only the Rust library does this |
| `.125 THK`, `2.50 LG` at a dimension line | a length with its name; without a line a note. The page asks for a look |
| `R.5 TYP 6 PLCS` | the size six times. `TYP` alone asks how often |
| `M12 x 45` | a thread that asks for a look: no thread has this pitch. Only the Rust library does this |
| `0.8` over `.03` on a drawing in mm | 0.8, with its rounded inches; it asks for a look |
| `1.25 THREAD LENGTH`, `5/16 TAP DRILL` | the size, in doubt: without a pitch it is no thread |
| `1.` `2.` `3.` below or above each other, each with words behind it | a list of notes: no number in it is a size. What stands at a dimension line, a circle or a leader of its own stays a size, and the list ends there |

A sign that is drawn as lines is known by its shape, also when its round comes as many short strokes, or when each stroke is drawn twice. A round of short strokes with a flat, as the end of a D-shaped shaft, stays a round with a flat. When the page cannot tell what is drawn before a number, the size asks for a look.

The pairs that are threads without UNC, UNF or UNEF, from 0-80 to 12-32, are those of the [Unified Thread Standard](https://en.wikipedia.org/wiki/Unified_Thread_Standard) (section Designation); BA threads go from [0BA to 22BA](https://en.wikipedia.org/wiki/British_Association_screw_threads). A whole number at the word DRILL can also be the number of a drill: on a sheet that is not in mm the page says so.

A round bracket that is drawn is known by its shape: a bow about as high as the letters, bent away from the number, whose ends touch nothing. A round corner of the part goes on into its edges, so it is none. One around a single number is up to 2.8 letters high. When two higher ones stand around a number, up to six letters high, the size asks for a look.

A size whose leader has no arrow, near a list of notes, stays a size and asks for a look.

Numbers in the title block, tolerance frames, notes, tables, item circles, zone letters and scales are no sizes. Neither are the number of a note in a hexagon, the roughness at the sign of a surface, and the two numbers of a scale that stand above each other behind the word SCALE (`web/page/read-signs.js`). They stand in a list of their own, "Not taken as sizes"; one press makes a size of them.

**Tolerance frames** (`web/page/read-frames.js`, `web/page/symbols.js`) are shown there cell by cell, such as `⌖ | Ø0.1Ⓜ | A | B`. The first cell is one of the 14 symbols of ASME Y14.5 and ISO 1101, or a `?`: never another sign, and never left out. A symbol that is drawn as lines is laid over forms that we drew for each symbol; when it fits none of them well, or two of them nearly as well, it is a `?`. A letter in a circle behind a tolerance or a datum (Ⓜ, Ⓛ, Ⓕ and the others) is told from a datum, also when it is much smaller than the text of the frame; when something stands beside the text of a cell that the page cannot read, the cell gets a `?`. The page shows a frame and does not use it. `web/tests/symbols.mjs` tries each symbol as a letter and as lines.

The same list also names what the page could not place: tolerances that belong to no size, dimension lines without a number, and comments, stamps and form fields of the PDF. Then it is open from the start.

What lies farther outside of the page than the page is large is left out. Step 1 says how many texts were left out like this, or because they are invisible, cut away by a clip path, very small or very large.

## No text is lost in silence

The page does not need to know a text to be careful with it. **Every** text near a size that it did not take in full, with or without digits and in any direction, makes that size doubtful and is shown beside it: `±0.1 TYP`, `H7/g6`, `SEE NOTE 3`, `AFTER PLATING`. The same holds for a number near it that is no certain size itself. "Near" is up to 3 letter heights beside the size, or 1.5 above or below it. A tolerance frame counts as such a text, and so does a comment, a stamp or a form field of the PDF that lies on the size or near it: it can be a correction. At most six are named at one size, and then how many more there are; those that belong to no size stand in the list.

The same rule holds inside of a callout (`web/page/read-beside.js`): each number and word in the text of a size that its row does not say makes the size ask for a look, and the row shows it. And it holds along the callout: what stands behind or below the depth of a hole, its thread or its counterbore counts as standing beside the hole, so a `4X` at the end is not lost. Limits belong to the number that they stand at: in `Ø20.05 / 20.01 X 12 DEEP` to the hole, in `Ø20 ↧ 12.05 / 11.95` to the depth. A tolerance that stands a little away behind a hole and its depth is not taken, only told. `web/tests/lost.mjs` tries this with 1500 callouts that a program makes of parts.

Two kinds of texts belong to the sheet and make no size doubtful, but only when the sheet itself shows what they are (`web/page/read-own.js`). They stand in the list all the same.

- The letter of a view or a cut, and its title: a text `VIEW C` or `DETAIL C` and one letter `C`, or `SECTION A-A` and two letters `A` at the two ends of one straight line. Without the title, with another number of these letters, or right beside a number in letters of the same size, the page asks: the letter can be that of a surface or of a revision. It also asks when another text names the letter of a view or a detail, as `C = GROUND` or `SURFACE C`.
- The numbers that an inspector puts beside the sizes ([#366](https://github.com/mkinney/pdf2sc/issues/366)): one or two digits, or digits drawn as lines when there are three such circles or more, in the middle of a small closed circle with no line through it or away from it, each number once, most of them beside a size. One or two circles with drawn signs still ask, because an M or an L in a circle changes what a size means. The numbers can begin at a later number, and one can be missing. The Rust reader finds them by this form before it puts any text together (`reader/src/sizes/inspection.rs`), then reads the sheet as if they were not there, and keeps which size each one stood beside. Their color does not matter. The circles are no edges and no holes either. A circle inside of a view can be a hole all the same, whatever stands in it: the importer leaves it out, begins the name of the part with `CHECK:` and says which circle it was and where, or asks with "Stop and tell me". So does a circle in no view that was found, when something around it can be an outline. The page asks the same view finder (`can_be_hole` in `plugin/src/sketches.rs`): in the lines that it saves such a circle stays, and the builder asks for its size or tells of it; only a circle that can be no hole is left out there. Signs drawn as lines are named too, because nobody has read them: each size beside one is doubtful, on the page, in the saved file and in SolidCraft. When the notes of the sheet have these numbers, with a sign or bare as in `1 BREAK EDGES`, the page asks.
- The numbers of an inspection plan that stand elsewhere: 1, 2, 3 and so on in circles of one size, each once, none missing, at least three. Step 1 says it once. When the sheet has notes, a number in a circle can point to one, and the page asks. Notes are the words `NOTE`, `REMARKS` or `LEGEND`, also in German, one of these numbers as an item or a place (`ITEM 1`, `KEY 1`, `HARDEN AT 1`, `SURFACE 2`), a text that begins with one of them, as `1. DEBURR`, `#1 GROUND`, `1 = GROUND` or `2. 0.2 MAX FLASH`, and such a number alone with a text behind it in its row.

At the end the page goes through all texts of the drawing once more: each one is in a size, is told beside one, or is in the list "Not taken as sizes". How many are in that list stands in sight in each of the three steps, also while the list is closed. `web/tests/made-up.mjs` tries this with 400 made-up texts at 4400 places.

## Letters without a name

A PDF can write its texts without saying which letter a shape is. The page then knows Ø, ⌴, ⌵ and ↧ by the shape that the font paints, and other letters by the font's own table; what neither says stays a `�`. A size or a note with a sign that only its shape tells asks for a look, unless the scale or a round of the drawing confirms it ([when](decisions/188-letters-of-the-font.md)).

What is drawn directly before or behind a number and is no known sign makes the size ask in the Rust library: "Something is drawn beside this number that cannot be read". Ø, ⌴, ⌵, ↧, R and □ before a number are known as filled shapes too, and ask when nothing on the sheet confirms them ([why](decisions/301-beside-a-number.md)).

## Hidden texts

A PDF can hold texts that nobody sees: on a layer that is off, as for the other unit or another language, or invisible ones. They are not read, and neither is a text outside of its clip path. For a clip path the page takes the box around it, so a text in a corner that a round path cuts away is still read. A text of which only a part is inside is doubtful. When a text is drawn in pieces, each piece is measured against its own clip path, so a text whose letters each have one is read. A text in a font without widths is never left out for its clip path. A visible text at the same place stays: the page finds each letter again in the order in which the file draws it, not by its place.

In a few files that is not certain, for example when an equal text stands outside of the page, or when a part of one text is hidden. Then the text stays, step 1 names it, and its size is doubtful and needs a look of its own. `web/tests/layers.mjs` tries this.

## How a number finds its line

Arrows (filled, open, slashes) make dimension lines, leaders to circles, and the round lines of angles. In a PDF it also takes outlined arrows, a V that opens away from its line, dots (also on the edge of a hole, but no open circles), thick slashes that are filled shapes, open arrows of up to 93 degrees, and half arrows that lie on one side of their line ([when](decisions/201-ends-and-units.md)). An end can also stand on the way of its line, which runs on over it to the number beside a short length, or from the middle of an arc to its R: there the number and what the end touches are the proof. The way of a filled arrow is that of the line behind it, because its own small head lies crooked in a file that rounds its places. A short and wide triangle is an arrow only when a line runs into the middle of its back and something is touched at its tip. When a sheet has numbers and the page finds not one dimension line, step 1 says so. A number belongs to the line that it stands on, above, or behind. When two lines are equally near, the length that fits the scale wins, and the page says that there was another one. A number without a line is "not joined". Arrows between two narrow places side by side can belong to them or to the place between them: the number takes the one that fits the scale. In a chain, a number at one end never belongs to a place beyond the next arrow, also when it does not fit the nearest one. When a number fits one line but stands as near, or nearer, to another one that it does not fit, the page asks for a look: the length alone does not say which line it belongs to. It does not ask when that other line has a number of its own that fits. A number that was pushed out to another line asks for a look too. A line or a narrow place in a chain that has no number is listed, also a line with a gap in which the page finds no text: there the number is missing, or is drawn as lines. Not listed are a line with more than one gap, and a narrow place between two wide ones that shares both of its arrows with them: it may have no size at all. A number that stands there is joined to it. When a number has no line because another one took it, and that one could stand at a free line, both ask for a look. A line with a gap is left out only when all that stands in the gap is the number of a narrow place beside it, without a doubt. A line may also run over its arrow to the number, as from the middle of a round. It may bend on its way, up to three times: the number belongs to it when the line ends free no farther than 1.3 times the size of the letters from it, which is about 1.8 heights of a digit, beside, over or under the number. The end is free when no other line ends there and no arrow points there; a line or a curve that only passes there is not seen yet. When all numbers have their lines, the end of the bent one is compared once more with what has no number: each straight dimension line with what goes on past its arrows, each line that leads to a circle, and the ends and corners of each other bent line. The distance from the letters counts, and up to half the size of the letters more is as near. When one of these is as near, or nearer, the page asks for a look and names it. Not compared are a line that has a number of its own, the round line of an angle, and a line with an arrow that leads to no circle. A corner from which the line goes on says less than an end ([#419](https://github.com/mkinney/pdf2sc/issues/419)). Two numbers in rows, each at a dimension line of its own, are two sizes, not two limits, also when the line is drawn in pieces. A bar without arrows between two limits is no dimension line, and limits may also stand above and below their line. The order in which a program wrote the lines does not change the result. A fraction whose bar is crossed by an upright line, as a centre line, stays one and asks for a look. Two small numbers, the first one raised, with a slanted line between them are a fraction too, and a number right before them that is not smaller is its whole part (`web/page/read-slanted.js`); another line through them makes it ask. Behind `1.5` or `1/2` they are none, and any other number before them stays by itself. Two units above each other are one size; when their tolerances do not say the same, the page asks which one is right.

The round line of an angle often comes in pieces. In a file whose places lie on a grid, as of 1/600 inch, each piece alone gives another circle; the page puts pieces together that go on end to end when all their points lie on one circle. The number may stand near an arrow or anywhere along the round line. An angle may be off by 0.6°. When the points of the round line themselves show that the places are rounded, it may be off by what 0.6 points are at its radius, as for the ends of a length: 1.3° at a radius of 27 points, 1.9° at 18. So on a small round line in such a file a number that is 2° wrong can pass without a mark; `web/tests/arcs.mjs` counts how often. From a radius of 18 points on, one that is 3° wrong did not pass there; at 14 up to 2 of 11 did.

A round can be written in one path with the straight sides beside it, or as many single strokes that go on end to end. The page cuts such a run where a stroke is much longer than the others, and finds the round and its sides. Some files go from one place of a coarse grid to the next, level, upright or across, so that also a slope is a staircase: such a run of at least 12 steps of up to 0.35 points becomes the lines and rounds that all its places lie on, to about one step (`reader/src/stairs.rs`; in SolidCraft the importer does not do this yet). So does a run of at least 12 short strokes, up to 8 points long, when each of them is a whole number of steps of such a grid and a round is among them. A round has at least 5 strokes, which turn by at most 34° one with another; what has fewer or turns more is corners and stays lines, as a row of small teeth does. A round of fewer strokes on a coarse grid can stay unfound, and one of three or four strokes always does; then its radius has no line, and says so.

A size can stand on the row of one of its two limits. That row is then one text in the file, and the page cuts it before the limit when the other one stands right above or below. It does not when each of the two rows has a number of its own before its limit, or when three limits stand above each other: then the page asks.

Two limits stay together also when the rows of other dimensions are close by: a line at which another number stands never splits them. Two limits stand equally far above and below their line, and on one drawing the numbers stand equally far over their lines: that tells limits from two sizes, and when the two signs do not agree, the page asks. When a number could be a limit of two sizes, the page takes the more likely one, and asks for a look at both.

A file can write a limit in pieces, and in any order: the digits before the signs, or the size and the sign of its limit in one text. The page goes by where they stand (`web/tests/pieces.mjs`). One form is not read yet and asks for a look: the minus in the text of the size, with `.000` over `.004` behind it.

**Only the Rust library so far** ([#301](https://github.com/mkinney/pdf2sc/issues/301)); the page gets these rules when it uses the library ([#167](https://github.com/mkinney/pdf2sc/issues/167)):

- One leader at rings on one middle, as of a counterbore, stands for each size of its note. When no length on the sheet tells the scale, each size goes to the ring that is as large as it says, by the scale that the sheet names, or by how large the rings are to each other. When they do not tell, or in more than one way, the size asks which circle it is.
- `R.377` over `R.373` is one radius with two limits, and so is `Ø.750` over `Ø.748`, or `4X R.377` over `R.373`. It asks for a look, as other limits above each other do. Two rows with a leader each are two sizes.
- An angle can have limits in degrees and minutes: `30° ±.5 DEG`, `35° +1° -2°`, `30°15' ±5'`, also when ° and ± are drawn as lines. What stands behind an angle and is not understood asks for a look.
- A second unit in brackets can have its own tolerance, `45 ±0.1 [1.772 ±.004]`. When the two do not say the same, the size asks.
- In a note at a hole each size can have its second unit, `⌴Ø.55[14] ↧.24[6]` ([#418](https://github.com/mkinney/pdf2sc/issues/418)): the hole, its counterbore or countersink, and their depths. Of each two numbers the one in the unit of the sheet counts, whichever stands first. Two that do not agree ask at that size. A size of such a note that has one number only asks "in which unit?", at that size: when it is written like those of the other unit, when the number in brackets was the one that counts at another size, when the brackets are round, and always when it is the first size of the note. Two numbers that stay with only a blank between them are never read as one, `Ø1 [25.4] 1/2 [12.7]` is not 1 1/2. In `Ø.201 [5.11] CSK Ø.385 [9.78] X 82°` the first size is the hole, because CSK has a size of its own behind it.
- Two sizes side by side, each in the gap of its own dimension line, are two. When nothing shows that, the first one asks, and the second one is listed under what was left out.

**Arrows that make no place** (`web/page/read-none.js`). Two sizes in two views often stand on one line, and then the last arrow of the one points at the first arrow of the other. When both sizes are shorter than the space between them, that space is no size: they had room for their arrows inside, so it would have it too. The arrows at the middles of the sheet's frame, its centring marks, are none either. Such a space takes only a number that fits its length, and it makes no other number doubtful. When the space is not longer than both sizes, the page goes on asking.

**Two equal places on one line** (`web/page/read-twin.js`). Behind the arrows of a narrow place, a number can stand over the place beside it. When both are equally long, the number fits both, and its length does not say which one it belongs to. When the other place has no number of its own, the page asks for a look. A number in the gap of its line stays without a question, and so does a chain in which each place has its number.

**Six more ways to fit a wrong line** (`reader/src/sizes/swapped.rs`, `finish.rs` and `scale.rs`, [#78](https://github.com/mkinney/pdf2sc/issues/78)). A number fits its line when both differ by less than 0.6 % or 0.6 points. So the fit alone does not prove the line, and these ask for a look:
- Two different numbers at two rounds close to each other, when each fits the round of the other as well, or when both stand at one round.
- A number with decimals to which another text of digits is joined without a gap: `30.5` and `17`.
- Each size that fits a scale which the title block does not say, when at most five sizes and no more than three quarters of them fit it, and no view has that scale written at it. A sheet that was printed smaller has them all, and a large detail has many.
- The same when no text says the scale that they fit, also not at a view: then two or three numbers at wrong lines can prove a scale to each other, and nothing on the sheet is against it. A number that found no line counts here as one that does not fit, when a line has no number: at the right scale the two would be one size. One length that fits and stands clear of every other line proves the scale, and then none of them asks.
- With slashes for arrows, a number in the middle of a place that is as long, beside the line it was joined to.
- A size whose line is shorter than 0.8 points: each small number fits such a line.

How often that happens on crowded made-up sheets: [tests/sure](../tests/sure/README.md).

**A place that is hardly wider than a line.** Two arrows that point at each other from outside are one place from 0.2 points on, when none of them has another partner. Before, it was 0.8 points, and a bar of 0.2 mm lost its sizes.

**Rows from one edge are no table.** Dimension lines that touch each other look like the rules of a table. A number in the gap of a line with an arrow at both ends is a size like any other. One that stands over such a line, or between two arrows from outside, is one when it fits the length and no other line is as near; else it asks.

**Lines with nothing at their ends** (`reader/src/sizes/bare_ends.rs`, [#560](https://github.com/mkinney/pdf2sc/issues/560)), in a PDF with exact lines. A line without arrows is a dimension line when its number stands at it and an extension line goes a little past it at both ends, equally far. A line is a leader when it aims at the middle of a circle, ends on it, and leads to a number with Ø or R. Each such size asks for a look, because an edge can look nearly the same. So does an angle that stands at such ends. On a sheet where two arrows make a dimension line, no line without them is one.

**Sizes from one zero edge** (`reader/src/sizes/zero_lines.rs`, `zero_slant.rs`, `zero_rows.rs`, `zero_meant.rs` and `zero_edge.rs`, [#370](https://github.com/mkinney/pdf2sc/issues/370)), also called ordinate dimensions. Numbers stand side by side along a side of a view, each at the end of a thin line without arrows, and one of them is `0`. Each number says how far its line is from the line of the `0`.
- The line may step aside twice, as where two numbers have no room. What counts is where it ends at the part, also when the slant begins right at the hole or the edge, without a straight piece there ([#533](https://github.com/mkinney/pdf2sc/issues/533)). A slant that stops at the rim of a hole, or a little before the hole or a corner, leads to the middle of that hole or to that corner. A number that fits only a place where such a line bends asks for a look, also when one slant follows directly on another. Such a line with two or more slants one after another is not followed to its end, so its right number asks too. Two bends are not marked: one behind which the line ends with a straight piece at the part, and one where another line ends on the piece at the number ([#570](https://github.com/mkinney/pdf2sc/issues/570)). A slanted line that begins where an edge of the part ends or runs through is no piece of it. A line of dashes counts at a `0`, for the zero is often a centre line; the sign of a centre line may stand beside a number.
- The `0` can stand at either end of the row or inside of it, and numbers on its other side may have a minus. It is a place and no size: the list of what was left out calls it "the zero of a row of sizes".
- Each view can have its own zero, and a row across from it, or in the next view, can go on from the same one. A number goes to the zero of its own row that it fits, by the scale of the sheet. It asks for a look when another place fits as well: a zero of any row, or a place that two other numbers of its row point to and where no line was found. It also asks when another place is likelier: most of its row say another one, another zero or a number that is measured from one stands between, or it fits only the zero of another row though its own row has one.
- A number that fits no zero stays at its place and says that it does not fit. The others stay as they are.
- When no line is found at the zero, three numbers or more that agree say where it is, and each asks for a look. When nothing on the sheet proves the scale, each asks too.
- On a picture a `0` that stands alone is not read, because a small hole looks like one. A row of three numbers or more is found there as if the zero had no line, and each asks for a look; a shorter row is left out, and the list of texts has it.
- `2X 40` is two places at 40, and not two lengths of 40: "2 places from the zero" stands in its words, and its count is 1. A tolerance, a box and brackets mean what they mean elsewhere.
- No row: a table, a scale bar (short even marks with even numbers), a `0` in a note or a tolerance, and numbers at lines with arrows, which stay as they were. A line shorter than a letter counts only when its number fits.

What was decided: [370-zero-edge.md](decisions/370-zero-edge.md).

**A list of parts without lines** (`web/page/read-parts.js`). Two heads such as `ITEM`, `QTY` or `PART NO` and `NAME` on one line, with rows of two cells or more right below or above them, are a table too: `91251` in it is no size.

**A crowded view is no table.** Leaders and dimension lines that touch each other can look like the rules of a table all over a view. When six arrows or more stand in it, a number that says by its sign or its tolerance that it is a size, as `Ø.500` or `1.21-.02`, is in the list of sizes and asks for a look. A plain `12` or a date stays in the other list.

**Numbers in circles are no part of a table in a view** (`web/page/read-balloons.js`). Where a group of lines with such numbers has the arrows of a dimension in it, two or more, the circles and their leaders do not count as rules and texts of a table. Without such arrows they do: a list of screws with circled numbers stays a table, and `M6` in it is no thread of the part.

**Holes named one below the other**, each with a leader of its own, are separate sizes and no callout of several rows.

### A count before a length

`2X 60` can be two times 60, or 2 by 60. The page asks, unless all of this is so: the number stands at a dimension line with two arrows and no other line is as near; 60 fits the length of that line by the scale of the sheet; 2 does not. And one of these three:

- The sheet writes its whole sizes with a point, as `4.00`, and none without: then a `2` is no size.
- The sheet writes its zeros: it has at least four sizes, all with the same number of digits behind the point, and one of them ends in a 0, as `3.450`, where the others are `1.125` or `0.875`. A 2 would be `2.000` there. A slot, pocket or rectangle of just these two sides still asks.
- The sign stands at the count, `2X 60`, not between two numbers as in `2 X 60` or `2x60`, and between the two ends of the dimension no shape is drawn that is 60 long and 2 wide, with sharp, round or cut corners: no slot, pocket or rectangle, and none that is open at the edge of the part, as a notch, a step or a flange. For an open one a long side with one short side at its end is enough to ask, also when only half of the short one is there and the rest is a corner. The sides of a filled shape count as lines. A picture, or a filled shape of more than 60 corners, that reaches from one end of the dimension to the other and is at least 2 wide is enough to ask: the page does not look into it. Dimension lines and the lines that lead to them are no sides, nor are the marks in the middle of two holes above each other: a gap of more than 12 points is no side. A side that ends at a sharp corner does not go on. The page knows a leading line by an arrow at it and an end that touches nothing. A short stroke with another one as long behind it is a part of a hidden line, and no leading line.

What the page cannot see: a groove whose width is drawn in another view only. Then the length is right, and the count is as it is written.

## The unit

The page takes the unit that the drawing names. It can stand in three places:

- in words: `DIMENSIONS IN INCHES`, `ALL DIMENSIONS IN MM`, `UNITS: IN`. Of two units the one in brackets, as in `INCHES [MM]`, and one that is said of the sizes in brackets are not the unit of the drawing. The unit of the general tolerance, as in `TOLERANCES ±0.005 INCHES`, is only a sign ([decision 187](decisions/187-unit-from-the-sheet.md)). On a drawing that names one unit only, the one right behind an amount or before the word for a pipe or a thread, as in `PLATING 0.005 MILLIMETERS` or `2 INCHES PIPE`, is not its unit either: then the sizes have to say it, or it is asked. The number of a note or a standard is no amount: `1. INCHES`. When a drawing names two units anywhere, also at an amount, a torque or a tolerance, each word that names one counts, for a note can be broken over two lines, as `PLATING THICKNESS 0.005` / `MILLIMETERS.`, and then nobody can say for sure what it speaks of. A unit that can be that of one thing, as in `FILM THICKNESS IN MM`, is taken there with "please check";
- at the sizes: `2"`, `1/2"`, `2'-6"`, `50.8 mm`. More than half of the sizes must say it, and at least four times as many as say the other unit;
- in two numbers for one size, as `25.4 [1.00]`: the first one is the size, and only in millimeters both are the same.

| On the drawing | What the page says |
|---|---|
| words and sizes say the same, or only one of them says something | From the drawing. When only the sizes say it, and not all of them: From the drawing: 3 of 5 sizes say inches. |
| the same, but a few sizes have the other unit | From the drawing. But 1 size says inches, please check. A size with the other unit behind it, as `12 mm` among inches, is taken in that unit and converted, and its row says so; from a scan it gets no value until you give it one. A fraction without a sign on a drawing in millimeters, as `3/8`, is taken in inch and asks for a look, unless its line fits in millimeters ([decision](decisions/301-unit-kinds.md)). Of two numbers for one size that say their unit, as `2.00in (50.8mm)`, the one in the unit of the drawing is taken; when the first one is a fraction of the other unit, as `5/8in [15.9mm]`, the size gets no value until you give it one. Without a unit, as `2.00 (50.8)` on a drawing in millimeters, the first one is taken as it stands, 2 mm, and asks for a look |
| words and most sizes differ, or the sizes say both | The drawing names both units, please check. |
| each size stands there in both units | The drawing gives sizes in both units, up to 0.094 mm apart (.39" and 10 mm). It is set to millimeters, please check. |
| words name one unit, and the scale of the title block fits the lengths only in the other one, as `INCHES` and `SCALE 1:1` at a line of 90 mm with the number 90 | From the drawing: only with it the lengths fit the scale. But the words of the drawing say inches, please check. Millimeters are filled in and the scale is set, with the same warning there and before the save, and the saved file says it too until you choose a unit, also when you go on to another page ([decision](decisions/311-sheet-facts.md#words-that-the-scale-of-the-sheet-does-not-fit)) |
| only a few sizes say one | Only 1 of 4 sizes says inches, please check. It does not decide: a pipe has inches on a drawing in millimeters too |
| centimeters, meters or feet | The drawing says feet, which this page does not have. Please check. This stays after you choose a unit, also above the button that saves |

**On another page of the same PDF** that gives no unit itself, the unit of the page before is taken: From the drawing, but not from this page. When the page asked for a look at it there, it does so here and on each page after it, with the number of the page that the unit is from: at the unit, at the scale, before the save and in the saved file. That ends when you choose a unit. A page that gives its own unit takes nothing from the page before.

A thread (`1/2"-13 UNC`), a pipe, the seconds of an angle and a word in quotation marks say nothing about the unit. `5 FT` at a size says "feet". The mark alone, `5'`, says it only when at least a quarter of the numbers have it, and a third on a picture, where a speck looks like it; on a drawing that names another unit too, one is enough, except on a picture. Feet and inches name the unit, but the page does not read their number: you type it in inches.

## The scale

The number of the sheet is no scale: `1/1` or `1/2` in the sheet's own cell, which has lines on all sides and holds the word SHEET and no other word of a title block. Everywhere else such a pair counts as a scale, and when it does not agree with the others, the page says so and takes none.

| Title block and lengths | What the page does |
|---|---|
| both say the same | sets the scale, and says why |
| both say the same if the unit is, say, inches, but no unit is written | takes this unit, sets the scale, and says why |
| they differ, as when a page was printed smaller | asks which one is right |
| only one of them says something | sets the scale from it, and says so |
| nothing is known | you mark a known length |

## How sure it is

The percentage is no measured chance. It begins high and gets lower for each doubt: not joined, does not fit its line, another line as near, a sign that cannot be read, other words beside it. The row and the form show the reasons, the form also other readings. "Confirm all that fit" takes only sizes with 80 % or more that fit their lines, can be read in one way only, and have nothing else open. All others have a sign on the drawing and in the list. One function decides both: `doubt` in [judge.js](../web/page/judge.js).

A size needs **a look of its own**, however sure it is, when something beside it can change what it means: a fit, a limit, `TYP`, a bolt circle, a tolerance that stood apart, any text near it that was not taken in full. So it does when the page finds another number of circles of its size than its count says; circles of one size are counted over the whole sheet, those drawn dashed apart. Only `THRU`, counterbore and countersink do not ask for it. The words stay with the size, as far as they have room there and it is clear whose they are: in its row, and in the saved file.

When a saved work is opened again and an open proposal in it says something else than the drawing, the page shows both and asks for a look. A size that a reader of the page read then, that nobody has confirmed and that it does not find on the drawing now, says so in the list and in the form, also when something else is open about it. How sure the page was then is not shown any more.

## The title block

Name, number, revision and material are filled in when a value stands at its label: in the same text (`MATERIAL: STEEL`), in the same cell, or in the cell beside it when another row of the block is made in the same way. English and German labels are known. A text without a label, such as a name in large letters, is only offered, and so are two different answers, the number of the *part*, and a text that holds a second field. `TBD` is no value. `SEE NOTE 1` is none either: the page shows it and offers the note with this number, and `MATERIAL: ...` in a note is filled in. The list of changes is no title block: its letters and dates are never taken. Each value says "From the drawing", and you can change it. An empty field stops nobody.

## The general tolerance

It is what holds for all sizes without a tolerance of their own. The page looks for it in the title block and in the notes:

| On the drawing | What the page takes |
|---|---|
| `±0.2 IF NOT GIVEN`, `GENERAL TOLERANCES ±0.3` | one value for all lengths |
| `.XX ±.01`, `.XXX ±.005`, `THREE PLACE DECIMAL ±.005` | a value for each number of decimals |
| `FRACTIONS ±1/64`, `ANGLES ±1°`, `ANGULAR ±0° 30'` | for fractions, for angles |
| `ISO 2768-mK`, `DIN ISO 2768 m`, `ISO 13920-B` | the name of the standard; for lengths in mm also its value ([source](decisions/56-general-tolerance.md)) |

Below each size in step 2 stands what it gets and why: "General tolerance ±0.005 inch, from .XXX in the title block". A tolerance of its own always wins. None gets one: a basic size (in a box), a size for reference, one with a fit, `MAX` or `MIN`. When there is no value for a size, the page says that too. The size and its own tolerance stay as they are.

**A note can take it away** ([#430](https://github.com/mkinney/pdf2sc/issues/430)): with `UNTOLERANCED DIMENSIONS ARE BASIC`, also with `ALL` in front or over two lines, no size gets the general tolerance, also not the one of the title block. Each size without a tolerance of its own is a basic one then, and one row says why. Another sentence that calls plain sizes basic (`SIZES WITHOUT A TOLERANCE ARE BASIC`), a line behind the note such as `EXCEPT HOLES`, or a tolerance or a fit that no size owns (`HOLES ±0.1`, `ALL HOLES H7`, `OD +0.02/0`, `BORES 12.00-12.02`, a cell of a table, also a ruled row without a heading such as `HOLES` and `±0.05`) is asked wherever it stands, also when the sheet has no general tolerance. So is a line without a number right over or below the note that is not understood, such as `VIEW A`, `PINS` or `HOLES ONLY`, by the rule for a general tolerance (below). A real tolerance frame asks nothing, and neither does a ruled row of the general tolerance such as `LINEAR` and `±0.1`. Known gaps: some rarer wordings are still passed over (`HOLES PER ISO 286 H8`, `PLATED HOLES 12.02 MAX`, `SQUARE HOLES PRESS FIT`), and so are some texts at the edge of the sheet; a size with its two limits in one row (`40.1/39.9`) is marked, but called basic ([#450](https://github.com/mkinney/pdf2sc/issues/450)). The shape does not change by the note: a hole that is drawn in the middle is put there or asked about as without it. `BASIC DIMENSIONS ARE IN BOXES` changes nothing. This is read in a PDF (`reader/src/sizes/untoleranced.rs`, `called_basic.rs`, `unowned.rs`), and not on scans and photos.

The number of decimals is that of the drawing: `.500` stays `.500` in the list, in the file and in the plugin.

**A text is taken as a whole or not at all.** With one word in it that the page does not know, as in `HOLE TOLERANCE ±.002`, with two values for the same sizes, with a unit that is not the one of the sheet, or in the list of changes, nothing is filled in: the page shows the text and the reason, and you say what holds. The same goes for a table that is only half understood: `.XXX` without a value, a value whose name stands on its right, `.XX = .01` without a ±. `ALL DIMENSIONS ±0.1` and `ISO 2768-2-K` are asked, too.

**Words that limit a tolerance** often stand in a line of their own: `SIZES 100 TO 200 MM`, `100 AND UP`, `OVER 100 MM` or `DRILLED HOLES` below `TOLERANCES ±0.5`, a second value such as `HOLES ±0.1`, a material. The reader looks at the lines right around the value for them, up to the next note or field of the title block (`reader/src/sizes/limited.rs`, and `web/page/read-limited.js` for scans and photos). It does not work out which sizes are meant. Such a value is used for none, also not for those that it would cover, and the page shows it together with the words. A note that only looks like a limit is asked too. A whole line about the roughness of surfaces, as `SURFACES 63 RA UNLESS OTHERWISE NOTED`, limits no length.

In a PDF this goes by one rule and not by a list of such words ([#73](https://github.com/mkinney/pdf2sc/issues/73)): **a text right at the value that is not understood is a doubt**, as `PINS`, `VIEW A`, `PART 2` or a heading in larger letters. What is understood stands in `reader/src/sizes/understood.rs`: other words about tolerances, the unit, a field of the title block with its value, a text behind a line of the title block, and notes about the finish, the material and the edges. A second value with a word, as `HOLES ±0.1`, counts wherever it stands on the sheet, unless a size close by has taken it. A label of the title block takes at most one value that fits it, the one in its row before one below it, and never one across the line of the tolerance (`captions.rs`): below `MATERIAL: STEEL` or `SCALE`, or below `MATERIAL` with `STEEL` beside it, `PINS` is a doubt.

**A note and a title block that both give one**, as `TOLERANCES ARE ±.003 UNLESS OTHERWISE NOTED` and `THREE PLACE DECIMAL ±.003`, are compared for each number of decimals, for fractions and for angles (`web/page/read-agree.js`). When they say the same for all sizes on the sheet that need a general tolerance, it is taken, also when another row of the block says something else for sizes that the sheet does not have. For those no value is given: a size of that kind that you add later says that the drawing gives more than one. When they differ for one size on the sheet, the page takes none and asks.

**When it is not clear**, each size without a tolerance of its own says so: "General tolerance: not clear which one the drawing gives here".

**A sheet can contradict itself**, as with `ALL TOLERANCES ±0.05` in a note and `TWO PLACE DECIMAL ±0.5` in the title block. The page does not choose. It shows both sides, each with a button, and uses none until you press one.

**Two for angles**, as in `ANGULAR: MACH ±1° BEND ±2°`: the rest of the table is read, and each angle says that it is not clear which one holds.

A number at a surface sign, in a tolerance frame or beside a size is never asked for this at all.

When nothing is found, the page says so and assumes nothing. It also says when a picture covers a part of the page, or when the only text about tolerances stands close to a size. You can choose one with a press. It is then called ASSUMED at each size and in the file.

On another page of the same PDF, what you chose or typed goes along. What the page before says is offered there and not used by itself: it can be a drawing of another part. What was only assumed does not go along to a page that says something itself.

**A saved work** keeps its general tolerance. When it says that it is from the drawing and the page reads other values there now, both are shown, at each size it says "from your saved work", and one press takes that of the drawing. In a work from before 2026-12-27 it does not say which sizes stand in a box: they get their mark when you choose a general tolerance.

## How well it works

[tests/drawings](../tests/drawings) has twenty drawings of ours with every size written down, and a program counts: right, wrong, missed, invented. The same twenty are drawn again in 19 other styles.

[tests/doubts](../tests/doubts/make.py) draws more sheets while the test runs, in the same styles. Their truth also says which size has to ask for a look, and a size that asks without a reason counts as wrong there.

```sh
node web/tests/reading.mjs target/web-page target/smoke/drawings -v
```

`web/tests/random.mjs` makes random pages: rows close together with and without limits, and chains, views side by side and rows that touch each other, whose numbers are right, changed, copied or missing. No wrong size may be without a mark there. With a second page it reads the same pages with both, for a table before and after a change.

These drawings and the reader have the same author, so a good count here shows that nothing got worse, not that each drawing of the world is read well.

## Scans, photos and screenshots

This is what the web page does. The plugin reads clean pictures itself, in Rust: [what it can and cannot](decisions/163-pictures-in-rust.md).

A page without text that a program can read is read as a picture, on your computer:

1. The paper is made even and the sheet is turned straight. A picture that is light on dark, as many screens are, is made dark on light.
2. The page looks for a proof of which way is up: whole words, in the direction in which most letters and digits stand, and more than half of the digits of the numbers, also of those that stand at a dimension line. Numbers alone prove nothing, and how sure the text recognition is does not count. **Without a proof it shows the sheet and asks "Is this the right way up?"**, before it shows any size. In [a clean picture](#a-clean-picture-of-the-screen) sizes in two units can be proof enough.
3. What has the size of letters goes to the text recognition (Tesseract), row by row. Points, `Ø`, `±` and `°` are known by their shape. Each digit is compared a second time.
4. The rest becomes lines, circles and arrow heads.
5. The rules above join each number to its line.

**A scan can be misread, so each size from it has a mark and needs a look of its own**, but for one in two units on a clean picture that its line settles. Its piece of the scan stands beside the number. A digit that can be another one is shown both ways, and so is a number that would fit its line better. The scale is asked; a unit that was read from a scan is filled in and marked "please check". A scan that names no unit and whose sizes are mostly fractions, as `7/8` and `2 1/8`, is taken as inches, and the page says why; one press changes it. When the page finds no unit on a scan, it says that it found none, not that there is none: look into the title block. "Confirm all that fit" takes no size from a scan, but for such a one. A scale in the title block is said, and goes into your work only when you take it.

The space in `1 3/8` is often lost. Then the page offers `1 3/8` first and `13/8` as the other reading, and when the scale is known, the length of the line decides. A single stroke in the gap between two arrows is read as `1`, and the row says so. When the page finds such a stroke in the gap of a line without arrows, it lists the line as one without a number.

**The title block and the general tolerance of a scan are never filled in.** What the page read there is offered, with one press each: compare it with the picture first. Until you take a general tolerance none is used, and each size without one of its own says so. What you took or typed stays when you turn the scan.

When you turn a scan by a quarter or more, the page reads it again. What was read the other way up goes at once, also in a work that you have saved and opened again. The unit, the scale and what you have confirmed or marked stay as they are. Where the page now reads something else, it says so and asks: only you change it. While a form is open, it waits. A button stops the reading, and then you mark by hand.

**A PDF whose letters are lines** (`web/page/read-drawn.js`). Some programs draw the numbers as strokes and write only a few words as text. When no size stands at a line and rows of drawn letters are found, the page reads the sheet as a picture, as a scan. Its real texts stay in the list, also when you turn it. A sheet with 60 texts or more is not looked at like this.

**A drawing that is a picture among real words**, as on a page of a book, is read as a scan too. The picture covers more than a tenth of the page, no size stands at a line, and the page has no dimension line of its own. The number of the page is then no size. When a size of the sheet stands at a line as text, the page keeps to the text and says that it did not read the picture. It also does when a line runs close to a size, less than the height of its letters away, and something is drawn at an end of that line: then the arrows have a form that the page does not know. A rule over the number of a page has nothing at its ends.

Where the file has a text, its words win over what the picture is read as, and they stand in one list only. A size that the picture shows at a line keeps that line and takes the number of the file; when the two differ, it says what was read. Where the picture was read as another kind, as `Ø32` can be read as `232`, the size of the file stands in the list, not joined to a line. A comment on the PDF is no text of the drawing and takes nothing away.

What it cannot do:

- handwriting and old hand lettering, and letters under about 2 mm at 300 dpi;
- surface signs, and tolerance frames that stand askew or on their side. In a level frame each cell that is not clear has a `?`. A row without a known symbol is no frame when its first cell reads as letters or a number, or when one of its sides is a dimension line with an arrow: it can be a chain of sizes or a table, and its numbers stay sizes;
- a sheet whose small notes have far more letters than its sizes: then most sizes are missing;
- straighten a photo that was not taken from straight above;
- read a letter of a scan or a photo that touches a line. It says that something stands close to the number.

Look over the whole drawing for sizes that are not in the list. How many it reads right, wrong and not at all: [the table](decisions/5-scans.md). `node web/tests/scans.mjs target/web-page target/smoke google-chrome 0 -v` measures the first row of it and lists what is not right.

### A clean picture of the screen

A screenshot of a drawing has one even light paper, and no noise. From such a picture the page can get the part by itself ([why](decisions/163-pictures.md)):

1. A shaded picture of the part is taken off first. It is no view. The page says that it was left out.
2. The long level and upright lines are cut out before the letters are looked for, so a line may touch or cross a number.
3. **A size in two units**, such as `40 [1.575in]`, is read twice. That both say the same takes no doubt away. The size has no `?` only when its line settles it: the line is as long, the next number up or down would not fit it, and nothing else is in doubt. When one cannot be read, the other one gives it, with a `?`. When they differ, the page shows both. The first number gives the unit of the sheet.
4. A number needs a dimension line, a leader or an extension line. On a sheet with sizes in two units a single number without one is no size.
5. When at least three lengths, and at least three quarters of them all, say the same scale, the page sets it and says from how many.
6. Its lines are measured to a part of a pixel, and go to the builder as those of a PDF do.

When the lengths do not prove this reading, the picture is read as a scan too, and the better reading stays.

### A clean picture of one flat outline

What the reader above has found is then looked at once more (`web/page/flat*.js`): is it one flat part that can be built?

1. The thick dark lines are the outline. It has to be one closed way of straight edges. Whole circles inside of it are holes, also small ones that look like a letter.
2. The ends of each dimension line say which edge, which two corners or which hole it measures. A number whose line was not found is tied to the edge that is as long.
3. The corners and the middles of the holes are worked out from the sizes, never from the pixels. What follows from others is filled in, with the reason. What does not fit, is missing, or can be read in two ways is asked.
4. Whatever is left over inside the outline (a line, a spot, a text) is asked about: it can be a step, a bend or a thread.

A round corner, a slot, a ring in a ring, an open outline or a second one: then the page says so, and it goes on as with every other scan.

What is asked, and what makes a part: [the decision](decisions/31-outline-to-part.md). `node web/tests/flat.mjs target/web-page` takes away, blurs and changes one size after the other of two plates of ours: the same part has to come out, or a question.

## What it does not read

- Handwriting, and small or hand-made letters on a scan.
- The meaning of tolerance frames, fits (`H7`), surface signs and welding signs. The page shows a fit, but not its limits.
- The general tolerance of angles and radii when the drawing names only a standard: the page says that you look it up there.
- Tables of holes.
- Which view a size belongs to. A detail with a scale of its own is shown as not fitting, with a hint.
- A depth or a thread as a size: they stay notes.
- Pages with more than 6000 texts or 60 000 lines.
