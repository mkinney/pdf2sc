# Single parts from old textbooks

39 drawings of one part each, from 17 textbooks of mechanical drawing that were printed before 1931 ([#417](https://github.com/mkinney/pdf2sc/issues/417)). They are real scans: hand letters, fractions with a bar, sizes that run upward, worn print. [tests/README.md](../README.md#single-parts-from-old-textbooks) has a row for each: book, author, year, publisher, figure, page and a free copy.

Each is cut out of the page, which was painted at 300 dpi; no scan has less of its own. Nothing is repaired. Two lie on their side in the book and are turned by a quarter.

**Why they are free.** The title page or the copyright notice behind it has the year that the row gives. Works that were published before 1931 are in the public domain in the United States; other countries may differ. The names of the authors are those of the title pages.

## The lists

[truth.json](truth.json) says what stands on each and where, 422 sizes and notes, in the form of [the public drawings](../public/truth.json): `at` is the middle of the text in pixels. An agent read each twice by eye, the second time from the picture alone. Where the two differed, an enlarged picture settled it; what stays in doubt is under `open`. After the first review another agent went through all 39 once more and measured the drawn lengths. No person has checked the lists yet.

- `says`: the text as it is printed, with an inch mark only where one stands. `unit_said`: where the inch comes from.
- `fits: false`: a number that stands there and that the drawing itself contradicts. It counts as right only together with a doubt. The 17 of them, on 7 drawings, are drawn more than about 15 % longer or shorter than they say, beside the other sizes of the sheet, and by more than the width of a line. It does not matter whether the numbers add up. A part that is drawn broken does not count.
- `also`: another kind that is right too, for a diameter or a radius without a sign beside its number.
- `enough`: the sizes are enough for one part. For these 24 there are `box` and `volume` in inches, by school arithmetic from the printed numbers; two of them, the slant pocket and the calendar back, have a number that the drawing contradicts. `left_out` names what the volume does not have, such as small roundings. The others lack a size or have one that cannot be right, and a reader has to ask.

## The count

[reader/tests/old_books.rs](../../reader/tests/old_books.rs) reads each picture and prints the count: `cargo test --release --test old_books -- --nocapture`. It allows one wrong number without a mark of its own, named in the test by its drawing and its reading, and none anywhere else. When that one is repaired, the test asks to take its name out.

The first count, on 2026-12-31, with nothing tuned for these pictures. A second count on the same day, with a newer `main` and the corrected lists, gave the same:

| Sizes and notes | Right | Right, in doubt | Wrong, marked | Wrong, no mark of its own | Missed | Not there, marked |
|---|---|---|---|---|---|---|
| 422 | 0 | 5 | 50 | 1 | 366 | 7 |

- The one without a mark of its own: `6"`, a diameter of the pulley, is read as 6 degrees. Like each number from a picture it still says that it is from a picture.
- Seven of the 39 pictures are refused: three as a photo (gray paper), one as a shaded picture, and three as lying on their side, although they stand upright.
- At the first count the importer built a part from none of the 39; the other 32 come out as the sheet alone.
