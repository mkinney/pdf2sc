# Lettering by hand, cut out of the old plates

Each character, pair, word, row and size that could be cut whole out of the five pictures of the US Navy book and the plates of `tests/old-books` is a test of its own ([#477](https://github.com/mkinney/pdf2sc/issues/477)). It measures the reader of this slice and changes nothing in it. The sources and licences of the drawings stand in [tests/README.md](../../../../tests/README.md); `adler-grooved-roller` is not used, as its letters are printed type.

    python3 -I slices/02-letters/tests/hand/cut.py            makes the sheets and their tables again, in some seconds
    python3 -I slices/02-letters/tests/hand/cut.py --check    ends with 1 when they are not what it makes
    cargo test -p pdf2sc-letters --test hand -- --nocapture   the score of each level, book and sign, and what is taken for what

## The files

| file | what it is |
|---|---|
| `places/BOOK.tsv` | where each text stands on its plate and what it says; what is left out as a whole, and why |
| `left-out.tsv` | single cuts that were thrown out after a look at them, each with its reason |
| `cut.py`, `match.py`, `picture.py` | cut the ink out: only the pieces of that text, set upright, with plain paper around them |
| `sheets/BOOK.png`, `sheets/BOOK.tsv` | the cut-outs of a book, 8 bit grey, and their table: one line for what is the same sign or text, with its use, level, what it says, and for each cut-out the drawing, its place there, its turn, the height of a capital of its row, its own height and its place on the sheet. All the tables together are one; no file here may have more than 400 lines |
| `hand.rs` (one folder up), `cuts.rs`, `judge.rs` | the test and its judge |
| `known.txt`, `known-test-only.txt`, `score.tsv` | what is wrong without a mark today, and how many are right |

**Red** is a wrong answer without a mark that the lists do not name, also when a known one turns into another wrong answer; a name in a list that is no fault any more; and fewer right answers than `score.tsv` has for a level. After a repair: run the test with `HAND_WRITE=1`, and look at what it changed. The lists may only get shorter.

## The books for the test only

Griffin, Johnston, New York, Rasmusen, Thorne and Wallis: six of the 16 books, chosen for their different hands before the reader was asked for the first time. **No character of them may be used to teach the reader, to choose a limit, or to find the cause of a fault.** Only their counts are for everyone. The column `use` of the tables says it in each line. The ten others are open.

## Where the right answers come from

- From `truth.json` of the three folders and from reading by eye. No answer of a reader was used, neither to cut nor to choose.
- A second read by eye knew nothing of the first: the texts as they stand on the plate, the single letters and digits without their neighbours, shuffled. 524 of 556 texts agreed, and 2,126 of 2,201 signs (0/O/o, 1/I/l and a large or small letter of the same shape count as one sign there, as no eye can tell them apart alone). Where the two differed, or the second could not tell, it is left out. Eight of the signs stood beside an example in the instructions for that read, so they were not read quite blind. Points, dashes, inch marks and other small marks were read twice only within their texts.
- Both reads were made by agents. No person has checked the labels yet.
- Every cut was then looked at beside its label; what had lost ink was left out.

## What there is

| level | open | test only | what it is |
|---|---|---|---|
| `sign` | 1,994 | 517 | one sign alone |
| `touch` | 53 | 9 | signs whose ink hangs together, also a fraction with its bar |
| `near` | 404 | 213 | two signs with less than 0.12 of a capital between them |
| `fraction` | 129 | 16 | a fraction with a level bar |
| `word` | 171 | 72 | a word of a note or title; 184 different ones |
| `row` | 27 | 11 | the words of a note in one row |
| `number` | 89 | 5 | a number, or a row with one, that `truth.json` has not as a size of its own |
| `size` | 246 | 39 | a whole size of `truth.json`, without the lines around it |

Digits, open + test only: 0 106+1, 1 229+33, 2 111+13, 3 71+9, 4 82+6, 5 50+8, 6 45+8, 7 36+3, 8 51+7, **9 7+1**. The texts of these books have a 9 only 17 times, so 30 of them cannot be had.

How often the texts have each letter (not all could be cut, `cut.py --count` says how many):

- large: E 111, R 113, A 109, I 102, S 96, T 80, N 75, D 71, L 70, O 65, C 56, P 33, H 31, B 30, M 24, F 23, G 17, V 17, W 17, U 14; **rare:** K 9, Y 7, X 6, Q 3; **none:** J, Z.
- small: e 44, o 30, l 29, i 24, n 23, r 22, a 21, s 20, t 19, d 17, p 10; **rare:** h 9, u 8, f 7, c 5, y 5, g 4, m 4, b 3, w 3, x 3, k 2, q 1, v 1; **none:** j, z. No Ø either. Of Q, g and q none could be cut.

Of the 426 sizes of `truth.json` with a place here, 84 are not cut because their ink hangs together with a line of the drawing, 11 because the print is broken, 5 because the two reads differ, and of 28 only single signs are cut.

## The score on 2027-01-01

After the rule for one stroke (#487), the height of a letter alone (#486), the upright reading of a sign alone (#488) and the fraction with a level bar as one text (#491).

| open books | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |
|---|---|---|---|---|---|---|
| sign | 366 | 1,076 | 248 | 9 | 295 | 1,994 |
| touch | 0 | 0 | 11 | 0 | 42 | 53 |
| near | 36 | 142 | 193 | 1 | 32 | 404 |
| fraction | 0 | 104 | 24 | 0 | 1 | 129 |
| word | 7 | 38 | 121 | 0 | 5 | 171 |
| row | 0 | 2 | 24 | 0 | 1 | 27 |
| number | 4 | 41 | 42 | 0 | 2 | 89 |
| size | 5 | 113 | 120 | 0 | 8 | 246 |

| books for the test only | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |
|---|---|---|---|---|---|---|
| sign | 113 | 271 | 80 | 1 | 52 | 517 |
| touch | 0 | 0 | 4 | 1 | 4 | 9 |
| near | 36 | 72 | 100 | 1 | 4 | 213 |
| fraction | 0 | 14 | 2 | 0 | 0 | 16 |
| word | 3 | 21 | 47 | 0 | 1 | 72 |
| row | 0 | 0 | 11 | 0 | 0 | 11 |
| number | 0 | 1 | 4 | 0 | 0 | 5 |
| size | 0 | 15 | 24 | 0 | 0 | 39 |

- **Words, letter by letter:** 546 of 888 letters are right in the open books, 274 of 379 in the others. **The right word:** with the 195 words of the sheets (large and small letters told apart) as the list, the nearest word is the right one for 82 of 171 and 43 of 72, and another one for 1 and 0; for the rest no word is near enough. A list that has only words that occur is kinder than a real one. The reader has no such list; the test never offers a word for a number.
- **Whole sizes, open books:** 75 have no fraction, and 33 of them are right; the 42 others are the most that better letters alone could repair. 171 have a fraction; 85 of them are right, and 86 have all their signs in one text. Before a fraction with a level bar was put together ([#491](https://github.com/mkinney/pdf2sc/issues/491)) the letters of 5 were right and 2 came out as one text. What is left: ink that hangs together with the bar or a line, a bar nearly as thick as it is long, and the inch sign.

## How the judge counts

- `sign`: 0/O/o are one answer, and so are 1/I/l: alone they are the same ink. A large and a small letter of one shape are two answers: the test gives the height of a capital.
- A text with a fraction is right when its signs are all there, in any order and without its bar, when the two numbers come out as rows of their own. Where one text says a fraction, it has to say it in its order, and a whole number before it apart: `31/4` is no `3 1/4`.
- A text is "marked" when one of its parts has a doubt.

## What the score does not say

- The cut-outs are kinder than a sheet: the lines around them are gone, and the paper is plain.
- They are also harder: a sign alone has no row that says how high it stands or whether a stroke is a 1. Two strokes alone can be an inch mark or two commas for an eye too. The levels `word`, `number` and `size` have the row.
- Nearly half of the open signs come from one book, the Navy's, and most of those from one sheet.
- It is the reader of this slice alone that is asked, not the picture reader of `reader/src/scan`.
