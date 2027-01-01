## #358 - A row is red only when the part may lack something

**Proposed** in the pull request that adds this file.

**Why.** A plain bushing with a title block, a stamp, a revision triangle and a finish sign was built right, and its report had three red rows about them. Who sees that on each sheet no longer reads the rows, and misses the one that counts.

**The rule.** A row is red ("Left out") when a view, an edge or a size of the part may be missing or wrong, and it says what to compare. What is **known** for something else is no row. What is **not known** stays a red row: a lost view is never silent. "It is small", "it is far away" and "it is most likely a stamp" are no proof.

**What is known for something else.** Each sign is proven by its own shape ([sheet_signs.rs](../../reader/src/sizes/sheet_signs.rs), [signs.rs](../../plugin/src/build/signs.rs)):

| Sign | Proof |
|---|---|
| A stamp, a box around a note, a datum letter | A box that stands tight around words, and no words that name a view |
| A revision mark | A triangle or a circle around a number or a letter |
| A finish sign | The two slanted legs of the sign, with their line |
| The sign of the projection | The two circles and the cone that the reader already looks for. Each of its centre lines is a sign of its own when it ends near the symbol; a longer line, and what stands beside it, keeps its row |
| A drawn sign in a size, such as Ø or the sign of a depth | It fills the gap in the text of that size |
| The frame and the title block | Where it stands: around all views and along the edges of the page; or in a corner of the frame at two of its sides, or a strip along a whole side, with no view in it. And what it is made of ([title_block.rs](../../plugin/src/build/title_block.rs)): all that touches the frame is one shape with it, so each face between its lines has to be the place of the views, the margin of the sheet, a cell with a text of the title block, of a table or of the edge or with the sign of the projection, or an empty cell in line with such cells or closed in by them. The cells that touch each other also have to be one rectangle, in a corner of the frame or in a strip along a whole side of it. A slanted or round line, a face that sticks out, also with a text in it, or one at which a size is measured, and the whole shape keeps its row |
| A leader, an open arrow head, the line of a size | It runs into an arrow, or ends at the marks of the size |
| A middle line | A chain line from one side of a view to the other, at its middle or along its side, also when it ends there |

A stamp, a triangle or a circle is not taken for a sign when it is measured or an arrow points at it ([measured_at.rs](../../reader/src/sizes/measured_at.rs)): a point of a size stands at its edge, a length is just as wide and in line with both of its sides, an extension line with an arrow or a size on it begins beside it, or an extension line begins at each of its two sides. Then it can be a small view with a word in it. On a sheet with too many lines to look through, nothing is known, and all rows stay. The signs are taken away only after each closed shape was compared with the views.

**A text alone proves no cell that sticks out.** The lines of a view that hangs on the title block make the block larger for the reader, and a word or a number in that view is then a text of the title block. So the outline decides first, and the texts only after it. The price: a title block with a step, or a table that hangs in the middle of a side of the frame, keeps its row too. In doubt a row stays: a row too many costs a look, a missing one may cost a part.

**The limits of these proofs.** These are not seen, and give no row:

- A view with a text in it that is exactly as wide or as high as the whole title block, stands flush on it and has no size: the two are one rectangle, and it looks like one more row of the block. Without a text it keeps its row, unless it is parted into cells as those of the block are. In the same way a box with a text in a corner of the frame, when the reader takes that text for one of a title block or a table.
- An open shape on the title block or the frame, such as two sides of a box or a box with a gap, when its lines are as wide as the edges: it is counted with the lines of the frame. Only closed shapes are looked at there. In thinner lines it keeps its row.
- A view that looks like a stamp, when its size was not read and its extension lines begin more than 12 points away from it, or when there is only one of them and nothing ends on it.

**What still asks without need.** A logo, a line picture or strokes that stand alone have no shape that proves them. They keep their row, on purpose.

**A general tolerance** changes no size of the model, so it is a note, also when it is not clear which sizes it is for.

**When the name begins with `CHECK:`,** the first line says why, in every case: "The part is built, but check it: what the drawing does not say was assumed.", "The part is built, but check it. This drawing mixes inch and mm: 1 size was taken in mm.", or how many sizes are doubtful.

**How it is counted.** [count_rows.py](../../plugin/importer/ci/count_rows.py) opens all made-up sheets and counts the red rows on those whose part is right. The tests that hold the rule are in [quiet_tests.rs](../../plugin/importer/src/quiet_tests.rs): a sheet with one more view and one with a loose edge keep their red row, and so does what almost looks like a stamp, a revision mark, the sign of the projection or a part of the title block. The finish sign and a drawn Ø have no test of their own there yet.

### The place of the report

What a plugin can do about the window, from the plugin guide and the source of SolidCraft 0.78.0 (**read**), and with solidcraft-cli 0.77.0 (**tried**). The window itself was not looked at for this.

| Question | Answer | |
|---|---|---|
| Does the window stay away when the report is empty? | No. It opens after each import by a plugin, and says that nothing was lost. | read |
| Is an empty report allowed? | Yes: no summary and no rows is taken without an error. | tried |
| Does it look different with notes only? | Yes, a little: it has the tone of a warning only when a row is red. | read |
| Can the plugin choose its place or size? | No. | read |
| Can the importer have a panel at the side? | No: `plugin check` refuses it with "panels require a command plugin runtime". | tried |
| Can another plugin show the report in a panel? | A command plugin can have a panel. It would be a second plugin, the window would still open, and nothing in the guide hands the report of an import to it. | read |
| Can the person close it and see it again? | Yes: **OK**, then **Plugins > Last import report…** | read |
| Is the first line anywhere else? | Yes, in the status line of the main window. | read |

So the report is as short as it can be, and not empty: an empty one opens the same window and would no longer say that nobody has checked the part. A part without a doubt gets the first line and only the notes that there are. On such a part the first line also says how to see the hidden drawing, which has a row of its own on every other one.
