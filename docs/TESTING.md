# Testing and verification

Three layers: pure unit tests in `crates/iching`, headless app tests with Rune's `Runtime`, and
**visual review** of headless snapshots. All three are required. Passing tests alone don't prove
the UI is right.

## 1. Domain tests (`crates/iching`)

| Module | Must test |
|---|---|
| `line` | `changed()` table; `is_yang`/`is_changing`; `from_sum` for 5..=10 (only 6 to 9 are Some) |
| `data` | 64/8 counts; unique bits; `bits == lower ‖ upper`; the 8 known lookups (DOMAIN §3); every text non-empty; `use_of` only on 1 and 2 |
| `random` | All of RANDOMNESS §4 (exhaustive byte mapping, seeded chi-square, OS smoke, coin independence, failure path) |
| `cast` | `PartialCast` accepts exactly 6 tosses; method fixed after the first |
| `reading` | primary/relating/changing lines for: all 7/8 (no relating); all 9 on hex 1 → relating 2; all 6 on hex 2 → relating 1; the example `7 8 8 6 7 8` → 3 → 17 with changing [4]; `7 6 8 6 7 8` → 3 → 58 with changing [2, 4] |
| `guidance` | One case per k = 0..=6, including 6 on hex 1, 6 on hex 2, and 6 on another hexagram. Exact copy strings from DOMAIN §5 |
| `labels` | All 12 combinations of nature × position; trigram caption "☵ Water over ☳ Thunder" for hex 3 |
| `export` | Snapshot tests (expected strings in files under `crates/iching/tests/snapshots/`) of the chat format and the markdown file, for readings with 0, 1, 2, 4 and 6 (hex 1) changing lines, with and without question and notes; plus the hexagram-detail chat copy for 1 and 3. Every rule in DOMAIN §7.1 is covered by at least one snapshot |
| `search` | `fold("Qián") == "qian"`, `fold("Lǚ") == "lu"`; digit query matches the number exactly; name substring match |
| `history` | Round trip; unknown schema → error; garbage → error, no panic; empty file → error |

Also, in the app crate:
- A palette contrast test (DESIGN §2).
- `seeded_random_only_in_scenes_and_tests`: walks `src/` and asserts `SeededRandom` appears only
  in `scenes.rs` and files under `src/tests/`.

## 2. Headless app tests (`src/tests/`)

Build state with `Store::Memory` and a `SeededRandom` override. Drive the UI with `Runtime`
(RUNE_NOTES §8).

1. `toss_once_adds_a_line`: tap `cast/toss`, advance 2 s → 1 toss, the result chip shows the
   right text, the coins' resting faces match the toss.
2. `six_tosses_complete_a_reading`: route becomes `Reading(id)`, history has 1 reading, the
   sidebar row with key `history/row/{id}` exists.
3. `toss_all_completes`: tap `cast/toss-all`, advance 10 s → reading complete with 6 lines.
4. `toss_disabled_while_flipping`: a second tap during the flip doesn't add a line.
5. `randomness_drawn_per_toss`: a counting source; 0 bytes on open, 1 per toss, plus 16 for the id.
6. `random_failure_disables_toss`: `FailingRandom` → callout visible, toss disabled, manual
   still works.
7. `manual_entry`: set three coins and Add line → correct value; key "9" adds old yang.
8. `start_over_confirms`: confirm dialog; cancel keeps the lines, confirm clears them.
9. `delete_reading_moves_selection`: per SPEC §6.
10. `notes_autosave_debounced`: typing then 0.6 s → one save scheduled (assert the Memory store
    write count).
11. `settings_apply`: toggle emphasis off → the callout is gone from the tree; Appearance Dark →
    the theme reports dark.
16. `copy_for_chat`: on a reading, ⇧⌘C (and the button) → the clipboard request equals
    `export::chat(..)` for that reading, and the toast is shown. ⌥⌘C copies only the question
    and is disabled for an untitled reading. Check how to observe clipboard writes from
    `Runtime` in the api-index (`Tx::copy`); if they can't be observed, assert on an
    app-level `last_copied` field set by the action.
12. `library_search_filters`: "kun" → tiles 2 and 47 are present; "64" → only tile 64.
13. `keyboard_shortcuts`: ⌘N, ⌘L, ⌘T, Space (not while the question field is focused), ← → in
    the detail view.
14. `a11y_labels`: `accessibility_json()` contains the figure label from SPEC §9 and coin labels.
15. `reduced_motion_flip`: with reduced motion, the coin faces don't rotate (presented rotation
    stays 0) and the toss still completes.

## 3. Scenes (`src/scenes.rs`) and visual review

Scenes are fixtures: each one sets `Ui` into a named state with `Store::Memory` and a seeded
random source. Required scenes:

| Scene | State |
|---|---|
| `cast-empty` | Cast screen, no lines, empty history |
| `cast-three` | 3 lines cast (one changing), question typed, last chip visible |
| `cast-manual` | Manual method, two coins set |
| `cast-yarrow` | Yarrow method, 2 lines |
| `cast-random-error` | OS randomness failure callout |
| `reading-none` | A reading with no changing lines |
| `reading-one` | One changing line |
| `reading-two` | `7 6 8 6 7 8` (3 → 58), question + notes |
| `reading-four` | Four changing lines (guidance points into the relating hexagram) |
| `reading-six-qian` | All nines on 1 → use of nines |
| `reading-copied` | `reading-two` just after Copy for chat (toast visible) |
| `library` | King Wen grid |
| `library-matrix` | Trigram matrix |
| `library-search` | Query "kun" |
| `hexagram-3` | Detail for 3 |
| `settings` | Settings dialog open |
| `about` | About sheet |
| `history-many` | 14 readings across all date groups, one selected |

Use a fixed "now" for history scenes (2027-03-04 09:41 local) so the date groups are stable. Put
the clock behind a `Clock` trait or a `now_ms` field on `Ui` that scenes set.

**Review procedure** (do this for every scene a change touches):

```sh
for t in light dark; do
  cargo run -- --snap target/snaps/$SCENE-$t.png --scene $SCENE --theme $t --settle --scale 2
done
```

Open each PNG and check against DESIGN.md:
- alignment, spacing on the 4 pt scale, no clipped or overflowing text
- colours from tokens, one accent meaning
- both themes look intentional

Commit the approved PNGs to `docs/screens/` at the end of each UI milestone, as a gallery for
humans.

**Motion review:**
- `docs/scripts/toss.json` taps `cast/toss` at t = 0.2. Render a strip with
  `--frames 90 --every 6`. Expect: coins rise, spin and land staggered; the chip appears; the
  line draws in; and for a changing line, the marker pops.
- `docs/scripts/complete.json` taps `cast/toss-all` and runs about 8 s. Check the matched flight
  to the reading.
- Optional: `--video target/toss.mp4` for a closer look.
