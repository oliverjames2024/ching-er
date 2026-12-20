#!/usr/bin/env python3
"""Build data/hexagrams.json, the one data file the app bundles.

Inputs (vendored, see data/sources/README.md):
  data/sources/legge_1882.json  James Legge, The Yi King (SBE 16, 1882). Public domain.
  data/sources/zhouyi_zh.json   Structure cross-check (trigram composition), CC BY 4.0 (FateTown).
                                Its Chinese text is NOT shipped: the app is English-only.
Plus the hand-written tables below (pinyin with tones, English names, trigram attributes).

Run:  python3 -I tools/build_data.py          (writes data/hexagrams.json)
      python3 -I tools/build_data.py --check  (fails if the committed file is stale)

Bit strings are written BOTTOM LINE FIRST everywhere: "100010" = line 1 yang, line 5 yang.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEGGE = ROOT / "data/sources/legge_1882.json"
ZH = ROOT / "data/sources/zhouyi_zh.json"
OUT = ROOT / "data/hexagrams.json"

# King Wen number -> (pinyin with tone marks, common English name)
META = {
    1: ("Qián", "The Creative"), 2: ("Kūn", "The Receptive"),
    3: ("Zhūn", "Difficulty at the Beginning"), 4: ("Méng", "Youthful Folly"),
    5: ("Xū", "Waiting"), 6: ("Sòng", "Conflict"), 7: ("Shī", "The Army"),
    8: ("Bǐ", "Holding Together"), 9: ("Xiǎo Xù", "The Taming Power of the Small"),
    10: ("Lǚ", "Treading"), 11: ("Tài", "Peace"), 12: ("Pǐ", "Standstill"),
    13: ("Tóng Rén", "Fellowship"), 14: ("Dà Yǒu", "Possession in Great Measure"),
    15: ("Qiān", "Modesty"), 16: ("Yù", "Enthusiasm"), 17: ("Suí", "Following"),
    18: ("Gǔ", "Work on What Has Been Spoiled"), 19: ("Lín", "Approach"),
    20: ("Guān", "Contemplation"), 21: ("Shì Hé", "Biting Through"), 22: ("Bì", "Grace"),
    23: ("Bō", "Splitting Apart"), 24: ("Fù", "Return"), 25: ("Wú Wàng", "Innocence"),
    26: ("Dà Xù", "The Taming Power of the Great"), 27: ("Yí", "Nourishment"),
    28: ("Dà Guò", "Preponderance of the Great"), 29: ("Kǎn", "The Abysmal"),
    30: ("Lí", "The Clinging"), 31: ("Xián", "Influence"), 32: ("Héng", "Duration"),
    33: ("Dùn", "Retreat"), 34: ("Dà Zhuàng", "The Power of the Great"),
    35: ("Jìn", "Progress"), 36: ("Míng Yí", "Darkening of the Light"),
    37: ("Jiā Rén", "The Family"), 38: ("Kuí", "Opposition"), 39: ("Jiǎn", "Obstruction"),
    40: ("Xiè", "Deliverance"), 41: ("Sǔn", "Decrease"), 42: ("Yì", "Increase"),
    43: ("Guài", "Breakthrough"), 44: ("Gòu", "Coming to Meet"),
    45: ("Cuì", "Gathering Together"), 46: ("Shēng", "Pushing Upward"),
    47: ("Kùn", "Oppression"), 48: ("Jǐng", "The Well"), 49: ("Gé", "Revolution"),
    50: ("Dǐng", "The Cauldron"), 51: ("Zhèn", "The Arousing"), 52: ("Gèn", "Keeping Still"),
    53: ("Jiàn", "Development"), 54: ("Guī Mèi", "The Marrying Maiden"),
    55: ("Fēng", "Abundance"), 56: ("Lǚ", "The Wanderer"), 57: ("Xùn", "The Gentle"),
    58: ("Duì", "The Joyous"), 59: ("Huàn", "Dispersion"), 60: ("Jié", "Limitation"),
    61: ("Zhōng Fú", "Inner Truth"), 62: ("Xiǎo Guò", "Preponderance of the Small"),
    63: ("Jì Jì", "After Completion"), 64: ("Wèi Jì", "Before Completion"),
}

# Trigram id -> (pinyin with tones, image, attribute, family member)
TRIGRAM_META = {
    "qian": ("Qián", "Heaven", "Strong", "Father"),
    "dui": ("Duì", "Lake", "Joyous", "Youngest daughter"),
    "li": ("Lí", "Fire", "Clinging", "Middle daughter"),
    "zhen": ("Zhèn", "Thunder", "Arousing", "Eldest son"),
    "xun": ("Xùn", "Wind", "Gentle", "Eldest daughter"),
    "kan": ("Kǎn", "Water", "Abysmal", "Middle son"),
    "gen": ("Gèn", "Mountain", "Still", "Youngest son"),
    "kun": ("Kūn", "Earth", "Receptive", "Mother"),
}

# OCR/format repairs to Legge, applied in order to every string.
FIXES = [
    (re.compile(r"\s*\[paragraph continues\]\s*"), " "),
    (re.compile(r"\bin 0 accordance\b"), "in accordance"),
    (re.compile(r"^T he\b"), "The"),
    (re.compile(r"^\.\s+"), ""),
    (re.compile(r"\s{2,}"), " "),
]


def clean(s: str) -> str:
    s = s.strip()
    for pat, rep in FIXES:
        s = pat.sub(rep, s)
    return s.strip()


def legge_name(title: str) -> str:
    m = re.search(r"THE (.+) HEXAGRAM", title)
    if not m:
        raise SystemExit(f"bad Legge title: {title!r}")
    return m.group(1).title()


def build() -> dict:
    legge = json.loads(LEGGE.read_text(encoding="utf-8"))
    zh = json.loads(ZH.read_text(encoding="utf-8"))

    tri_by_zh = {}
    trigrams = []
    for t in zh["trigrams"]:
        tid = t["pinyin"].lower()
        py, image, attr, family = TRIGRAM_META[tid]
        bits = "".join(str(b) for b in t["lines"])  # bottom line first
        tri_by_zh[t["name"]] = tid
        trigrams.append({
            "id": tid, "symbol": t["symbol"], "pinyin": py,
            "image": image, "attribute": attr, "family": family, "bits": bits,
        })
    tri_bits = {t["id"]: t["bits"] for t in trigrams}

    hexagrams = []
    for L, Z in zip(legge["text"], zh["hexagrams"]):
        n = L["n"]
        assert n == Z["number"], (n, Z["number"])
        py, en = META[n]
        bits = "".join(str(b) for b in Z["lines"])  # bottom line first
        lower, upper = tri_by_zh[Z["lower"]], tri_by_zh[Z["upper"]]
        assert tri_bits[lower] + tri_bits[upper] == bits, n
        h = {
            "number": n,
            "symbol": chr(0x4DC0 + n - 1),
            "pinyin": py,
            "english": en,
            "legge_name": legge_name(L["title"]),
            "lower": lower,
            "upper": upper,
            "bits": bits,
            "judgment": clean(L["judgment"]),
            "image": clean(legge["image"][str(n)]),
            "lines": [clean(x) for x in L["lines"]],
            "use_of": clean(L["extra"]) if L.get("extra") else None,
        }
        hexagrams.append(h)

    return {
        "schema": 1,
        "sources": {
            "english": "James Legge, The Yî King, Sacred Books of the East vol. 16 (1882). Public domain.",
            "structure": "Hexagram/trigram structure cross-checked against github.com/shengyustudio/i-ching-hexagrams, CC BY 4.0, FateTown (fatetown.com).",
        },
        "trigrams": trigrams,
        "hexagrams": hexagrams,
    }


def validate(d: dict) -> None:
    hs = d["hexagrams"]
    assert len(hs) == 64 and [h["number"] for h in hs] == list(range(1, 65))
    assert len({h["bits"] for h in hs}) == 64
    assert len(d["trigrams"]) == 8 and len({t["bits"] for t in d["trigrams"]}) == 8
    for h in hs:
        n = h["number"]
        assert re.fullmatch(r"[01]{6}", h["bits"]), n
        assert len(h["lines"]) == 6 and all(h["lines"]), n
        assert h["judgment"] and h["image"], n
        assert (h["use_of"] is not None) == (n in (1, 2)), n
        for s in [h["judgment"], h["image"], *h["lines"]]:
            assert not re.search(r"\[|\]|\d|  ", s), (n, s[:80])
        # Legge names each line by its place and its nature: 'NINE' for yang, 'SIX' for yin.
        for i, line in enumerate(h["lines"]):
            want = "NINE" if h["bits"][i] == "1" else "SIX"
            other = "SIX" if want == "NINE" else "NINE"
            assert want in line or other not in line, (n, i + 1, line[:80])
    known = {"111111": 1, "000000": 2, "100010": 3, "010001": 4, "111000": 11,
             "000111": 12, "101010": 63, "010101": 64}
    by_bits = {h["bits"]: h["number"] for h in hs}
    for bits, n in known.items():
        assert by_bits[bits] == n, (bits, by_bits[bits], n)


def main() -> None:
    d = build()
    validate(d)
    text = json.dumps(d, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if OUT.read_text(encoding="utf-8") != text:
            raise SystemExit("data/hexagrams.json is stale: run python3 -I tools/build_data.py")
        print("data/hexagrams.json is up to date")
        return
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)}: {len(d['hexagrams'])} hexagrams, {len(d['trigrams'])} trigrams")


if __name__ == "__main__":
    main()
