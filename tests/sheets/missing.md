# Made-up sheets on which one size is missing

Part of [the made-up sheets](README.md).

[missing.py](missing.py) makes sheets of a plate with round corners and two holes (`plate`), of a turned part with a collar (`turned`), of one with a tapped hole (`shoulder`) and of a block with two chamfers (`chamfer`), in mm and in inch ([#469](https://github.com/mkinney/pdf2sc/issues/469)):

```sh
python3 -I tests/sheets/missing.py --list                  # the sheets, and what has to come out
python3 -I tests/sheets/missing.py plate-mm-round          # missing-plate-mm-round-0.pdf and its two files, in target/sheets
```

The part and a mark have to come out when a size is not there (`round`, `place`, `corner`, `across`, `long`), when it has a line and no number (`lost`), when the view from the front has no size and lines up with the one from above (`other`), when another size has two limits and is drawn at one of them or beside both (`upper`, `lower`, `plain`), and when a drill ends at the shoulder of the part (`point`). Of `5 X 45.00°` the size is read and not measured (`angle`). A question has to come out when a size does not fit its line (`beyond`, `off`), when the view from the front has no size and other words say the thickness (`other-noted`: `T = 12`, `other-field`: the field MATERIAL), and when the sheet says NOT TO SCALE (`forbidden`, `other-forbidden`).

`plate-mm-field-wrong` and the like have no size for the thickness, and say something about the stock in the field MATERIAL (`field`) or as a note (`note`): the 12 mm or 1/2 inch of the plate (`right`), another number (`wrong`: `10 PLATE HOT ROLLED`), or the same in other words (`steel`, `unit`, `behind`, `flat`, `from`, `short`). Each has to be a question, or the part with a mark at its thickness that names these words whole. Only as a note: words of a finish, a heat treatment, a coat or a pressure with the stock in them (`anneal`, `case`, `zinc`, `finish`, `bar`), and a note whose number stands behind letter 120 (`longthk`, `longplate`, `longhrs`), which the mark cuts, but never its number. `other` has no such words, and its mark names none.

[test_missing.py](../../plugin/importer/ci/test_missing.py) opens two of each with SolidCraft, and twelve of each with `right` and `wrong`: the field was not read in some looks only.
