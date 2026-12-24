"""Makes the small copies of two fonts used by the desktop window.

Needs fonttools and the full files from https://github.com/google/fonts (ofl/shantellsans and
ofl/notosanssc). Usage: python3 common/subset-fonts.py ShantellSans.ttf NotoSansSC.ttf
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

FONTS = Path(__file__).resolve().parents[1] / "rust/assets/fonts"


def charset(codec: str, leads: range) -> set[int]:
    found = set()
    for lead in leads:
        for trail in range(0xA1, 0xFF):
            try:
                found.add(ord(bytes([lead, trail]).decode(codec)))
            except (UnicodeDecodeError, TypeError):
                continue
    return found


def save(source: str, axes: dict[str, float], characters: set[int], name: str) -> None:
    font = TTFont(source)
    options = subset.Options()
    options.layout_features = ["kern", "mark", "mkmk", "ccmp", "locl"]
    options.name_IDs = ["*"]
    worker = subset.Subsetter(options)
    worker.populate(unicodes=characters)
    worker.subset(font)
    instancer.instantiateVariableFont(font, axes, inplace=True)
    font.save(FONTS / name)
    print(name, (FONTS / name).stat().st_size, "bytes")


def main() -> None:
    save(
        sys.argv[1],
        {"BNCE": 0, "INFM": 0, "SPAC": 0},
        {*range(0x20, 0x180), *range(0x400, 0x460), *range(0x2010, 0x2040), 0x2116},
        "ShantellSans.ttf",
    )
    # GB 2312 for Chinese; kana and the first level of JIS X 0208 for Japanese.
    save(
        sys.argv[2],
        {"wght": 400},
        charset("gb2312", range(0xA1, 0xF8)) | charset("euc_jp", range(0xA1, 0xD0)),
        "NotoSansSC-subset.ttf",
    )


if __name__ == "__main__":
    main()
