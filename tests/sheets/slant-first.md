# Bent lines from a zero edge whose slant begins at the part

[slant_first.py](slant_first.py) makes a plate with three holes whose sizes are counted from one zero edge, and draws the lines of one or more numbers bent ([#533](https://github.com/mkinney/pdf2sc/issues/533)). It writes the PDF and the truth of the part:

```sh
python3 -I tests/sheets/slant_first.py --list          # the forms, and what has to come out
python3 -I tests/sheets/slant_first.py fan --seed 2    # fan-2.pdf and its truth, in target/sheets
```

The eight seeds of a form are mm and inch, the numbers left of the view and below it, and a bend to each side. In the forms with `fan` a line ends level with the next hole. In the two with `says` the number is that of the bend and not that of the hole: they have to ask. In the two with `cut` no line bends, and straight lines touch the ends of cut corners. [test_slant_first.py](../../plugin/importer/ci/test_slant_first.py) opens all of them with SolidCraft.
