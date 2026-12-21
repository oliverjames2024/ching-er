#!/usr/bin/env python3
"""Build data/hexagrams.json, the one data file the app bundles.

Inputs (vendored, see data/sources/README.md):
  data/sources/simple_iching.json  Simple I Ching: Richard Wilhelm's 1924 edition in English
                                translation, with his commentary. CC0 1.0.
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
WILHELM = ROOT / "data/sources/simple_iching.json"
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


def tidy(s: str) -> str:
    """Trim, collapse runs of spaces and tabs, no trailing spaces on any line. Keeps newlines."""
    lines = [re.sub(r"[ \t]+", " ", ln).strip() for ln in s.strip().split("\n")]
    return "\n".join(lines)


def verse(s: str) -> str:
    """Verse: lines joined by single newlines, blank lines dropped."""
    return "\n".join(ln for ln in tidy(s).split("\n") if ln)


def prose(s: str) -> str:
    """Commentary: paragraphs separated by one blank line."""
    paras = [" ".join(p.split("\n")) for p in re.split(r"\n\s*\n", tidy(s))]
    return "\n\n".join(p.strip() for p in paras if p.strip())


HEADING = re.compile(
    r"A (?P<k>nine|six) (?:at the beginning|at the top|in the (?:second|third|fourth|fifth) place) means:"
    r"|When all lines are (?P<all>nines|sixes), this means:"
)


def split_heading(raw: str) -> tuple[str, str]:
    """Wilhelm line text -> (heading, verse). The heading is dropped from the output."""
    head, sep, rest = raw.partition("\n")
    assert sep and HEADING.fullmatch(head.strip()), head
    return head.strip(), verse(rest)


def legge_name(title: str) -> str:
    m = re.search(r"THE (.+) HEXAGRAM", title)
    if not m:
        raise SystemExit(f"bad Legge title: {title!r}")
    return m.group(1).title()


def build() -> tuple[dict, dict]:
    """The data file, and Wilhelm's stripped line headings (for the cross-check in `validate`)."""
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

    wilhelm = json.loads(WILHELM.read_text(encoding="utf-8"))
    assert [w["id"] for w in wilhelm] == list(range(1, 65))

    hexagrams = []
    headings: dict[int, list[str]] = {}
    for L, Z, W in zip(legge["text"], zh["hexagrams"], wilhelm):
        n = L["n"]
        assert n == Z["number"], (n, Z["number"])
        py, en = META[n]
        bits = "".join(str(b) for b in Z["lines"])  # bottom line first
        lower, upper = tri_by_zh[Z["lower"]], tri_by_zh[Z["upper"]]
        assert tri_bits[lower] + tri_bits[upper] == bits, n
        assert W["value"][::-1] == "".join("7" if b == "1" else "8" for b in bits), n
        wl = [split_heading(x) for x in W["lines"]]
        headings[n] = [hd for hd, _ in wl]
        wuse = None
        if len(wl) == 7:
            wuse = wl.pop()[1]
        wc = [prose(x) for x in W["linesCommentary"]]
        wc_use = wc.pop() if len(wc) == 7 else None
        legge_use = clean(L["extra"]) if L.get("extra") else None
        h = {
            "number": n,
            "symbol": chr(0x4DC0 + n - 1),
            "pinyin": py,
            "english": en,
            "legge_name": legge_name(L["title"]),
            "lower": lower,
            "upper": upper,
            "bits": bits,
            "text": {
                "wilhelm": {
                    "judgment": verse(W["judgment"]),
                    "image": verse(W["image"]),
                    "lines": [v for _, v in wl],
                    "use_of": wuse,
                },
                "legge": {
                    "judgment": clean(L["judgment"]),
                    "image": clean(legge["image"][str(n)]),
                    "lines": [clean(x) for x in L["lines"]],
                    "use_of": legge_use,
                },
            },
            "commentary": {
                "overview": prose(W["commentary"]),
                "judgment": prose(W["judgmentCommentary"]),
                "image": prose(W["imageCommentary"]),
                "lines": wc,
                "use_of": wc_use,
            },
        }

        hexagrams.append(h)

    return {
        "schema": 2,
        "sources": {
            "wilhelm": "Simple I Ching (simpleiching.netlify.app): Richard Wilhelm's 1924 German edition in English translation by Claude (Anthropic), 2026, edited by Jess Hewitt. CC0 1.0. Includes Wilhelm's commentary.",
            "legge": "James Legge, The Yî King, Sacred Books of the East vol. 16 (1882). Public domain.",
            "structure": "Hexagram/trigram structure cross-checked against github.com/shengyustudio/i-ching-hexagrams, CC BY 4.0, FateTown (fatetown.com).",
        },
        "trigrams": trigrams,
        "hexagrams": hexagrams,
    }, headings


def validate(d: dict, headings: dict[int, list[str]]) -> None:
    hs = d["hexagrams"]
    assert d["schema"] == 2
    assert len(hs) == 64 and [h["number"] for h in hs] == list(range(1, 65))
    assert len({h["bits"] for h in hs}) == 64
    assert len(d["trigrams"]) == 8 and len({t["bits"] for t in d["trigrams"]}) == 8
    for h in hs:
        n = h["number"]
        assert re.fullmatch(r"[01]{6}", h["bits"]), n
        legge, wilhelm, com = h["text"]["legge"], h["text"]["wilhelm"], h["commentary"]
        for t in (legge, wilhelm):
            assert len(t["lines"]) == 6 and all(t["lines"]), n
            assert t["judgment"] and t["image"], n
            assert (t["use_of"] is not None) == (n in (1, 2)), n
            assert not t["use_of"] == "", n
        # Legge: no digits, brackets or double spaces; no line breaks.
        for s in [legge["judgment"], legge["image"], *legge["lines"]]:
            assert not re.search(r"\[|\]|\d|  |\n", s), (n, s[:80])
        # Legge names each line by its place and its nature: 'NINE' for yang, 'SIX' for yin.
        for i, line in enumerate(legge["lines"]):
            want = "NINE" if h["bits"][i] == "1" else "SIX"
            other = "SIX" if want == "NINE" else "NINE"
            assert want in line or other not in line, (n, i + 1, line[:80])
        # Wilhelm: the heading we stripped agrees with the bits for every line.
        hd = headings[n]
        assert len(hd) == (7 if n in (1, 2) else 6), n
        for i in range(6):
            m = HEADING.fullmatch(hd[i])
            assert m and m.group("k") == ("nine" if h["bits"][i] == "1" else "six"), (n, i + 1, hd[i])
        if n in (1, 2):
            m = HEADING.fullmatch(hd[6])
            assert m and m.group("all") == ("nines" if n == 1 else "sixes"), (n, hd[6])
        # Wilhelm text: no headings left, tidy whitespace, verse and prose well formed.
        for s in [wilhelm["judgment"], wilhelm["image"], *wilhelm["lines"], wilhelm["use_of"] or "x"]:
            assert "means:" not in s and s == s.strip() and not re.search(r"  |\n\n| \n|\n ", s), (n, s[:80])
        # Commentary: complete, Wilhelm only, use_of exactly for 1 and 2.
        assert com["overview"] and com["judgment"] and com["image"], n
        assert len(com["lines"]) == 6 and all(com["lines"]), n
        assert (com["use_of"] is not None) == (n in (1, 2)), n
        assert com["use_of"] != "", n
        for s in [com["overview"], com["judgment"], com["image"], *com["lines"], com["use_of"] or "x"]:
            assert s == s.strip() and "  " not in s and "\n\n\n" not in s and not HEADING.match(s), (n, s[:80])
    known = {"111111": 1, "000000": 2, "100010": 3, "010001": 4, "111000": 11,
             "000111": 12, "101010": 63, "010101": 64}
    by_bits = {h["bits"]: h["number"] for h in hs}
    for bits, n in known.items():
        assert by_bits[bits] == n, (bits, by_bits[bits], n)


def main() -> None:
    d, headings = build()
    validate(d, headings)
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
