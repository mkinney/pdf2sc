# Slice 10b: depth

**Its question:** how deep is each hole, step and slot? ([#318](https://github.com/mkinney/pdf2sc/issues/318), [decision](../../docs/decisions/317-features-slice.md))

It gets the `Sheet` and the `Features` of [slice 10](../10-features/README.md) and hands on `Depths`: for each feature a claim of `Reach`, which is `sheet::Depth` (how deep, and which witness said so) with where the feature begins and ends along its axis. Nobody uses the crate yet.

Depth has two witnesses, and they are kept apart: the words at the feature, and what another view shows of it.

| The words | A view | Then |
|---|---|---|
| say it | shows the same | taken |
| say it | is silent | taken |
| are silent | shows it with a number at its end | taken |
| are silent | shows it by lines only | taken from the drawing, marked |
| say it | shows something else | open: a question |
| say more than the part has there | is silent | open |
| say just as much as the part has there | is silent, or shows it through | through, marked |
| say a depth and THRU, or two depths | | open |
| only a note for all holes says it, and it says more than that | | taken, marked |
| are silent | is silent | through, marked ([201](../../docs/decisions/201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows)) |
| are silent, and a text at no feature speaks of a depth | is silent | open |
| are silent | has hidden lines, and none of this hole | open |

"Open" is the answer of the slice: whether the part is then built with a mark or not is the choice of the person, for the first user of the crate.

A depth goes by its own unit sign (`6 MM DEEP` on an inch sheet), else by the unit of the sheet; where the note has the other unit it is marked or open. A fraction without a sign on a sheet in mm (`↧3/8`) is in inches and marked, unless a view shows it in mm ([301](../../docs/decisions/301-unit-kinds.md)).

A counterbore or a spotface without a depth, a countersink without an angle and a hole that ends in the part with no number are open. A depth is no surer than what it was reckoned from: it takes over the doubts of its feature, of its mouths, and of the steps and rings that took material away on its line.

## How it is tried

```
cargo test                                     # the witnesses, the settled rules (tests/settled.rs), notes that were misread (tests/notes.rs)
cargo build --release --example depth          # then, from the root of the repository:
python3 -I slices/10b-depth/sheets/score.py            # each made-up part in each style, with the true input
python3 -I slices/10b-depth/sheets/score.py --damage   # the same with one size wrong, one gone, one view too many
```

**The numbers**, each made-up part in each style and each form of [notes.py](../../tests/sheets/notes.py), with 3 seeds:

| | right | right, marked | asked | wrong, marked | wrong without a mark |
|---|--:|--:|--:|--:|--:|
| 1449 whole sheets | 928 | 278 | 102 | 141 | **0** |
| 8694 damaged ones | 50 | 4930 | 2039 | 1675 | **0** |

336 of the whole sheets and 2016 of the damaged ones are those of notes.py; most of the wrong ones show a mouth in their note that is not drawn. The score also says of how many parts that are wrong and marked a mark stands at what is wrong, a hole with its mouths being one thing: all of them today. A mark that a feature took over from its view or from the body counts there too.

Not in it: the sheets with several parts. The hand-drawn, aged and photographed styles count as if the slices before had read each line where it was meant: what those slices would misread is not tried here. No real drawing was tried, because nothing makes the input of the slice from one yet.

The score ends with 1 when a sheet is wrong without a mark, when a doubt of the input is in neither answer, or when a sheet comes out otherwise than `sheets/known.json` says. `--sheets` names the folder of another `make.py`, say that of a branch with more parts and styles.

A part that is still right after a damage needs no mark: the damage did not reach it (a size of the body, which slice 9 has said already).
