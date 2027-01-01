# 163: What real scans have and clean drawings have not

**Status:** proposed in the pull request that adds this file; it holds when that is merged. It goes on from [163-pictures-in-rust.md](163-pictures-in-rust.md).

**Why:** ten faults of the reader of pictures were found on real scans, and listed in [a comment on #275](https://github.com/mkinney/pdf2sc/pull/275#issuecomment-8199898430). Those scans are not public. Each fault that is repaired here has a made-up sheet that shows it, and a test that fails without the repair (`reader/tests/scan_faults.rs`).

## What is accepted

- **Each height of letters is read by itself**, up to four of them. The sizes are measured by the height that most plain numbers have, not by the small print, also when that has ten times as many letters. Lines and arrows are measured by the most common height as long as the sizes are less than 1.6 times as high: a sheet with small arrow heads lost them otherwise.
- **A crowded sheet gives up a height before it is refused.** Each height takes time, and the plugin has 30 seconds. The height with the most letters goes first, never the most common one, so that no sheet is refused that was read with one height.
- **Each time that the picture is gone over counts to the limit** of [163-pictures-in-rust.md](163-pictures-in-rust.md), and not only its lines and letters. With four heights that is up to nine times: once to look at each height, once to read it, and once more for the most common one. Once over 12.5 million pixels took 0.21 seconds, about as long as 1000 pieces of lines, and counts as so many. When there is no room for that, the least common heights go before anybody looks at them. A picture that is read again as it came, because the enlarged one is too full, counts with what the first try took.
- **A first look has a limit.** It says how much larger the picture is to be made. What it takes counts to the same time when that is more than 6000 pieces of lines, about 1.3 seconds: for a shorter one no sheet is refused that could be read without it. A sheet with more than 2000 pieces of ink goes without it. When the enlarged picture is then too full, the sheet is read as it came.
- **One mark of a foot does not put a scan in feet.** A speck beside a number looks like it, and the sheet lost all its sizes for that. On a picture a third of the numbers have to have the mark. A PDF is read as before.
- **A word that is not wholly read behind a whole hole size leaves the size, with a doubt:** 2X Ø7 T?U gives Ø7, and asks.
- **A number beside ink that nobody read asks.** A digit or a tolerance can be lost there.
- **A decimal point is judged by the height of its letters**, not by a number of pixels. Where two digits have room for a point between them, the size asks: "Look whether there is a decimal point between them."
- **What is as large as a letter and was not read is named in the report with its place:** beside "62.5", or at the top left. That holds for the letters of a height that a crowded sheet gives up as well. Holes, arrows and marks of two strokes are left out. It is one row, "A size may be missing".
- **Slashes count as arrows** where two lines meet squarely. Dots are found as before (`scan/dots.rs`). A filled head may be up to twice as wide as long, when it touches a line.
- **A line that ends without any arrow counts only with a doubt of its own.** A number has to stand over its middle or in it, and the lines at both ends have to go a little past it. The edge of a part with a number beside it can look the same, so such a size always asks: "Its line has no arrows at its ends." Where another line joins the two lines at the ends, it is a row of a table and no dimension line.
- **Specks are taken out first** when many of them stand all over the sheet. What stands at the foot of a letter stays, because it can be a decimal point. On such a sheet every point asks.
- **A picture that is still too full is refused with what to do:** scan it again from a clean sheet, or cut out the views of one part with their sizes.
- **A large picture is made only so much smaller that it has 12.5 million pixels.** Before, it was halved: an A3 sheet at 300 dpi was read at 150, now at 254.
- **A level or upright line stands where the middle of its ink is**, and not on a whole row of pixels. A length that is measured from two lines was up to a pixel off before, and its error in mm was larger the coarser the picture is. What is left is in [201-assumed.md](201-assumed.md).
- **A sheet lies on its side only when whole words say so.** A sign that was not read proves nothing, and a piece of a word neither: an upright sheet of an old book was refused for such pieces. A digit breaks no word, because a letter is often read as one.
- **One sign with a doubt is handed to the second reader** ([309-letters-slice.md](309-letters-slice.md)) and not painted over. Small letters are looked for everywhere, and the round in a large 8 was read as a 9. A row that is more than twice as high, and lies around such a sign, replaces it.
- **A dashed line that goes a little past an edge is a center line**, from a fifth of the height of a capital on. A hidden wall ends at the edge.
- **Small letters that run together are left for their own height.** TIT of TITLE looks like an 8 on its side that is as high as the sizes. When a small letter stands right beside such a sign in the same row, it is a piece of that word.
- **A row has the height of the letters that are looked for.** A 50 that is read from below has its digits above each other, and looked like a low g.
- **Dashes at an edge that they cross are no word** when the only letter among them has a doubt and another sign cannot be read. They were taken out of a center line, and the line ended there.
- **The second reader is told how high the letters are that were read.** They are painted over before it looks, and by the scraps that are left a large number was taken for lines.

## What was counted

29 made-up sheets: the 20 of `tests/drawings` and nine that have the faults. Each is painted at 100, 150, 200 and 300 dpi in seven looks: clean, noise, tilted by 0.6 degrees, blurred, gray, thin lines, and black and white with specks. That is 812 pictures with 7056 sizes. Right means the kind, the value, the tolerance and the count. "Not marked" is a wrong size with no doubt but "it was read from a picture".

`cargo run --release --package pdf2sc-reader --features picture --example worn` counts it again.

| | Right | Wrong and marked | Wrong and not marked | Missed | Pictures refused |
|---|---|---|---|---|---|
| `main` at acc3963b | 4942 | 294 | 7 | 2114 | 0 |
| With this | 5873 | 209 | 0 | 1183 | 0 |

By resolution, before and after: 1110 and 1319 right at 100 dpi, 1267 and 1477 at 150, 1312 and 1541 at 200, 1253 and 1536 at 300. More of the right ones have a doubt of their own now, 2633 instead of 2208: each at a line without arrows, and each with a point among specks.

Not each picture gained: 232 have more right sizes, and 16 have fewer, 19 sizes in all. Most of those are at 100 dpi. One sheet has fewer over all its pictures, the one with two units at each line (`18-both-units`): 66 instead of 69.

**Parts.** 256 pictures of sheets with small print, 100 to 300 dpi, some without a length, were opened in SolidCraft. `main` at a3c4fa0b gave 49 right parts, each marked, and this gives these 49 and 13 more. Both give the same 8 wrong ones, each marked. The other sheets end with a question.

## What this does not say

- **The nine sheets were made for these faults**, by who wrote the repairs. It says that the faults are repaired, not how well a real scan is read. Real scans that are not public are counted apart, before this goes in.
- **The time in SolidCraft is still long.** Six made-up A3 sheets up to the limit took 14 to 34 seconds of the processor in SolidCraft's command line, on a busy computer, and 14 to 33 on `main`. That counts from its start to its end, with the sketches that it draws. None was stopped. One took 31 instead of 25: it gives 12 sizes now, and gave none. A slower computer can come to the 30 seconds that the plugin has.
- **Stronger noise is still refused as a photo.** The noise here spreads by 5 of 255 steps of gray. With 9 the reader did not find the paper.
- **Still weak:** letters that are 7 pixels high or lower (100 dpi), blurred ones, small fractions with a slash, two units at one line, and tolerances that stand apart from their number.
- **Not repaired from the list:** a round part without a diameter sign that is given as a plain length (4), parts of dates near a table that are given as sizes (6), and sizes in the box around a shaded picture or a watermark (9).
- **A height with fewer than three plain numbers is taken for something else,** such as small holes. Letters more than 1.5 times as high as those that lines are measured by can then be missing without a word, as on `main` before.
- **More doubts.** That comment says that many right numbers ask already. The repairs that keep wrong ones from being silent add to that.

## Dropped

- A second way to find dots at the ends of lines: `main` had one already.
- To take small points out as dust and ask nowhere: 95.6 became 956 with no doubt.
- To count a line without arrows as a plain size: the edge of a part looks the same.
- To allow more pixels for large sheets: the numbers of the pieces and the ink need about seven bytes for each pixel, and 128 MB would not hold them.
