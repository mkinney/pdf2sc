"""Is what was read of a value of our own right (#529)? The judge knows the value from the generator and the answer from the reader, and shares no
code with either. Original code, no packages.

A value has parts: the size, its upper and its lower limit, each row of a note. Every part has to be read at its own place, so a 4 with a lower
limit of 0 beside it that is read as 40 is wrong: a text belongs to the one part that it is nearest to. A blank is not judged, nor whether an x is
small. A part that comes as several texts is right only when it is cut at its blanks, and is counted apart: nothing says that they belong together.

Each part is judged by itself, by the rule of tools/draftforge/judge.py: all that is wrong needs a mark of its own, and a mark at one size says
nothing of the one beside it. So a value is "wrong, marked" only when this holds for each wrong part: a text of it has a mark, and no sure text of it
says what is not there, as `94.` beside a doubtful 8 does for 94.8. A part that is lost has no text: it is marked only when each text of the value is.
"""

import math
import re

RIGHT, MARKED, PIECES, WRONG_MARKED, WRONG, NOTHING = VERDICTS = ("right", "right, marked", "right, in pieces", "wrong, marked", "WRONG", "nothing")
MARK = " (?)"  # behind a text that the reader has a doubt about, in what was read
DIGITS = tuple("0123456789.")
FAR = 1.0  # capitals: a text whose middle is farther from each part than this is no part of the value
SAME = str.maketrans({"×": "X", "x": "X", "−": "-", "–": "-", "⌀": "Ø", " ": None})


def plain(text):
    return text.translate(SAME)


def away(place, box):
    (x, y), (x0, y0, x1, y1) = place, box
    return math.hypot(max(x0 - x, 0, x - x1), max(y0 - y, 0, y - y1))


def cut_at_blanks(says, texts):
    """Do the texts make up the part, and is each cut where it has a blank?"""
    blanks, at, cuts = set(), 0, set()
    for c in says:
        if c == " ":
            blanks.add(at)
        else:
            at += 1
    at = 0
    for text in texts[:-1]:
        at += len(plain(text))
        cuts.add(at)
    return cuts <= blanks


def is_of(says, text):
    """Does the text stand in the part as it was read, with each of its numbers whole? `94.` is not of 94.8, and `-9` not of 9."""
    says, text = plain(says), plain(text)
    first, last = (r"(?<![\d.])" if text[:1] in DIGITS else "", r"(?![\d.])" if text[-1:] in DIGITS else "")
    return bool(text) and re.search(first + re.escape(text) + last, says) is not None


def is_right(says, some):
    letters = [t[0] for t in some]
    return plain(says) == plain("".join(letters)) and cut_at_blanks(says, letters)


def is_marked(says, some, whole):
    """Has this wrong part a mark of its own? `whole`: each text of the value has one."""
    return whole if not some else any(not t[1] for t in some) and all(is_of(says, t[0]) for t in some if t[1])


def judged(parts, asks, floor, texts):
    """(the verdict, what was read). `parts`: [(what it says, its box)]. `texts`: [(letters, is it sure, its middle)], in the places of the value as
    it is written. Below `floor` stands another text."""
    texts = [t for t in texts if t[2][1] > floor]
    near = [min(range(len(parts)), key=lambda i: away(t[2], parts[i][1])) for t in texts]
    mine = [[t for t, i in zip(texts, near) if i == part and away(t[2], parts[i][1]) <= FAR] for part in range(len(parts))]
    own = [t for some in mine for t in some]
    added = [t[0] for t in texts if t not in own and t[1] and any(c.isalnum() for c in t[0])]  # a sure text where nothing is written
    for some in mine:
        some.sort(key=lambda t: t[2][0])
    read = " ¦ ".join(" | ".join(t[0] + ("" if t[1] else MARK) for t in some) or "nothing" for some in mine) + "".join(f" + {a}" for a in added) if own or added else ""
    if not own and not added:
        return NOTHING, read
    if asks:  # two numbers over each other: whoever names one of them without a mark guessed
        return (WRONG if any(t[1] and any(c.isdigit() for c in t[0]) for t in own) or added else MARKED), read
    wrong = [(says, some) for (says, _), some in zip(parts, mine) if not is_right(says, some)]
    if added or wrong:
        marked = not added and all(is_marked(says, some, not any(t[1] for t in own)) for says, some in wrong)
        return (WRONG_MARKED if marked else WRONG), read
    return (PIECES if any(len(some) > 1 for some in mine) else RIGHT if all(t[1] for t in own) else MARKED), read
