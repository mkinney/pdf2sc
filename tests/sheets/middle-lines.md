# Sheets with middle lines

Three kinds of the [made-up sheets](README.md): sizes that run to a middle line, the same with a number that is a little off, and chain lines that are no axis.

## Sizes that run to a middle line

[middles.py](middles.py) makes plates and blocks whose sizes run to a middle line of the part, where no edge and no hole is ([#383](https://github.com/mkinney/pdf2sc/issues/383)), with the same three files:

```sh
python3 -I tests/sheets/middles.py --list                  # the forms, and what has to come out
python3 -I tests/sheets/middles.py two-lines --seed 1      # middle-two-lines-1.pdf and its two files, in target/sheets
```

An even seed is in mm, an odd one in inch, and two of four seeds have a view from the side too. The forms that begin with `off-` are counterexamples: the line, a hole or a step is 0.3 to 2 mm or 0.01 to 0.08 inch beside the middle, and no size says so. No part may come from them without a mark. In the forms that begin with `said-` one hole is 0.07 mm or 0.003 inch farther from the line than the other, so little that they look even, and a size for reference says so: its number has to win. In `note-between` only a note says it, in eight wordings, such as `HOLE PITCH 52.07`: two seeds after each other have the same one, in mm and in inch. No part may come from it without a mark. `plain-notes` has notes with numbers that are about something else, and has to give its part without a question: with a mark, because nobody guesses what a note means. [test_middles.py](../../plugin/importer/ci/test_middles.py) opens four of each with SolidCraft, and compares the volume and the place of each hole. It is red when a part is wrong, also with a mark where nothing is off, and when fewer than 40 of the 56 sheets with nothing off are right without a mark. The others are `plain-notes`, or ask about a text whose line the reader does not find or doubts.

## Numbers that are a little off

[slips.py](slips.py) makes plates with one number that is 0.2 to 1 mm off its line, in the scales 1:1, 1:2 and 1:5: at most 0.2 mm on the paper, so little that the built part can still look like the sheet. In 32 sheets it runs from a middle line or lies evenly about it, beside a right whole length. In 16 the sheet has the size from the line to the right end in place of the whole length, and that one or the one to the hole is off. In 8 the whole length itself is off, with a hole that has its size from the line. In 16 the number runs from the left end. The forms that begin with `right-` are the same without the slip.

```sh
python3 -I tests/sheets/slips.py --list                    # the forms, and what has to come out
python3 -I tests/sheets/slips.py line-pair --seed 1        # slip-line-pair-1.pdf and its two files, in target/sheets
```

[test_slips.py](../../plugin/importer/ci/test_slips.py) opens each with SolidCraft and both choices. A part with the wrong number is red unless this very size says that it does not fit its line, and so is a right number that says it.

## Chain lines that are no axis

[chains.py](chains.py) makes plates with chain lines that no hole explains ([#384](https://github.com/mkinney/pdf2sc/issues/384)): a box for a marking, lines through the middle of the plate, through a row of holes and between two equal ones, and one that shows nothing of these. In the forms that begin with `gone-` a hole of the part is not drawn, and only its middle lines are. No part may come from them without a mark.

```sh
python3 -I tests/sheets/chains.py --list                   # the forms, and what has to come out
python3 -I tests/sheets/chains.py gone-corner --seed 1     # chain-gone-corner-1.pdf and its two files, in target/sheets
```

In half of the seeds the lines go on beyond the view, in the others they end inside of it: the builder has looked at the two in different places. [test_middles.py](../../plugin/importer/ci/test_middles.py) opens them with `--of chains`; a sheet of a `gone-` form is right there when it asks or says "check this".
