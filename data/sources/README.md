# Vendored sources

These are inputs to `tools/build_data.py`, kept verbatim so the build is reproducible offline.

| File | Origin | Licence |
|---|---|---|
| `legge_1882.json` | `sources/legge_raw.json` from https://github.com/Jalam1001/iching-living-oracle (fetched 2026-12-20). The text is James Legge, *The Yî King*, Sacred Books of the East vol. 16 (1882). | Text: public domain. The repo's code is MIT. |
| `zhouyi_zh.json` | `hexagrams.json` from https://github.com/shengyustudio/i-ching-hexagrams @ `30a72d7b72221a071e53ccdb1a271a231209ecef` | CC BY 4.0. Credit "FateTown (fatetown.com)". Used only to cross-check structure; its Chinese text is not shipped. |

See `docs/DATA.md` for the schema of the generated file and the validation it passes.
