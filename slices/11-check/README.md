# Slice 11: does the part, drawn again, show the sheet?

The check of [#301](https://github.com/mkinney/pdf2sc/issues/301): [#319](https://github.com/mkinney/pdf2sc/issues/319) and [#323](https://github.com/mkinney/pdf2sc/issues/323). The design and what it cannot do: [docs/decisions/319-check-slice.md](../../docs/decisions/319-check-slice.md) (accepted). A crate of its own, `pdf2sc-check`; its one dependency is the crate [`sheet`](../../sheet). The importer runs it beside `plugin/src/build/look.rs` (`plugin/importer/src/again*.rs`).

## What it does

`check::check(&Given, &Fine) -> Verdict`. `Given` is the answer of all slices before it: the part, the views, the sizes at their places, the strokes of the sheet. The verdict is a list of findings, each one plain sentence (`check::words`), and its state is **fits** (nothing to say), **marked** (the part, with "check this" at a size or a place) or **asked** (what follows from that is [the choice of the person](../../docs/decisions/319-check-slice.md#the-verdict)).

| It asks | A finding sounds like |
|---|---|
| Is each seen line of the part a thick line of the view, and the other way round? The same for hidden lines and dashes. | "The front view has a circle or an arc that the part does not have." |
| Does the part go by each size, measured where the size stands? | "The part does not go by the size 2.875: it is 3 there." |
| Do sizes that say one thing in two ways agree? | "The sizes 14, 40, 24 do not agree: they are 2 apart." |
| Does a size fix each number of the part? | "No size on the sheet says where the hole of 0.406 is from front to back. It was taken as drawn: check it." |
| When a size is moved a little, does its own measure move, and nothing else? | "The size Ø1.250 changes nothing of the part: it may belong to another place." |
| Is each number as long as its line, as far as the sheet is exact? | "The size 24 does not fit its line, which is 26 long: check the number." |
| Has each number a second witness, its line or *other* sizes that can tell it from the next number? | "Nothing but its number says the size 3.000: no line of the sheet shows it to scale. Compare it with the sheet." |

A line that rounds to the number itself speaks for it. A short thick stroke at the end of a thin line is the tick of an arrow, unless it joins thick lines at both of its ends: then it is an edge that a leader points at. A round may be read a little too wide where a file draws it with curves (`Fine.round`). A size may stand at no line: `Place::Thick` is a note of how thick the part is, and `Place::NoWord` something that the check has no word for, such as a thread; no doubt about that one is closed.

What it could not ask it hands on as a mark: a size in a detail that could not be laid on the part, and dashes that a section draws and the part has not. A section may leave out what is hidden, so the other way round there is only the note that hidden lines were not compared.

It repairs nothing. `seam::close` closes a doubt about a size with the right of `Slice::Check` and a reason, and only where the size has a second witness, and neither that size, nor its witness, nor the sheet as a whole is marked (where a finding names two or more sizes, each of them counts as marked); every other doubt goes on. A witness is another size: an equation that follows from the size alone (the circle through counterbored holes, which are two rounds with one middle) is none. And it speaks for a number only where it fits that number better than the next one, closer than half of one last digit: 14 and 26 say 40, and they do not say 41, though whole mm may be rounded and nobody is asked. One last digit of 3/8 is an eighth, and one of 12,5 a tenth. To close a doubt they have to say just that number: 14.4 and 26 do not contradict a 40, which may be rounded, but it may have lost its decimal too, so its doubt stays. That witness speaks for the number alone, so it closes no doubt of another kind: that a thread is left-hand, that a page was not read, that a part is folded or a tube.

## The files

| File | What |
|---|---|
| `part.rs`, `outline.rs`, `solid.rs` | The part: an outline pushed along an axis, or a round along an axis, added, cut, or kept (all outside of it goes). Each number is a formula of the sizes. |
| `curves.rs`, `meets.rs`, `draw.rs`, `few.rs`, `flat.rs`, `geo.rs` | The projector: the lines of the part from one side, seen and hidden. For the points of one curve it asks only the bodies that can matter there (`few.rs`). |
| `dash.rs`, `dashes.rs` | Dashes that are strokes of their own, as wide as the edges, put together to the hidden or middle line that they stand for, before anything is laid. |
| `undecided.rs` | Which of the other short strokes in that pen are proven to be edges. What is not lays no view and is no difference. |
| `ink.rs`, `laid.rs`, `compare.rs` | The strokes of a view by their pen, where the part lies on them, and the four questions between them and the part. |
| `model.rs`, `ties.rs`, `count.rs`, `exact.rs` | What the sizes fix, what a moved size moves, and each number against its line. |
| `check.rs`, `verdict.rs`, `seam.rs` | All of it together, the sentences, and the doubts. |
| `given.rs`, `told.rs` | What the check is given, and the file of a case. |
| `trial.rs`, `damage.rs`, `ring.rs`, `same.rs`, `tally.rs` | Parts and input broken on purpose, and the table: to measure the check. |
| `tools/truth.py` | Writes the true input of each made-up sheet (`tests/sheets`) as a case. Python: it shares no code with the check. |
| `before/` | A package of its own: what main does today with the same input. |

## How it is measured

The slice alone. Its input is the true answer of all slices before it, taken from the objects that make a made-up sheet and not from a reader.

```sh
python3 -I slices/11-check/tools/truth.py --sheets tests/sheets --out target/check-cases --seeds 3
cargo run --release -p pdf2sc-check --example measure -- target/check-cases            # the table; ends with 1 when a part is wrong without a mark, or a wrong number has a witness
cargo run --release -p pdf2sc-check --example measure -- target/check-cases --scan     # each stroke and place up to 0.4 points beside
cargo run --release -p pdf2sc-check --example say -- target/check-cases                # what the check says to each sheet
cargo run --release --manifest-path slices/11-check/before/Cargo.toml -- target/check-cases   # main's comparison, the same cases
```

`measure` takes each sheet as it is, and then breaks it on purpose, one fault at a time. `same.rs` says whether the part is still the right one: a part that is its own mirror image is not wrong when it is mirrored, and a hole that is made deeper inside of a wider hole is the same part.

### The numbers

1113 sheets: the 13 parts of the made-up sheets that are one part, in each style that they can have, 3 seeds each. 156 of them must not give a part in silence (sizes that contradict, a size that is missing or that nobody can read, a table).

**The sheet as it is, true input**

| | sheets | right | right, marked | right, asked | wrong, asked | wrong, marked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|---|---|
| before: a right sheet | 957 | 780 | 0 | 177 | 0 | 0 | 0 |
| **after: a right sheet** | 957 | **876** | 81 | 0 | 0 | 0 | **0** |
| before: a sheet that must ask | 156 | 0 | 0 | 39 | 0 | 0 | 117 |
| **after: a sheet that must ask** | 156 | 0 | 0 | **156** | 0 | 0 | **0** |

In the last row "asked" is a question or a mark: 27 get a question, 129 the part with a mark at what is missing or cannot be read.

The 81 that are right and marked: 39 sheets of the style `zero-edge`, whose `0` moves nothing of the part; 21 sheets with a broken view, where the length that is broken has no line that is as long, and no other size says it; and 21 sheets whose sizes are drawn with the pen of the edges (9 `one-pen`, 12 `one-pen-strokes`), where a line of a size runs through a view or short strokes could not be told apart. Before `undecided.rs`, without `dashes.rs` 35 of the 39 sheets of `one-pen-strokes` got a question, and no sheet of another style was judged differently.

**The check as a detector: one fault in each, 98 196 sheets, and 1008 that say a length twice**

| after | cases | right | right, marked | right, asked | wrong, asked | wrong, marked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|---|---|
| a hole moved | 13104 | 0 | 0 | 0 | 11014 | 2090 | 0 |
| a body missing | 3189 | 0 | 0 | 0 | 3138 | 51 | 0 |
| a wrong depth | 3792 | 620 | 1459 | 0 | 1613 | 100 | 0 |
| mirrored | 2871 | 1010 | 373 | 0 | 1482 | 6 | 0 |
| one size wrong | 46075 | 0 | 0 | 1272 | 36859 | 7944 | 0 |
| one size missing | 7770 | 0 | 7770 | 0 | 0 | 0 | 0 |
| a view too many | 1495 | 320 | 42 | 1133 | 0 | 0 | 0 |
| a size that drives nothing | 7557 | 0 | 7557 | 0 | 0 | 0 | 0 |
| two equal sizes at each other's place | 297 | 0 | 297 | 0 | 0 | 0 | 0 |
| three sizes that say one thing (no fault) | 1008 | 941 | 67 | 0 | 0 | 0 | 0 |
| one of those three is wrong | 12046 | 0 | 2262 | 2106 | 6774 | 904 | 0 |

**Each size, not only each sheet.** A sheet can have a mark at one size while another is taken for proved. So `measure` also asks of each size that was made wrong whether other sizes speak for the wrong number; one is enough to fail. It also asks whether there is a question, or a mark at that size itself: as drawn it is so for all 58 121. As after a scan 16 of them have a mark only elsewhere on the sheet: there the places happen to lie so that the line fits the wrong number. No doubt about these is closed, and `measure` prints them. No made-up sheet says a length twice, so there no size has a witness but its line. `ring.rs` adds the size that is missing for it: between the far ends of two sizes that begin at one place.

| | sizes | have a second witness, before the repair of #341 | after |
|---|---|---|---|
| right, and two others say it too | 3024 | 2772 of 2772 | 3024 |
| made wrong | 58121 | 2782 of 53375 | **0** |
| as after a scan: right, and two others say it too | 3024 | 2772 of 2772 | 3024 |
| as after a scan: made wrong | 58121 | 2816 of 53375 | **0** |

"One size wrong", "one size missing" and "a view too many" are the damaged input: the check asks or marks each. "Right" in a row of faults: the fault left the part as it was (a wrong depth inside of a wider hole, a mirror image that is the same, a view twice that looks the same from the other side). All 1272 of "one size wrong" that are right and asked are in `zero-edge`: the part keeps its shape there, and the wrong number is asked about. A size that is one of its last digit off moves a line by less than the sheet can show: there the number, and not the line, is the witness (the part must go by each size exactly), and where a number has no second witness it is marked. The 51 with a body missing that are marked and not asked are on sheets of one pen: there a line that the part lacks can be a line of a size.

| before (main's comparison) | cases | right | right, asked | wrong, asked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|
| a hole moved | 13104 | 0 | 0 | 11437 | 1667 |
| a body missing | 3189 | 0 | 0 | 3189 | 0 |
| a wrong depth | 3792 | 1650 | 429 | 1544 | 169 |
| mirrored | 2871 | 1144 | 239 | 1488 | 0 |
| one size wrong | 44864 | 15 | 1257 | 37570 | 6022 |
| one size missing | 7770 | 6308 | 1462 | 0 | 0 |
| a view too many | 747 | 292 | 455 | 0 | 0 |
| a size that drives nothing | 7557 | 6098 | 1459 | 0 | 0 |
| two equal sizes at each other's place | 297 | 235 | 62 | 0 | 0 |

Before, 7858 of 84 191 broken sheets are wrong without a mark, and 117 of the sheets that must ask; after, none of 98 196 and none of those. (The table of before is without the sheets that say a length twice.)

**What "before" is, and is not.** It is main's rule of comparing a built part with the sheet, `plugin/src/build/look.rs`, given the same sheets and the same broken parts. It has two answers and no mark. It is not all of main: the projector of this slice stands in for SolidCraft's drawing; main's rule is not told the centre lines, the threads and which view is the side view of a turned part, because the true input has no word for them, and some of the 177 right sheets that it refuses are refused for that; other parts of main, which are not measured here, catch some sizes that contradict, and a size that is missing or cannot be read is asked about before anything is built. 1959 cases are not counted before: the projector cannot draw their part, or a view of them has no outline, so main's form of them could not be made. Where main has no mark, "a size missing" counts as right for it: the part is right, and nobody is told that a size was taken as drawn.

**As after a scan** (each end of a stroke and each place up to 0.4 points beside, lines compared to 1.5 points): of 957 right sheets 413 fit, 528 are marked and 16 are asked without need (417, 488 and 52 before `undecided.rs`); of the 98 196 broken ones none is wrong without a mark. The marks say that the drawing is too coarse to show a last digit, which is true of a scan. So the check is safe on a scan and not yet quiet on one.

**What the input leaves out.** A sheet that looks drawn by hand has its lines as they were meant, each one stroke, and not as the pen ran: short pieces, ends that miss a corner. On a sheet with a size that nobody can read, the tool takes one number away by the seed; the size that is blotted on the picture of that sheet can be another one. The workflow `check-slice.yml` runs all of this with the same 3 seeds as the gate of the slice, for each pull request that touches it and for `main`: one job as drawn and one as after a scan, side by side. `measure` also ends with 1 when a case cannot be read or when there is none, and `truth.py` when a sheet cannot be made.

`tests/charts` has no part, so it is no input of this slice.

**Real sheets.** Looked at, in private, for what they do; counts only. Of 150 real PDF files, 97 are drawn with strokes; 92 of those have more than one width of line and 5 have one; 38 use dashes of the pen. So the one rule that tells an edge from a line of a size, by the pen, has its ground on most of them, and on the few with one width the check says that it compares less. Counted before the last merge of `main`, and only what the strokes look like: that count is of the pens and not of the check. The check itself has since run on 11 real parts, through the importer: it says something new on 4 of them, and on 2 of these that a place differs. All 11 had a mark before.

## A case file

Plain lines; `told.rs` reads it, with caps and a sentence for a broken file. Places are points of 1/72 inch from the top left of the page, y down. A number of the part is a formula: `rest|size:times|size:times`.

```
pdf2sc check case 1
name block/tidy/0
unit inch
must_ask <why>                      only where no part may come without a question
view <name> <plain|section|broken|detail> <scale> <left top right bottom> <right x y z> <up x y z> <more>
size <kind> <value|-> <step> <count> <view> <flags> points x1 y1 x2 y2 lx1 ly1 lx2 ly2 | <as written>
size <kind> <value|-> <step> <count> <view> <flags> circle x y r | <as written>
body <add|cut> pushed <axis> <from> <to> <n> <x z round> ...
body <add|cut> round <axis> <c1> <c2> <d0> <d1> <from> <to>
stroke line x1 y1 x2 y2 <width> <dash|->
stroke arc x y r <from> <sweep> <width> <dash|->
```

## What the seams lack for it

- `sheet::Span` has the two places of a size and not the way of its dimension line. A size between two places that are not level is measured along that line, so `Size::of` can only take sizes whose places are level or upright.
- `sheet::View` says where a view is and at what scale, and not from which side it looks, whether it is a section and where it cuts, or what a broken view leaves out. `given::Look` has these.
- `sheet::Body` is the outside of a part, in values, and `sheet` has no type yet for a hole or a step at its place. The count needs each number of the part as a formula of the sizes (`part::Num`), or the tie of each size to what it fixes: without it "a size that moves nothing" cannot be asked.
- `sheet::Settled` gives a scale as units for one point; `given::Look` has points for one unit. One of them is to turn.

## Before it can take the place of `look.rs`

`look.rs` looks at the part that SolidCraft has built, from the plan of the builder. The importer makes a `Given` from that plan, and the check runs beside `look.rs`. But this slice has no word yet for what `look.rs` judges beside the edges: centre lines. An edge that bends by less than 10 degrees is one that a sheet may show or leave out (`Drawn::slight`). A thread, and a drill that is drawn on through its counterbore, the importer puts into the lines that the part has (`again_drawn.rs`). Put in its place today, it would lose those checks. With few sizes on a sheet, how exact it is can also come out too fine. Only when that is done, and counted on real drawings, does one of the two go. No mark that `main` sets goes away with it unless a second witness closes it.
