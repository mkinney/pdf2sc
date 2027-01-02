# Numbers at the end of a bent line

[bent.py](bent.py) makes plates with a narrow size whose number stands away from its place, at the end of a line that bends ([#419](https://github.com/mkinney/pdf2sc/issues/419)), with the same three files:

```sh
python3 -I tests/sheets/bent.py --list                     # the forms, and what has to come out
python3 -I tests/sheets/bent.py shoulder-15-two --seed 2   # shoulder-15-two-2.pdf and its two files, in target/sheets
```

| Form | What it is | What has to come out |
|---|---|---|
| `beside-03` to `beside-15` | the line ends 0.3, 0.6, 0.9, 1.2 or 1.5 letter heights beside the number | the part |
| `shoulder-…`, `under-…` | the same, with a short level piece before the number; the line ends under the middle of the number, or over it | the part |
| `…-two`, `…-units` | the same three with two rows: two limits, or the size in both units | the part |
| `between`, `between-other`, `between-same`, `nearer` | two grooves, and one number between the ends of their two lines | a question or a mark: one groove has no width |
| `stacked`, `stacked-near` | two numbers in two rows, a line to each from its own side | the part, or a question |

An even seed is in mm, an odd one in inch. In two of four seeds the number stands to the left. In the labels such a size has the points of its bent line as `bent`. [test_bent.py](../../plugin/importer/ci/test_bent.py) of the importer opens four of each with SolidCraft.
