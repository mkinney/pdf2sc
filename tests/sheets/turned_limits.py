"""Turned parts with a diameter that is given as two limits (#376): drawn at the upper one, the lower one, or at the plain size that is
beside both of them, while another diameter has no size. All parts and numbers are made up. Original code, no packages.
"""

import dataclasses

from lathe import TurnedPart, turned
from turned_view import Limits, long, wide

# The steps (diameter, how long), the two limits of the first one, its plain size, and how many digits its limits have. The limits are
# so far apart that the line of the plain size is more than 0.2 points of the paper away from the number that the part keeps.
SHAFTS = {"mm": (((36, 22), (24, 40), (14, 26)), (35.8, 35.6), 36, 2), "inch": (((1.5, 0.75), (1, 1.5), (0.625, 1.25)), (1.49, 1.48), 1.5, 3)}
WRONG = {"mm": 25, "inch": 1.0625}  # at the second step
LACKS = "one diameter has no size"


def shaft(unit, at, lacks=True, form="slash", said=None):
    """`at`: the first diameter is drawn at the "upper" limit, the "lower" one, or at the "plain" size. The one of the last step has no size
    when `lacks`. `said`: the number at the second step, when that is wrong."""
    steps, (upper, lower), plain, places = SHAFTS[unit]
    drawn = turned([({"upper": upper, "lower": lower, "plain": plain}[at], steps[0][1]), *steps[1:]])
    true = turned([(upper, steps[0][1]), *steps[1:]])  # the part keeps the first number that is written (decision 57)
    r, (a, b, c) = drawn.widest(), [s[1] for s in steps]
    limits = Limits("front", (0, 0, 0), (0, 0, 2 * r), "left", round=True, upper=upper, lower=lower, said=upper, places=places, form=form)
    sizes = [limits, wide(drawn, a + b / 2, "right", 1, said=said), long("front", (0, 0, 0), (a, 0, 0), "below"),
             long("front", (0, 0, 0), (a + b, 0, r - steps[1][0] / 2), "below", 1), long("front", (0, 0, 0), (a + b + c, 0, r - steps[2][0] / 2), "below", 2)]
    if not lacks:
        sizes.append(wide(drawn, a + b + c, "right"))
    return TurnedPart("LIMIT SHAFT", unit, "STEEL", ("front",), (), (), tuple(sizes), "a shaft with two limits", lathe=drawn, true=true)


def alone(unit):
    """No diameter has a size but the one with two limits."""
    whole = shaft(unit, "plain")
    return dataclasses.replace(whole, sizes=tuple(s for i, s in enumerate(whole.sizes) if i != 1))


def cases():
    """For each name: (what it is, what has to come out, the part, why it must ask)."""
    out = {}
    for unit in ("mm", "inch"):
        for at in ("upper", "lower", "plain"):
            out[f"limits-{at}-{unit}"] = f"two limits, drawn at the {at} size, and {LACKS}", "marked", shaft(unit, at), LACKS
        out[f"limits-stack-{unit}"] = f"two limits above each other, drawn at the plain size, and {LACKS}", "marked", shaft(unit, "plain", form="stack"), LACKS
        out[f"limits-all-{unit}"] = "two limits, drawn at the plain size, and no size is missing", "part", shaft(unit, "plain", lacks=False), None
        out[f"limits-wrong-{unit}"] = f"the same, but a plain size does not fit its line, and {LACKS}", "question", shaft(unit, "plain", said=WRONG[unit]), "a plain size is wrong"
        out[f"limits-alone-{unit}"] = "only the diameter with two limits has a size", "question", alone(unit), "nothing plain says the scale across the part"
    return out
