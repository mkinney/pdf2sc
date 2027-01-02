# 201: A table of holes, and sizes that are measured from the axes of a view

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201). It is about the Rust reader and the builder. The page reads such a table with the same library, and what was assumed goes into its file and its design ([303](303-assumed-about-the-sheet.md)). The points that its review left open are answered [there](https://github.com/mkinney/pdf2sc/pull/256#issuecomment-8196044489).

| What | Taken when | Else |
|---|---|---|
| **A table of holes** | the sheet has one head with `X`, `Y` and `Ø` (or a word such as `DIA`), at least two rows, and each row has a name of its own and three plain numbers | its numbers are read like all others, as before |
| **Its origin** | one text of the sheet says `(0,0)`, and one small circle is at it | the table is not taken |
| **A row** | exactly there, as large as the row says, is a whole circle that no other row has | there is no part, and the report names the row. On the page it is a size without a number, which the person can mark or take out |
| **Any other cell of a row** | it is `THRU` or a dash; another word is asked as "check this" at the diameter of its hole | the table is not taken |
| **A length to an axis of a view** | two middle lines, one level and one upright, cross the whole view, and no third one does. Else a line through the middle of the outline ([#383](90-what-follows.md)) | the length belongs to no view, as before |
| **The outline around many holes** | the lines that most sizes point at are only whole circles, and exactly one wider kind of line closes a shape around all of them | the circles are taken for views, as before |
| **A number at the edge of the sheet** | it stands beside a free dimension line, no farther than any other number, and the line is as long as the number says | it is no size, as before |

**The origin mark is no hole.** It is left out of the lines of the part, and the report says so under "Assumed". That holds only when it is smaller than each hole of the table, and no size and no arrow with another text is at it. Else, and when a row has 0 and 0, the circle stays: without a size it is a question.

**What a row gives.** The diameter of its circle, and one length along X and one along Y from the origin. Holes in one line share a length. The scale to find the circles comes from the longest size that is sure. A circle may be 0.6 points beside its place, plus a thousandth of its way from the origin, and its radius may be 0.4 points off.

**A circle that has a size keeps it.** When the row says the same diameter, it adds none, and a size with a count goes for that many equal rows. When the two differ, both stay, and that is a question.

**A table that says more is not taken at all.** With a thread, a depth, a count, a fit or any other number in one more cell, on either side of the four columns and whatever its head says, some of what it says about the holes would get lost. The same goes for a cell to the left of the name, for a name that is itself a thread or a count, for numbers as names that do not count on, and for a row that cannot be read. A cell is what stands near the table, between its lines, or in one column with a text of another row.

**A word that nobody knows**, as the use of a hole, does not stop the table, but it is never passed over: the diameter of that hole is marked "check this", with the word.

**Letters in a row that are drawn as lines** cannot be read, and can be a thread or a depth. The diameter of that hole is marked "check this" too ([#50](https://github.com/mkinney/pdf2sc/issues/50)).

**The names in the view** beside their circles are no sizes. A number can be one: it is taken for a name only when no line has it and each hole has exactly one such number.

**A doubt about the whole file**, as a font that is missing, is one about each row too.

**Where the axes are in the part** no table says. It is one more length each way. When the sheet does not give it, it is measured from the lines and marked "check this". It is a question when the person wants no guesses.

**The check of the built part.** The part has no edge at an axis, so a length from there cannot be found in it. Each one is compared with another one from the same axis: the two holes have to be as far apart as the two numbers say. One such length alone is not enough, and there is no part, unless the line is in the middle of the outline: that place is known in the built part too.

**A middle line without a round** is [said or marked](201-asked.md#a-middle-line-without-a-round), unless it is one of two axes and a length of the drawing is measured from it.

**The number at the edge** is marked "check this", as before.

**What can go wrong.** The table has a wrong number and the circle is drawn at the same wrong place: nobody sees that from the sheet. A hole that is drawn but is in no row has no size, and is a question as every hole without one.
