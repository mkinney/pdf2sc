# Slice 2: which letter or sign is it, where the file does not name it?

Board: [#309](https://github.com/mkinney/pdf2sc/issues/309). Decision (in part proposed): [309-letters-slice.md](../../docs/decisions/309-letters-slice.md). The split into slices: [301-slices.md](../../docs/decisions/301-slices.md).

One reader in Rust for letters, digits and signs that come as strokes of a pen, as filled shapes or as pixels of a picture. No dependency but the crate `sheet`, no network, no system library. **Its first user is the picture reader** (`reader/src/scan/second.rs`): on a scan or a picture this crate reads the rows where that reader says nothing, and each number from it has a doubt ([the counts](#beside-the-picture-reader-on-the-same-pictures)). What a PDF draws or names is read without this crate; filled letters of a PDF are read by the net of the picture reader ([below](#filled-letters-of-a-pdf)). What is still to do stands at the end.

**The network of this crate was made on Linux x86-64**, and only there do its bytes come out again ([how](#the-numbers-of-the-network-how-they-are-made-again)).

## What goes in and what comes out

In: `Page` (`src/ink.rs`): the strokes with their pen, the filled outlines, the pictures as grey pixels, the texts that the file names (each with the box of its capitals), and the height of a capital where the one who asks knows it. Points are counted from the top left, y goes down. A page with too much on it or with broken numbers is refused with `Refusal`, never read halfway.

Out: `Reader::read` gives one `Claim<Text, Doubt>` for each text, with the degrees by which it is turned. A text that the file names goes through as it came. A text that was read has its letters, for each sign what else it can be (`alts`), the other readings of the whole text (`others`), and what is open about it: a narrow choice, as each claim of `sheet` can have it, and the doubts of `src/doubt.rs`: `Unknown`, `Bare`, `Turned`, `Coarse`, `Point`, `Framed`, `Crossed`, `Beside`, `Joined`, `Fraction`, `AtBar`. A sign that could not be read stands as `�`. A text is sure only when its margin is not narrow and it has no doubt.

## How it reads

1. `pieces.rs`, `blobs.rs`, `heads.rs`: ink that hangs together is a piece. What is larger than a letter can be is a line of the drawing. A filled triangle on a line is the head of an arrow.
2. `rows.rs`, `draft.rs`: pieces of like height beside each other are a row, level, on its side or aslant. Small marks go to the row at which they stand. Pieces above each other are one sign; a ring or box around a sign is set apart. `row.rs`: where most signs of the row are sure, its marks stay. Where they are not, each mark is judged by itself: a point, dash or colon that stands where such a sign stands stays in its row, and the others are read apart ([#515](https://github.com/mkinney/pdf2sc/issues/515)). A number beside which such a mark was handed on apart, or put to another row, has the doubt `Point`. 
3. `look.rs`, `paint.rs`, `frame.rs`: each sign becomes a picture of 24 × 24 places and five numbers that say how high and wide it is and where it stands in its row. From here on the three kinds of ink are the same.
4. `judge.rs`, `net.rs`, `kept.rs`: two witnesses. A small network (165,664 bytes) and 3,994 kept examples with a distance map (323,522 bytes). A sign is sure only when both name it.
5. `settle.rs`, `line.rs`: the row decides what a shape cannot: 0/O/o, 1/I/l, a large or a small letter, where a word ends. A zero that stands only among letters which look the same large and small (`0Z`) stays unsure. `decimal.rs`, `rings.rs`, `form.rs`, `alike.rs`: a digit that comes out of a letter, or a letter out of a digit, needs a second witness ([below](#letters-and-digits-that-look-alike)). `stroke.rs`: a stroke as high as a capital that leans as its row does is a 1 or an I and no slash, tick or dash.
   `fraction.rs`, `apart.rs`, `flat.rs`, `stacked.rs`: a flat stroke with one or two digits close above and below it is a fraction with a level bar, level or on its side. In its row it stands as one sign, so `1 3/4` and `3/8 DRILL` are one text. Above and below the bar stand digits only: that chooses the digit (a slanted stroke is a 1, a `g` a 9) and makes none sure but the 1. Two strokes high behind it are its inch sign. A fraction that no rule has (halves to 64ths, the top odd and smaller than the bottom) gets the doubt `Fraction`. Three letters of a word look the same from the side (`TIT` of `TITLE`): the letter that follows on the same two lines tells them apart. Where a line of the drawing runs through the place, one of the digits has to be seen as a digit without that rule: what is left of a hole and its centre lines has the form too.
6. `read.rs`, `turn.rs`, `alone.rs`, `claim.rs`: a row that does not read is tried from its other end, and one sign alone stays as it reads upright, with the other reading beside it; what stands alone is judged by the whole page; `joined.rs`: a sign that is wider than its like can be two, and two texts can be one number; each doubt is put into the claim.
7. `whole_page.rs`, `both.rs`, `same_ink.rs`: a page is read two ways, without any rule of fractions and with them, and only a text that has a fraction is taken from the second one ([FRACTIONS.md](FRACTIONS.md): when a fraction counts, what gives it a doubt, and the counts).

## The numbers of the network: how they are made again

Only made-up letters: the ten open fonts of `tests/charts`, and the strokes of `tests/signs`, `tests/charts` and `tests/sheets`. No drawing of a person. All ten fonts are under the SIL Open Font License 1.1, each with its licence beside it, and [FONTS.md](../../tests/charts/FONTS.md) has their sources: Old Standard, Arimo, Questrial, Pathway Gothic One, Cousine, Courier Prime, Stardos Stencil, Routed Gothic, Architects Daughter and Reenie Beanie (the last two look like lettering by hand).

**The shapes are those of the tests as they were at commit `cd47cfaf` (#326).** #329 added signs to `tests/signs` after that. The folders of today give other shapes (14,010 in place of 11,074, SHA-256 begins 5151a7f6) and would give another network. From the root of the repository:

    git worktree add --detach OLD cd47cfaf
    python3 -I slices/02-letters/tests/shapes.py --signs OLD/tests/signs --charts OLD/tests/charts --sheets OLD/tests/sheets
    cargo run --release -p pdf2sc-letters --example teach -- target/letters/shapes.pack FOLDER --seed 1 --steps 40000

The second line writes `target/letters/shapes.pack` (SHA-256 begins 88723f49). The third runs on the processor for some minutes and writes two files into FOLDER, which are those of `src/`:

| file | what it is | bytes | SHA-256 begins |
|---|---|---|---|
| `letters.bin` | the network, about 41,000 numbers of four bytes | 165,664 | 0db8bdf2 |
| `examples.bin` | the 3,994 kept examples | 323,522 | 13c77796 |

**On Linux x86-64 both files come out byte for byte:** first recorded in [#309](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8208957998), and checked again on 2026-12-30 with Rust 1.100.1. On an ARM Mac the examples are the same and the network is another one of nearly the same quality (it begins 3cef9a08): the bytes depend on the kind of processor, or on the compiler and the mathematics library that come with it. No CI job makes the network again.

On 20,000 made-up letters that the teaching did not see, the network alone is wrong for 211; of the 18,578 that it calls sure from 0.98 on, 26 are wrong. That is why it is never the only witness.

`examples/teach` is the program of the first round, as it was in commit 3f25a160.

### The teaching that was tried and not taken

`examples/teach_tried` is the teaching of the second round, kept as it was run; it shares the steps of the learning (`teach/learn.rs`) with `examples/teach`. It added our own lettering by hand (`teach_tried/pen.rs`: skeletons of upright and slanted lettering, an open 4, a 1 of one stroke, a 7 with a bar, written by a pen that wobbles and changes its size, lean and width), a point or comma that hangs on a digit, a line beside or through a digit (`teach_tried/make.rs`), and wear (`teach_tried/wear.rs`: uneven light, faint and broken strokes, thick strokes, fax dots, blocks). It was run with seed 1, twice: 30,000 steps, then with milder wear 60,000 steps. Its numbers were **worse on what we can measure and were not taken** (counted on the sheets and signs of 2026-12-29):

| with 60,000 steps | the numbers of `src/` | the teaching that was tried |
|---|---|---|
| made-up sheets: texts right | 3,502 | 3,384 |
| made-up sheets: WRONG without a mark | 2 | 7 |
| texts by hand: right | 1,506 | 1,420 |
| worn sheets, paper grain: right | 985 | 925 |
| worn sheets, uneven light: right | 1,046 | 996 |
| the doors: right | 569 | 581 |

On worn sheets fewer were right for each kind that was run; only the doors gained. Not solved: why more kinds of hand make the hands of `tests/sheets` worse; our guess is that the network is too small for both, and that is not tried. Its `examples.bin` has 326,681 bytes. Never name `src` as its folder.

## The trial that chose the way

The signs of `tests/signs` as they were on 2026-12-29 (1,581 cases with our two doors for strokes and filled letters), with the same pieces and rows:

| Way | right | marked | none | WRONG without a mark |
|---|---|---|---|---|
| ink in zones against kept examples | 109 | 1,463 | 8 | 1 |
| distance map against kept examples | 104 | 1,469 | 8 | 0 |
| the network alone | 592 | 893 | 93 | 3 |
| **the network and the distance map** | **581** | **906** | **94** | **0** |

The examples alone are nearly never sure. The network alone is right most often and wrong in silence three times. Both together lose 11 right answers and no wrong one is left. The zones stay in the code for this trial only (`--way zones`).

**Today `tests/signs` has more signs: 1,916 cases, 701 right, 1,129 unsure, 86 none, 0 WRONG.** Since [#486](https://github.com/mkinney/pdf2sc/issues/486) a letter alone that can be the large or the small one, and a D alone, are not sure: that took "sure" from 22. Right by door (font / by hand): letters 85 of 216 / 264 of 610; words 3 of 18 / 24 of 52; symbol 0 of 20 / 12 of 77; strokes 14 of 81 / 18 of 97; beside 32 of 111 / 30 of 132; filled 9 of 37; our door letters-strokes 9 of 21 / 162 of 341; letters-filled 39 of 103.

What main does on the six doors that it has (1,451 cases, `known.json` of `tests/signs`): 737 right, 472 unsure, 141 none, **101 WRONG**. This slice has 504 right there and 0 WRONG: fewer right, and none wrong in silence. The doors `symbol` and `strokes` ask main only whether a sign is one of the 14 characteristics; here a sign that is none of them is judged as a sign.

One of the new signs showed a fault: `OZ` by hand was read as a sure `0Z`, at two doors. A zero among such letters is not sure now, and an O is a candidate. No other answer changed by it.

## The made-up sheets, with the true input

`tests/sheets` with 13 parts and 3 seeds: 39 sheets for each of seven styles, 9,502 label texts. The input is what the labels say that slice 1 hands on (`tests/truepage.py`). Counted on 2026-12-30, this slice again on 2027-01-01:

| | right | right, marked | asked | wrong, marked | WRONG without a mark | texts |
|---|---|---|---|---|---|---|
| main today (screenshots not measured) | 4,910 | 0 | 2,170 | 0 | **1,063** | 8,143 |
| this slice before the rules for a stroke and a letter alone | 3,789 read + 3,014 named = **6,803** | 1,035 | 1,498 | 165 | **1** | 9,502 |
| with these rules (#486, #487, #488) | 3,762 read + 3,014 named = **6,776** | 1,071 | 1,491 | 163 | **1** | 9,502 |
| **this slice**, also with those for a line through a number (#530) | 3,744 read + 3,014 named = **6,758** | 1,086 | 1,495 | 162 | **1** | 9,502 |

The row of main counts only a mark at the text itself. For 929 of its 1,063 it hands on nothing, most of them letters that are drawn as lines; whether the importer says so for the whole sheet is not in this count. Main reads the style `hand` from the names in the file (1,348 right); here its letters are read by their shape.

By style (right / right, marked / asked / wrong, marked / WRONG): hand, by hand 820 / 274 / 220 / 33 / 1; lines, by hand 223 / 82 / 145 / 26 / 0 and 186 named; lines, plain 389 / 65 / 2 / 5 / 0 and 214 named; no-table, by hand 332 / 68 / 44 / 10 / 0; no-table, plain 756 / 131 / 7 / 11 / 0; scan, by hand 134 / 53 / 177 / 8 / 0; scan, plain 456 / 164 / 343 / 24 / 0; screenshot, by hand 127 / 53 / 175 / 17 / 0; screenshot, plain 390 / 187 / 382 / 28 / 0; strokes 60 / 5 / 0 / 0 / 0 and 1,314 named; tidy 57 / 4 / 0 / 0 / 0 and 1,300 named.

**The one that is left, and is not solved:** `STEPPED PIN` by hand, where I and N touch and are read as one sure N. It is 1.13 times as wide as an N of that hand, and hands vary by as much: a bound of 1.12 takes "sure" from 176 right texts and still does not find it. It needs signs that touch in the teaching; the teaching that has them was tried and not taken (above). It stands by name in [known.txt](tests/known.txt).

`2.125` in a screenshot, where the point hangs on the 2, has a mark now: that 2 is 1.3 times as wide as the others of its sheet (`Joined`, from 1.25 on; it takes "sure" from 3 right texts). The judge found one more when it began to tell `3 4` from `34` (a blank between two digits counts now): a 34 that came out as two sure texts. Two texts of digits with less room between them than between two words are marked.

How the rounds of the work compare was counted on the 36 sheets for each style that there were on 2026-12-29 (8,741 texts): first round 6,320 right and 18 wrong without a mark, second round 6,298 and 2. A few fewer are right, because a text that a line touches or crosses has a mark now, also where it was read right.

### Lettering by hand, counted apart

Texts of the sheets whose letters are by hand (3,208; the 186 of them that the PDF names are left out of "right"): **1,636** right, 1 wrong without a mark (above). In the doors, signs by a hand: 510 right, 733 unsure, 66 none, 0 wrong of 1,309. The second round did not make lettering by hand better: what it built for it is in the teaching that was not taken. Fractions with a slanted or level bar and degree signs are not in the made-up sheets, so nothing is measured for them.

**Real lettering by hand** is measured since [#477](https://github.com/mkinney/pdf2sc/issues/477), on 2,511 signs and 1,484 pairs, fractions, words, rows, numbers and sizes cut out of the public plates of 16 books, six of them for the test only. Of the signs 479 are right, 1,347 right with a mark, 328 wrong with a mark, **10 WRONG without a mark**, and for 347 nothing is read. Of 285 whole sizes 133 are right (41 before a fraction with a level bar was put together, #491), and of 243 words 69. [tests/hand/README.md](tests/hand/README.md) has the tables, and what they do not say.

### Our own values in the patterns of real sheets

Since [#529](https://github.com/mkinney/pdf2sc/issues/529) 374 patterns of real sheets are filled with values of our own and drawn in 27 fonts, in each size and quality, with what sheets do to a number, and turned. Of 1,521 values with one trouble each 666 are right, 356 right with a mark, 73 right in pieces, 381 wrong with a mark, **25 WRONG without a mark** at the part that is wrong, and for 20 nothing is read. [tests/own/README.md](tests/own/README.md) has what they show. They are tests: teaching takes other seeds.

### The signs of a size, one by one

A number is worth more than a word. For each text that is a size, the judge counts its signs apart (texts that the PDF names are left out):

| sign | plain: right | right, marked | marked | WRONG | all | by hand: right | right, marked | marked | WRONG | all |
|---|---|---|---|---|---|---|---|---|---|---|
| digits | 3,133 | 1,244 | 122 | 0 | 4,499 | 2,519 | 1,093 | 184 | 0 | 3,796 |
| points | 398 | 125 | 20 | 0 | 543 | 281 | 153 | 26 | 0 | 460 |
| diameter signs | 252 | 58 | 3 | 0 | 313 | 90 | 116 | 5 | 0 | 211 |
| plus-minus signs | 63 | 5 | 2 | 0 | 70 | 41 | 4 | 5 | 0 | 50 |
| fraction bars, degree signs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

In a number with a point a ring is a zero and a bar is a one, whatever the shape said (`decimal.rs`): no word is written so. Behind a letter that stands before no size (`NO.10`) that holds only behind the point. A dash behind the last digit of a row is never sure, and in a picture a dash before the first digit is not sure either: it can be what is left of a dimension line, and a minus is worth too much to guess it.

### Letters and digits that look alike

O and 0, I or l and 1 are the same ink in many hands; S and 5, B and 8, Z and 2, G and 6 are near to it. A digit that comes out of a letter, or a letter out of a digit, is sure only with a second witness:

- **a ring or a bar:** a plain digit beside it, a letter on both sides (`BOLT`), a short word of drawings (`NO`, `TO`, `IN`), or the form of a size: Ø, R, SR, CR, M or a count with its X before it, or what is written behind a size (`10MM`, `10THRU`). One letter beside it is none: `R10`, `REV0` and `NOTE1` are written so (`rings.rs`, `form.rs`);
- **a ring before a point behind another letter** (`NO.10`, `D0.10`): an O only where the word and the shape say so, else not sure (`decimal.rs`);
- **S, B, Z, G among digits, and 5, 8, 2, 6 among letters:** not sure, with the other one as a candidate. The class of a thread (`2B`) and the number of a drawing (`B1299`) vouch for the letter (`alike.rs`);
- **two equal signs with a dash between them** (`8-8`, `1-1`): the name of a section as likely as a number, not sure;
- **one stroke that the shape alone takes for a slash, a tick or a dash:** as high as a capital and within 10 degrees of the slant of its row it is a 1 or an I, and its neighbours say which; `1"` and `1R.` are sizes. Between two digits a slash stays (`1/2`), and so does one that leans more than its row (`N/A`). It is never sure. Alone it is a 1 with I and the slash beside it, only where the one who asks knows the height of a capital (`stroke.rs`);
- **D, O and 0:** a D between digits is a 0, a ring in a word of drawings (`DIA`, `DRILL`) a D, both with a mark. Alone each has the other reading and a mark (`alike.rs`);
- **S and s, C and c, V, W, X, Z, U alone:** the height says which, where that of a capital is known; else, and for P, K and Y always, not sure (`settle.rs`);
- **a 1 closer than a tenth of a capital to a 3:** it can be the B of a stencil, not sure (`claim.rs`).

`tests/alike.py` draws 79 such words in each open font, each face of single strokes and four times by a hand:

| 1,728 words | right | right, marked | marked | WRONG without a mark |
|---|---|---|---|---|
| before these rules | 691 | 373 | 533 | **131** |
| with them | 654 | 743 | 331 | **0** |
| with the rule for one stroke (`stroke.rs`) | 652 | 780 | 296 | **0** |

### Fonts that the teaching never saw

The doors (1,916 signs), by where the letters are from:

| letters | right | unsure | none | WRONG | all |
|---|---|---|---|---|---|
| a font that the teaching never saw (9 fonts) | 70 | 124 | 12 | 0 | 206 |
| a font that the teaching has (4 fonts) | 50 | 90 | 7 | 0 | 147 |
| a hand | 510 | 733 | 66 | 0 | 1,309 |
| our own strokes | 71 | 182 | 1 | 0 | 254 |
| all | 701 | 1,129 | 86 | 0 | 1,916 |

A font that was never seen is read as often as one that was taught (34 % each), and never wrong in silence.

## Text that hangs together with a line

In a picture, ink that is much longer than a letter is high goes through three steps before it is cut into pieces (`lines`, `arcs`, `mend`). Straight lines are found as runs of ink along the pixel lines of each slope, with one pixel of play to each side; a stroke that stands at a line and goes on beside it is kept. Arcs are circles through three pixels of the ink that many other pixels lie on, fitted by least squares. What was taken between two pieces of ink that stayed is put back, so that a 4 keeps its bar where a line ran through it. In a vector page a straight stroke that is more than three capitals long is a line of the drawing and is not joined with the signs that it crosses (`through`). What is left of a line at the end of a row is no sign of it (`stubs`). A row with ink that was cut, with ink taken out of its box, or with a line through it gets the mark `Crossed`; a row of three signs or more that was cut and cannot be read is handed on with that mark, not dropped.

### A line through a number

Since [#530](https://github.com/mkinney/pdf2sc/issues/530) a line that is hardly longer than its digit is told from a stem too (`short`, and `short_ink` in pictures): it goes on past the signs at both ends, and is 1.5 times as long as they are high. The stroke of a Ø, the bar of a fraction, a `1`, an `l`, a `|` and a sign alone on a line stay. A bar on which a comma hangs is such a line, and so is one beside which two digits hang together; the second one stays where a fraction is found at it ([FRACTIONS.md](FRACTIONS.md)). A digit that lost a side to a line along it is looked at once more with the ink of that line (`hidden`). A torn sign at the end of a row that is as high as a digit and stands where one does is no stub: `10` was read as `0`.

And a number beside which something can be lost has a mark: beside a text or a piece that a line crossed, at a line that runs across the end of its row, before a text that begins with a point, and beside what is left of a digit that could not be read.

`tests/own/crossed.py` draws each value clean and with five kinds of line. Of 1,000 values 627 are right when they are clean. So many of these stay right with the line, and so many of all 1,000 are wrong without a mark that are not so when clean:

| a line | right before | right now | WRONG before | WRONG now |
|---|---|---|---|---|
| thin, past the text on both sides | 85 % | **91 %** | 11 | 3 |
| hardly longer than the digit | 4 % | **78 %** | 87 | 1 |
| thick, three times as wide | 55 % | **65 %** | 15 | 5 |
| aslant | 81 % | **86 %** | 4 | 1 |
| along the row | 69 % | **85 %** | 0 | 0 |

Counted again together with the rules for one stroke (#487): 636 are right when they are clean; of these 91, 78, 66, 87 and 86 % stay right, and 3, 2, 5, 2 and 0 are WRONG, in the order of the table.

On whole sheets, six rounds of `damage.py`, the texts that the file does not name and that got a line: of 339 drawn ones 299 were right with a mark and 317 are, of 164 in pictures 45 and 69. In pictures 4 were lost without a word; none is now. Its price is in the tables here: 18 of 3,789 texts that were right and sure have a mark now or are asked, and 123 more scraps of the 273 whole sheets are handed on as `�`.

**Not solved:** a thick line on the side of a digit covers what tells a 6 from a 5; there the mark is the answer. And the 10 that are left in the table: most are values that are read wrong when they are clean too, with a mark, and lose it where the line changes how the row is cut.

## Input that is damaged on purpose

`tests/damage.py` damages one label text of each sheet: a letter of another size, a stroke missing, a line through the text; in pictures a blot, a line, or half a letter erased. Of the 960 damaged texts (703 of them named, where the damage does not reach the letters) 54 are right, 89 right with a mark, 74 asked, 36 wrong with a mark and **4 WRONG without a mark**. On the sheets of 2026-12-29 (860 texts) the first round had 49, the second 10.

**What is left of a sign** that was erased by half is handed on as `�` now, from a quarter of the usual height on, where no line of the drawing touches it and it is no dash (`alone.rs`). That gave 6 texts their mark and took none from a right one. Its price: 410 more scraps of the 273 whole sheets are handed on with a mark where no text stands, 353 of them on the 78 sheets that are pictures, four or five on each. The tables above do not count them.

**The 4 that are left, and are not solved** (by name in [known.txt](tests/known.txt)): 3 where a stroke is missing and what is left is another text that is whole (`14` without its 1, `1.250` without its 1, a `44` whose first 4 is a clean 1): nothing on the page says that ink is gone. A mark for each number that could have lost a digit would be a mark for nearly all. 1 `2X` with a letter of another size that is read as `2x`: many drawings write the count with a small x beside capitals, and no made-up sheet does, so what a mark would cost is not measured. The number is right.

## Paper that was used

`examples/wear.rs` wears the pictures of a made-up sheet as a real sheet is worn, with the truth of the sheet unchanged; `tests/run.py sheets --worn KIND` judges the reader on it. The styles `scan` and `screenshot`, 2,718 texts for each kind; WRONG without a mark has texts and invented ones together:

| wear | right | right, marked | asked | wrong, marked | WRONG without a mark |
|---|---|---|---|---|---|
| as made | 1,120 | 440 | 1,080 | 78 | **0** |
| paper grain and fibres | 1,078 | 423 | 1,111 | 102 | **4** |
| uneven light and a shadow | 1,126 | 442 | 1,066 | 84 | **0** |
| half of the sheet in faint ink | 908 | 423 | 1,240 | 131 | **16** |
| thin strokes with gaps | 655 | 391 | 1,413 | 240 | **22** |
| thick strokes that run together | 283 | 215 | 2,027 | 161 | **37** |
| blueprint, light on dark | 1,097 | 426 | 1,103 | 88 | **4** |
| fax: black and white, ragged, dots | 625 | 479 | 1,478 | 123 | **13** |
| JPEG blocks | 432 | 277 | 1,850 | 146 | **14** |
| 100 pixels to the inch | 416 | 408 | 1,773 | 107 | **16** |
| 300 pixels to the inch | 1,052 | 312 | 1,242 | 110 | **2** |
| 600 pixels to the inch | 771 | 206 | 1,655 | 84 | **2** |

Grain and blueprint have more than before the rules for signs that look alike (3 and 3). The texts that came in were lost before too: the judge gave them the wrong reading `I OF I` that stood in their field, and that one is right now.

On the sheets of 2026-12-29 the first round had 672 with uneven light, 609 with faint ink and 106 with thick strokes ([the counts of both rounds](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8207990910)).

What does it (`paper.rs`, `blobs.rs`): the level of the paper is measured in fields and the light is evened before ink is told from paper; the bound between ink and paper lies below the grain of the paper (its most common grey less 3.5 times its spread); a sheet with a dark ground and a light tail is a blueprint and is turned; a second, lighter ink is taken where its pixels hang together and lie away from the dark ink; each sign is seen with the depth of its own ink.

**Not solved, and wrong without a mark on worn sheets** (looked at on the sheets of 2026-12-29). Most of them are texts that are lost whole, mostly short numbers, with nothing handed on at their place: in faint ink where the ink comes near the grain of the paper, with broken strokes where the pieces are as small as specks, with thick strokes, JPEG blocks and 100 pixels to the inch where a text runs together into one blot that is taken for a part of the drawing. The others: a number that lost its point (`2.000` read as `2000`, in faint ink, JPEG blocks and at 100 pixels to the inch), a speck read as a point (`16.`, `.15`), a first digit lost (`15` read as `5`), what is left of a line read as a dash before a letter (`-R14`), a list number lost before its note, and with thick strokes five numbers that stand nowhere (`15`, `11`, `17`) made from lines of the drawing. Only two kinds are at 0: **the aim of 0 is not reached.** No CI job counts the worn sheets.

## Beside the picture reader, on the same pictures

`tests/compare.py` gives the same grey pixels to the picture reader of `reader/src/scan` and to this crate, and counts the numbers (texts with a digit) of both against the truth. Counted on 2026-12-30. "Private" are 42 pages of PDFs that are not public, painted at 100 and 200 pixels to the inch, with the texts that the PDF names as the truth: counts only. "Real" are the ten public scans of `tests/old-us-sheets`. The 54 real scans with labels of [#163](https://github.com/mkinney/pdf2sc/issues/163) were not at hand, so nothing is said about them here.

Each cell: right / right, marked / wrong, marked / **WRONG without a mark** / missed or refused. "Marked" says that a doubt lies in the box of the text. It does not say that a person reads "Check this" there: a number that finds no line becomes no size, and can only stand in the list of texts that nothing was made from.

| pictures | the picture reader alone | this crate alone | **the picture reader, and this crate where it says nothing** |
|---|---|---|---|
| clean, 100 | 215 / 24 / 0 / **0** / 1 | 93 / 101 / 33 / **3** / 10 | 215 / 24 / 0 / **0** / 1 |
| clean, 150 | 221 / 8 / 1 / **0** / 10 | 134 / 105 / 0 / **0** / 1 | 221 / 18 / 1 / **0** / 0 |
| clean, 200 | 210 / 19 / 0 / **0** / 11 | 141 / 98 / 0 / **0** / 1 | 210 / 30 / 0 / **0** / 0 |
| letters of single strokes, 100 to 200 | 338 / 195 / 24 / **1** / 72 | 258 / 295 / 37 / **1** / 39 | 338 / 218 / 24 / **1** / 49 |
| by hand, 100 to 200 | 322 / 208 / 25 / **1** / 89 | 286 / 237 / 38 / **0** / 84 | 322 / 216 / 25 / **1** / 81 |
| screenshot | 152 / 34 / 0 / **0** / 23 | 106 / 79 / 9 / **0** / 15 | 152 / 40 / 0 / **0** / 17 |
| scan | 65 / 7 / 5 / **0** / 132 | 130 / 73 / 3 / **0** / 3 | 65 / 13 / 5 / **0** / 126 |
| old scan and blueprint | 0 / 0 / 5 / **0** / 313 | 11 / 84 / 83 / **0** / 140 | 0 / 1 / 9 / **0** / 308 |
| private, 100 | 682 / 402 / 121 / **4** / 597 | 394 / 585 / 546 / **12** / 269 | 682 / 538 / 187 / **4** / 395 |
| private, 200 | 906 / 425 / 100 / **8** / 367 | 575 / 772 / 299 / **6** / 154 | 906 / 606 / 120 / **8** / 166 |
| real | 29 / 37 / 110 / **3** / 182 | 5 / 20 / 129 / **0** / 207 | 29 / 37 / 110 / **3** / 182 |

- **Alone this crate is not better.** At 100 pixels to the inch it loses the decimal point of 331 private numbers, 10 of them without a mark (the picture reader: 7, none without). So it never replaces an answer.
- **Where the picture reader says nothing it is worth much:** of the 357 private numbers that were missed at 200 pixels to the inch it has 249 right and 37 wrong, each with a mark. Of those it reads now, the ones that lost their point (47 more at 100 and 11 more at 200) have a mark too.
- **From texts to sizes the gain is small:** on these sets (without the real scans) 1,045 of 2,267 sizes were right, with or without a mark, and 1,066 are now; wrong with a mark 98 and 99, wrong without one 6 and 6. A number is a size only at a dimension line, and of the 221 private sizes that are still lost at 200 pixels to the inch 185 have their number read already.
- **Nothing goes out of the drawing** for a number from this crate. `--drawn` counts the holes and lines that are left; the set `beside` has a small hole and an edge that stand beside a number like its last sign. On its 39 pictures 189 of 198 holes and 1,796 of 1,797 lines are found without this crate and with it. When the ink of a row was still taken for letters, it was 169 and 1,776. On the other made-up pictures (`clean`, `lines`, `hand`, `screenshot`, `scan`) the holes and lines were the same in all three cases, so only `beside` shows this loss. `--parts` counts the whole parts that SolidCraft builds.
- **Counted again after #380** (heads that find each other, watermarks), on 247 made-up pictures, the sets above and `watermark`, `wide-heads` and `worn-heads`: 1,201 of 1,995 sizes are right without this crate, with or without a mark, and 1,237 with it. None that was right is lost: a number from here finds its line only when the others have theirs (but not in a row from a zero edge, where all are tied together). Wrong with a mark 22 and 23, wrong without one 1 and 1. The private pages were not counted again.
- Time, both readers on one core: the private pages take about twice as long as the picture reader alone. A picture that needs a third of the time of the plugin without this crate does not get it (`Load::leaves_time`).

## From a real file

`examples/read_file.rs FILE [PAGE]` opens one PDF, PNG or JPEG and prints one line of JSON: for each text its letters, its `place` on the page of the file (points from the top left corner, `[left, top, right, bottom]`), its `height`, its `angle` (degrees against the clock), whether it is `sure`, its `doubts`, and what else it can be (`signs`: another sign at one place; `texts`: another whole text). The page comes with its size in points, how many pixels go on an inch and whether the file says so (a picture that does not say it is taken as 200), and how the picture was turned before it was read.

- A page of a PDF is painted at 300 pixels to the inch (fewer when the page is very large) and read as a picture. The letters that the PDF names are not used here: that is what slice 1 hands on, and the adapter from `reader::Page` is still to be written.
- A picture that lies askew by up to 8 degrees is set level first (`file/upright.rs`: the slope at which the ink, summed along rows and columns, has the sharpest peaks). A sheet on its side or on its head is found from what was read: when most letters of the rows that read stand another way, the picture is turned by quarters and read again. The places and angles in the answer are those of the file as it came.
- Limits: a file of at most 64 MB, a picture with sides of at most 20,000 pixels, at most 40 million pixels kept (a larger picture is made smaller), and 120 seconds (`--seconds`), after which the answer is a refusal with its reason.
- An A3 page at 300 pixels to the inch (17 million pixels) takes 0.9 to 1.5 seconds on one core of a desktop processor with the painting of the PDF, and 115 MB at its peak; 2 to 3 seconds when it has to be turned and read again.
- The three crates that open the files (hayro, png, zune-jpeg) are dependencies of this example only (`[dev-dependencies]`): the library keeps `sheet` as its one dependency.

**The private real files, counts only** (181 files, none refused; what is right is not known, as nobody wrote down what stands on them, and they were never used for the teaching):

| kind of file | files | texts | sure | marked |
|---|---|---|---|---|
| PDF, drawn with lines and letters | 102 | 8,235 | 1,987 | 6,248 |
| PDF with a large picture and letters | 58 | 4,816 | 1,133 | 3,683 |
| pictures (PNG, JPEG) | 21 | 568 | 74 | 494 |

About one text in four is sure in a PDF and one in eight in a picture; the rest goes on with its mark and what it can be. In the pictures of one folder the sure texts rose from 32 to 60 with the paper rules of this round. No page was found by our rough rule to be a scan without letters in the file. Lettering by hand on these private sheets cannot be counted apart without labels, and is not; on public plates it is (above).

Tried with made-up sheets turned by one, two and three quarters and askew by 1.3, 2.5 and 4 degrees (`--try QUARTERS DEGREES` turns the picture first): each was set upright, and the places agree with those of the sheet that stands upright.

## The catalogue: what real sheets use, each shape labelled once

Where a PDF draws its letters as outlines, the same letter of the same font is drawn by the same lines each time. `examples/catalogue` ([#493](https://github.com/mkinney/pdf2sc/issues/493)) takes such PDFs and writes each different shape once: how often, on how many sheets, filled or by strokes, how high; each different row of shapes with what this slice reads there; and pictures of the shapes in a grid. First shapes with the same drawing commands are one (place, size and turn taken out), then those that differ by a small tolerance, each held against the first of its kind only. A person labels each shape from the grids, a second one does it without seeing the first list, and `tests/catalogue.py` makes the table of what the sheets use and what the reader makes of it. Where the two lists disagree there is no label. Two equal labels are no proof: where a sure reading differs from the label, a third person looks at the place on the sheet before it counts as a fault of the reader. That look found an N under the label H: the tool had taken the H and the N of one font for one shape, as it compared only their corners. It compares the whole sides now, and the N has a label of its own.

On 300 private sheets: 1,310 shapes, and 99.4 % of the 28,685 places of signs have a label ([the table](https://github.com/mkinney/pdf2sc/issues/493#issuecomment-8274588231) and what was corrected in it since, in the comments below it; counts only). Both who labelled these were agents, each looking at the pictures, the second without the list of the first. Without a mark 1 of these signs is read as another sign (an α as a) and none is left out. What the reader makes up is counted apart:

| made up, on the 300 sheets | with a mark | without a mark |
|---|---|---|
| a sign that does not stand there, in a row where each shape is a sign with a label | 1,814 (1,694 of them in rows with Chinese characters) | 0 |
| the same in a row with a shape that is no writing or has no label: the sign can belong to that shape | 379 | 6, on 4 sheets |
| two numbers made one over a gap (`4   0` as `40`), of 58 such gaps | 0 | 0 |
| one number made two (`40` as `4 0`, `0.8` as `0. 8`), each number once; on 72 sheets | 153 | **122, on 52 sheets** |
| cannot tell: a gap beside a narrow digit, one number or two; 78 on 40 sheets, not among the 58 | 30 | 48, each read as one number |
| cannot tell: a blank is read where the sheet has a gap before a point only (`4 .5`), or at a comma (`4, 5`) | 1 | 0 |

A gap counts when it is wider than 0.42 of a capital and has a digit right before it and right behind it. A narrow digit, most often a 1, is taken as wide as the others. Where only that room makes the gap no blank, it can be `15` with much room in it or `1 5`, so it is counted apart and is neither right nor lost. At a point a gap on the sheet says nothing, as many fonts leave much room there: `0. 5` is one number, right as `0.5` and split as `0. 5`. A gap before the point only can part two numbers, so a blank that is read there is counted as "cannot tell"; where they are made one (`4 .5` as `4.5`) nothing is counted. All 122 numbers that are split without a mark have a gap behind their point. They are 67 different rows; 65 of these were looked up on the sheet, and each is one number (the pictures of the other 2 did not show their place). That is a fault of the reader, [#546](https://github.com/mkinney/pdf2sc/issues/546); the open fonts Cousine and Courier Prime show it too. A + or - keeps two numbers apart by itself. A sign that comes out as `�` with a mark is not counted as made up. What is missing on most sheets, and the sheet of `tests/drawn.py` for it (counted before the repair of #515, not again after it):

| sign or word | missing on | made-up sheet | issue |
|---|---|---|---|
| Chinese characters | 70 % | `chinese` | [#495](https://github.com/mkinney/pdf2sc/issues/495) |
| the finish sign | 40 % | `finish` | [#514](https://github.com/mkinney/pdf2sc/issues/514) |
| the decimal point | 30 % | `point` | [#515](https://github.com/mkinney/pdf2sc/issues/515) |
| the words "through all" | 28 % | `through-all` | #495 |
| the counterbore sign | 26 % | `counterbore` | [#516](https://github.com/mkinney/pdf2sc/issues/516) |
| the words "all other surfaces" | 26 % | `other-surfaces` | #495 |
| 0 | 16 % | `zero` | [#517](https://github.com/mkinney/pdf2sc/issues/517) |
| the word "through" | 14 % | `through` | #495 |
| the dash | 12 % | `dash` | #515 |
| the colon | 11 % | `colon` | [#518](https://github.com/mkinney/pdf2sc/issues/518) |

The sheets are drawn with the open fonts of `tests/charts` and with strokes of our own for the signs and the eight Chinese characters that those fonts do not have. What is not read on them stands in [missing.txt](tests/missing.txt), and `tests/test_catalogue.py` is red when a row is new there or went.

**The catalogue of private drawings is private:** the tool writes into the folder that it is given, and that folder lies outside of this repository. Only the counts of `catalogue.py table` are for others.

What the tool cannot do: two rows that nearly touch are taken for one; a single upright stroke that is no outline of a font is taken for a line of the drawing; a sign that stands alone beside a text, as the finish sign does, is only taken when it is on three sheets or more.

## One value, one test

Each value of a drawing is cut out whole (a size with its limits, a sign with its number, a frame with its cells) and read alone: `tests/test_values.py` ([#525](https://github.com/mkinney/pdf2sc/issues/525)). Of 352 values of our own and of DraftForge 187 are right, 46 of them with a mark, and 39 are wrong without one. Of 50,360 on private sheets 35,096 are right, 8,473 of them with a mark, 1,226 are wrong without one, and of 607 nobody can tell whether they are one number or two. [VALUES.md](tests/VALUES.md) has the tables by way and by kind, how sure the counts are, and the causes.

## What it cannot do

- A text whose ink hangs together with a line is marked, and often not read.
- A text that lost a whole stroke and still reads as a text: see above.
- Letters that touch each other come out as `�`, and once as a sure wrong letter (above).
- **On real scans it is not better than the picture reader that main has**, and at 100 pixels to the inch it loses decimal points ([the counts](#beside-the-picture-reader-on-the-same-pictures)). Counted on private sheets, at an older state of this branch ([counts only](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8208654261)): it read 461 numbers of 875 where main's reader read 493, and marked nearly all of them. It is better on turned texts, on large letters and on letters that a PDF draws as lines. Neither reads lettering by hand.
- A level row that reads as well from its other end (66 and 99, 68 and 89) is taken level, without a mark. Rule 10 of [RULES.md](../../docs/standards/RULES.md) asks for a mark there. A decimal point at half height (`23·4`, row 11 of [HARM.md](../../docs/standards/HARM.md)) is not tested.
- Signs of tolerance frames, welds and surfaces come out as `�` or with `Framed`, not as what they are.
- A colon alone, with a blank before and behind it, comes out as two points or is not handed on at all ([#518](https://github.com/mkinney/pdf2sc/issues/518)).
- A number above another without a bar comes out as rows of their own. So does a fraction whose bar hangs together with a digit, a comma or a line, is thicker than half its length, or has no digit that can be read as one, and, until [#629](https://github.com/mkinney/pdf2sc/issues/629), one whose bar is flush with its digits: as wide as both numbers, within a tenth of its length at each end, it is taken for the middle letter of a word. Nor is a fraction put together when another short line stands close above or below it, as one that is underlined. These rows can be without a mark (`15` and `32` for `15/32`). A point or comma that hangs together with a digit at a bar is not seen, as elsewhere: in strokes `15` above a stroke and `3.2` below it can be a sure `15/32`; in a picture it has the doubt of each fraction there. A fraction in a picture is never sure. And a short word of low letters that touch (`UNITS`, 9 pixels high) can still be taken for a fraction on its side, with a mark.
- Real sheets: three texts of four get a mark (above), and how many of the sure ones are right is not known. Private files have no labels; a set of real scans with labels that may be published is what is missing most.
- Lettering by hand is not better than in the first round, and the teaching with our own pen strokes was not taken (above). Fractions, degree signs, commas as short strokes and a 7 with a bar have shapes in the teaching code and no test that measures them.
- Worn paper: faint ink, broken and thick strokes, fax and JPEG still give wrong answers without a mark (the table above).
- `read_file` paints a PDF and reads the picture: the letters that the file names are not used, the checks of `reader` for a hostile PDF are not applied (only the limits above), and the turn that a JPEG names in its EXIF data is not read.
- A dash before a number in a picture is never sure, so a true minus always gets a mark.
- How many marked texts stand where the labels have none is not counted by the judge: a mark too many costs a person a look and is not in the tables above.

## The tools

    cargo clippy -p pdf2sc-letters --all-targets -- -D warnings && cargo test -p pdf2sc-letters
    cargo build --release -p pdf2sc-letters --examples                                  before the judges
    python3 -I slices/02-letters/tests/doors.py pack                                    the doors, into target/letters/doors
    python3 -I slices/02-letters/tests/run.py doors [--way net]
    python3 -I slices/02-letters/tests/alike.py                                         words with signs that look alike
    python3 -I slices/02-letters/tests/sheets.py pack                                   the sheets, into target/letters/sheets
    python3 -I slices/02-letters/tests/damage.py --seed 1                               the damaged sheets, for `--damaged 1`
    python3 -I slices/02-letters/tests/run.py sheets [--damaged 1] [--worn faint] [--known slices/02-letters/tests/known.txt]
    python3 -I slices/02-letters/tests/compare.py [--sets clean,scan] [--sizes]         beside the picture reader, on the same pictures
    cargo run --release -p pdf2sc-letters --example read_file -- FILE [PAGE]            a real PDF, PNG or JPEG
    cargo test -p pdf2sc-letters --test hand -- --nocapture                             real lettering by hand, cut out of old plates
    python3 -I slices/02-letters/tests/hand/cut.py [--check]                            makes those cut-outs again
    python3 -I slices/02-letters/tests/test_score.py                                    the judge judges itself
    cargo run --release -p pdf2sc-letters --example catalogue -- OUT FILE.pdf ...       the shapes that PDFs draw, each once
    python3 -I slices/02-letters/tests/catalogue.py table OUT                           what they use, from two lists of labels
    python3 -I slices/02-letters/tests/drawn.py OUT                                     the sheets for what is missing most
    python3 -I slices/02-letters/tests/test_catalogue.py                                the tool and its judge on those sheets
    python3 -I slices/02-letters/tests/test_values.py                                   one value, one test
    python3 -I slices/02-letters/tests/own/run.py [--new 3000] [--eye FOLDER]           our own values in the patterns of real sheets

`examples/read_file` reads a real file (above). `examples/ask` reads a pack and prints one line of JSON for each page; `examples/trace` shows the pieces and rows of a page. The judges are Python and share no code with the reader. `tests/pairs.rs` holds the pairs that are easily taken for each other (the point and the comma, 1 and 7, 6 and 8, 0 and O and Ø, ± and +) on `tests/pairs.pack`.

The form of a pack: `case <name> [words]`, `size <w> <h>`, `cap <points>`, `s <pen> x,y ...` a stroke, `f x,y ... ; x,y ...` a filled shape with its outlines, `p <w> <h> <offset> a b c d e f` a picture whose pixels are in `<pack>.bin`, `n <left> <top> <right> <bottom> <text>` a named text, `end`.

The tests of the crate run in `ci.yml` with those of the workspace. The workflow `letters-slice.yml` runs the judges of the doors, the words with signs that look alike, the sheets, the damaged sheets, the catalogue, the values and the fixed set of `tests/own`. It is red when a sign or a text is wrong without a mark that [known.txt](tests/known.txt) does not name, and when one of that list went; and when an answer of `tests/own` is not the one of its list. It also checks that the cut-outs of `tests/hand` are what `cut.py` makes.

## For the slice that follows, and what the first user left open

Slice 3 gets `Vec<Found>`: the claims with their doubts, and `turned`. It chooses among `alts` and `others` when a number has to be a number, and it may say what a sign in a ring is (a balloon, a datum in its box). It closes no doubt: only slices 8 and 11 do that ([301-slices.md](../../docs/decisions/301-slices.md)).

The picture reader is the first user, for one kind of row: those of a picture where it says nothing itself. It gives this crate the picture with what it read painted over, takes only rows with a number, and gives each number a doubt, also where this crate is sure. Two readers that agree take away no doubt. Still to do:

1. for what a PDF draws as strokes: the adapter from `reader::Page` to `Page` of this crate. Filled outlines are read already ([below](#filled-letters-of-a-pdf)), and `reader/src/shape.rs` keeps them with all their corners, so this crate can be their second reader;
2. hand on which doubt it is. Today the person sees "its 5 is not clear", the sign that it can be instead, or the point that can be missing; the other names of `Doubt` and the `others` are not shown. The list `Doubt` then moves into `sheet`;
3. count it on the real scans with labels;
4. find a way to ask less: in a scan nearly each right number has a mark;
5. know a decimal point again in a coarse picture: that is where it is behind the picture reader most;
6. reach the aim first: `known.txt` empty, and the worn sheets counted in CI like the others;
7. have fractions in the made-up sheets, with a slanted and with a level bar, and count them. Those with a level bar are counted only on the lettering by hand and in `tests/fractions.rs`. The judge tells `1 1/2` from `11/2` already.

## Filled letters of a PDF

Many programs write no text into a PDF but draw each letter as one filled shape ([#492](https://github.com/mkinney/pdf2sc/issues/492)). `reader/src/scan/drawn.rs` reads them with the net and the rows of the picture reader:

1. `reader/src/shape.rs` (slice 1) keeps each small filled path whole, with all its outlines. They are looked at only when the sheet has no text at all, or has drawn letters in rows and no number that is text stands at a line: a sheet with real text stays as it is.
2. `drawn/heights.rs` finds how high the letters are. Each height is read by itself, and each way in which letters are turned too.
3. `drawn/ink.rs` paints only these shapes, 24 pixels high, each row apart from the others. No line of the drawing is ever in that picture. Narrow letters are painted as wide as usual ones.
4. `drawn/alike.rs`: letters with the same outline are one letter on the whole sheet. When two looks at it differ, none of them is sure.
5. Letters of **single strokes** take the same way, after the filled ones and apart from them, and only when no size is known by then, as text or from filled letters. `reader/src/thin.rs` (slice 1) keeps each short stroke with the lines and arcs that it left on the page. In `thin_letters.rs` strokes that touch are one sign, and a sign that touches a longer line is none. In `thin_rows.rs` a sign is a letter only where it stands in a row, level, upright or along a slanted line of the sheet: one pen, one height, close together. A sign alone has to be as high as such rows, by the same pen, and to stand at a line. A point of the row can be a short stroke, a dot by any pen or one of no length, or a filled one (`thin_rows/points.rs`), and a slash can go over and under the digits. Any other short line, a dash, a hatching or a centre mark, stays a line of the part. What is left is painted as a pen leaves it that is 0.12 of a capital wide, and goes to 2. A row of nothing but rounds (zeros, or a C and an O) is no text unless another text goes on from it on its line: its strokes can be the slots of the part, and they stay. So can those of each row whose signs leave no end open, as an 8, a keyhole or a cross, or are one form again and again (`thin_windows.rs`): they go off the page only when the number is used as a size that is as long as its line, in a note or in the title block. Else they stay, and the text is told as one without a use.
6. The texts go on at their place, and only the ink of letters that were read goes off the page. Ink that stays in a row that was read gives that row a mark of its own, whatever the ink is: another pen, a dash, a filled dot, a small picture, a point that is text (`reader/src/thin_ink.rs`), for without its point 62.5 is 625. A digit that touches a line is ink like that too: what is as high as the row, on its line and next to it gives the doubt, also a 1 of one upright stroke. A size says it itself, and a note is named in the report (`reader/src/sizes/not_read.rs`). A U whose strokes meet in a point at the foot has a doubt, for it can be a V. Each size has the mark `DrawnLetters`, whatever the net says.

**The score** is that of [pairs.py](../../tests/sheets/README.md#the-same-sheet-with-text-and-with-drawn-letters): the same sheet with text and with drawn letters. Counted on 2026-12-31:

| | before | sizes the same as with text | other, with a mark of its own | not read | other, WITHOUT a mark of its own |
|---|---|---|---|---|---|
| outlines of eight typefaces, also narrow: 48 pairs, by which it was made | 0 of 290 | **284 of 290** | 4 | 2 | **0** |
| the same: 64 pairs more | 0 of 395 | **382 of 395** | 6 | 7 | **0** |
| our own lettering as filled shapes: both | 0 of 238 | **238 of 238** | 0 | 0 | **0** |
| single strokes: 48 pairs | 0 of 103 | **103 of 103** | 0 | 0 | **0** |
| the same: `--count 200 --seed 1000` | 0 of 392 | **381 of 392** | 1 | 10 | **0** |

The rows for single strokes were counted on 2027-01-02. The 48 pairs are those of CI (`--count 48`, seed 0).

Not done for single strokes: letters that touch a line, a row whose letters are by several pens (each row that was read has a mark there), and rows that turn in a way that no line of the sheet has. An upright row is always read from below: one that is written from above can give another number, as 25 is a clean 52 on its head, with the mark. A point that is painted as a clip of its own size with a larger fill in it is lost without a mark of its own. A slash that is more than about 1.3 times as high as the digits and very steep is read as a 1 or not at all, with a mark. An open 4 of straight strokes, as on a display, is read as an H, with the mark. CADCraft's A is not read. Letters that lean to the left are mostly not read: 1 of 35 sizes at 15 degrees, and 32 of 44 at 22 degrees to the right ([counted in the review](https://github.com/mkinney/pdf2sc/pull/650#issuecomment-8305547783)). Most texts of the charts of `tests/charts`, which have many more signs, heights and hands, are still missed or wrong, each wrong one with a mark.

Not done: letters whose outline is one path for a whole word, and a name for one or two letters alone that could not be read (three or more in a row are named with their place).
