# 301: Pages that were not read, folds, tubes and thin lines mark the part

**Status:** accepted, with all of its points, in [this comment of #301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8218433510).

The second hunt for a wrong part without a mark ([#301](https://github.com/mkinney/pdf2sc/issues/301)) found parts that were built as if the drawing had said all, though it says that something is missing. Nothing more is built now. But the name of the design says `CHECK: `, and a row of the report says why.

## 1. More than one sheet

Only the first page of a file is read ([168](168-pdf-to-part.md)). That stays.

- **A file with more than one page:** the name gets `CHECK: `, and the first row says "Look here: page 2 was not read and is not in the part". Behind it stands that the other pages can change the part.
- **A sheet that says that there are more** (`SHEET 1 OF 2`, `SHT 2 OF 3`, `BLATT 1 VON 2`, `1 OF 2` in the title block or beside the label SHEET), when the file has fewer pages than that: the same, with the numbers of the sheets.
- `SHEET 1 OF 1` asks nothing. With a slash it counts only when nothing else is in the text: `SHEET 1/4 THK` is a plate.
- **A cover, a parts list or an empty page counts as not read too.** To say that a page does not matter, somebody has to read it.
- Without a part nothing is new: the first line says "This is page 1 of 2" as before.

**What can go wrong.** A file whose other pages do not matter gets a mark for nothing. `SHEET 1` and `OF 2` as two texts in two cells are not joined: then only the number of pages helps. `SEE SHEET 2` alone counts since [decision 311](311-sheet-facts.md), and so does `1 OF 2` alone in a note, which can count something else. A file of sizes that the web page saved is not changed: there the person chose the page and confirmed each size.

**What reading all pages would need.** This is not built. It belongs to the slice of the views ([#312](https://github.com/mkinney/pdf2sc/issues/312)), and needs an answer to each of these:

1. *What is on the page?* Views with sizes, or a parts list, a cover, a certificate. A page that is wrongly called "no drawing" would be the same silent fault again, so in doubt it stays a mark.
2. *Which part is it of?* The same part goes on over several sheets, or each sheet has a part of its own. Signs are the number and the name in the title block and `SHEET n OF m`. When they do not agree it is a question: views of two parts in one design are worse than a missing page.
3. *Which view is it, and where does it stand?* Views on one page find each other because they stand in line. Across pages nothing is in line. Only names are left (`SECTION A-A`, `VIEW FROM THE REAR`, `DETAIL B`) with the arrows of the section on another page, and sizes and outlines that fit.
4. *What holds for which page?* Each page has its own scale, and can have its own unit, projection and general tolerance.
5. *What does the file say?* The format of the sizes ([format.md](../format.md)) has one page with its lines and points. Several pages are a new version of it.
6. *Room and time.* The limits for texts, lines and time hold for one page.

A first step that needs none of this: read each page alone, and name in the row what it is ("page 2: 1 view, 5 sizes").

## 2. Words that say that the sheet is flat and the part is not

`FOLD`, `ROLL`, `FORM`, `FLAT PATTERN`, `DEVELOPED`, `BLANK` and `RAD` ask for a shape, as `BEND` did already ([speaks.rs](../../reader/src/sizes/speaks.rs)). The flat plate is built as before, the last row says that the text can be about the shape, and the name gets `CHECK: `.

- `FLAT PATTERN` and `DEVELOPED` count in the name of the part too: `TITLE: BRACKET, FLAT PATTERN` is said, and marks the part without any other word.
- These ask nothing: `FORMED IN ONE PIECE`, `ROLLED STEEL`, `COLD ROLLED`, `HOT ROLLED`, `ROLL PIN`, `ROLLING DIRECTION`, `DEVELOPED BY` somebody, `BREAK SHARP EDGES .015 RAD MAX`.
- One word alone asks nothing in a title block, where it can be the label of a field: `ROLL`, `FOLDED`, `FORMED`, `DEVELOPED`, `RAD`. `FORM` and `BLANK` ask nothing there with other words either. Nor do `FORM APPROVED`, `FORM 2579` and `LEFT BLANK` anywhere.
- `THREAD ROLLING`, alone or with `PERMITTED` and the like, is a process and asks nothing any more. `THREAD ROLLING BOTH ENDS` asks for a thread, as before.

**What can go wrong.** A folded part that is drawn as it is when it is finished, with a note such as `FOLD UP 90`, gets a mark for nothing. That is the same as with `BEND`.

## 3. A part that is made from tube

`TUBE 40 OD X 3 WALL`, `ERW TUBE 40 X 3`, `PIPE SCH 40` or `RECT TUBE 60 X 40 X 3` in the material, a note or the title block says that the part is hollow ([tubes.rs](../../reader/src/sizes/tubes.rs)). When the part comes out solid ([hollow.rs](../../plugin/importer/src/hollow.rs)), its name gets `CHECK: `, and one of the first rows names the wall: "Look here: made from tube with a wall of 3, but built solid". The whole text stands behind it.

- **No bore is made up.** The stock can have been machined, and the text can be about another part of the assembly. The person cuts the bore, or not.
- The wall is the number at `WALL`, a schedule or a gauge, or the least number of a row, when it leaves room for a bore. `TUBE 40 OD X 34 ID` and `STEEL TUBE` have no wall that is said: then the row only says that the part is solid.
- A part is hollow when one can look through its middle from end to end. One whose bore is drawn and built gets no mark from its material. A blind bore or a hole across the bar is no bore of a tube.
- These ask nothing: `PIPE THREAD`, `PIPE PLUG`, `TUBE CLAMP`, `FITS TUBE 40 X 3`, `WELD TO STEEL TUBE 40 X 3`, and `SPACER TUBE` as the name of the part.
- One text can name both: `TUBE 40 X 3, WELD TO PIPE FLANGE` is made from tube. Only a tube that the part goes with is passed over, and its sizes are not taken for the wall. `MATERIAL TO BE STEEL TUBE 40 X 3` names the stock too.

**What can go wrong.** A tube with so thick a wall that less than a third of it is empty gets a mark for nothing when it is not turned. A wall of the text that differs from the bore that is drawn is not noticed. A material whose words stand in two texts, `TUBE` and `40 X 3`, is not joined.

## 4. A line inside of a view in another width

The builder goes by the lines in the width of the edges, and passes over the others. The row asks: "Compare 1 line inside of the front view: is it an edge?". It counts only the lines that are not known for something else ([358-quiet-report.md](358-quiet-report.md)). New is that the name gets `CHECK: ` when nothing says that such a line is another kind of line ([inside.rs](../../plugin/src/build/inside.rs)). It is no edge, and gives no mark, when it is one of these:

- **A leader:** it runs into the back of an arrow or a dot, or goes on from there to the text, with at most three pieces. The reader hands its arrows over for this; they are in no saved file. A line that begins where an arrow points is an edge.
- **A middle line:** it goes over the middle of a round, where an edge would end at the hole, or along the axis of a turned part. A round line through the middles of at least three holes is one too. A line in the middle of a flat view, with no round there, can be a ridge, and gets the mark.
- **Hatching:** at least four slanted lines side by side, each as far from the next one.

Letters that are drawn as lines inside of a view get the mark: what is engraved is not in the part. So does a view with so many lines and arrows that looking at each pair would take too long.

**What can go wrong.** Four slanted ribs in a thin pen, evenly spaced, look like hatching. A leader without an arrow gets a mark for nothing.

## What stays as it is

- The mark is that of the importer. The web page and the files that it saves are not changed. A part that is opened from such a file can get the mark for nothing by a leader over a view, since the file has no arrows.
- No limit for what is built changed: each part that was built before is built still, with the same sizes.
