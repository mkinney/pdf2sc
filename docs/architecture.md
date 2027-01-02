# From the drawing to the part, slice by slice

The way from a drawing to a SolidCraft part is divided into thirteen **slices**. Each slice answers one question. It has its own input and output, its own tests, its own score and its own issue. The numbers are those of [#301](https://github.com/mkinney/pdf2sc/issues/301), so depth is 10b. The rules and the reasons are in [the decision](decisions/301-slices.md).

**Most of the division is only planned.** pdf2sc reads drawings and builds parts today, but its code is not divided like this yet: see [what is built and what is planned](#what-is-built-and-what-is-planned).

```mermaid
flowchart TD
    file([PDF of a drawing]) --> s1[1 Page]
    s1 -->|texts| s2[2 Letters] --> s3[3 Texts] --> s4[4 Statements]
    s1 -->|lines| s5[5 Views] --> s6[6 Places]
    s4 --> s7[7 Ties]
    s6 --> s7
    s7 --> s8[8 Settle] --> s9[9 Outline] --> s10[10 Features]
    s10 --> s10b[10b Depth] --> s11[11 Check] --> s12[12 Report and design]
    s12 --> part([Part in SolidCraft, with a report])
```

This is the plan, and only its main road. Some slices also use an earlier result: the table says which.

## Three groups

- **See** (slices 1 and 2): from ink to letters. Slice 2 is the text recognition. Text that the PDF names letter by letter does not need it.
- **Read** (3 and 4): from letters to what a text says. No picture is needed: text goes in, meaning comes out.
- **Understand** (5 to 12): from sizes and lines to the part.

Between See and Read stands a text with its place, what else its letters can be, and its doubts. It has the same form whoever read the letters, so another text recognition can take the place of ours. And it is plain where a fault belongs: the letters are wrong, or the letters are right and the meaning is wrong ([#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8201022874)).

## The slices

| Slice | Its question | What goes in | What comes out | Code today | Folder later |
|---|---|---|---|---|---|
| 1 Page [#308](https://github.com/mkinney/pdf2sc/issues/308) | What is drawn? | the PDF | texts, lines, arcs and pictures, without a meaning | `reader/src/` | `slices/01-page/` |
| 2 Letters [#309](https://github.com/mkinney/pdf2sc/issues/309) | Which letters are these, where the PDF does not name them? | the page | texts, with what else a letter can be | `reader/src/`, `reader/src/sizes/`, `slices/02-letters/` | `slices/02-letters/` |
| 3 Texts [#310](https://github.com/mkinney/pdf2sc/issues/310) | Which pieces are one text, and of what kind: at the part, title block, table, note? | texts | whole texts with their kind | `reader/src/sizes/` | `slices/03-texts/` |
| 4 Statements [#311](https://github.com/mkinney/pdf2sc/issues/311) | What does one text say by itself? | whole texts | a size, a thread, a depth or a note, with count and tolerance; signs for mm or inch | `reader/src/sizes/` | `slices/04-statements/` |
| 5 Views [#312](https://github.com/mkinney/pdf2sc/issues/312) | Which lines are which view of which part? | the lines, and no size | the views, and which projections they fit | `plugin/src/build/`, `reader/src/sizes/` | `slices/05-views/` |
| 6 Places [#313](https://github.com/mkinney/pdf2sc/issues/313) | Which two places do these arrows and thin lines mark? | the lines and the views, and no number | pairs of places, rounds and angles | `reader/src/sizes/` | `slices/06-places/` |
| 7 Ties [#314](https://github.com/mkinney/pdf2sc/issues/314) | Which statement belongs to which place? | statements and places | each size at its place, and the second best place | `reader/src/sizes/`, `plugin/src/build/` | `slices/07-ties/` |
| 8 Settle [#315](https://github.com/mkinney/pdf2sc/issues/315) | With which unit, scale and projection do the most sizes fit? | the ties, the signs for the unit (4), the projections that fit (5) | one unit, one projection and a scale for each view, or a question | `reader/src/sizes/`, `plugin/src/build/`, `plugin/importer/src/` | `slices/08-settle/` |
| 9 Outline [#316](https://github.com/mkinney/pdf2sc/issues/316) | What kind of part is it, and how large outside? | the views (5), the ties (7), what was settled (8) | turned, flat or a block, and at most three lengths | `plugin/src/build/` | `slices/09-outline/` |
| 10 Features [#317](https://github.com/mkinney/pdf2sc/issues/317) | Which holes and steps, and where? | the outer body, the ties (7) | the steps that build the part | `plugin/src/build/` | `slices/10-features/` |
| 10b Depth [#318](https://github.com/mkinney/pdf2sc/issues/318) | How deep is each hole and step? | the features, the other views (5), the words (4) | each depth, and what shows it | `plugin/src/build/`, `plugin/importer/src/` | `slices/10b-depth/` |
| 11 Check [#319](https://github.com/mkinney/pdf2sc/issues/319) | Does the part, drawn again, show the sheet? | the steps that build the part, the page (1) | it fits, or what does not | `plugin/src/build/`, `plugin/importer/src/`, `slices/11-check/` | `slices/11-check/` |
| 12 Report and design [#320](https://github.com/mkinney/pdf2sc/issues/320) | What does the person hear, and what does SolidCraft get? | all doubts, the steps that build the part | the report, and the design with its named sizes | `plugin/importer/src/` | `slices/12-report/` |

[slices/today.tsv](../slices/today.tsv) says for nearly each file which slice it belongs to today. The files that it calls `road` lead through all slices and belong to none.

## The three ideas

1. **A seam is a type.** A seam is the place where one slice hands its result to the next. The result has a fixed form there, a type of the crate [`sheet`](../sheet/src/lib.rs). So people can work on two slices at the same time, and a test can give a slice the true answers of the slices before it.
2. **A doubt is handed on and never dropped.** Each result carries what else it can be, and what is doubtful about it. Each slice may add a doubt. Only slices 8 and 11 may close one, and they write down why. In the end each doubt is a mark at a size, a question, or a written reason.
3. **Each slice has its own score.** It gets the true answers of the slices before it, so a fault counts where it happens. Its results are counted as right, marked, asked or wrong. **Wrong without a mark has to be 0 in every slice.**

## What is built and what is planned

| | State |
|---|---|
| Reading a PDF, building simple parts, the check, the report | **Built**, in `reader/` and `plugin/`. [What works and what does not](../README.md#works-today) |
| This order of the slices | **Planned.** Today the unit is chosen before the sizes are tied to their places, and the builder finds the views last, with the help of the sizes |
| The types at the seams, and the test that no doubt gets lost | **Built** in `sheet/`. The reader shows in them what its steps found in slices 3, 4, 6 and 7, but **nothing goes by them yet**. What slices 10, 11 and 12 hand on has no type there yet |
| Each doubt goes through all slices | **Planned.** Today some are lost between the reader and the builder ([the plan](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416), part 3) |
| A score for each slice alone | **Built**: [the table below](#the-score-of-each-slice), one command for all thirteen. Slices 2, 6 to 8, 10, 10b and 11 have larger scores of their own besides: [2](../slices/02-letters/README.md#the-made-up-sheets-with-the-true-input), [6 to 8](../slices/07-ties/sheets/README.md#the-result), [10 and 10b](../slices/10b-depth/README.md#how-it-is-tried), [11](../slices/11-check/README.md#how-it-is-measured) |
| A folder for each slice | **Begun**, and two of the five folders are in use. `slices/02-letters/` reads letters that the file does not name: on a picture it is asked where the reader in `reader/src/scan/` says nothing, and all else is read in `reader/src/`. `slices/07-ties/` has [slices 6 to 8](../slices/07-ties/README.md) in one crate ([decided](https://github.com/mkinney/pdf2sc/pull/346#issuecomment-8227962528)). `slices/10-features/` and `slices/10b-depth/` find the holes, steps and slots and how deep they are; what builds a part is still `plugin/src/build/`. `slices/11-check/` has the check of slice 11: the importer runs it beside `plugin/src/build/look.rs`, and the web page only the second. All else is where [today.tsv](../slices/today.tsv) says |
| A check in CI that a pull request changes one slice | The script [one_slice.py](../scripts/one_slice.py) is **built**. That CI runs it on each pull request is **planned** |

The next steps are in [the decision](decisions/301-slices.md#the-way-there).

**The web page** reads a PDF with the same Rust reader, in `reader/` ([how](reading.md), [#303](https://github.com/mkinney/pdf2sc/issues/303)). Only scans and photos are still read in JavaScript, until a decision moves them: `web/page/read.js` and `read-*.js` are there for them alone and get no new repair.

## The score of each slice

`python3 -I tools/score/board.py` prints this table in less than a minute ([how it counts](../tools/score/README.md)). Counted on 2027-01-02, with the six pull requests of group 2 on `main` at `2d49b3fb`; the real drawings on 2027-01-01 at `c99ae3d2`, and not again since. Each slice gets the true answer of the slices before it, and what is scored is the program of today; only for slice 2 it is the crate that reads drawn letters.

**Parts gained**: how many more parts come out right when this one slice gives the true answer and all else stays as it is. *Made-up* are the 236 sheets of the command, of which 202 give the right part today (159 of them with a mark), 34 end with a question and none is wrong. *Real* are three private sets of CAD drawings, where 75 of 126 parts are right today (7 of 35, 63 of 80, 5 of 11). There the true answer is one that a person could give in the dialog.

| Slice | Small cases | Right | Right, marked | Asked | Wrong, marked | WRONG without a mark | Gained, made-up | Gained, real |
|---|---|---|---|---|---|---|---|---|
| 1 Page | 126 | 74 | 3 | 1 | 2 | **46** | 0 | not tried |
| 2 Letters | 352 | 141 | 46 | 0 | 126 | **39** | 13 | not tried |
| 3 Texts | 54 | 50 | 0 | 0 | 0 | **4** | 0 | not tried |
| 4 Statements | 6367 | 5665 | 454 | 248 | 0 | 0 | 4 | not tried |
| 5 Views | 68 | 41 | 8 | 2 | 4 | **13** | 0 | 4 |
| 6 Places | 35 | 32 | 0 | 3 | 0 | 0 | 9 | not tried |
| 7 Ties | 37 | 32 | 1 | 3 | 0 | **1** | 0 | not tried |
| 8 Settle | 41 | 24 | 12 | 5 | 0 | 0 | 0 | 3 |
| 9 Outline | 47 | 24 | 17 | 4 | 0 | **2** | 7 | 0 |
| 10 Features | 80 | 34 | 26 | 20 | 0 | 0 | 0 | not tried |
| 10b Depth | 66 | 35 | 10 | 21 | 0 | 0 | 1 | 8 |
| 11 Check | 31 | 19 | 4 | 5 | 2 | **1** | 0 | not tried |
| 12 Report | 30 | 24 | 4 | 2 | 0 | 0 | 0 | 0 |

- **Slices 1, 5, 6, 9, 10 and 10b** have the cases for [the kinds of lines](https://github.com/mkinney/pdf2sc/issues/658) too, 115 of them. 45 of the 46 in slice 1 that are wrong without a mark are theirs: the program has words for whole, dashed and chain lines, and none for a phantom line, a stitch line, a break, a cutting plane or a line of symmetry. `python3 -I tools/score/kinds.py` counts them by kind.
- **Slices 5, 9, 10 and 10b** have 46 cases for [holes and key slots](https://github.com/mkinney/pdf2sc/issues/660). None is wrong without a mark. 18 end with a question where the drawing says all: countersinks, the word SF of a spotface, slots in a shaft, and some views in section. `python3 -I tools/score/shapes.py` counts them by shape.
- **Each slice but 2** has more cases for what was missing, such as rows of four views, breaks, boxed sizes, a hole in one wall of a tube, and sheets in inches that name no projection. `tools/score/cases.tsv` lists the cases that are not right today.
- **Slice 2** gains on the 13 made-up sheets whose letters are strokes without a name. That says how many such sheets are in the mix, not how common they are.
- **Slice 4** is the table of [what a text means](../tests/meaning/README.md), which holds slices 3 and 4 together. Its marks may stand at a right value or at a wrong one. "Asked" holds 48 texts there of which the reader says nothing, or that it only lists as a note.
- **Not tried** on real drawings: nobody has written down the true answer of that slice for them. For the set of 35 that is so for slices 9 and 10b too.
- Two true answers together gain most with 2 + 6 (22), 2 + 9 (20), 2 + 4 (17) and 2 + 10b (14); without slice 2 with 4 + 6 (13) and 6 + 9 (12). On real drawings with 10b + 8 (9).
- No single answer is enough for most of the set of 35: with the best one 26 of them still do not come out right.

### The order of work

By parts gained, real drawings before made-up ones:

1. **10b Depth**: 8 on real drawings
2. **5 Views**: 4 on real drawings, and a view that is lost without a mark
3. **8 Settle**, the projection: 3 on real drawings
4. **6 Places**: 9 on made-up sheets
5. **9 Outline**: 7 on made-up sheets, and 0 on the real ones where it was tried
6. **4 Statements**: 4 on made-up sheets
7. **2 Letters**: 13 on made-up sheets, once drawings with such letters count

What is WRONG without a mark (slices 1, 2, 3, 5, 7, 9 and 11) has to go whatever it gains.
