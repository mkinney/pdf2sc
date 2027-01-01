# Sheets on which not each shape is a view

[causes.py](causes.py) makes sheets with one trouble each ([#301](https://github.com/mkinney/pdf2sc/issues/301)), with the same three files:

```sh
python3 -I tests/sheets/causes.py --list                   # the causes, and what has to come out
python3 -I tests/sheets/causes.py detail --seed 3          # detail-3.pdf and its two files, in target/sheets
python3 -I tests/sheets/causes.py pictured --dots 150      # as a clean picture of the screen, a PNG
```

| Cause | Its trouble | What has to come out |
|---|---|---|
| `detail` | a slot whose sizes stand only at an enlarged view of it | the part |
| `other-scale` | a view that stands there once more, twice as large | the part |
| `table` | a ruled table beside the views | the part |
| `one-width` | all lines have one width, and the arrow heads are drawn as lines | the part |
| `broken` | a turned part that is drawn broken | the part |
| `moved` | a view a few mm out of line | the part |
| `pictured` | three views and a shaded picture, in first and in third angle | the part |
| `in-pieces` | a view with a gap in its edges | the part, marked |
| `equal-plates` | two plates of one width in line, as two views are | a question |
| `equal-steps` | two parts of one height whose steps are equally high, each with all of its sizes, and one shaded picture | a question |
| `shortened` | a view that is drawn shorter than its size says, with a gap in its edges | a question, and the gap is named |
| `hatched` | a section with fine hatching beside the front view | the part; as a picture each view has its sketch |
| `hatched-detail` | the same with an enlarged view of a slot | the part; as a picture each view has its sketch |
| `far-off` | a view far out of line | a question |
| `a-view-more` | one view of another part | a question |
| `two-parts` | two whole parts, in one scale or in two | a question |

[test_causes.py](../../plugin/importer/ci/test_causes.py) opens four of each with SolidCraft.
