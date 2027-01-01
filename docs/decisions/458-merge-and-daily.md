# 458: Quick tests on each merge, all of them once a day

**Status:** accepted ([record](https://github.com/mkinney/pdf2sc/pull/465#issuecomment-8272479961)), for [#458](https://github.com/mkinney/pdf2sc/issues/458): quick tests on each merge, the slow ones once a day with more tests than before, and the daily run on the timer of GitHub for now. A run on our own computer may come later ([comment](https://github.com/mkinney/pdf2sc/issues/458#issuecomment-8268624747)). The record names no sheets: which ones leave the merge is the work of this file.

The tests grew until a job came to its limit. GitHub cuts such a job off and calls it "cancelled", which looks as if a person had stopped it: on 2026-12-31 the job `open` on `main` and the daily run were cut off, and nobody was told.

## What goes where

[tests/groups.json](../../tests/groups.json) is the one list of all groups of tests: what each one is, its command, its sheets, its measured minutes, the job that runs it on a merge, and its form once a day. `python3 scripts/groups.py list` prints it with the sums.

- **On each merge** runs what finds a fault of a kind that was there before. A group stays whole when it is short. Of a long one these sheets stay, by name, in [sharp.json](../../plugin/importer/ci/sharp.json): each that came wrong with an older version ([list](#wrong-once)); one of each form that the sheet maker knows; and one in first angle of each form that has it, because a mirrored part comes from those. [test_sharp.py](../../plugin/importer/ci/test_sharp.py) is red when one of them is missing.
- **Once a day** each group runs at its full size, and with new made-up sheets. The seed is the number of the day, and the same seed makes the same sheets.
- **With a pull request that changes what a long group tests** that group runs at its full size too, by the `paths` in the list ([made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml)). No label: one that a person has to think of is forgotten. For all other cases there is the run by hand.
- **Nothing moves by feeling.** A group goes to the daily run, or gets a smaller form on a merge, for its measured minutes. They stand in the list, and the run shows the slowest ten.

When a fault is repaired, its sheet goes into `sharp.json` and into the list below in the same pull request, when its group is not whole on a merge.

## Wrong once

The sheets that gave a wrong part, or a part where a question was due, in `main` or in an earlier form of a pull request that is merged now. Found in the answers and reviews of the pull requests, and then by running today's sheets with the package that CI built from each of those heads. Each row has its sheets by name. `test_sharp.py` checks that each one runs on each merge, and is red for a row without names.

| Where it is told | What came | Sheets |
|---|---|---|
| [#395](https://github.com/mkinney/pdf2sc/pull/395), for #382 | a flat plate, at once or after a typed thickness | `plates: short-slope-below-letter 2, short-slope-below-letter 3, short-slope-below-odd 2, short-slope-below-odd 3, side-channel-below-letter 2, side-channel-below-letter 3, side-channel-below-odd 2, side-channel-below-odd 3, side-short-slope-below-letter 2, side-short-slope-below-letter 3, side-short-slope-below-odd 2, side-short-slope-below-odd 3, side-slope-letter 2, side-slope-letter 3, side-slope-odd 2, side-slope-odd 3, side-slope-tall-letter 0, side-slope-tall-letter 1, side-slope-tall-letter 2, side-slope-tall-letter 3, side-slope-tall-odd 0, side-slope-tall-odd 2, side-slope-tall-odd 3, side-step-below-letter 2, side-step-below-letter 3, side-step-below-odd 2, side-step-below-odd 3, side-step-below-tall-letter 2, side-step-below-tall-letter 3, side-step-below-tall-odd 2, slope-letter 0, slope-letter 1, slope-letter 2, slope-letter 3, slope-odd 0, slope-odd 1, slope-odd 2, slope-odd 3, slope-tall-letter 0, slope-tall-letter 1, slope-tall-letter 2, slope-tall-letter 3, slope-tall-odd 2, slope-tall-odd 3` |
| [#395, NIT 4 of the review](https://github.com/mkinney/pdf2sc/pull/395#issuecomment-8248823848) | the right block, and the odd size is only named as not used. So it is today | `plates: part-slope-odd 1, side-slope-tall-odd 1, slope-tall-odd 0, slope-tall-odd 1, step-odd 3` |
| [#396, first form](https://github.com/mkinney/pdf2sc/pull/396#issuecomment-8250235393), for #362 | a step for a slanted face, without a mark | `levels: slanted-back-holes 0, slanted-back-holes 2, slanted-back-holes 3, either-back-holes 0, slanted edge front-above holes 3, slanted edge front-side holes 11` |
| the same | a floor that no view shows, at a wrong height | `levels: unseen-floor 0, unseen-floor 3` |
| [#399, first form](https://github.com/mkinney/pdf2sc/pull/399#issuecomment-8249916308), for #367 | the part without a hole, and nothing named the hole | `crowded: logo cover 0 large, logo cover 0 small, frame cover 0 large, frame cover 0 small, all cover 0 large, all cover 0 small` |
| [#399, second form](https://github.com/mkinney/pdf2sc/pull/399#issuecomment-8251442008) | the same beside a long note | `crowded: words cover 0 large, words cover 0 small` |
| the same | turns left out without a question | `crowded: turns cover 0, turns cover 1, turns sleeve 0, turns sleeve 1, all cover 0, all cover 1, all sleeve 0, all sleeve 1` |
| [#402, first form](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8252773001), for #375 | holes just beside the middle: the mirrored part, or one that had to ask | `laid: eitherway beside-mm-fits 0, eitherway beside-mm-fits 1, eitherway beside-inch-fits 0, eitherway beside-inch-fits 1` |
| the same | a sheet with a section, with the projection guessed | `laid: eitherway cut-mm-fits 0, eitherway cut-mm-fits 1, eitherway cut-inch-fits 0, eitherway cut-inch-fits 1, eitherway cut-mm-behind 0, eitherway cut-mm-behind 1, eitherway cut-inch-behind 0, eitherway cut-inch-behind 1, eitherway saddle-mm-fits 0, eitherway saddle-mm-fits 1` |
| the same, for #373 | the part without a narrow slot, and no row named it | `laid: meeting slant-mm-slot 0, meeting slant-mm-slot 1, meeting slant-inch-slot 0, meeting slant-inch-slot 1` |
| [#402, second form](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8256868051) | the section in another scale, with the projection guessed | `laid: eitherway saddle-mm-half-beside 0, eitherway saddle-mm-half-beside 1, eitherway saddle-mm-half-elsewhere 0, eitherway saddle-mm-half-elsewhere 1, eitherway saddle-mm-half-sized 0, eitherway saddle-mm-half-sized 1, eitherway saddle-mm-larger-beside 0, eitherway saddle-mm-larger-beside 1, eitherway saddle-mm-larger-elsewhere 0, eitherway saddle-mm-larger-elsewhere 1, eitherway saddle-mm-larger-sized 0, eitherway saddle-mm-larger-sized 1, eitherway saddle-mm-double-beside 0, eitherway saddle-mm-double-elsewhere 0, eitherway saddle-mm-double-elsewhere 1, eitherway saddle-mm-double-sized 0` |
| [#338](https://github.com/mkinney/pdf2sc/pull/338), for #301 | what sheet 2 shows is missing, or the flat blank for the bent part, without a mark | `hunt: two-sheets-hidden, two-sheets-hidden-said, one-of-two, fold-line, fold-up, roll-rad` |
| [#350](https://github.com/mkinney/pdf2sc/pull/350), for #78 | a bar without its small slanted side, and no mark | `bars: chamfer-0.6mm-1to2-lean, chamfer-0.6mm-1to2-full, chamfer-0.024in-1to2-lean, chamfer-0.024in-1to2-full` |
| the same | the same with a mark | `bars: trapezoid-0.2mm-2to1-lean, trapezoid-0.4mm-1to1-lean, trapezoid-0.6mm-1to2-lean, trapezoid-0.6mm-1to2-full, trapezoid-0.008in-2to1-lean, trapezoid-0.016in-1to1-lean, trapezoid-0.024in-1to2-lean, trapezoid-0.024in-1to2-full, chamfer-0.2mm-2to1-lean, chamfer-0.2mm-5to1-lean, chamfer-0.4mm-1to1-lean, chamfer-0.4mm-2to1-lean, chamfer-0.6mm-1to1-lean, chamfer-1mm-1to2-lean, chamfer-1mm-1to1-lean, chamfer-2mm-1to2-lean, chamfer-0.008in-2to1-lean, chamfer-0.008in-5to1-lean, chamfer-0.016in-1to1-lean, chamfer-0.016in-2to1-lean, chamfer-0.024in-1to1-lean, chamfer-0.04in-1to2-lean, chamfer-0.04in-1to1-lean, chamfer-0.08in-1to2-lean` |
| [#350, first form](https://github.com/mkinney/pdf2sc/pull/350#issuecomment-8237667776) | a blind hole came out through, 40 of 40 | `floors: blind-0, blind-1, blind-2, blind-3, blind-4, blind-5, blind-6, blind-7, blind-8, blind-9, blind-10, blind-11, blind-12, blind-13, blind-14, blind-15, blind-16, blind-17, blind-18, blind-19, blind-20, blind-21, blind-22, blind-23, blind-24, blind-25, blind-26, blind-27, blind-28, blind-29, blind-30, blind-31, blind-32, blind-33, blind-34, blind-35, blind-36, blind-37, blind-38, blind-39` |

The other merged pull requests up to a3c4fa0b name no wrong made-up sheet of a group that is smaller on a merge.

`laid` and `hunt` are whole on each merge now: all forms of `laid` have a sheet in first angle, which is half of the group, and both are short (1.6 and 0.4 minutes).

## Limits

- The groups of a job take half of its limit at most, by their measured minutes. [scripts/test_groups.py](../../scripts/test_groups.py) is red when they take more.
- `sheets` in the list is a lower bound: how many a group had when the number was written. It stays when sheets are added, so that two pull requests do not clash there ([#600](https://github.com/mkinney/pdf2sc/issues/600)); the run counts them and prints the number. A group that ran fewer is red, also when all of them were right: a test that loses its sheets would stay green. Where new seeds can leave out a few, `least` says how many have to be there.
- Each group has a budget on a merge (`most`). When it is over, the run says so at that moment and names the group. That is a warning, because a runner can be slow.
- [groups.py](../../scripts/groups.py) ends a group three minutes before the job comes to its limit. Then the job is red, which everybody sees, and not "cancelled".

## Once a day

[made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml) runs it on GitHub's own timer: each day at 04:47 UTC, only on `main` of this repository, and in no fork. It takes about 18 minutes and costs nothing, because the repository is public, and [tell.yml](../../.github/workflows/tell.yml) tells a red run at once. It runs also when `main` did not change since the last green one: the new sheets are the point. GitHub can start a timer late, and [turns it off](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule) after 60 days without activity in the repository.

[scripts/daily.py](../../scripts/daily.py) does the work, and is the same script on any computer. A timer on our own can come later, for more sheets than 45 minutes have room for; it is not part of this.

```sh
python3 scripts/daily.py <folder> --cores 4 --seed 20818     # writes <folder>/result.json
python3 scripts/daily_issue.py <folder>/result.json --dry     # prints the text of the issue, or that there is nothing to tell
```

It tests the commit that is checked out, in a copy of its own, without a token. The result has each group as "green", "red" or "cut", and each red sheet with the command that makes it again. Every group is "cut" in it until it has run, so the file is true also when the computer goes off.

**Who tells it.** [tell.yml](../../.github/workflows/tell.yml), when a run of CI, Pages or Made-up sheets on `main` is red or was cut off. One issue is open at a time, and each further run is a comment there. Red runs that end close together wait for their turn, up to 100, and a green one takes no place ([`queue: max`](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)). What GitHub says about the whole run is enough for a text, also when it names no job or does not answer; each question is asked once more when it fails. When the script runs on another computer, whoever starts it sends the text. Only one small job can write, and only issues. It has no code of the repository, and names and lines of logs stand in the text as code only.

New seeds for the scanner fuzz can find a text that is read wrong. That is no fault of the commit, so the group stays green, as before; the finds stand in `result.json` under `finds`, each with the command that makes it a fixed case.

So it is with the new blocks and plates of `plates-new` ([#531](https://github.com/mkinney/pdf2sc/issues/531)): a sheet that gives no part and a reason where the fixed seeds give the part, or the name of a view, stands under `finds`, with its seed. The group is red for a wrong part, a flat plate, a crash, a hang or too few sheets. The fixed seeds stay as strict as they were.

## A release

[plugin-release.yml](../../.github/workflows/plugin-release.yml) goes on only when the workflow "Made-up sheets" is green for the same commit. A person starts that run: Actions > Made-up sheets > Run workflow > Use workflow from: the tag. Or:

```sh
gh workflow run made-up-sheets.yml --ref v0.2.0
```

The run of the timer does not count for this, because it is on the newest `main` and not on the tag. Nor does one on another computer: GitHub has no record of it.

## Dropped

- No timer until our own computer has one: days without a full run, and nobody would see that they are missing.
- No run on a day without a change: the same commit gets other sheets each day.
- An issue for each red day: after a week nobody reads them.
- A smaller set by chance on each merge: the same commit has to give the same answer.
- Step sheets in the daily run. They need [build123d](415-kernel-for-tests.md), and run at full size when their files change.

## The price

A change can make a sheet worse that only the daily run has. It is found a day later, and the report names the commits since the last green run.

**Cost to change:** small. A group moves by its lines in the list.
