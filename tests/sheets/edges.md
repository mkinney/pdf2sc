# Sheets whose sizes go to the edge of a hole

[edges.py](edges.py) makes one plate with two holes whose sizes are given in the four ways that the paper of DraftForge names ([arXiv 2612.23643](https://arxiv.org/abs/2612.23643), figure 2): the same part each time ([#572](https://github.com/mkinney/pdf2sc/issues/572)). The plate and its numbers are our own. `python3 -I tests/sheets/edges.py --list` names the 42 forms.

| Form | What it shows | What has to come out |
|---|---|---|
| `baseline`, `chain`, `tangent`, `mixed` | all from one edge, from hole to hole, to the edges of the holes, mixed; also in inches (`inch-`) and as pictures at 150 dpi (`picture-`) | the part |
| `far-edge`, `edge-to-edge`, `near-to-far`, `middle-to-edge`, `from-edge` | to the other edge, and between two holes | the part |
| `both` | the middle and the edge of one hole | the part |
| `both-odd`, `says-middle`, `says-edge` | the two do not agree; the line goes to the one, and the number is that of the other | a question |
| `in-line`, `same-size`, `edge-at-middle`, `edge-near-middle`, `short-middle`, `short-edge` | two holes above each other, and middle lines that end at the round | the part |
| `same-edge`, `edge-only-at-middle` | one size to where two different holes have something | the part, marked |
| `bore-`, `slot-`, `small-` | a counterbore and its inner hole, the ends of a slot, a hole of 1.5 mm | the part |
| `tiny-edge`, `tiny-middle` | the edge and the middle of a hole of 0.3 mm: the two are one place on paper | the part, marked with both values |
| `tiny-edge-cut` | its edge beside a corner that is cut off by 0.1 mm, for which the sheet is looked at larger | the same mark |

[test_edges.py](../../plugin/importer/ci/test_edges.py) builds two of each with SolidCraft. There it is a fault too when the part is right and a size was not used, and when a size at the very small hole has another mark than its own. It names the five pictures that are not right today for other reasons. [test_edges.py](test_edges.py) beside the sheets checks them without a reader.
