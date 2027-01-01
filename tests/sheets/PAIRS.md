# The same sheet with text and with drawn letters

[pairs.py](pairs.py) makes each sheet twice or three times ([#492](https://github.com/mkinney/pdf2sc/issues/492)): with text, and with the same words as filled outlines or as single strokes. Nothing else differs, so both have to give the same sizes.

```sh
python3 -I tests/sheets/pairs.py --out target/pairs --count 48                                          # the pairs
python3 -I tests/sheets/pairs.py --out target/pairs --judge target/release/examples/sizes --all         # how many sizes are the same, and which are not
```

`outlines` are those of eight typefaces of `tests/charts/fonts` ([outlines.py](outlines.py)), in their own width, at 0.8 and at 0.6 of it, since many CAD programs write narrow letters. `filled` and `lines` are the letters of `letters.py`. CI makes 48 and stops when fewer than 95 % of the sizes are the same, or when one differs without a mark of its own (`--strict`). One pair is kept in [../drawn-letters](../drawn-letters).

[pairs_draftforge.py](pairs_draftforge.py) does the same with the eight sheets of [DraftForge](../draftforge/README.md), a style that is not ours: each line of their text becomes the outlines of each of the eight typefaces, and everything else in the file stays. That gives 64 pairs in `target/draftforge-pairs`, for the same judge and the same limit in CI. In `outlines` each letter is a path of its own, in `words` each line of text is one, in the units of the page, as SolidCraft writes it. `words` leaves the stencil out: its letters are in pieces, and a path that is a whole word does not say which pieces belong together, so most of its sizes are not read, or are wrong with a mark.
