# Sheets that are built in the usual projection

[usual.py](usual.py) makes sheets whose lines fit both projections, in inches and in mm ([#636](https://github.com/mkinney/pdf2sc/issues/636)): a block with a hole beside its middle (`drilled`), one with a second hole from the front, whose mirror image is another part (`crossed`), and a turned disc with two unequal holes (`disc`). Beside them stand two that need no assumed projection: a plate that lies, which is its own mirror image when it is turned over (`flat`), and a block with a groove, whose lines prove the projection (`grooved`). Even seeds are drawn in third angle, odd ones in first:

```sh
python3 -I tests/sheets/usual.py --list                    # the sheets, and what has to come out
python3 -I tests/sheets/usual.py drilled-inch-silent       # usual-drilled-inch-silent-0.pdf and its two files, in target/sheets
```

| How | The sheet | What has to come out |
|---|---|---|
| `silent` | no word and no sign names the projection | in inches the part in third angle, with "check this" at its projection: the right one on even seeds; on odd seeds `crossed` becomes its mirror image, with that mark, and the others are the right part also then, for they are their own mirror images when they are turned over. In mm a question. `flat` and `grooved`: the right part, but for `grooved-inch-silent` with seed 0. That one is a question about something else today, "one size was not found on the drawing" |
| `other` | the same, and the view from the side is the one from the other side | the same |
| `both` | words name the first and the third angle | a question |
| `signs`, `row` | no word, and the signs of both angles: one over the other, or side by side (only in inches) | a question |
| `word`, `sign` | a word or the sign names the projection | the right part |

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft. 19 of these 40 sheets become the right part.
