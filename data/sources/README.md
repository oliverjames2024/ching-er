# Vendored sources

These are inputs to `tools/build_data.py`, kept verbatim so the build is reproducible offline.

| File | Origin | Licence |
|---|---|---|
| `legge_1882.json` | `sources/legge_raw.json` from https://github.com/Jalam1001/iching-living-oracle (fetched 2026-12-20). The text is James Legge, *The Yî King*, Sacred Books of the East vol. 16 (1882). | Text: public domain. The repo's code is MIT. |
| `zhouyi_zh.json` | `hexagrams.json` from https://github.com/shengyustudio/i-ching-hexagrams @ `30a72d7b72221a071e53ccdb1a271a231209ecef` | CC BY 4.0. Credit "FateTown (fatetown.com)". Used only to cross-check structure; its Chinese text is not shipped. |
| `simple_iching.json` | `hexagrams.json` from https://simpleiching.netlify.app/data/hexagrams.json (fetched 2026-12-20, sha256 `fa2f3abb4bcd2a7deb811424c7eb092d7e280637413060d01365be3d457430bb`). Simple I Ching: Richard Wilhelm's 1924 German edition in English translation by Claude (Anthropic), 2026, edited by Jess Hewitt (https://simpleiching.netlify.app/about). Includes Wilhelm's commentary. | CC0 1.0 |

See `docs/DATA.md` for the schema of the generated file and the validation it passes.
