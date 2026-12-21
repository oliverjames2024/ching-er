# Data

`data/hexagrams.json` is the only text data the app ships, embedded with `include_str!`. It is
**generated** by `tools/build_data.py` from the vendored sources in `data/sources/`, and already
built and validated. Don't edit it by hand. Change the sources or the script instead, re-run
`python3 -I tools/build_data.py`, and commit both.

## Provenance and licences

| Content | Source | Licence |
|---|---|---|
| Default English Judgment, Image, line texts, use of nines/sixes, plus Wilhelm's commentary | Simple I Ching (simpleiching.netlify.app), Richard Wilhelm's 1924 German edition, English translation by Claude (Anthropic) 2026, edited by Jess Hewitt, vendored as `sources/simple_iching.json` | CC0 1.0 |
| Alternative English Judgment, Image, line texts, use of nines/sixes | James Legge, *The Yî King*, Sacred Books of the East vol. 16 (1882), parsed as `sources/legge_raw.json` by github.com/Jalam1001/iching-living-oracle (MIT code; text public domain) | Public domain |
| Structure cross-check (trigram composition, bit patterns). Its Chinese text is **not** shipped, because the app is English-only | github.com/shengyustudio/i-ching-hexagrams `hexagrams.json` @ 30a72d7b72221a071e53ccdb1a271a231209ecef | CC BY 4.0, credit "FateTown (fatetown.com)" (shown in the About sheet) |
| Pinyin with tones, English short names, trigram attributes/family | Written for this project in `tools/build_data.py` | Ours |

The Baynes translation of Wilhelm is deliberately **not** used (still under copyright). Wilhelm's text comes only through the CC0 Simple I Ching translation.

**Repairs applied to Legge** (`FIXES` in the script): stripped "[paragraph continues]" markers,
fixed the OCR artefacts "in 0 accordance" and "T he", removed a stray leading ". ", and collapsed
double spaces. Legge's parenthetical insertions are part of his translation and are kept.

## Schema

```jsonc
{
  "schema": 2,
  "sources": { "wilhelm": "…", "legge": "…", "structure": "…" },
  "trigrams": [ { "id": "qian", "symbol": "☰", "pinyin": "Qián", "image": "Heaven",
                  "attribute": "Strong", "family": "Father", "bits": "111" } ],
  "hexagrams": [ {
    "number": 1, "symbol": "䷀",
    "pinyin": "Qián", "english": "The Creative", "legge_name": "Khien",
    "lower": "qian", "upper": "qian",
    "bits": "111111",          // bottom line first
    "text": {
      "wilhelm": { "judgment": "…", "image": "…",
                   "lines": ["…line 1…", "…", "…line 6…"],   // index 0 = bottom line
                   "use_of": "…" | null },                   // only 1 and 2
      "legge":   { /* same shape */ }
    },
    "commentary": {            // Wilhelm's, English
      "overview": "…", "judgment": "…", "image": "…",
      "lines": ["…", "…", "…", "…", "…", "…"], "use_of": "…" | null
    }
  } ]
}
```

Text conventions:
- Wilhelm verse (`judgment`, `image`, `lines`, `use_of`) keeps `\n` between verse lines. Legge's
  text has no line breaks.
- Wilhelm's "A nine at the beginning means:" and "When all lines are nines, this means:"
  headings are stripped (the app shows its own labels). They are checked against the bit
  pattern first.
- Commentary paragraphs are separated by `\n\n`.
- All strings are trimmed, runs of spaces collapsed, no trailing spaces on any line.

Notes:
- `legge_name` is Legge's romanisation (Wade-like, with diacritics). Legge spells 1 and 15 the
  same way ("Khien"). That's historically accurate, not a bug.

## Validation already performed (in `validate()`, re-run on every build)

- 64 hexagrams numbered 1 to 64, with 64 unique bit patterns. 8 trigrams with unique bits.
- `bits == lower.bits + upper.bits` for every hexagram.
- Six non-empty line texts each; Judgment and Image present.
- `use_of` is present exactly for 1 and 2, in both translations and in the commentary.
- No digits, brackets or double spaces remain in Legge's text.
- **Wilhelm cross-check:** for all 384 lines (and the two use-of texts), the stripped heading's
  nine/six agrees with the bit pattern, and the source's `value` matches our bits reversed.
- Wilhelm text is complete, has no leftover "means:" headings, and tidy whitespace; the
  commentary is complete for every passage.
- **Cross-source check:** for all 384 lines, Legge's own wording ("NINE" = undivided/yang, "SIX" =
  divided/yin) agrees with the bit pattern from the Chinese dataset.
- Known lookups: 111111→1, 000000→2, 100010→3, 010001→4, 111000→11, 000111→12, 101010→63,
  010101→64.

The Rust side repeats the structural checks in `crates/iching/src/data/tests.rs`, so a corrupted
embed fails `cargo test`.
