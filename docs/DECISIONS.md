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

## M3 (cast screen)

- **`random_override` is a boxed trait object.** `Ui.random_override: Option<Box<dyn RandomSource>>`
  rather than `Option<SeededRandom>`, so the name `SeededRandom` appears only in `scenes.rs` and
  `src/tests/` (RANDOMNESS §2 grep test). `Ui::random()` returns a small `Source` enum (OS or override).
- **Machine phases carry extra timers.** `Flipping` has `fall_at` (coins come down at 0.42 s), and
  `Settling` / `Holding` have `release_at` (landing pulse ends 0.14 s after landing). The line is added
  to `partial` at landing. When it is the sixth, the machine goes straight to `Holding` (0.5 s) and
  skips `Settling`, so the hold is exactly M-complete-hold. `Event::TossAll` carries no clock and
  yields `Effect::NextToss`; `Event::Add` is the manual/no-flight path. `Phase` derives `PartialEq`
  only (it holds `f64`).
- **Timings.** `Motion::timings(reduced)` returns `Timings { normal, fast }`. Fast landing is 0.58 s
  (0.52 s flight spring + 2 x 0.03 s stagger), not the 0.55 s of the ARCHITECTURE table. Reduced
  motion: 0.25 s / 0.15 s, no jump, no stagger. The machine receives timings; it never sees springs.
- **Reduce Motion reaches actions through the view.** Handlers have no `Cx`, so the root view writes
  `cx.is_reduced_motion()` into `Ui.reduced_motion` (an `Rc<Cell<bool>>`) every commit.
- **Cosmetic spin counts** come from a small hash of (value, line, coin) in `machine.rs`, not from
  `SeededRandom`. The count is 3 to 5 half-turn pairs (2 to 3 for Toss all). Float rounding in
  `next_angle` can add one extra full turn; harmless.
- **Primary button.** Per the style direction, the single primary button is the kit's
  `ButtonVariant::Contrast` (near-black, inverting in dark), not an accent fill. Secondary actions
  are `Ghost`. No custom button component exists.
- **Result chip** is plain centred `ui` text in `ink_muted`; a changing result ends with the word
  "changing" in `accent`. No pill, shadow or dot.
- **Randomness failure** uses the kit `Callout` (Danger) with the SPEC §6 copy; the OS error text is
  in its tooltip.
- **Empty slots** (`components/line.rs::empty_slot`) are now a faint filled bar (`ink_faint` at 16%)
  instead of a dashed outline, to follow "no solid borders". The "?" coin of manual mode keeps its
  dashed ring (it belongs to the approved M2 coin).
- **Yarrow** stage is a bare fan of 13 stalks and a faint band (no card): it rises 16 pt and pulses
  1.04 on each draw. Its button reads "Draw a line" (SPEC does not name it).
- **Forming figure** uses `fig_sm` (120 pt) in a 240 pt column, beside the stage; it stacks under the
  coins below 980 pt of window width. The page scrolls as one column.
- **Focus parking.** A pressed toss or Add line button becomes disabled; Rune then moves focus to
  the first text field, so the keys 6 to 9 and Space would type into the question. The actions call
  `tx.focus("cast/page", false)` and the page is a focusable element with no focus ring.
- **Shortcuts** (Space, Cmd+T, Shift+Cmd+T, Cmd+Return, 6 to 9) live in `AppSpec::on_key` until the
  M7 menus. Each is ignored while a text field has focus except the Cmd chords.
- **`App::headless_runtime` lands `matched` flights at once**, so the figure-flight test uses a plain
  `Runtime::new(Ui::default(), app::view, ..)` and calls `complete_cast` directly.
- **Completion failures.** If `new_id` fails when the hold ends, `random_error` is set and the six
  lines stay; the person can only start over. Rare; revisit in M4.
- **Placeholder reading route** shows the primary figure (168 pt, `matched("cast-figure")`) and
  "n · pinyin · English". M4 replaces it.

## Restyle (borderless surfaces)

- **Final surface recipe** (`theme/surface.rs`, tuned by eye with the squint test in both themes).
  Fill: light `#FFFFFF` to `#FBFBFA`, dark `#1D1D20` to `#19191B`, angle 3π/4. Rim (1 pt,
  `border_linear_gradient`, 3π/4): light `(0, #0000001C) (0.5, #0000000C) (1, #00000010)`, dark
  `(0, #FFFFFF1F) (0.45, #FFFFFF0A) (1, #FFFFFF05)`. The DESIGN light stops (`0F/08/0B`) were
  invisible at scale 2 against `#F5F5F3`, so the light rim was raised; dark is as specified.
- **Kit accent seed is `ink`**; `accent_soft`, `accent_ink` and `hairline` are gone (`divider`
  replaces `hairline`). The contrast test now checks `accent` on `surface` instead of `accent_ink`.
- **Line row gutter** is 48 pt with a 26 pt glyph (DESIGN said 40 and 28): the changing marker
  hangs 10 pt right of the glyph and collided with the label at 40.
- **Question field** is the kit `TextArea` in `.plain()` mode inside an `El` that carries the recipe
  (radius `md`), instead of the kit's outlined field.
- **Guidance info button** is a kit `IconButton` (`glyphs::INFO`, GhostMuted) with the tooltip.
- **"?" coin** keeps its place in manual mode but is now a recipe disc, not a dashed ring.
- **Randomness failure at completion** (M3 open issue): `actions::retry_random` clears the error and,
  if the cast is complete, retries `complete_cast`. The kit Danger callout carries a "Try again"
  action button (`cast/random-retry`). On a failed toss it just re-enables tossing.
- The kit's Danger `Callout` keeps its own tinted fill and outline; that is the kit's component, per
  DESIGN §5.4 ("never a custom box").
