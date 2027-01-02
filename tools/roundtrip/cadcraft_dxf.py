"""What stands at the sizes of a sheet that CADCraft saved as DXF (#566): only the printed texts, their places and what was measured, for the check
whether the sheet says the part. The group codes are those of Autodesk's public DXF reference: 0 kind, 1 text, 2 block, 10/20 place, 40 height,
42 measured, 50 turn. Original code, no packages."""

import math
import re

NEEDED = ("DIMENSION", "MTEXT", "TEXT")


def entities(text, needed=NEEDED):
    """(those of the model, {block: its own}), each as (kind, {code: [values]})."""
    lines = text.splitlines()
    model, blocks, section, block, one, asked = [], {}, None, None, None, False
    for code, value in zip(lines[::2], lines[1::2]):
        code = int(code)
        if code == 0:
            one, asked = (value, {}), value in ("SECTION", "BLOCK")
            if value == "ENDSEC":
                section = None
            elif value == "ENDBLK":
                block = None
            elif value in needed:
                if section == "BLOCKS" and block is not None:
                    block.append(one)
                elif section == "ENTITIES":
                    model.append(one)
        elif one:
            one[1].setdefault(code, []).append(value)
            if code == 2 and asked:
                asked = False
                if one[0] == "SECTION":
                    section = value
                else:
                    block = blocks.setdefault(value, [])
    return [e for e in model if e[1].get(67, ["0"])[0].strip() != "1"], blocks


def flat(text):
    """The text of an MTEXT as a person reads it, in one line. Two values above each other: "4 1/2", "76 +0.2 -0.1", "76.1 – 75.9"."""
    def stacked(m):
        above, way, below = re.fullmatch(r"(.*?)([/#^])(.*)", m[1]).groups()
        above, below = above.strip(), below.strip()
        if way != "^":
            return f" {above}/{below}"
        return f" {above} {below}" if below[:1] in "+-" else f" {above} – {below}"

    text = re.sub(r"\\S([^;]*);", stacked, text)
    text = re.sub(r"\\[ACHQTWfFp][^;\\]*;", "", text).replace("\\P", " ").replace("\\~", " ")
    text = re.sub(r"\\[LlOoKk]", "", text).replace("{", "").replace("}", "")
    for code, sign in (("%%c", "Ø"), ("%%p", "±"), ("%%d", "°")):
        text = re.sub(code, sign, text, flags=re.I)
    return " ".join(text.replace("⌀", "Ø").split())


def box_of(one, text):
    """The four corners of a text in units of the model. The width is an estimate: 0.65 of the height for each letter."""
    get = lambda code, usual: float(one.get(code, [usual])[0])
    high, turn, attach = get(40, 1), math.radians(get(50, 0)), int(get(71, 1))
    wide = 0.65 * high * len(text)
    left = -wide * ((attach - 1) % 3) / 2
    top = high * ((attach - 1) // 3) / 2
    spot = get(10, 0), get(20, 0)
    return [[spot[0] + x * math.cos(turn) - y * math.sin(turn), spot[1] + x * math.sin(turn) + y * math.cos(turn)]
            for x, y in ((left, top), (left + wide, top), (left + wide, top - high), (left, top - high))]


def sizes(path):
    """([each dimension as {text, value, box}], [each text beside them, of a leader, as {text, box}]), in the order in which they were drawn."""
    model, blocks = entities(path.read_text(encoding="utf-8", errors="replace"))
    found, loose = [], []
    for kind, one in model:
        if kind != "DIMENSION":
            text = flat("".join([*one.get(3, []), *one.get(1, [])])) if kind == "MTEXT" else flat(one[1][0])
            loose.append({"text": text, "box": box_of(one, text)})
            continue
        inside = [(o, flat("".join([*(o.get(3, []) if k == "MTEXT" else []), *o.get(1, [])]))) for k, o in blocks.get(one[2][0], []) if k != "DIMENSION"]
        found.append({"text": " ".join(t for _, t in inside), "value": float(one[42][0]), "box": box_of(*inside[0]) if inside else None})
    return found, loose
