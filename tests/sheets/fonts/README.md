# The font of the sheets with Chinese notes

[tongues.py](../tongues.py) writes its Chinese signs with a real font, cut down to the 44 signs of its notes (11 KB).

| File | Font | Source | Licence |
|---|---|---|---|
| [NotoSansSC-cut.ttf](NotoSansSC-cut.ttf) | Noto Sans SC, the thinnest weight, only the signs in `SIGNS` of tongues.py | `ofl/notosanssc` of [google/fonts](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosanssc) at commit `d50d12f162efc7bde4ce60f64b03949c56c9f317` | Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'. [SIL Open Font License 1.1](NotoSansSC-cut.OFL.txt), not the licence of this repository |

[cut_font.py](../cut_font.py) cuts it: `python3 -I tests/sheets/cut_font.py <font> <signs> <out>`. A new sign goes to the end of `SIGNS`, and the font is cut once more.
