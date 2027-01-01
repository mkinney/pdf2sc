# 201: Sheets that lie, letters without a table, the projection symbol, and a chamfer around a hole

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201). Each row takes something from the sheet without a question that was a refusal or nonsense before.

| What | Taken when | Else |
|---|---|---|
| **A sheet that lies** on its side or on its head is turned upright | three quarters of its letters stand that way, and there are 12 or more | it stays as it is |
| **A sheet a little askew** is made level | 80 % of the length of its long lines are off by one angle, of 5 degrees at most, and its letters by the same one | it stays as it is |
| **Letters of a font without a table** are read by the usual order of Windows fonts | the letters of this font then spell two different words of a drawing, such as SCALE and SECTION | they stay unknown, as before |
| **The symbol for the projection** is read | no word on the sheet names the projection, its two circles and its cone are complete, it cannot be a view of a part (below), and all symbols of the sheet say the same | both ways are planned, and only when they differ it is a question, [as before](7-build.md) |
| **TYP** below or behind a chamfer note counts for it | no other text with a number is as near, and no dimension line runs between | it is a text of its own, as before |
| **A chamfer around the mouth of a hole** is built from a note such as `1 X 45°` | a section shows its two slanted edges and the end of the walls, the view of the hole shows the second circle, and the count of the note is the number of holes | a question about the count or the circle |
| **A diameter beside its circle** belongs to it | two extension lines lead to the sides of the circle, or it stands at two walls that are in line with the circle and as wide | a circle without a size, as before |
| **The hole in a counterbore** goes through without a word | the section shows its walls from the one face to the floor of the counterbore, and that floor, and the walls of the counterbore from there to the other face | a question, as before |

**Only in the importer:** the turned sheet, because the web page has its own step to straighten a drawing. The rest the web page has for PDFs too, since it reads them with the same library ([#303](https://github.com/mkinney/pdf2sc/issues/303)); a projection from the symbol is named as assumed there, in its file and in its design ([303](303-assumed-about-the-sheet.md)). Its reader for scans does not change. What is built from the sizes is one code for both. The picture in the work is turned with the lines, so a person sees both in one place.

**Why the symbol says what it says.** Both circles are drawn as seen. The small one is seen only from the narrow end of the cone, so the eye stands there. When the circles stand beside the narrow end, a view stands on the side that it is seen from: third angle. Beside the wide end: first angle.

**A hole is no symbol.** A hole with a chamfer or a countersink has the same two circles, and its section the same cone. There the eye looks into the wide end, so read as a symbol it would say the wrong way. The symbol counts only when all of this is so:

- the larger circle has a radius of 30 points (about 10 mm) at most;
- the cone is slender: more than twice as long as each side comes in. A chamfer of 45° and a countersink of 60° or more are not;
- nothing but its own centre lines touches it or stands between its halves. The walls and the face of a hole go on from the cone, and the outline of its view stands between;
- no extension line, slanted line, diameter or bare number is close to it, and no other view is in line with it.

**On a picture** the traced lines are not exact ([#360](https://github.com/mkinney/pdf2sc/issues/360)), so "complete" means there: a side of the cone may lack up to 35 % of its length at its corners, and a circle may come in short pieces that cover 5 of its 6.28 radians or more. The picture itself must then show both circles without a gap: a hidden small circle, in dashes, is that of a cone seen from its wide end, and it would say the wrong way. A blur fills short gaps, so on a soft picture a much shallower dip in the line counts as a gap, and a picture that is too soft to tell has no symbol. This was tried down to gaps of 0.5 points (0.2 mm on a sheet with letters of the usual height); shorter ones can be missed on a soft picture.

When one of these is not sure, the symbol says nothing. A word always wins over a symbol, also when they do not agree. When only the symbol says the projection, the report names it as assumed.

**The look at the built part stays the judge.** All lines of the drawing are compared with the part, those of the chamfer too.

**What can go wrong.** A sheet with the wrong symbol, such as a title block that was copied from another company, gives the mirrored part when no word on the sheet names the projection. The report then says that the symbol was used. The words `THIRD ANGLE` could be as wrong before.

## Not taken

- **A place that is only drawn in the middle,** a length that no text gives, and equal rounds of which one has a size. The decisions [90](90-what-follows.md) and [31](31-outline-to-part.md) say that these are questions, and this file does not change them. **Decided later:** [what is assumed](201-assumed.md).
- **The order of the letters from one word,** or from the name of the font: a wrong order gives wrong numbers.
