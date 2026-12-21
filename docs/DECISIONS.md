# Decisions

Choices made where the spec was silent or inconsistent.

- **DOMAIN §7.1 example date.** The example shows "Thursday, March 4, 2027", but 4 March 2027 is a
  Thursday. The code computes the weekday from the date, so exports and snapshots say
  "Thursday". (TESTING §3 and SPEC §2 use the same date; it is only the weekday that's wrong.)
- **Time zone in exports.** `iching` has no time-zone database. `export::chat`, `export::markdown`
  and `labels::long_datetime` take a `utc_offset_secs: i32` that the app supplies;
  `labels::Civil::from_ms` does the conversion (also used for history date groups and "9:41 AM").
- **Callout copy case.** Line labels inside guidance sentences use the lowercase form
  ("six in the fourth place"), per DOMAIN §6, including after a colon in the k = 5 sentence.
- **Guidance natures.** Labels for `OneLine` and `TwoLines` take the line's nature from the primary
  hexagram; for k = 4 and 5 they are read from the same positions (unchanged, so identical in
  both hexagrams).
- **History `coins` field.** Written as `null` when no toss has coins, otherwise as six entries,
  each a coin triple or `null`. This keeps manual readings that mix coin entry and direct values
  lossless. `parse` also accepts the plain `[[..]; 6]` / `null` shape from ARCHITECTURE §5. It
  validates ids (32 lowercase hex), line values 6 to 9 and that coins sum to the line value.
- **Export section layout.** "Changing line(s)" uses the heading "Changing line" for one line and
  "Changing lines" for several. The use-of section follows the changing-line cards and precedes the
  relating hexagram. The hexagram-detail chat copy labels the use-of text `**Use of nines:**` /
  `**Use of sixes:**`.
- **No `thiserror`.** `RandomError` has a hand-written `Display`, as the crate allows only the
  dependencies listed in ARCHITECTURE §1.
- **Search scope.** Library search matches number (exact for all-digit queries), English name,
  pinyin and Legge's name. History search matches question, notes, and the primary hexagram's
  number, English name and pinyin (SPEC §2.1 lists no relating-hexagram fields).
- **Palette is built, not `const`.** `Color::srgb` is not a `const fn`, so `Tokens::light()` /
  `Tokens::dark()` build once into `OnceLock` statics. All DESIGN §2 values passed the contrast
  test unchanged; no lightness adjustments were needed.
- **Kit cache.** `Kit` is not `Send`/`Sync`, so the per-appearance cache is a `thread_local`
  of `Rc<Kit>` rather than a `OnceLock`.
- **Figure a11y words.** Primary: "nine, changing; six; ..." names changing lines. Relating:
  the changed values (seven/eight), no "changing". Plain figures (no cast): "yang"/"yin".
- **`Settings` in M2.** `state.rs` holds `Settings` (appearance, method, animation, emphasis,
  text_size) and a one-field `Ui`; the full `Ui` arrives with later milestones.
- **`#![allow(dead_code)]` in main.rs** until later milestones consume all tokens; remove at M7.
- **Coin hole** is a chamfered (1.2 pt) polygon rather than a radius-2 arc, and the disc is a
  120-gon, because SVG-arc compound gradient fills left specks near the highlight.
- **Extra type token `callout`** (15 pt serif, fixed) for the guidance callout, independent of
  the reading text size.
