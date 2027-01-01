"""Made-up sheets for the hunt (#301), fifth batch: a sheet that names no unit and has a note with the word of the other unit, and
a bore that a sheet without hidden lines gives only by a leader. Each gives (the sheet, the truth). All parts are made up; none is
a real part or a size from a standard. Original code; draws with tests/drawings/pen.py.
"""

from cases1 import INCH, middle, truth
from cases4 import USUAL, bar
from sheets import DEEP, DIA, box, cone, dashed, pen, rod, sheet


def inch_plate(notes, about):
    """A plate of 4.50 x 2.50 x .25 inch with a hole of .50 at 1:1. No word names its unit, as on most older sheets in inches."""
    def draw():
        s = pen.Sheet(size=11, unit=pen.INCH)
        s.frame([("TITLE", "PLATE"), *USUAL], notes=("MADE UP. NO REAL PART.", *notes))
        s.view(170, 250)
        box(s, 4.5, 2.5)
        s.hole(2.25, 1.25, 0.5)
        s.leader(2.25, 1.25, 0.25, 50, 30, f"{DIA}.500 THRU", 0.5, drop=50)
        s.across((0, 0), (4.5, 0), -60, "4.500", 4.5)
        s.across((0, 0), (2.25, 0), -34, "2.250", 2.25)
        s.across((0, 0), (0, 2.5), 60, "2.500", 2.5)
        s.across((0, 0), (0, 1.25), 34, "1.250", 1.25)
        s.view(560, 250)
        box(s, 0.25, 2.5)
        dashed(s, ((0, 1), (0.25, 1)), ((0, 1.5), (0.25, 1.5)))
        s.across((0, 0), (0.25, 0), -34, ".250", 0.25)
        return s, truth(about, 4.5 * 2.5 * 0.25 - rod(0.5, 0.25), (4.5, 0.25, 2.5), k=INCH)
    return draw


def inch_block(notes, about, cells=()):
    """A block of 4.50 x 2.50 x 1.25 inch at 1:1. Only its numbers, its notes and these cells speak of a unit: the title block has no scale."""
    def draw():
        s = pen.Sheet(size=11, unit=pen.INCH)
        s.frame([("TITLE", "BLOCK"), ("PROJECTION", "THIRD ANGLE"), *cells], notes=("MADE UP. NO REAL PART.", *notes))
        s.view(170, 250)
        box(s, 4.5, 2.5)
        s.across((0, 0), (4.5, 0), -60, "4.50", 4.5)
        s.across((0, 0), (0, 2.5), 60, "2.50", 2.5)
        s.view(560, 250)
        box(s, 1.25, 2.5)
        s.across((0, 0), (1.25, 0), -34, "1.25", 1.25)
        return s, truth(about, 4.5 * 2.5 * 1.25, (4.5, 1.25, 2.5), k=INCH)
    return draw


def bush():
    """A bush of 40 x 50 in one view from outside. Its bore of 16 is given by a leader at its end, as on a sheet without hidden lines."""
    s = sheet("BUSH").view(170, 250)
    box(s, 50, 40)
    middle(s, (-4, 20), (54, 20))
    s.across((0, 0), (50, 0), -34, "50", 50)
    s.across((0, 0), (0, 40), 40, f"{DIA}40", 40, kind="diameter")
    s.leader(50, 20, 0, 35, 40, f"{DIA}16 THRU", 16, drop=40)
    return s, truth("the bush has a bore of 16 right through", rod(40, 50) - rod(16, 50), (50, 40, 40))


def drilled_pin():
    """The pin in one view, with a hole of 6 in the middle of its end, 12 deep, given by a leader there."""
    s = sheet("PIN").view(150, 260)
    box(s, 40, 30)
    s.edge([(40, 5), (88, 5), (90, 7), (90, 23), (88, 25), (40, 25)])
    s.edge([(88, 5), (88, 25)])
    middle(s, (-4, 15), (94, 15))
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((90, 7), (90, 23), -60, f"{DIA}16", 16, kind="diameter")
    s.across((90, 5), (90, 25), -100, f"{DIA}20", 20, kind="diameter")
    s.across((88, 25), (90, 25), 34, "2", 2, narrow=True)
    s.leader(90, 15, 0, 40, 40, f"{DIA}6 {DEEP}12", 6, drop=60)
    return s, truth("the pin has a hole of 6 in its end, 12 deep", rod(30, 40) + rod(20, 48) + cone(20, 16, 2) - rod(6, 12), (90, 30, 30))


FILM = "3. FILM THICKNESS IN MM: 0.02 TO 0.05."
BROKEN = ("2. TIGHTEN SCREWS TO 25 POUND-INCHES.", "3. PLATING THICKNESS 0.005", "MILLIMETERS.")
CASES = {
    "inch-plain": inch_plate((), "inches, and no word names the unit"),
    "inch-plating-mm": inch_plate(("2. PLATING THICKNESS 0.005 MILLIMETERS MINIMUM.",), "inches; a note gives the plating in millimeters"),
    "inch-screw-mm": inch_plate(("2. FOR SCREWS OF 6 MM.",), "inches; a note names a screw in mm"),
    "inch-film-mm": inch_plate(("2. FILM THICKNESS IN MM: 0.02 TO 0.05.",), "inches; a note gives a film in mm"),
    "inch-tolerance-film": inch_block(("2. TOLERANCES ±0.005 INCHES.", FILM), "inches, as the general tolerance; a note gives a film in mm"),
    "inch-amount-film": inch_block(("2. PLATING THICKNESS 0.0002 INCHES.", FILM), "inches; one note gives a plating in inches, one a film in mm"),
    "inch-torque-screw": inch_block(("2. TIGHTEN SCREWS TO 25 POUND-INCHES.", "3. SCREW SIZES IN MM."), "inches; one note gives a torque in pound-inches, one says that screw sizes are in mm"),
    "inch-broken-units-in": inch_block(BROKEN, "inches, in a cell beside UNITS:; a note for the plating is broken before MILLIMETERS", [("UNITS:", "IN")]),
    "inch-broken-decimal-inch": inch_block(BROKEN, "the same, with DECIMAL INCH in the cell", [("UNITS:", "DECIMAL INCH")]),
    "inch-broken-units-empty": inch_block(BROKEN, "the same, and the cell beside UNITS: is empty", [("UNITS:", "")]),
    "inch-broken-dimensions-in": inch_block(BROKEN, "the same, with DIMENSIONS ARE IN beside IN.", [("DIMENSIONS ARE IN", "IN.")]),
    "inch-short-tolerance-film": inch_block(("2. TOLERANCES ±0.005 IN.", FILM), "inches, as the short sign at the tolerance; a note gives a film in mm"),
    "mm-plating-pipe": bar(USUAL, notes=("2. PIPE SIZES IN INCHES.", "3. PLATING THICKNESS 0.005 MILLIMETERS."), about="mm; one note says that pipe sizes are in inches, one gives the plating in millimeters"),
    "mm-microinches": bar(USUAL, notes=("2. SURFACE FINISH 125 MICROINCHES.",), about="mm; a note gives the finish in microinches"),
    "mm-torque": bar(USUAL, notes=("2. TIGHTEN SCREWS TO 25 POUND-INCHES.",), about="mm; a note gives a torque in pound-inches"),
    "mm-pipe": bar(USUAL, notes=("2. PIPE SIZES IN INCHES.",), about="mm; a note says that pipe sizes are in inches"),
    "bush-leader": bush,
    "drilled-pin": drilled_pin,
}
