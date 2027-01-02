# Sheets with round bites at the rim

Part of [the made-up sheets](README.md).

[rims.py](rims.py) makes sheets of a turned part with a hub (`knob`) and of a round plate (`disc`) with 3, 4, 6 or 8 equal round bites around the rim, in mm and in inch ([#475](https://github.com/mkinney/pdf2sc/issues/475)). The note stands at one bite and says how many there are. The bites are arcs and no whole circles. `python3 -I tests/sheets/rims.py --list` names the sheets, and `rims.py knob-mm-8` makes one:

| How | The sheet | What has to come out |
|---|---|---|
| none | as it is drawn | the part |
| `rows` | the note has three rows, and its leader ends at the middle of a bite, beside the part | the part |
| `behind` | one bite is not drawn in the view of the end | a question |
| `larger` | one bite is a little larger | a question |
| `off` | one bite stands a little off the circle | a question |
| `aside` | one bite stands a little aside | a question |
| `more` | the note says one more than there are | a question |
| `ring` | as many holes as wide stand on a second circle | a question |

Some `knob` sheets have as many whole holes between the bites and the hub: in one flange (`holes`, and `holes-bare` without any hidden line: the part), or before a second flange that the bites do not reach (`two`, with the walls of the holes drawn in both: the part; `two-bare`, where the holes can go through one flange or both: a question). [test_laid.py](../../plugin/importer/ci/test_laid.py) opens two of each with SolidCraft. Of the 64 without whole holes that have to become a part, 4 are still a question: a short length between slashes, with its number in the line, is not read as one. Of the 24 with whole holes one is still a question: a round is not found where its size is marked.
