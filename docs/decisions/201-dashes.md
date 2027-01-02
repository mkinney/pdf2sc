# 201: Hidden lines that the file has as single short strokes

**Status:** proposed in the pull request that adds this file.

Many programs do not write "this line is dashed" into a PDF. They write each dash as a short line of its own. To the plugin these were edges that begin and end at nothing, so such a sheet gave no part.

**The rule** ([dashes.rs](../../plugin/src/build/dashes.rs)). What is drawn with one pen (one width of line; the file does not say the colour) becomes hidden lines when all of this holds:

- the pen is narrower than another one of the sheet. The widest pen draws the edges, and a sheet with one pen says nothing;
- its strokes go on from one to the next over gaps of at most 6 points of the paper, no more than 30 degrees aslant;
- at least three dashes stand between two gaps, and 70 % of these are equally long, by a quarter more or less. The long and short strokes of a middle line are not;
- no row is long, short, long: a dash at its end more than 1.75 times as long as the usual one between its gaps. That is a middle line, also a short one at a small hole, and a pen that draws one stays as it is;
- 90 % of all that the pen draws lies in such rows. A pen that also draws dimension lines stays as it is.

Then each row becomes one line or one round, when all its places lie within 0.3 points of it. A line ends at a corner, and where three strokes meet. What is drawn twice is one line before all this. A bent row that is no round stays in its pieces, but as a hidden line.

**What can go wrong.** A thin pen that draws only a row of equal short marks, one behind the other, is taken for a hidden line. It can not become an edge that way: a hidden line that fits nothing is a question, and the finished part is compared with all lines of the drawing as before.

**Dropped.** To put dashes of the widest pen together: the edges of a small part are short lines too. To take one row out of a pen that also draws other things: what is left over would have to be explained, and no drawing that was seen needs it. Since [#581](https://github.com/mkinney/pdf2sc/issues/581) two programs do need it, and the reader takes such rows out of the pen of a PDF before this rule sees them ([strokes.rs](../../reader/src/strokes.rs)). What is left over is explained in the plainest way: when one stroke there looks like a dash and is in no row, the page stays as it is drawn, and this rule goes on as above. A line does not go on over a gap at which other lines end at two places, for so stand the floors of two holes side by side. And when a PDF gives no part with the strokes put together, it is looked at once more as it is drawn; a part that is only guessed to be one flat plate does not count then, for it would leave the hidden lines out.

**Cost to change.** Small: one file, no file format. The numbers above are constants with a name.
