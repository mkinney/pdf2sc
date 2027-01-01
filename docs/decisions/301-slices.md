# 301: The work is split into slices, and the code follows the split

**Status: the split is decided by the owner** on 2026-12-29: the work is divided into the slices #308 to #320, and after the two bundles of finished branches this is how the work goes on ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200642513)). The same comment settles four details, which stand under "Settled details"; the fourth, the limit on open pull requests, was changed on 2026-12-31. The rest was proposed with [#321](https://github.com/mkinney/pdf2sc/pull/321), which added this file: nothing in it is decided by the owner but what has a link.

What was recorded before: the plan with twelve slices was taken over, with depth as a slice of its own, doubts that are handed on and never dropped, a score for each slice alone, and new files only until the open pull requests are in ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416)). After the first measurement the order changed: views and the projection first, then the outline, then the ties witness is joined ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198406463)).

This file has the rules that make the split hold in the code. For a first look at the way from the drawing to the part, read [the architecture page](../architecture.md).

## Settled details

- **The folders** are `slices/NN-name/`, as in the table below. They stand outside of `reader/` and `plugin/`, because the plugin has a lock file and a release of its own, and both use the slices.
- **The projection:** slice 5 says which projections the views fit, and slice 8 chooses.
- **A pull request that must touch two slices** says in its text which ones and why, and its reviewer checks that reason. There is no label that only the owner can set.
- **There is no limit on open pull requests** ([decided on 2026-12-31](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8248500944), after the comment above; it was five at first, because everybody changed the same files). `AGENTS.md` says what happens when two clash.

## The slices

Each slice has one question, one input and one output, its own tests and its own score. Its issue is its board.

| Slice | Its question | It hands on | Folder | Issue |
|---|---|---|---|---|
| 1 Page | What is drawn? | `reader::Page` | `slices/01-page/` | [#308](https://github.com/mkinney/pdf2sc/issues/308) |
| 2 Letters | Which letters, where the PDF names none? | `Text` with `alts` | `slices/02-letters/` | [#309](https://github.com/mkinney/pdf2sc/issues/309) |
| 3 Texts | Which pieces are one text, of what kind? | `Run` with its `Kind` | `slices/03-texts/` | [#310](https://github.com/mkinney/pdf2sc/issues/310) |
| 4 Statements | What does one text say by itself? | `Reading`, `UnitSign` | `slices/04-statements/` | [#311](https://github.com/mkinney/pdf2sc/issues/311) |
| 5 Views | Which lines are which view of which part? | `Views` | `slices/05-views/` | [#312](https://github.com/mkinney/pdf2sc/issues/312) |
| 6 Places | Which arrows and thin lines mark which two places? | `Span` | `slices/06-places/` | [#313](https://github.com/mkinney/pdf2sc/issues/313) |
| 7 Ties | Which statement belongs to which place? | `Tied` | `slices/07-ties/` | [#314](https://github.com/mkinney/pdf2sc/issues/314) |
| 8 Settle | Which unit, scale and projection make the most ties fit? | `Settled` | `slices/08-settle/` | [#315](https://github.com/mkinney/pdf2sc/issues/315) |
| 9 Outline | What kind of part, how large outside? | `Body` | `slices/09-outline/` | [#316](https://github.com/mkinney/pdf2sc/issues/316) |
| 10 Features | Which holes and steps, and where? | `build::plan::Plan`, for now | `slices/10-features/` | [#317](https://github.com/mkinney/pdf2sc/issues/317) |
| 10b Depth | How deep is each hole and step? | `Depth` | `slices/10b-depth/` | [#318](https://github.com/mkinney/pdf2sc/issues/318) |
| 11 Check | Does the part, drawn again, show the sheet? | a verdict, not a type yet | `slices/11-check/` | [#319](https://github.com/mkinney/pdf2sc/issues/319) |
| 12 Report, design | What does the person hear, what does SolidCraft get? | the report and the design | `slices/12-report/` | [#320](https://github.com/mkinney/pdf2sc/issues/320) |

A folder holds all of its slice: `src/` (a crate), `tests/`, `sheets/` with its test sheets and what is known to fail, and `changes/` with one file for each change. The types between the slices are in `sheet/`. The numbers stay as they are in #301, so depth is 10b and no other slice gets a new number.

Until a slice has its folder, [slices/today.tsv](../../slices/today.tsv) says for each file of `reader/src/`, `reader/src/scan/`, `reader/src/sizes/`, `plugin/src/build/` and `plugin/importer/src/`, and for some tests in `reader/tests/`, which slice it belongs to: 416 files, each in one line. The files that the plan does not name were sorted by their first line, by an agent, and two lines differ from the plan on purpose: `symbol.rs` and `symbol_alone.rs` read the sign of the projection and are in slice 5, not 2; `meets.rs` finds closed shapes and is in slice 5, not 11. Thirty-two files and a test are the one road through all slices (`read.rs`, `mod.rs`, `lib.rs`, `plan.rs` and their like, and `pattern.rs` and `num.rs`, which know nothing of drawings) and belong to none.

## The rules

1. **A seam is a type.** What one slice hands to the next is a type of the crate `sheet`. The made-up sheets write the same facts as truth in their labels, so the true answer of a slice can go in where its output would. A change of a seam type is a pull request of its own.
2. **A doubt is data.** Each thing handed on is a `Claim`: the value taken, the other candidates, the margin to the second best, and its doubts, each with the slice that raised it. A narrow margin is one of the doubts, so a claim that is made from a narrow one is not sure either. There is no percent: a claim is sure when nothing else fits or the next one is clearly worse, and nothing is open. A slice adds doubts and never drops one. Only Settle and Check close one, and write by what.
3. **One test for all.** `sheet::lost` gets what went into a slice, what came out and what was closed, and names each doubt that is in neither. Each slice calls it in its own tests. The fields of a claim are not public, so a doubt leaves a claim only by `close`, which writes it into the list, or by `into_parts`, where `lost` finds it.
4. **Score alone.** A slice is scored with the true answer of all slices before it: right, right and marked, asked, wrong and marked, wrong without a mark. The last one is 0 in each slice, or CI is red.
5. **Not back.** Slices 1 to 7 run once and hand on candidates. Settle tries the few readings of the whole sheet side by side. No slice calls an earlier one again: it would have no input that a test can hold still. In the code of today earlier slices still use later ones: [slices/ahead.txt](../../slices/ahead.txt) counts these uses for each pair of files, and [scripts/ahead.py](../../scripts/ahead.py) keeps the list from growing, in the CI job `rules` ([#328](https://github.com/mkinney/pdf2sc/issues/328)). It reads the code without the compiler, so it does not see a field of a type, nor a method whose name several files have.
6. **One pull request, one slice.** See below.

## The CI rule: one pull request, one slice

A pull request changes files of one slice. One that must touch two gives its reason, as settled above. [scripts/one_slice.py](../../scripts/one_slice.py) says which slices a change touches, from `slices/today.tsv` and later from the folder.

- What is in no slice is free: documents, the workflows, the made-up sheets that all slices use, the web page, the send service.
- The road is a class of its own: a change of `read.rs` or `plan.rs` is not made together with a change of a slice.
- A list of modules (`mod.rs`, `lib.rs`) that only got a line `mod x;` does not count, as long as a new file needs one.
- A change in `sheet/` may touch every slice, because who uses a type has to follow it. So it is alone, and seen by all.

**Not switched on.** Tried on the branches that wait: those with new files only pass (`issue-301-signs`, `-ties`, `-outline`), and `issue-301-views` touches 8 slices, `-silent` 7, `-sanity` 5 and `issue-288-fast` 5. They were written before there were slices, and to cut them up now would cost more than it gives. The rule begins when they are in. Then one step in `ci.yml` runs the script for each pull request. The script ends with 1 for two slices, so that step also has to let a pull request through that says which two and why.

## The lists that every pull request touches

`plugin/CHANGELOG.md`, `tests/sheets/known.json` and the lists of modules are where pull requests of different slices meet. The plan has one file for each change and for each known sheet, with a script that gathers them (its step 8).

- [scripts/gather.py](../../scripts/gather.py) is that script. A change is one small file with its rows for the changelog, and the rows are gathered in the order of the names of the files, so that the list is the same whichever pull request is merged first. A known sheet `block/tidy` is the file `block/tidy.json`. `split` writes the list of today into such files, and the test holds that they say the same when they are gathered again.
- **The changelog is switched** ([#600](https://github.com/mkinney/pdf2sc/issues/600)): a change is a file in `plugin/changes/`, and `plugin/ci/release.py` gathers them for a release. `plugin/CHANGELOG.md` keeps the rows that it had.
- **The known sheets are not switched yet.** `test_styles.py` reads `known.json`, which open pull requests touch. `tests/sheets/known/` is proposed as the folder, until each slice has its own.
- **`slices/today.tsv` has one line for each file**, sorted ([#393](https://github.com/mkinney/pdf2sc/issues/393)). Until then it was `slices/today.txt`, with one long line for many files. A pull request that still brings that one clashes with `main` once: keep its `today.txt`, run `python3 -I scripts/one_slice.py --write`, which takes its lines into the new list and the old list away, and commit both.
- The lists of modules end when each slice is a crate.

## The way there

| Step | State |
|---|---|
| The board: an issue for each slice, the table in #301 | done |
| The crate `sheet` with `Claim`, the seam types and the test that no doubt gets lost; nobody uses it | [#321](https://github.com/mkinney/pdf2sc/pull/321) |
| `slices/today.txt` (now `today.tsv`) and the script of the CI rule, not switched on | [#321](https://github.com/mkinney/pdf2sc/pull/321) |
| The script that gathers one file for each change and each known sheet | [#321](https://github.com/mkinney/pdf2sc/pull/321) |
| The release reads the gathered changes | [#600](https://github.com/mkinney/pdf2sc/issues/600) |
| `read()` of the reader is five public functions, each of which shows what it found in the seam types; the same output byte for byte | [#324](https://github.com/mkinney/pdf2sc/pull/324) |
| `test_styles.py` reads the gathered sheets; `known.json` goes | after that |
| Views before the ties, from lines alone; `Settled` as the one place for unit, scale and projection; the importer hands claims to the builder | steps 4 to 6 of the plan |
| Each slice a crate in its folder; the CI rule on | step 7 of the plan |

## Why the crate is as it is

- **No dependency, and the doubt is a parameter.** Every slice will depend on `sheet`, so it depends on nothing. `Claim<T, D>` takes the list of doubts as `D`: today that is the reader's `sizes::Doubt` with its sentences for the person. When a slice outside of the reader raises doubts, that list moves into `sheet`, in a pull request of its own.
- **A member of the workspace since the reader uses it.** Before, it was a workspace of its own, so that the pull request that added it had new files only.
- **Plain facts in the seam types.** They follow the labels of the made-up sheets: a box is left, top, right, bottom; a place is in points from the top left corner. `Span` has the places that are meant, not the tips of the arrows. `Reading` says for what it holds, which is where values that stand elsewhere go: a letter with a table and a note for all holes are read by slice 4 and tied by slice 7.
- **Three slices have no type yet.** The steps that build a part, the verdict of the check and the report get theirs when their slice is cut out. A type that nobody has used is a guess.
- **The name `Claim`** is also used on two branches that wait, for other things: the numbers that ask for a place (`issue-301-ties`) and a length with its witnesses (`issue-301-outline`). They are private there. Each gets a name of its own when it meets the seam.

## Still open, for the owner

The numbers "done for a first usable release" in the thirteen issues are proposals.

**Dropped.** A label that only the owner can set, for a pull request that touches two slices: the reviewer checks the reason instead. The slices as folders inside `reader/` and `plugin/`. The choice of the projection in slice 5. One crate for each slice now: each move of a file collides with the open pull requests. A percent for how sure a claim is: two witnesses that agree are sure, two that differ are a mark. A doubt as a sentence: code would steer by its words, as the plan found it doing today in two places. A slice that may drop a doubt that it thinks is answered: only the two that see the whole sheet may, and they write by what.

**Cost to change.** Small today: new files, no user. It grows with each slice that uses a seam type; from then on a seam is a format that others depend on, and its change is a decision.
