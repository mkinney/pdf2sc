# 163: The plugin reads pictures itself, with a small text reader of our own

**Status:** accepted, as recorded in [pull request #275](https://github.com/mkinney/pdf2sc/pull/275#issuecomment-8205041050).

**Chosen:** the importer opens PNG, JPEG and WebP. Lines, circles, arrows and numbers are found in Rust (`reader/src/scan`), and go to the same rules and the same builder as those of a PDF. The numbers are read by a small net of our own that knows 81 signs.

**Why now:** the first person who tried the plugin has only pictures of clean drawings, and was told that they are "damaged".

## Which text reader

The one that invents least was to be taken. Compared on clean pictures: the drawings of `tests/drawings`, painted at 100, 150 and 200 dpi (155 sizes that have a value), and 21 pictures of a user that are not public (293 sizes, read by eye).

| | Made up, 100 dpi: right / wrong | 150 dpi | 200 dpi | The 21 pictures: right / wrong |
|---|---|---|---|---|
| Own net, in the plugin, since [#339](https://github.com/mkinney/pdf2sc/pull/339) | 129 / 8 | 140 / 7 | 145 / 3 | 216 / 14 |
| The same before | 126 / 8 | 139 / 7 | 145 / 3 | 193 / 11 |
| The page's reader with Tesseract, before [#287](https://github.com/mkinney/pdf2sc/pull/287) | 98 / 40 | 143 / 10 | 145 / 6 | 115 / 79 |

At 150 dpi the page reads three sizes more. It has more wrong ones at each. No wrong size of the plugin is without a doubt of its own beside "read from a picture".

The page reads clean pictures in a new way since then ([163-pictures.md](163-pictures.md)). That file counts 108 right, 62 wrong and 37 invented on the same 21 pictures, with a judge of its own; the table was not measured again. On its nine made-up pictures ([tests/shots](../../tests/README.md)) the page is ahead: it builds nine of nine parts, and the plugin six, none of the three at 100 dpi. The plugin reads 95 of their 102 sizes right and two wrong, both at 100 dpi and with a doubt: their text names its unit, so they get a value in it ([301-unit-kinds.md](301-unit-kinds.md)).

- **ocrs 0.14.0** (MIT or Apache-2.0) cannot be compared by sizes without the rest of our reader, so only its texts were: it found 226 of 322 numbers on the 21 pictures and 61 that are not there; the own net 271 and 44. On the made-up ones it found 101, 96 and 86 of 155; the own net 141, 146 and 146. It needs 745 to 903 MB of memory on a computer, and SolidCraft gives a plugin 128 MB. Its models are 12 MB, learned from pictures under CC BY-SA 4.0, and their own licence is not clear. Not taken.
- **Tesseract as a part of the plugin** was not built. What is published is made for JavaScript and needs its functions, and building it for a plugin needs a second compiler with its library. It is wrong more often too. Not taken.

## The own net

- 60 KB, in `signs.bin`. `reader/examples/signs` paints the signs and teaches it; the same command gives the same file. It was taught 79 signs first; the two square brackets were added to that net, and all else in it stayed as it was. An exam of 40 000 painted signs: 39 488 right. It was sure of 37 563, and 62 of these were wrong, mostly O for 0. Nets that were taught anew with all 81 signs did as well in the exam, and read the 21 pictures a little worse.
- It learned from 69 free fonts, all under the SIL Open Font License 1.1, from [google/fonts](https://github.com/google/fonts). Neither the fonts nor their outlines are in the repository or in the plugin: Aldrich, Arimo (upright, italic), B612, B612 Mono, Barlow (light, regular, medium, italic), Barlow Semi Condensed, Carlito, Chakra Petch, Comfortaa, Courier Prime, Cousine, DM Sans, Dosis, Electrolize, Exo 2, Fira Mono, Fira Sans (light, regular), Heebo, IBM Plex Sans, Inter, JetBrains Mono, Jura, Kanit, Karla, Lato (light, regular), M PLUS Rounded 1c, Manrope, Michroma, Nanum Gothic Coding, Noto Sans, Nunito, Open Sans, Orbitron, Overpass, Overpass Mono, Oxanium, Oxygen Mono, PT Sans, PT Serif, Play, Public Sans, Quantico, Questrial, Quicksand, Rajdhani, Roboto (upright, italic), Roboto Mono, Rubik, Saira, Sawarabi Gothic, Share Tech, Share Tech Mono, Source Sans 3, Space Grotesk, Space Mono, Teko, Tinos, Titillium Web, Varela, Varela Round, Work Sans, Zilla Slab.
- **How sure it is counts only against it.** A sign below 97 percent is a doubt with its other reading; below 50 percent nothing is read. A large piece of ink beside a number that is not explained is a doubt too, since a digit may be missing.

- **Where it says nothing, a second reader is asked** ([accepted](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8245524840), [309-letters-slice.md](309-letters-slice.md#where-it-is-used)): the crate of slice 2 reads what is left of the picture, and each number from it has a doubt. It changes no answer of this net. In SolidCraft, with 43 pages of about 12 million pixels that are not public, eight at a time: each page ended as before, and none ran out of time or memory. The longest page took 20.0 seconds without it and 23.4 with it in one run, 21.7 and 16.9 in a second one: the computer had other work, which counts for more than the second reader. The middle one of the 43 took 5.8 and 6.5 seconds. The file of the plugin grew from 10.0 to 10.9 MB.

## What is accepted, and what is not

- **Each size from a picture says "check this: it was read from a picture".** The report says it once.
- **A number is a size only at a dimension line or a leader**, as on a PDF.
- **A size in two units,** `40 [1.575in]`, is one size, the first one. When only the second one cannot be read, the first one stands with a doubt of its own, as in point 1 of [163-pictures.md](163-pictures.md). When both are read and differ, that is a doubt too. That they agree takes no doubt away here.
- **The unit has to be named or chosen.** A picture does not know how large its paper was, so the scale proves nothing. What the sheet says in words counts.
- **A sheet that lies on its side or stands on its head is refused** in one sentence. 60 on its head is a clean 09. The page asks the person which way is up; the plugin can only say it.
- **Refused in one sentence:** a photo or a shaded picture, a picture without numbers, one with too many letters, one with so many lines and letters that it would take too long, one with too many pixels, a broken one.
- **A picture with far too many lines is read, not refused** ([decided](https://github.com/mkinney/pdf2sc/issues/163#issuecomment-8220078300)). Of more than 6000 pieces the longest are followed, and what lies outside of the frame of the sheet goes first. Each size says "check this:" for it, the name of the part begins with `CHECK:`, and the report says how many pieces were left out and names each text outside of the frame.
- **A watermark is taken out before the picture is read** (`reader/src/scan/wash.rs`): wide faces in one pale grey that lie across the sheet. Thin lines of the same grey that touch it go with it, and so does a pale face of the part that is as large. The report says in one row that something was taken out.
- **Above a second, higher limit it is refused in one sentence.** The limit is the time that the picture would take, counted in pieces of lines: one piece that can be a letter counts as 12, and the limit is 54 000 (`reader/src/scan/spent.rs`). Since [163-scan-faults.md](163-scan-faults.md) a picture is gone over more than once, and each time after the first counts too: one for each 12 500 pixels. It holds only where there are clearly more than 6000 pieces of lines, and is looked at before the letters are read and again while they are.
- **Limits.** 12.5 million pixels, and 100 million for a PNG that is not interlaced, which is made smaller while it is read; known from the header before anything is unpacked. A drawing of 4000 x 3000 took 1.9 to 2.6 seconds within SolidCraft's 128 MB and 30 seconds. With the second limit, on a computer that was busy with other work: pictures of that size full of streaks, grids and dust were refused after 1.2 to 5.9 seconds, with the start of SolidCraft. Those just below the limit were read in 11 to 17 seconds, and real pages with too many lines in up to 12. A computer half as fast says the sentence after about 12 seconds of the 30; a picture just below the limit can need all of them there. Of 260 pages of PDFs that are not public, painted at 200 and 300 dpi, 48 were refused for too many lines or letters before, and 10 are now; no page that was read before is refused.
- `png`, `zune-jpeg` and `image-webp` (MIT or Apache-2.0) unpack the files. The first two are in the plugin already, for the pictures inside of PDFs.

## From lines to a part

- **What was measured.** Of the 29 made-up sheets that give a part as a PDF with the unit chosen, 16 give one as a picture of 100 dpi, 16 at 150 and 21 at 200. In SolidCraft each of these parts had the volume and the box of the one from the PDF, and the others gave no part. Of the 21 pictures of a user two give their part, each with the unit chosen and the thickness typed; sizes that are missing on them are measured from the lines, and say so.
- **A round with no size of its own.** *Status: accepted for "Build it, and mark each guess", under the maintainer's decision that [the part is built on the first drop, with every guess marked](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863).* A plain length is taken as its size only when it is surely about this round: it belongs to the view of the round, it ends at its outermost points or at its middle and one of them, and no side, middle line, hidden line, end of a slanted line or other round stands at one of its ends. The size then says "check this:", the report has a row for it, and the name of the part begins with `CHECK:`. With "Stop and tell me" nothing is taken from a length: there is no part, and the report asks for the size of the round and names the length that can be it. That decision is about a drop into SolidCraft: a design that the web page saves takes and marks the size in the same way, and whether the page has to ask first is *not decided*. In each other case the round has no size, and that goes [the way of a missing size](201-assumed.md) as before.
- **What most often stands in the way:** a letter that was not read is taken for a small view, one length or round is not found, or the part is of a kind that the builder does not make.
- **Hidden walls and center lines** are told by where they end: a wall goes from edge to edge, a center line past the edges. A wall that begins at an edge and stops one gap before the next one reaches it, unless its floor is drawn there. Where other lines cross one wall of a hole and its dashes are lost, the other wall shows that it goes on.
- **Sharp or round.** A corner of wide lines that is sharp in the drawing is a little round in the picture. It is taken as sharp when there is ink where its two sides cross. A true round of a size close to the width of the line can become a sharp corner by that: a round of 0.7 mm at 100 dpi sometimes did, one of 1 mm did not. The row of the report about pictures says so to the person.

## Beside the page's JavaScript

The lines, circles, arrows and letters of `web/page/scan*.js` are ported here, and the page still has its own. [#167](https://github.com/mkinney/pdf2sc/issues/167) moves the page to the Rust rules; the page's reader of pictures goes then. It stays until the Rust one also has what it lacks: the three pictures of `tests/shots` at 100 dpi, a sheet that is folded, askew or photographed, the question which way is up, and tolerance frames.

## Dropped

- To take a picture inside of a PDF as a drawing. The report says to save the page as a picture.
- To guess the size of the paper from the number of pixels.
