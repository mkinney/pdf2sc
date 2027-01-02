# The scoreboard of the thirteen slices

How good is each step from a drawing to a part, and which one is worth work first ([#301](https://github.com/mkinney/pdf2sc/issues/301))?

```
python3 -I tools/score/board.py               the whole table, in less than a minute after the first build
python3 -I tools/score/board.py --quick       without the whole sheets
python3 -I tools/score/cases.py               the small cases of each slice, in a second
python3 -I tools/score/cases.py 05-views      one slice
python3 -I tools/score/cases.py two-parts     one case, with what came out
python3 -I tools/score/kinds.py               the cases by the kind of line that they try
python3 -I tools/score/shapes.py              the cases for holes and key slots by their shape
```

`cases.py` needs the tool: `cargo build --release --manifest-path tools/score/Cargo.toml`. `board.py` builds it by itself. The numbers of today are in [docs/architecture.md](../../docs/architecture.md#the-score-of-each-slice).

## The columns

- **right**, **right, marked**, **asked**, **wrong, marked**, **WRONG without a mark**. The last one has to be 0 in every slice. The worst thing in a case decides: WRONG without a mark, then wrong with a mark, asked, right with a mark, right. A question excuses only what it asks for, and [a mark covers only the thing that it names](#what-a-mark-covers).
- **parts gained**: 236 made-up sheets go through the program of today. Then once more, with the true answer of this one slice put in its place and all else as it is. So many more parts come out right. This says what to repair first; the columns before it say what is broken.

Each slice gets the true answer of the slices before it. So a fault counts where it happens.

## The files

| File | What it does |
|---|---|
| `slices/<slice>/cases/*.txt` | The small cases. |
| `cases.py`, `named.py`, `cases.tsv` | Judge them; `named.py` says what a mark names. The list has those that are not right today: a new one is red, and so is one that is right now and still stands there (`--write` brings it up to date). "Right, marked" counts as right there: from right to right with a mark is not red. |
| `kinds.py` | The cases for the kinds of lines ([#658](https://github.com/mkinney/pdf2sc/issues/658)) in two tables: is the kind seen (`kind-...`, `pair-...`), and is the line used as that kind (`use-...` in a view, `built-...` in a part)? |
| `shapes.py` | The cases for holes and key slots ([#660](https://github.com/mkinney/pdf2sc/issues/660)) in one table: `shape-...`, and `near-...` for what looks like another shape. |
| `mix.py` | The fixed mix of whole sheets, from the makers in [tests/sheets](../../tests/sheets/README.md): plates, blocks and turned parts; inch and mm; first and third angle and sheets that do not say it; a picture, a detail, a section. Always the same seeds. |
| `worth.py` | Judges the parts, and counts what each true answer gains. |
| `board.py` | Runs all of it and the lists that slices have already, and prints the one table. |
| `src/` | The tool in Rust: what the program of today says to a case (`case.rs`, `drawn.rs`, `look.rs`, `kinds.rs`), and a sheet with true answers put in (`truth.rs`). It never sees what is right in a case. |
| `test_score.py`, `tests/same_way.rs` | Tests of the judges; and that the tool gives a part exactly where the plugin does. |

Slices 2 and 4 have their small cases elsewhere: [values.tsv](../../slices/02-letters/tests/VALUES.md) and [tests/meaning](../../tests/meaning/README.md).

## A small case

One text file, one thing. No PDF, no other slice, no change of code:

```
# A block 60 x 30 x 20: three outlines and three lengths.
scale 2
box 100 200 220 260
box 260 200 300 260
box 100 120 220 160
size length 60 100 200 220 200
size length 30 100 200 100 260
size length 20 260 200 300 200
= box 60 30 20
```

The first line says what it tries. Lines with `=` are the right answer: they come from the rules of drawing and from sums that a person can do, never from what the program says. The page is 600 x 400 points, x to the right and **y down**.

| What is there | |
|---|---|
| `edge`, `thin`, `dashed`, `chain` `x1 y1 x2 y2` | a line in this pen |
| `drawn PEN 6,3 x1 y1 x2 y2` | a line with these dashes and gaps in points, as a file with a dash pattern has it. `PEN` is `edge` or `thin`; `x y r` in the place of the ends is a circle |
| `strokes PEN 6,3 x1 y1 x2 y2` | the same, each dash a stroke of its own. In both the reader of today says what it is, so it can be wrong in a later slice too |
| `pens 0.7 0.7` | how wide `edge` and `thin` are from here on. Both alike: one pen for all, and the program looks at it as at such a sheet |
| `which x y` | for slice 1: which kind of line is at this place? |
| `box x1 y1 x2 y2`, `path x,y x,y ...`, `shape x,y x,y ...` | four lines; an open and a closed row of lines. A pen may stand behind it, else it is an edge |
| `round x y r`, `arc x y r from sweep` | degrees, clockwise as the page is seen |
| `arrow x y dx dy` | its tip, and where it points |
| `text x y WORDS`, `upright x y WORDS` | the middle of the words |
| `dim x1 y1 x2 y2 off WORDS` | a whole dimension from place to place, its line `off` points beside |
| `size length V x1 y1 x2 y2`, `size diameter V at x y r`, `size radius V at x y r`, `size depth V of N`, `size thickness V` | a size that is read and at its place already; `N` is the number of the size before it. Behind it `x4` and words |
| `doubt N` | size N was read with doubt |
| `limits N 0.05 0` | how much size N may be more, and less: `0.05 -0.02` |
| `unit inch`, `projection first`, `scale 2` (points for one unit), `note WORDS` | what the sheet says. Without `unit`: mm |
| `page W H`, `pdf OPERATORS` | another page; the page itself, for slice 1 |

| What is right | |
|---|---|
| `= none KIND` | nothing of this kind |
| `= asked unit`, `= asked tie 35`, `= asked box 60 30 ?` | nobody can know this one thing: a question about it is right, a guess whose mark names it is right with a mark, a sure answer is WRONG. Open is each `?`, and all behind the last word: `= asked hole 8 y` leaves the place open. `= asked hidden` (slice 1): something may be hidden. `= asked volume`: a shape that has no line of its own here, such as a slot without a depth. Without a word for what is open the case is refused. What is known can stand beside it, also of the same kind: `= hole 6 y 15 10` |
| `*` in the place of a word | whatever it is |
| 1 | `line x1 y1 x2 y2 WIDTH DASH`, `round x y r SWEEP DASH`, `text x y WORDS`, `filled N` |
| 1, with `which` | `kind x y KIND`: `visible`, `hidden`, `centre`, `symmetry`, `freehand` (a break), `long-break`, `dimension`, `extension`, `leader`, `section`, `cutting`, `phantom`, `stitch`, `chain`. `thin` is what the program says of a thin whole line of which it knows no more, `size` of one that belongs to a size |
| 3 | `text KIND WORDS`, `with TEXT WORDS`, `note WORDS` |
| 5 | `view x1 y1 x2 y2 front` (or `above`, `below`, `right`, `left`, `behind`, `-`), `parts one` (or `several`, `unsure`) |
| 6 | `length x1 y1 x2 y2`, `round x y r`, `angle x y`. More places than these are no fault |
| 7 | `tie TEXT x1 y1 x2 y2`, `tie TEXT round x y r` |
| 8 | `unit mm`, `scale N`, `projection first` (or `third`, `either`) |
| 9 | `kind turned` (or `block`), `box A B C`, the longest first |
| 10 | `hole D AXIS U V`, `volume V`, `limits V UPPER LOWER` in the unit of the sheet. Axes: x to the right, y away, z up in the front view; the place from the lowest corner. The program says `long X Y Z` too, for marks that measure from the far edge |
| 10b | `deep D through`, `deep D 12`, `volume V` |
| 11 | `check fits`, `check differs` |
| 12 | `name check` (or `plain`, `none`), `row WORDS`, `no row WORDS`: these words stand in the report, or do not. `row 38 or 22 and 64`: a row names the 38, or one row names both others |

### What a mark covers

A mark covers only the thing that it names, in each slice:

| Wrong is | The mark has to name |
|---|---|
| a tie | its number, right behind it |
| the kind of a line (slice 1) | the line at this place |
| the unit, the scale, the projection, how many parts, the kind of part | that, in words |
| a view | the views. The projection names only from where a view is seen: never its outline, and no view too many |
| a length of the box | that length |
| a hole, a depth | its diameter and what is wrong of it (the place, the depth), or the wrong number itself |
| `check` | that the part was not held against the sheet, or is not the whole part; a line that no other view shows; a view without its hidden lines |
| a volume | a size, a line that the part does not have, or that it may be no flat plate. A mark at a thing that another line of the case shows to be right does not count |
| anything else | nothing covers it |

A false line stands for a lost one only with the same number or at the same place. What is lost beyond that is WRONG without a mark, unless a question asks for it. "Compare the part and its sizes with the drawing" names no size. When a mark says a thing in words that `named.py` does not know, the case turns red: on the safe side, and a person looks.

## What the true answer of one slice is

Put in by `src/truth.rs`, from the labels that the makers write:

| Slice | Its true answer |
|---|---|
| 1, 2 | the same sheet with plain dashes; with letters that the file names |
| 3 | no text that is no size, and each lost size with what slice 4 says to it alone |
| 4 | kind, value and count of each size, and what the words of a note at a hole mean |
| 5 | only the lines of the true views, or only the true views chosen |
| 6, 7 | a size without a place has its own; a size at another place has its own |
| 8 | the unit and the projection |
| 9 | what kind of part, the thickness of a plate, and the lengths outside that the sheet leaves out |
| 10, 10b | the diameter and the place of each hole; its depth or THRU |
| 11 | a part that the check refused is taken when it is the right one |
| 12 | nothing: no report makes another part |

Some of these can be told to the program in more than one way. Each way is tried, and one right part is enough. So the number is **the most** that a perfect slice would gain with the rest as it is today. A 0 can also mean that the mix has no sheet with that trouble: slice 2 gains on exactly the 13 sheets whose letters are strokes, because there are 13.

## What it does not say

- The made-up sheets are as varied as their makers. What counts more is what the same answers gain on real drawings; those are private, and only their sums are in [docs/architecture.md](../../docs/architecture.md#the-score-of-each-slice).
- A small case is a case that somebody thought of. 20 right ones do not say that the slice is done. When a real drawing fails, its trouble becomes a case: in words and sizes of our own.
