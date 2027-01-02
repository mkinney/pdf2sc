# Sheets with a picture of a round part

Part of [the made-up sheets](README.md).

[round_pictures.py](round_pictures.py) makes sheets of a disc, a washer, a cap, a shaft and a bushing that have a picture of the part beside the views ([#637](https://github.com/mkinney/pdf2sc/issues/637)). Each circle is an ellipse there. The eye stands at a corner as most programs have it (`corner`), at a corner by chance (`aside`), or above the end, so that each ellipse lies level (`level`). Each ellipse is drawn as four curves (`curves`), as many short ones (`short`), as parts of circles (`arcs`), as one line of many steps (`steps`) or as single lines (`pieces`). The part has to come out, and the picture is named as left out.

```sh
python3 -I tests/sheets/round_pictures.py --list                  # the sheets, and what has to come out
python3 -I tests/sheets/round_pictures.py cap-corner-short        # round-pictures-cap-corner-short-0.pdf and its two files, in target/sheets
```

The `shaft-round` sheets have no picture. The narrow end of the shaft is behind its flange, and its size stands at the dashed circle. That is a part when the circle has a dash pattern (`pattern`). When each dash is a line or a curve of its own in the pen of the sizes (`strokes`, `arcs`), most are still a question. In the two `-other` sheets the view from the side shows a wider step than the size says: always a question.

[test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each of 30 sheets with SolidCraft: each part in each kind of line, from one of the three places.
