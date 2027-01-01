"""What some sizes say together about the unknowns of a STEP part (#415): is one more size new, or does it follow? School algebra, by numpy.
Original code."""

import numpy as np

SCALE = 10.0  # mm: a slope and a place are of one size with it


class Space:
    """What some rows say together: is one more row new, or does it follow?"""

    def __init__(self, names):
        self.at = {name: i for i, name in enumerate(names)}
        self.basis = np.zeros((0, len(names)))
        self.scale = np.array([1 / SCALE if name[0].startswith(("slope", "axis tilt")) else 1.0 for name in names])

    def line(self, row):
        out = np.zeros(len(self.at))
        for name, n in row.items():
            out[self.at[name]] += n
        return out * self.scale

    def fill(self, rows):
        if rows:
            _, s, v = np.linalg.svd(np.array([self.line(r) for r in rows]), full_matrices=False)
            self.basis = v[s > 1e-5 * max(1.0, s[0])]

    def rest(self, row):
        line = self.line(row)
        long = np.linalg.norm(line)
        for _ in (0, 1):  # twice, for the rounding
            line = line - self.basis.T @ (self.basis @ line)
        return line, long

    def says(self, row):
        """Does it follow from what is known?"""
        line, long = self.rest(row)
        return np.linalg.norm(line) < 1e-4 * max(long, 1e-9)

    def add(self, row):
        line, long = self.rest(row)
        n = np.linalg.norm(line)
        if n < 1e-4 * max(long, 1e-9):
            return False
        self.basis = np.vstack([self.basis, line / n])
        return True

    def is_full(self):
        return len(self.basis) == len(self.at)
