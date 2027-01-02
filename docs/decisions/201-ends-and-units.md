# 201: Other ends of a dimension line, and the unit from more words

**Status:** accepted, 2026-12-28, for [#201](https://github.com/mkinney/pdf2sc/issues/201). The coordinator took the open decision from the [owner's word on units](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8156376751), that a parameter that says the unit is enough: a unit may be taken from a sheet that gives each size in both units without a question, as long as the report and the page say which one was taken and the largest difference, and the person can choose the other. It is about the Rust reader, which opens a PDF in SolidCraft and reads PDFs for the web page ([#303](https://github.com/mkinney/pdf2sc/issues/303)). For a scan the page takes none of this.

| What | Taken when | Else |
|---|---|---|
| **An outlined arrow**: three strokes that close a triangle | the line runs into its back, and another straight line passes its tip | it is no arrow |
| **A V that opens away from its line** | another straight line passes its tip | it is no arrow |
| **A dot** ([#558](https://github.com/mkinney/pdf2sc/issues/558)), a small filled round, 0.8 to 6 points wide | the line aims at its middle and stops there or at its rim, and another straight line, or the round edge of something larger that is not dashed, passes that middle | it is no arrow |
| **A thick slash** ([#577](https://github.com/mkinney/pdf2sc/issues/577)): a filled bar at 45 degrees, in one piece or as two triangles that share the long side between two of its corners, 2.5 to 16 points long and at least four times as long as it is wide | the line ends at its middle, and the same passes that middle as at a dot | it is no slash, and the end that it would make a size with is none either |
| **An open arrow of up to 93 degrees** ([#578](https://github.com/mkinney/pdf2sc/issues/578)) | the line ends at its tip, the same passes that tip as at a dot, and both strokes end free: at a chamfer, a corner, a break line and a hatch they meet other lines. Up to 83 degrees the older rule holds, without these conditions | it is no arrow, and the end that it would make a size with is none either |
| **Any of these on the way of its line**, which runs on over it ([#562](https://github.com/mkinney/pdf2sc/issues/562), [#587](https://github.com/mkinney/pdf2sc/issues/587)): a slash, an open arrow, a dot | **a length:** two or more of one kind stand on one full line, another line passes each of them, and a number stands at the end of that line, over its last piece or in the middle between two of them. **A radius:** the line begins at the middle of an arc that passes the end, and leads to an R with its number; here an open circle counts too | none of them is an end. When one of a row is refused, or is of another kind, the whole row is |
| **Half an arrow** ([#188](https://github.com/mkinney/pdf2sc/issues/188)): a filled triangle with one side on its line, from the tip back, and the third corner beside the line, level with the end of that side or behind it, up to 1.8 times as far from the tip | its line or round line goes on behind it, and another line or curve passes its tip; the corner stands 0.1 to 0.6 times as far beside the line as it stands behind the tip | it is no half arrow |
| **The unit behind a word in other languages**, such as `Einheit: mm` or `单位 mm` | the unit stands right behind the word, and the word stands alone | the sheet names no unit, as before |
| **One size in two units**: in one text or above each other, with brackets, with both units named, or as bare numbers | one is the other one converted, to the last digit that it shows; whole inches and fractions within 1 %. Round brackets above or below, and a bar between two numbers, count from two such sizes on, bare numbers above each other from three, and then only when most sizes of the sheet are so | they stay two sizes, or the number in brackets stays a question |
| **1, 2, 3, 4 in equal steps** along the frame of a sheet | four or more in one row, not in circles; the same row stands across from it, and all other texts between the two | they are numbers like any other |

**The ends of a V, a dot and a slash do not say their direction.** A length takes them only in pairs, as it takes slashes. A leader has one end, so one dot or slash is enough for it: the line and the edge that it touches say where it points.

**A wide end that is refused takes its partner with it** (#577, #578). When the middle one of a chain is refused, the outer two would make one line, and a number would get the length of two sizes, without a mark when the sheet names no scale. So the thick slash or wide arrow that it would make a size with is refused too, also over the gap for a number, and all of them on the round line of an angle: the sizes stay without a line, and that is marked.

**A size with such an end may be sure although the page's old reader doubts it** (#577, #578; [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/628#issuecomment-8290970993), 2027-01-01), because that reader does not know the end. In the comparison of the two readers this holds only when "Not joined" is all that it doubts, the reason on the list is `end`, and a truth beside the sheet that no reader made has this kind and value at this place, with the line between the same two points. For the two CADCraft sheets that truth is [sizes.json](../../tests/cadcraft/sizes.json), from the DXF that CADCraft wrote beside each. Nothing wider: [167](167-sizes-in-rust.md#the-comparison) has the rule.

**A dot at a round edge is taken** (changed for [#558](https://github.com/mkinney/pdf2sc/issues/558); before, no such end at a circle was). The leader of a diameter ends on the edge of its hole, and mostly no straight line passes there: without this rule a sheet with dots loses the size of each hole that has a leader. A V at a round edge is not taken, as before.

**An open circle gets no rule for a length** ([#559](https://github.com/mkinney/pdf2sc/issues/559)). It can be a small hole as well: two rules that were tried took a hole for an end ([#596](https://github.com/mkinney/pdf2sc/issues/596)), or tied a number to the length of two sizes. So it is read as before. The reader does not know the color of a filled shape, and an open circle can be filled with white. So a round that also has an outline, or another filled round about its middle, gets nothing from the rules for #558, also when it is a black dot with an outline.

**An open circle at an R** is an end only when nothing says that it is a hole: no other line through its middle, and no second one like it on the same round. Two open circles on one line with a number at its end are no length: they can be holes in a row of sizes from a zero.

**Which of two units** (changed for [#301](https://github.com/mkinney/pdf2sc/issues/301), skill 3). One of the two numbers is the one that the designer meant, the other was converted and rounded. The reader looks first which one was converted, then at what the sheet says about itself. The first step that gives an answer wins:

| Step | Sign | When it counts |
|---|---|---|
| 1 | **Sizes with one number only** | all are in one unit: in the other they would have no number |
| 2 | **The sum goes one way only.** 4.72 in is 119.89 mm and not 120.0, but 120 mm is 4.72 in: 120 was there first | two sizes or more show it, none shows the opposite. Less than one of the last digit apart counts as converted, because some programs cut off |
| 3 | **Round numbers:** whole and half mm; fractions, sixteenths and steps of .05 in inches | three sizes or more, half of all, and four times as many as for the other unit |
| 4 | **Words:** a note, then the title block | it names a unit |
| 5 | **Brackets** | the number without them is the main one |
| 6 | **Tolerance:** the general one, then the number that has one | only one unit has it |
| 7 | **The first number**, upper or left | nothing else says it |

- **What is against it is told once.** When a later step says the other unit, or when step 7 decided, the unit is marked "?? check this", with one row for the sheet and not one for each size: "Check the unit: mm taken, but a note says inches". So a note that says inches does not win when the numbers were plainly made in mm.
- **No mark** when the note, the title block or the brackets say the unit that was taken, and nothing says the other one.
- **It is such a sheet** when at least as many sizes have both numbers as have one, or when three have both and that is a quarter of those with one.
- **No signs:** how many digits a number has, a thread, and a table of conversions beside the drawing. `30 (30)` is a size for reference.
- **The tolerance** comes from the main number. When only the converted number has one, or when both differ by more than their last digit, the size asks.

**Each pair is checked.** The other number has to be this one converted, to the last digit that it shows. Else the size asks, with both numbers and how far they are apart: `4.5 [115.3]` is 1 mm off.

**How sure this is.** The reader was tried on the made-up sheets in [tests/charts/units/both](../../tests/charts/units/both), and the rule was written with these in view. The arithmetic of steps 2 and 3 was also tried on numbers by chance ([chance.py](../../tests/charts/units/both/chance.py)). No real drawing was tried, so nobody knows how often each case comes. A wrong unit from this rule costs the rounding of the converted number, not 25.4 times the size.

**The person is told.** When no words and no brackets say the unit, one row of the report says that the sheet has both units, which one was taken and the largest difference between the two numbers of a size: "The sheet gives mm and inches: inches taken, up to 0.094 mm apart". The text behind it says why, names that size and how to choose the other unit. The row is there with a part and without. When the person chose the unit, the report says it too. The web page reads a PDF with the same reader ([#303](https://github.com/mkinney/pdf2sc/issues/303)): its line "Assumed" says which unit was taken, by what, the largest difference, and what on the sheet says the other unit. For a scan it takes no unit from a sheet with bare numbers in both units and asks.

**When the two numbers of a size are far apart.** When both name their units and the inches are rounded by 1 % or more, the size asks for a look.

**The numbers of the zones** do not take the line of a size. One row alone proves no frame: sizes that are all measured from one edge, 0, 1, 2, 3, 4, stand in equal steps too. A row with a 0 before it is never one of zones.

**What can go wrong.** An old inch part that was drawn again in mm, `12.70 [.500]`, is taken in inches, with the mark. When the words name the converted unit and no number shows it, that unit is taken, with the mark if anything is against it. A slip in the last digit hides in the rounding. A sheet says `mm` behind one of these words and means only a table. The word `UNITS` could be as wrong before. A sheet with zone numbers along one side only, or with a text outside of its frame, keeps them as sizes without a line, and the report lists each.
