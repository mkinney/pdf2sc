# 361: Lines of sizes are no edges, also when no number is known

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

A picture in thin lines of one width came in with its dimension lines, extension lines and leaders as real lines of the sketch, because most of their numbers were not read. The rule of [#109](109-one-width.md) asks for sizes, and the one of [#312](312-one-pen.md) was used only for the second look at a PDF. A person sees at once that a line with an arrow at its end is no edge, in color or in black.

**The form comes first** ([size_lines.rs](../../reader/src/size_lines.rs)). The rule of #312 is asked for every sheet, and for pictures too. New in it: a line or an arc with a loose end at a text is a leader or a dimension line, an arc with an arrow head is one of an angle, and each line is an edge, of a size, or doubtful. The pen of the edges is the widest one that has the arrow heads near its lines: a frame and the sign in a title block can have a wider one.

**The color is one more witness** ([line_colors.rs](../../reader/src/line_colors.rs)). Each line of a picture gets its color from the picture ([tint.rs](../../reader/src/scan/tint.rs), [colored.rs](../../reader/src/scan/colored.rs)). It is heard only when it is plain: nearly all lines that the form is sure of have one color, and nearly all that close an outline have another.

| The form says | The color says | The line is |
|---|---|---|
| of a size | of a size, or nothing | of a size |
| of a size | an edge | doubtful |
| edge, with a loose end | of a size | of a size |
| edge that closes something | of a size | doubtful |
| edge | a third color, on a picture: a stamp | doubtful |

A picture gives an edge and its extension line as one line when no gap shows between them. Such a line is cut at the last corner of the outline ([runs_on.rs](../../reader/src/runs_on.rs)): the edge stays, and the end behind it, where the arrow points, is of the size. Short loose lines in a row are the dashes of a middle line that nobody put together, and are doubtful ([in_rows.rs](../../reader/src/in_rows.rs)). Both are asked for the sketches only. And where two edges meet, a picture can have so much ink in the corner that it looks like a filled arrow head: a side that ends at a corner of the outline at both ends, with only one such head on it, stays an edge ([one_pen_heads.rs](../../reader/src/one_pen_heads.rs)).

**A number that only the second reader saw** ([#309](309-letters-slice.md)) says nothing here. To that reader two edges can look like an 11, and its numbers take no line out of the drawing. So a line that ends at such a number is judged as if no text stood there.

**What happens to them** ([size_lines.rs](../../plugin/src/size_lines.rs) of the plugin). In the sketches of a drawing without a part, a line of a size is left out, and a doubtful one goes in for construction. The report counts both. "Original drawing" keeps them all. A view that only a doubtful line closes stays a view.

**Parts from a picture.** The rule for a sheet in one width whose sizes have a color ([#188](../../reader/src/by_color.rs), [#277](https://github.com/mkinney/pdf2sc/pull/277)) knew colors only from a PDF. It hears those of a picture now, as strictly as before. The digits are read from the grey picture as before.

**What is small is named.** A hole of half a millimeter can be drawn in another pen or color than the edges. So each line and round that its pen or color leaves out of a view stands in the report, however short it is, and the row marks the part ([small_lines.rs](../../plugin/src/build/small_lines.rs)). That holds for a sheet in one width and for one with two real pens, in a PDF; for a picture see the limit below. It is left out of the report only when it is proven to be something else: the same edge once more, a piece of an arrow head, of a dimension line, of a leader, of a middle line or of hatching. On a picture in color the reader also lists the ink that no line, round, arrow, dot or letter explains ([leftover.rs](../../reader/src/scan/leftover.rs)). A line explains only as much ink as it has on most of its way: where it is darker, something small stands on it, such as a cut corner ([on_lines.rs](../../reader/src/scan/on_lines.rs)). The report says how many such marks lie in or at a view. Small open shapes that touch a view have a row too; they were counted as marks of the sheet before, and those are not shown.

**The limit.** On a picture small shapes can be lost without a row, mostly on an all-black picture ([#606](https://github.com/mkinney/pdf2sc/issues/606)). Such a picture has no list of unread ink. In color it happens too, at a line and above all on an arrow head, and a V whose tip lies on the end of a line of a size can be taken for an arrow head. No size is promised from which on a shape is safe. An example: the largest that was seen to be lost is a slanted edge of 16 pixels across the corner of a view, on a picture all in black ([review](https://github.com/mkinney/pdf2sc/pull/407#issuecomment-8287599298)). That is what was measured and no limit: a larger one can be lost too. The report of each picture says that a small shape can be lost without a row, and names the picture in black.

**A second look without the colors.** A hue that was seen wrong can take an edge away, and then there is no part. What was read is looked at once more by form and width alone; the picture is not read again. A part from that has a row that says so, and its name begins with `CHECK:`. When it gives no part either, the look at the views alone follows ([360](360-one-or-several.md)), with the colors, and a part from that look names the unread ink too ([looks.rs](../../plugin/importer/src/looks.rs)).

**What can go wrong.** An edge with a loose end that an arrow points at is left out. The row in the report says how many lines went and where they are.

**Not covered.** A picture does not get the second look of a PDF by its arrows (#312): tried on the made-up pictures in color, it gave no part more, and each picture without a part took longer.

**Cost to change.** Small: no file format.
