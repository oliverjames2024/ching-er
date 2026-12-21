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

## M4 (reading screen and persistence)

- **Production data path.** `AppDirs::new("app.ching-er")`: history is
  `~/Library/Application Support/app.ching-er/history.json`, settings `.../app.ching-er/prefs.json`
  (macOS config and data share the folder). `RUNE_DIRS_ROOT` moves both.
- **Headless never touches real data.** `Store::production()` returns `Memory` when
  `rune::is_headless()`; `app::build()` (tests) is always `Memory`. A disk store loads from
  `App::on_ready`, which headless runs skip. Disk tests use `AppDirs::rooted(tmp, ..)`.
- **Saves.** One `rune::task::serve` worker per session; `schedule_save` replaces a shared "latest
  snapshot" slot and pings the worker, so writes are serial and the latest wins. Temp file, fsync,
  rename, then a best-effort folder sync. The danger toast shows once per session. `Persist`
  counts requests (`requested`, `last_json`) so tests observe saves on any store.
- **Unreadable history file** (not just invalid JSON) is treated like a corrupt one: set aside as
  `history.json.bad-<ms>`, empty history, warning toast.
- **Settings** load synchronously in `Ui::with_store` (ARCHITECTURE allows it); `settings_io::save`
  is asynchronous and awaits its caller, the M7 settings dialog.
- **Clock.** `Clock` (fixed in scenes, at UTC offset 0) replaces `now_ms()`. The local offset comes
  from `libc::localtime_r` (new direct dependency, already in the lock file).
- **Shortcuts** for the reading (⇧⌘C, ⌥⌘C, ⌘E) use `App::on_key_capture`, because a focused button
  or text field otherwise takes ⌘C first. The kit `menu` feature is now enabled.
- **Export failure** has its own danger toast, "Couldn’t export the reading." (SPEC lists none).
- **Reading layout.** The use-of text is a row of the Changing lines card (title weight 650,
  "Leads"), not a separate card. Judgment rows also carry "Leads" when the guidance names them.
  "All six lines" is a kit `Collapsible` header inside its own card (`build_parts`), and in the
  relating list the changed lines have the softened accent glyph and no "changing" word.
- **Test 2 partly deferred.** The sidebar row `history/row/{id}` arrives with M5; the test checks
  the route, history, saved file request and the figure key now.
- **Extra scene** `reading-open` (both accordions expanded) for review.
- Figure clicks are a no-op with a TODO until M6.

## M5 and M6 (sidebar, history, library, hexagram page, window shell)

- **Window shell** (`screens/shell.rs`, `screens/pane.rs`): every screen returns a `Pane` (title, optional back
  button and view switch, actions, page). The shell draws the `sidebar`-toned window, the sidebar, and the raised
  panel with the fixed 56 pt header; the page scrolls beneath it. The header divider shows once the scroll offset
  passes 1 pt (`Ui::pane_scrolled`, set by `on_scroll_offset_state`). The panel shadow is light-mode only
  (`theme::surface::panel`, literals `#00000008` and `#0000000F`). Page padding is now 32/24 pt, 8 top, 48 bottom.
- **M-route** is a keyed scroll container per route (`pane/page/{route}`) with opacity + 8 pt rise in and a 0.15 s
  fade out (`Motion::route_exit`). Scroll position therefore resets on every route change.
- **Sidebar vibrancy:** not used. `system_material` cannot be judged headlessly and the panel layout already has two
  clear tones, so the sidebar stays the flat `sidebar` token in both themes.
- **History rows:** the symbol, arrow and relating symbol share a fixed 56 pt lead so titles align, which leaves
  about 140 pt for the title (it truncates early). The relating symbol is `ui` size in `ink_muted`. Today shows the
  time, every other group "Mar 4". Readings with equal timestamps keep arrival order (newer later in the vector).
- **Date groups** live in `iching::labels::date_group` (Previous 7 days = 2 to 7 calendar days ago, local time;
  a future reading counts as today).
- **Keyboard:** the list is a `focus_group().focus_follows()`, so ↑/↓ select (and open) as they move; ↓ in the search
  field enters the first row; Tab leaves the list in one step. ⌫ / Delete on a row asks to delete. ⌘N, ⌘L, ⌘F, ⌘,
  and ← / → on a hexagram page are in `on_key_capture` until the M7 menus.
- **Context menu** is Rune's native pop-up (`Tx::popup_menu` at the click point), so tests drive it with
  `secondary_down/up` and `resolve_popup`. Its items act on the clicked row, not the open reading.
- **Delete** from the sidebar only moves the route when the deleted reading is the one on screen. The confirm
  dialog now lives in `screens/dialogs.rs` so it mounts on every route.
- **Settings gear** opens a placeholder dialog (`Dialog::Settings`) until M7.
- **Search field clear button** is only added while the field has text (the kit shows it permanently otherwise).
- **Library grid:** tiles are `row().flex_wrap()` children keyed by number, widths computed so columns exactly fill
  the width (minimum 132, height 148, gap 12); `directional_focus()` gives 2D arrow navigation. Hover lift is a
  scale of 1.02 plus an `e2` shadow layer that fades in (`group_opacity`); the dark rim brightening on hover is
  skipped. The matrix cells use a 1.03 scale only. Matrix headers stack symbol, image and pinyin in the columns (the
  one-line "☰ Heaven · Qián" is their accessibility label); row headers sit beside the symbol. A small "Lower →" /
  "Upper ↓" corner caption names the axes.
- **Library search** also matches Legge's name (SPEC §5), so "kun" shows 2, 3, 47 and 61 (Legge writes 3 as "Kun" and
  61 as "Kung Fû"). Test 12 asserts that 2 and 47 are present.
- **Hexagram page:** header holds the back chevron, "‹ ›" icon buttons and the Contrast "Copy for chat"; the page
  also carries the footer prev/next ghost buttons from SPEC §5. Use-of text is the last row of the Lines card.
  Copy for chat uses `export::hexagram_chat` (its first line differs from SPEC's heading wording and is covered by
  snapshot tests).
- **Scenes** `cast-*` (except `cast-empty`, which shows the empty sidebar) and `reading-*` get a seven-reading
  backdrop (`scenes/history.rs`).

## M7 (settings, menus, accessibility, polish)

- **Drawn glyphs replace the Unicode symbols** (`components/glyph.rs`, built on the new `line::bar`
  primitive). Trigram: 3 bars, 14 pt wide (16 pt in matrix headers), `ink_muted`. Hexagram mark: 6 bars,
  bar height 0.11 x width, gap 0.085 x width; 18 pt `ink` for the primary in history rows and caption
  rows, 12 pt `ink_muted` for the relating mark, 26 pt on the hexagram page header. The `symbol` and
  `symbol_display` type styles are gone.
- **History rows:** the lead is a fixed 36 pt (primary 18 pt, relating 12 pt beside it, no arrow). The
  relating mark in muted ink and smaller size reads as secondary, and titles now get about 190 pt.
  Row accessibility labels read "{question}. Hexagram 3, Difficulty at the Beginning, changing to
  hexagram 58, The Joyous. {time}".
- **Changed lines in the relating figure** use a new token `accent_changed`: light stays `accent` at 55%
  (`#B5382A8C`, a clean salmon on white); dark is `accent` blended 50% towards `ink` (`#EBAAA0`), which
  reads as lighter and clearly secondary instead of brown. `Theme::accent_at` is gone.
- **Dead code:** removed `Tokens::surface_raised` (nothing paints it; dialogs use the kit's surface),
  `metrics::{BLOCK_GAP, RADIUS_SM, e1, e3}`, `Motion::fade_s`, `Clock::offset_now`, `copy::BACK`.
  `Tokens::surface` stays for the contrast test and is `allow(dead_code)` outside tests;
  `Loaded::Corrupt::backup` likewise (read by tests). `reason` was dropped.
- **Appearance:** the view resolves dark itself (`actions::is_dark`: override, else `cx.system_dark()`), and
  also calls `tx.set_color_scheme` so native chrome follows, plus `tx.color_motion(calm)`.
- **Settings dialog** is the kit `Dialog` (460 pt, `body_padded`, transparent footer fill) holding one
  `section::group` card of rows (label left, kit `SegmentedControl` / `Select` / `Switch` right). Footer:
  a muted kit `Link` "About Ching-er" and the Contrast Done button. Return closes it (`on_key`), except
  while the method select is open. The About sheet is a second kit dialog (`Dialog::About`); Done closes
  it to the page, not back to Settings.
- **Settings saves** go through a serial worker (`settings_io::schedule`, latest wins) like history, not
  one task per change, so quick changes cannot land out of order. Casting method here is the default for
  new casts; a cast under way keeps its own method. About's sources paragraph is ours (SPEC gives no
  text); the randomness paragraph is RANDOMNESS §6 verbatim (a test compares it to the doc).
- **Menus** (`menus.rs`): About (replaces the standard item), Settings... (app menu), a Reading menu and a
  View menu, with the SPEC §8 shortcuts, on top of `standard_menus()`. Enabled state is per route (plus
  "no dialog open"); `menus::sync`, called from the root view, re-sends the set with
  `AppHandle::set_menu` only when `MenuCtx` changes. Delete Reading uses `keys_first` so a focused text
  field keeps cmd-Backspace. "Toss Coins" and "Toss All" are enabled only when a toss can start.
- **Shortcuts moved to the menu:** cmd-N, L, F, comma, T, shift-T, shift-C, option-C, E, delete and
  cmd-[ / ] (removed from `on_key` and `on_key_capture`, so nothing fires twice). Still key handlers:
  Space, 6 to 9, cmd-Return (cast) and left / right (hexagram page). AppKit never routes menu
  equivalents through Rune's headless runtime, so tests pick items with `tests::menu(rt, id)`.
- **Toss announcements** were already `tx.announce`; actions now also record `Ui::last_announced` so
  tests observe them.
- **Reduce Motion** is tested by forcing it in the root view (`cx.reduced_motion(true)`): `presented` has
  no rotation, so test 15 asserts the cast machine never lifts the coins (`air`) and the toss completes
  with the same result as the normal run.
- **System material** for the sidebar stays flat (decided in M5).
- **Needs a real window:** the native menu bar (order, separators, disabled items, key equivalents,
  cmd-Backspace in a text field), `set_color_scheme` on native chrome, and Reduce Motion with the system
  setting on.
- **Icon.** The original `assets/icon.svg` was a generic teal "CE" placeholder (kept as
  `assets/icon-original.svg`). The new icon is a hexagram (Tai, with one vermilion line) on a dark
  ink rounded square in the macOS 824/1024 template. `assets/AppIcon.icns` is rendered from it
  (QuickLook render, alpha recovered by black/white matting, `iconutil`); preview in
  `docs/screens/m8-icon-preview.png`.
- **Bundle.** `rune bundle` (rune-cli at the pinned rev) from `[package.metadata.rune.bundle]`;
  ad-hoc signed, not notarised. Minimum macOS 13.0 (Rune's default). No fallback script was needed.
- **Launch time.** Release build, `process_age` at `on_ready` (after frame 1 is presented):
  246, 297 and 327 ms. `frame.first.presented` is about 155 ms after the first mark.

## M9: Simple I Ching (Wilhelm) translation

- **Default text** is the Simple I Ching translation of Wilhelm (CC0), with his commentary.
  Legge stays as the "Translation" setting (Select, "Wilhelm (modern English)" / "Legge
  (1882)"). The setting is stored as `translation` in `prefs.json`; a missing or unknown value
  means Wilhelm. It sits above "Reading text size" in the Settings card.
- **Data schema 2**: `text.{wilhelm,legge}` plus a Wilhelm-only `commentary` object (DATA.md).
  Hexagram names, pinyin and trigram data are unchanged; Legge's romanised name still shows on
  the hexagram page.
- **Verse** is rendered as one text element per `\n`-separated line (a column with no gap), so
  breaks do not depend on Rune's handling of `\n` and long lines still wrap.
- **Commentary disclosure** is the kit `Collapsible` (Mini size, muted 11.5 pt "Commentary" with
  a chevron that turns), so it is a focusable control with the screen-reader label "Commentary
  on the Judgment" and so on. It animates on the kit's own disclosure spring (the same one the
  "All six lines" accordions use) rather than a new theme spring; Reduce Motion is applied by
  the framework. Open state lives in `Ui::commentary_open`, keyed by hexagram and passage, so it
  survives switching translation and is shared between a changing line and nothing else (the
  "all six lines" rows have their own keys). Body text is the serif body in `ink_muted`.
- **Hexagram page** shows the Wilhelm `overview` as muted serif paragraphs under the title block.
- **Export**: chat text never carries commentary and joins verse lines with spaces. The Markdown
  file uses hard breaks and adds commentary blockquotes under the Judgments (primary and
  relating), changing lines, use-of and shown unchanging lines. The Image commentary is omitted
  to keep the file readable; the app shows it.
- **Search** in the library also matches Judgment, Image and line text of both translations
  (verse breaks fold to spaces). History search is unchanged.
- **About / README credits** list Simple I Ching first, then Legge.

## Cross-platform port (0.2.0)

- **Accelerators use `mod+`, never `cmd+`.** In Rune's `Shortcut`/`Chord` grammar `cmd` is an
  alias of `super`: the Windows key off macOS. `mod` is the primary key (⌘ on macOS, Ctrl
  elsewhere). `menus.rs` uses `mod+…` and the on-screen hints are produced from the same strings
  by `Chord::label()` (`src/keys.rs`), which prints "⇧⌘C" on macOS and "Ctrl+Shift+C" elsewhere.
  The old `*_KEYS` string constants in `copy.rs` were glyph literals and are gone.
- **Delete Reading is Ctrl+Backspace off macOS**, the direct translation of ⌘⌫. The item is
  `keys_first`, so a focused text field (notes, question) gets the chord first and keeps its
  "delete word" meaning; only outside a field does it delete the reading (after the usual
  confirmation).
- **`App::titlebar` replaces `App::chrome`.** Same macOS result (the render of every scene is
  byte-identical to before on macOS) but Windows and Linux get window controls. Titlebar band is
  40 pt (`metrics::TITLEBAR_H`, equal to `SIDEBAR_TOP`). The pane header pads its right side by
  `chrome_insets().trailing - PANEL_MARGIN + 8` when something sits there (Windows caption
  buttons, a Linux frame's right-hand buttons), else 24 pt as before. A left-hand button layout
  on Linux lands over the sidebar's empty top 40 pt, which is a drag area.
- **Linux draws Rune's frame (`own_frame(true)`) on X11 and server-decorated Wayland**, so the
  integrated header looks the same as on GNOME Wayland (where Rune always draws it) instead of
  stacking a native title bar over our own. `RUNE_LINUX_FRAME=0` restores the native frame if a
  desktop misbehaves.
- **No serif; sans everywhere** (user preference, later in the port). Question, verse, commentary,
  names and guidance use Rune's embedded Inter, which is the same on all three OSes, so nothing
  is bundled and the serif investigation (Source Serif 4, `Tx::add_static_font`) was removed.
  Weights: display 600, question 600, title 600; body 400 at 15/16/18 pt with 1.6 line height.
  The guidance sentence stays italic (Inter's oblique reads well).
- **English name first, pinyin quiet.** Pane titles, section headings, footer buttons, the
  guidance sentences, chat/Markdown export headings and accessibility labels lead with the English
  name. Pinyin survives as a small `meta` line under the name (figures, tiles, detail page) and
  in parentheses in exports ("## 3 Difficulty at the Beginning (Zhūn)"; summary lines
  "3 Difficulty at the Beginning ䷂ (Zhūn; Water over Thunder)"). Search still matches pinyin.
- **Time zone offset on Windows** uses the UCRT's `_localtime64_s` (declared locally) instead of
  `libc::localtime_r`, which doesn't exist there; the offset is the local calendar fields minus
  the instant. The one test that makes writes fail with a read-only directory is unix-only.
- **Windows exe icon** is embedded by `build.rs` with `winresource` (a Windows-only
  build-dependency). On Linux the window icon comes from the `.desktop` entry, matched through
  `rune::set_app_id("app.ching-er")`.
- **Bundling.** `rune bundle` takes one icon and one category, so `Cargo.toml` keeps the macOS
  values and the Windows and Linux builds pass `--icon` (PNG) and `--category` on the command
  line (the release workflow does). Formats: dmg (aarch64 and x86_64), win-zip and msix,
  appimage, deb and tar-gz. Nothing is signed.
- **CI renders on the headless path on every OS** with debug builds (the headless flags are
  debug-only), Linux on lavapipe. The scene PNGs are an artifact per OS, not compared pixel for
  pixel: font rendering differs by platform.
- **Copy** no longer names macOS ("your operating system's cryptographic random number
  generator", "stored on this computer", "your system's reduce-motion setting").
- **Copy button.** The reading and hexagram pages' primary button is "Copy" (accessible names
  "Copy reading" / "Copy hexagram"); the menu item and the sidebar context-menu item are "Copy
  Reading", because a bare "Copy" would sit beside Edit → Copy (⌘C). The toast keeps "Copied.
  Paste it into a chat to talk it over.", which is still true of the text it copies.
- **Question field.** The cast screen's question is a 3-row text area growing to 10 rows, Return
  inserts a newline, and the primary key plus Return tosses (an `on_key_preview`, since the kit
  field otherwise swallows that chord as "submit"). A question over 80 characters or with a line
  break is shown on the reading screen as body text under a small "Your question" label, not as
  a title; history rows show its first line.
- **Headless renders on Windows draw the caption buttons**; on Linux and macOS they draw no window
  controls, so the Linux frame's buttons are covered only by the inset test
  (`src/tests/chrome.rs`), not by a picture.
- **Release workflow on a branch.** `workflow_dispatch` only registers once the file is on the
  default branch, so the bundles were tested by a temporary push trigger for this branch, since
  removed. After merge, "Run workflow" works.
- **Windows headless renders omit the sidebar history and the library grid.** Seen in CI on the
  Windows runner (software D3D12 adapter) only: the element tree for the `library` scene is
  identical to Linux's (same 14 history rows, 128 tiles, same rects, opacity 1.0), but the PNG
  paints none of them while everything else, including the reading page, is drawn. State and
  layout are therefore the same; what is lost is paint, in Rune's headless path on that adapter.
  Not diagnosed further. The Linux and macOS renders are the reference for those two views.

## Flat coin and 0.6 s toss (M11)

- Coin tokens `coin_hi/mid/lo/ink` removed; coins draw in `ink`. Yang is a solid disc, yin a ring
  with an outlined hole (7 pt weight, tuned by eye at 96 pt). Idle coins are the solid face at 30%.
- Toss: `coin_spin` (0.44, 0.04) and `coin_hop` (0.30, 0.2); fall at 0.22 s; coins land by 0.60 s.
  The old landing pulse (scale 1.06) is replaced by the apex scale 1.1 easing back with the hop
  spring. `Timing.stagger` became `delays: [f32; 3]` (30, 90, 0 ms).
- The spoken announcement keeps the full `chip_text` ("Young yang", "changing"); only the visible
  caption is lowercase with the accented label (`copy::caption`).
- Coin accessible labels now say "solid side" / "ring side".

## Time-driven toss and the vertical cast column (M12)

- **Cause of the jank.** The hop was two spring retargets (rise on the press, then a "fall" wake at
  0.22 s) with an underdamped spring. A per-frame trace (`presented("cast/coin/N/body")`) showed the
  retarget at the wake did not animate: every coin snapped from its apex straight to the table in one
  frame. The spring also overshot, and the apex scale rode the same spring.
- **Fix.** Each hop is one `El::sequence` (Rune keyframes on the shared render clock): a single
  parabola, up on `cubic(1/3, 2/3, 2/3, 1)` (y = 2s - s^2) and down on `cubic(1/3, 0, 2/3, 1/3)`
  (y = s^2), meeting at the top at rest and ending exactly at 0. No landing bounce. The spin is one
  `Curve::tween` (ease-out) over the whole flight, with `AnimExt::delay` for the stagger. Nothing
  is retargeted mid-air; the machine no longer has a "fall" wake (`fall_at` removed).
  `Motion::hop`/`spin`/`flip` build them (`Sequence` needs `'static` beats, so each distinct hop is
  built once and cached). The sequence is attached only while a thrown toss is on screen (phase not
  Ready), and consecutive hops differ by 1 microsecond of delay so a repeated hop restarts.
- Timings: flight 0.50 s, delays 40 / 100 / 0 ms, last coin lands at 0.60 s; "Toss all" flight 0.36 s,
  delays 10 / 40 / 0 ms, lands at 0.40 s. Heights 28 pt times 0.88 / 1.0 / 0.76. No apex scale (the
  yarrow bundle keeps 1.04). `coin_spin`, `coin_hop` springs removed.
- **Layout.** One centred column under the question: forming figure (`fig_md` 168, shrinking to
  `fig_sm` 120 in short windows, by `figure_width`), then coins (64 pt, 24 pt apart, 32 pt of hop
  headroom), caption, buttons, count. Manual and yarrow use the same spot. At 880x600 the whole
  column fits with the 120 pt figure. The side-by-side layout and its 980 pt breakpoint are gone.
- A new line enters with an offset rise (2 line heights) plus the existing scale and fade, so it
  appears to come up from the coins. It starts when the last coin lands.

## PDF export (M13)

- **Library: `krilla` 0.8.2** (high-level, from the Typst ecosystem) over `printpdf` and a raw
  `pdf-writer` layout. It shapes text with rustybuzz, subsets and embeds TrueType fonts with a
  ToUnicode map (so text is selectable and searchable), has vector paths and builds on 1.99.1.
  Taken with `default-features = false, features = ["simple-text"]` so no image decoders come
  along. `printpdf` has weaker shaping and subsetting; `pdf-writer` alone would mean writing font
  embedding by hand. Binary size and build time are in the milestone report.
- **A new crate, `crates/ching-pdf`,** rather than a module of `iching`: `iching` stays free of
  PDF and font dependencies, and the app depends on both. Shared headings and credits moved into
  `iching::labels` (`headings.rs`) and `Translation::plain_credit`, with `copy.rs` re-exporting
  them, so the screen, the Markdown and the PDF use one wording. Export headings ("Changing
  line(s)", the use-of title, "Unchanging lines") now come from the same helpers.
- **Layout model apart from drawing:** `content` builds chunks (items positioned inside a chunk
  plus keep-with-next flags), `paginate` places them, `draw` writes the PDF. The first two are
  tested without producing a PDF. Text is measured with rustybuzz, the shaper krilla draws with.
- **Fonts.** Rune embeds the variable `InterVariable.ttf`, which krilla cannot instance and Rune
  does not expose, so the static Inter 4.1 Regular, Italic and SemiBold TTFs (about 1.2 MB) are
  vendored in `assets/fonts/` with `OFL.txt` and embedded with `include_bytes!`.
- **Content equals the Markdown file:** emphasis always shown (not tied to the on-screen toggle),
  no Image commentary, "Changing line" singular for one. The PDF has no "Lines, bottom to top"
  cast legend: the figures carry it.
- **Paper:** A4, or Letter for US/CA/MX/CL/CO/VE/PH/GT/CR/PR locales (`Paper::for_locale`). The
  locale comes from `defaults read -g AppleLocale` on macOS, `GetUserDefaultLocaleName` on
  Windows and `LC_PAPER`/`LC_ALL`/`LC_MESSAGES`/`LANG` on Linux, on the export's task thread.
  Windows and Linux detection were compile-checked, not run.
- **Unsupported characters.** Inter has no CJK or emoji and there is no system-font fallback
  (cross-platform and offline), so such characters in a question or notes print as `?`. The
  Markdown export keeps them.
- **Menu.** "Export…" opens a kit `Menu` (as the overflow menu) with "Export as PDF…" (⌘E) and
  "Export as Markdown…" (⇧⌘E). The Reading menu has both items. The hexagram page has no export,
  so it is unchanged. Status toasts reuse "Exported" / "Couldn’t export the reading.".
- **Page 1 is not a forced cover:** the first section starts below the emphasis if its heading
  and first lines fit, else on page 2.
- **Dev profile:** `ching-pdf` and its font/PDF dependencies compile with `opt-level = 3` in dev,
  because unoptimised shaping made a PDF take about 30 s in tests.
- **"What to read" replaces "Traditional emphasis".** The guidance label (screen, Markdown line
  `**What to read:**`, PDF cover) is now "What to read", with the more specific sentences in
  `guidance.rs` (DOMAIN §5). The Markdown line no longer says "(Zhu Xi)"; the rule's source is
  still named in DOMAIN §5 and the screen's info tooltip.
