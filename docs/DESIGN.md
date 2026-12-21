# Visual design

The direction is **Rune's own visual language** (see `.reference/rune/demo/settings-light.png`
and `demo/kit/*.png`), with a classical reading voice:
- quiet, near-neutral surfaces
- content grouped into one rounded card per section, with faint inset dividers between its
  rows (like a macOS/Rune settings list), never a box per item
- near-black "Contrast" buttons for the main action
- sans throughout: Inter, with weight and size doing the work a serif would
- one seal-vermilion accent, reserved for what is *changing*

The hexagram figures and the flat ink coin are the personality; everything around them stays
restrained.

**Avoid:**
- coloured left-edge bars
- tinted boxes
- pill badges ("★ leads", "changing" chips)
- letter-spaced ALL-CAPS labels
- per-item cards
- drop shadows on content

These read as generic generated UI. (This change was made at the user's request after M2.) Motion is physical (springs),
brief, and always explains a change of state; it is never decoration for its own sake.

Everything here is a token in `src/theme/`. Views never contain colour literals, raw springs or
off-scale spacing.

## 1. Principles

1. **The text is the hero.** Reading pages are a single centred column (max 720 pt), with
   generous leading and nothing competing beside them.
2. **One accent, one meaning.** Vermilion marks *change*, and only change: changing lines and
   their ○/× markers, the transformation arrow, and the word "changing". Buttons are not
   vermilion. The primary action is the kit's `Contrast` button.
3. **Group, don't box; tone, not borders.** Related rows share one card (§5.4). A card is
   defined by its **fill**, a surface a step off the page with a barely-there diagonal gradient,
   and at most a **whisper of an edge**: a 1 pt rim with a diagonal gradient that is faintly lit
   at the top-left and fades to almost nothing at the bottom-right (the Linear/Vercel
   "lit edge"). There are no solid outlines and no coloured edges anywhere. A section is a
   sentence-case label above its card, the same pattern as Rune's settings window.
   - **The squint test:** at arm's length, you see soft panels, not outlines. If an edge reads as
     a line, it's too strong.
4. **Motion explains.** A coin spins because it's being tossed, a line draws because it was just
   made, and the figure flies because the cast *became* the reading.
5. **Both themes are first-class.** Every screen is checked in light and dark (TESTING §3).

## 2. Colour tokens (`theme/palette.rs`)

`pub struct Tokens { … }` has one `const LIGHT: Tokens` and one `const DARK: Tokens`. Use
`Color::srgb(0xRRGGBB)` (verified constructor) and `Color::srgba(0xRRGGBBAA)` for alpha.

| Token | Light | Dark | Use |
|---|---|---|---|
| `page` | `#F5F5F3` | `#111112` | window/main background |
| `sidebar` | `#EDEDEA` | `#0B0B0C` | sidebar background |
| `surface` | `#FFFFFF` | `#1B1B1D` | grouped cards, text areas, tiles |
| `surface_raised` | `#FFFFFF` | `#242427` | dialogs, popovers, hovered tiles |
| `ink` | `#18181B` | `#EDEDEF` | primary text, yang/yin line ink |
| `ink_muted` | `#6B6B71` | `#A1A1A8` | secondary text, section labels |
| `ink_faint` | `#A3A3A8` | `#626268` | placeholders, slot numbers, empty slots |
| `divider` | `#0000000D` (ink 5%) | `#FFFFFF0F` (white 6%) | the only "line" inside cards: row dividers, inset |
| `accent` | `#B5382A` | `#EA6752` | changing lines, markers, the word "changing", ⟶ |
| `jade` | `#3E7A65` | `#73B79D` | "Saved" flash only |
| `selection` | `#E4E4E1` | `#252528` | sidebar selected row |
| `hover` | `#0000000A` (alpha) | `#FFFFFF0D` | row/tile hover overlay |

**Card surface recipe** (`theme::Surface`; every card, tile, input-like area and dialog uses it):

| Part | Light | Dark |
|---|---|---|
| Fill (`linear_gradient`, angle 3π/4 = top-left → bottom-right) | `#FFFFFF` → `#FBFBFA` | `#1D1D20` → `#19191B` |
| Edge (`border_linear_gradient(1.0, 3π/4, stops)`) | `(0.0, #0000000F)`, `(0.5, #00000008)`, `(1.0, #0000000B)` | `(0.0, #FFFFFF1F)`, `(0.45, #FFFFFF0A)`, `(1.0, #FFFFFF05)` |
| Shadow | none at rest; hover `e2` for tiles only | none |

In dark mode the rim reads as light catching the top-left edge. In light mode it is a faint
shadow line that is strongest at the top-left and nearly gone at the bottom-right. Both are tuned
by eye: render, squint, and reduce until it is only just perceptible. Record the final stop values
in DECISIONS.md. The angle uses Rune's CSS convention: `0.0` = bottom-to-top, `PI` =
top-to-bottom, and `3π/4` = toward the bottom-right (verified API, `El::border_linear_gradient`).
| `shadow` | `#3A2A1420` | `#00000066` | elevation shadows |

**Kit mapping:** rune-kit controls (Button, Switch, SegmentedControl, Select, TextInput,
TextArea, Dialog, Menu, Tooltip, Toast, Accordion) get their colours from
`Kit::from_palette(PaletteSeed { bg: page, fg: ink, accent: ink })`. The accent seed is `ink`,
so kit focus and selection stay neutral, as in Rune's demos. The vermilion `accent` is applied
only by our own components., built once per theme. Keep it in
`Theme` and cache it with a `OnceLock` per (dark) bool; don't rebuild it every frame.

**Contrast requirement (tested):** `ink` on `page`/`surface` ≥ 7:1, `ink_muted` on `page` ≥
4.5:1, `accent` on `page` and on `surface` ≥ 4.5:1, in both themes. Compute
contrast with WCAG relative luminance in a unit test, `theme::palette::tests` (rune's
`Color::luminance()` exists). If a value fails, adjust its lightness slightly and record the
change in docs/DECISIONS.md.

## 3. Typography (`theme/typography.rs`)

**Families**
- UI: Inter, Rune's default embedded sans (`Family::Sans`).
- No serif anywhere: the reading text, question, guidance and names are all the UI sans. Rune's
  `Family::Sans` is its embedded Inter (SIL OFL) on every OS, so the face is identical on macOS,
  Windows and Linux and nothing is bundled by the app. The guidance sentence is the one italic
  (Inter's oblique, which looks right at 15 pt); everything else is upright.
- Hexagram names: the English name is always the primary text; the pinyin is secondary, in
  `meta` and `ink_muted` or `ink_faint`, or dropped where space is tight (history rows, headings,
  footer buttons).
- Symbols (䷀–䷿ hexagrams, ☰–☷ trigrams): not shown in the UI, because the fallback font renders
  them tiny and blurry. They are drawn instead (`components/glyph.rs`: trigram 14 pt, hexagram
  marks 12 to 26 pt). The Unicode text stays in clipboard and export text. No Chinese text appears
  anywhere in the UI.

Build styles with `TextStyle::new(size, weight).lh(line_height).tracking(t).family(f)`
(verified).

| Token | Family | Size / weight / line height | Tracking | Use |
|---|---|---|---|---|
| `display` | sans | 30 / 600 / 38 | −0.5 | hexagram English name on detail |
| `question` | sans | 26 / 600 / 34 | −0.4 | reading question |
| `title` | sans | 20 / 600 / 28 | −0.2 | figure captions' English name, cast prompt |
| `headline` | sans | 15 / 600 / 20 | 0 | card titles (line labels), dialog titles |
| `body` | sans | 16 / 400 / 26 (S 15/24, L 18/29) | 0 | Judgment, Image, line texts |
| `ui` | sans | 13 / 440 / 18 | 0 | controls, rows |
| `ui_strong` | sans | 13 / 560 / 18 | 0 | selected row, buttons |
| `pane_title` | sans | 17 / 600 / 22 | −0.2 | pane header title (§7) |
| `meta` | sans | 11.5 / 450 / 14 | 0 | timestamps, captions; use `font_features("tnum")` for numbers |
| `section` | sans | 13 / 560 / 18 | 0, sentence case | section labels above cards, history groups ("Today") |
| `symbol_display` | sans (fallback) | 44 / 400 / 52 | 0 | hexagram symbol in the detail header |
| `symbol` | sans (fallback) | 22 / 400 / 26 | 0 | ䷂ in history rows and figure captions |

Text is single-line unless you call `.wrap()`. All body copy must `.wrap()` and have a bounded
width.

## 4. Space, size, radius (`theme/metrics.rs`)

Base unit 4 pt. Allowed spacing: **2, 4, 6, 8, 12, 16, 20, 24, 32, 40, 48, 64**.

| Token | Value | Use |
|---|---|---|
| `sidebar_w` | 248 | sidebar width |
| `page_pad_x` | 48 | main content side padding (24 under 980 pt window width) |
| `page_pad_top` | 40 | below the titlebar area |
| `reading_max_w` | 720 | reading/detail column |
| `cast_max_w` | 880 | cast screen |
| `section_gap` | 32 | between reading sections |
| `block_gap` | 16 | between blocks in a section |
| `row_h` | 52 | history row |
| `nav_h` | 32 | sidebar nav item |
| `radius_sm` / `md` / `lg` / `xl` | 4 / 8 / 12 / 16 | chips / inputs, rows / cards, tiles / dialogs |
| `coin` | 64 | coin diameter (cast stage) |
| `fig_lg` / `fig_md` / `fig_sm` / `fig_xs` | 200 / 168 / 120 / 56 | figure widths: detail / reading and cast forming (shrinks to `fig_sm` in a short window) / minimum / tiles |

**Elevation** (`box_shadow`):
- `e1`: 0 1 2 `shadow`
- `e2`: 0 6 18 −6 `shadow` plus 0 1 3 `shadow` (hovered tile, popover)
- `e3`: 0 24 48 −12 `shadow` (dialog)

## 5. Components

### 5.1 Coin (`components/coin.rs`)

A cash coin in the app's flat language: a disc in `ink` (the same token as the figure's yang
lines, so near-black in light and near-white in dark) with a true square hole cut out with an
even-odd path, so the page shows through. No gradient, rim, shadow or bronze.

- **Size:** `coin` (64). Two stacked faces of the same size are absolutely positioned at (0, 0).
  The square hole is 14.7 pt (22/96 of the diameter).
- **Yang face (3):** the solid disc with the hole.
- **Yin face (2):** a ring of 4.7 pt weight (7/96 of the diameter) with the hole outlined by a square ring of the same weight. Hollow against solid echoes broken against unbroken lines, so the result reads at a
  glance. `Face::of(Coin)` maps 3 to `Solid` and 2 to `Ring`.
- **Spin (verified approach):** Rune culls faces turned past ±90° about Y. The coin keeps a
  cumulative angle θ; the solid face renders at `rotate_y(θ)`, the ring face at
  `rotate_y(θ + π)`. `θ_new = θ_old + 2π·n + adjust`, `adjust ∈ {0, π}`, n = 1 or 2 full turns
  (cosmetic, RANDOMNESS §3; "Toss all": 1). One `Curve::tween` over the whole flight, ease-out
  `cubic(0.2, 0.55, 0.35, 1)`, so it is fast off the hand and never lingers edge-on.
- **Hop:** one time-driven parabola per coin (`El::sequence`, `Motion::hop`): up on `cubic(1/3, 2/3,
  2/3, 1)`, down on `cubic(1/3, 0, 2/3, 1/3)`, zero speed at the top, ending exactly at rest. No
  bounce, no apex scale. Height `JUMP` 28 pt times 0.88 / 1.0 / 0.76; flight 0.50 s; start delays
  40 / 100 / 0 ms (`AnimExt::delay`); the last coin lands at 0.60 s. The stage reserves 32 pt of
  headroom above the coins. Nothing is retargeted mid-air.
- **Idle (before the first toss):** the solid face at 30% opacity, no hover effect.
- **Manual mode:** the coin is a button (`role("button")`, label "Coin 1: unset"). A press turns
  it to the next face. The unset state is a faint 3 pt ring in `ink_faint` with a "?" in
  `ink_faint`.
- **Caption:** after landing, small `meta` text in `ink_muted` fades in under the coins:
  "3 + 3 + 2 = 8 · young yin". For 6 and 9 only the label ("old yin", "old yang") takes `accent`.
- **Reduced motion:** no spin, hop or scale. The faces cross-fade (opacity, 0.22 s) and the caption
  appears.

### 5.2 Line (`components/line.rs`)

`fn line(value: Option<LineValue>, width: f32, state: LineState) -> El`
- **Height:** `width × 0.09`, rounded to whole points, minimum 4. The radius is height × 0.25.
- **Yang:** one bar the full width.
- **Yin:** two bars, each `(width − gap) / 2`, where `gap = width × 0.16`.
- **Ink:** `ink` for static lines. Changing lines in the primary use `accent`. In the relating
  figure, lines that changed use `accent_changed` (light: `accent` at 55%; dark: `accent` blended
  halfway to `ink`, because alpha over the dark page turned muddy brown).
- **Changing marker** (primary only), centred to the right of the line at 10 pt distance, sized
  height × 1.6:
  - ○ for old yang: a ring with 2 pt stroke in `accent`.
  - × for old yin: two crossed rounded bars in `accent`.
- **Empty slot (cast forming):** a faint filled yang bar (`ink_faint` at 16%, no outline) with
  the slot number on the left in `meta` `ink_faint`.
- **Line draw (M-line-draw):** a new line mounts with `Transition::scale(0.4)` combined with
  `Transition::opacity()`, using `motion.line_draw`. Scale it from the line's centre on the x
  axis only if `scale_xy`/`Transition::scale_anchor` allows, otherwise uniformly. Make the
  marker's `enter_delay(0.18)` pop with `bouncy` (M-marker).

### 5.3 Hexagram figure (`components/figure.rs`)

`fn figure(lines: [LineValue; 6] or bits, role: FigureRole, width: f32) -> El`
- A column of six lines, **top line first in layout** (line 6 at the top), separated by
  `gap = width × 0.075`.
- `FigureRole::{Primary, Relating, Plain}` controls the accent rules above.
- **Key:** `"fig/{role}/{reading-id-or-n}"`. The cast's forming figure and the reading's primary
  figure share `.matched("cast-figure")` for M-matched.
- **Accessibility:** a single element with `role("image")` and the label from SPEC §9. Child
  lines are hidden from accessibility.

### 5.4 Other pieces

- **Section label:** `section` style in `ink_muted`, sentence case ("Primary · 3 Difficulty at the Beginning", "Changing
  lines"). 24 pt above it, 8 pt below it to its card. Optional actions sit right-aligned on the
  same baseline.
- **Grouped card** (`components/section.rs::group`): the card surface recipe from §2, radius
  `lg`, no shadow. It holds rows separated by 1 pt `divider` lines inset 16 pt from the left (and
  stopping 16 pt from the right). Rows have 16 pt horizontal and 14 pt vertical padding. The
  layout pattern is `.reference/rune/demo/settings-light.png`, but borderless.
- **Text row (Judgment/Image):** a `ui_strong` label in `ink_muted` on its own line, then the
  body text 4 pt below it. They are two rows of the same group card.
- **Line row** (inside the "Changing lines" or "All six lines" group card): a left gutter 48 pt
  wide holds a **mini line glyph**, the actual line drawn at 26 pt wide, in `ink` or, if changing,
  in `accent` with its ○/× marker. To the right are the label (`headline` style, `ink`) and the
  text below it. On the label's line, right-aligned in `meta`:
  - the word "changing" in `accent`, for a changing line
  - "Leads" in `ink` at weight 600, when Zhu Xi guidance names this line; then the label text
    also takes weight 650

  There are no tinted backgrounds, badges or side bars. Everything uses typography and the glyph.
- **Guidance:** no box. It is a single block directly under the figures, centred, max 560 pt
  wide. A `meta` label "What to read" in `ink_muted` sits above the guidance sentence in
  italic 15/24 `ink`, with a small kit `IconButton` (info) and the tooltip text from SPEC
  §4 beside the label.
- **Result line (cast):** plain centred `meta` text under the coins in `ink_muted`: "3 + 2 + 2 = 7
  · young yang". For a changing result the label ("old yin") is `accent`.
- **Errors and warnings:** the kit `Callout` component (Danger/Warning variants), never a custom
  box.
- **History row:** height 52, radius `md`, `hover` overlay. The selected row uses the
  `selection` fill and `ui_strong` title. The symbol is in `symbol` style.
- **Library tile:** the card surface recipe, radius `lg`, no shadow at rest. Hover: the `e2`
  shadow and scale 1.02 (M-hover-lift); in dark mode the rim's top-left stop also brightens to
  `#FFFFFF2E`.
- **Buttons:** kit `Button` throughout, unstyled beyond the kit. The one primary action per
  screen uses `ButtonVariant::Contrast` (near-black in light, near-white in dark). Others use
  `Neutral` or `Ghost`. Destructive confirmations use `Danger`.

### 5.5 PDF export (`crates/ching-pdf`)

The PDF is the reading screen as a printed page: white paper, the light-theme tokens only (`ink`,
`ink_muted`, `ink_faint`, `accent`, `accent_changed` blended over white, `selection` for hairlines;
a test compares them with `theme/palette.rs`). Sans only, Inter Regular / Italic / SemiBold.
No boxes, borders or badges.

| Element | Face / size / leading | Colour |
|---|---|---|
| Kicker ("I Ching reading") | Semibold 9 / 13 | `ink_muted` |
| Question | Semibold 25 / 31, balanced lines | `ink` |
| Long-question body | Regular 11 / 17.5 | `ink` |
| Meta line | Regular 9.5 / 14 | `ink_muted` |
| Hexagram name | Semibold 17 / 22 | `ink` |
| Number, pinyin, trigram line | 9 to 9.5 | `ink_muted` |
| What to read | Italic 12.5 / 19.5, centred, 350 pt | `ink` (label `ink_muted` 8.5) |
| Section heading | Semibold 9.5 / 14 over a 0.6 pt hairline | `ink_muted` |
| Passage label | Semibold 9.5 | `ink` ("changing" `accent`, "Leads" `ink` semibold 8.5) |
| Verse | Regular 10.5 / 16.5 | `ink` |
| Commentary | Regular 9 / 14, label 8 | `ink_muted`, label `ink_faint` |
| Footer | Regular 7.5 | `ink_faint` |

Grid: 64 pt side margins, a 120 pt label column, a 24 pt gutter, the text column filling the rest.
Figures: 168 pt wide, centres 296 pt apart, an accent arrow between. Proportions are the app's:
line height 9%, gap 7.5%, split of a broken line 16%, marker 1.6 line heights at 10/168 of the
width, stroke 2/168. Hairlines between passages use `selection`.

## 6. Motion (`theme/motion.rs`)

Every spring is defined here as `Spring::new(duration_seconds, bounce)` (verified signature), then
divided by the animation-speed factor (Relaxed 0.75, Normal 1, Brisk 1.5) when the `Motion` struct
is built.

| Token | Spring (duration, bounce) | Used by |
|---|---|---|
| `instant_hover` | `Anim::INSTANT` | all hover fills (root `.hover_motion_within`) |
| `quick` | (0.22, 0.0) | press feedback, small toggles |
| `smooth` | (0.42, 0.08) | layout changes, route content, sidebar selection |
| `bouncy` | (0.55, 0.32) | markers |
| `line_draw` | (0.5, 0.18) | new line entrance |
| `matched` | (0.65, 0.14) | cast figure → reading figure flight |
| `calm` | `tok::motion::CALM` | theme colour change (`tx.color_motion`) |

Named motions (referenced from SPEC as M-*):

| ID | Description |
|---|---|
| M-route | Route content keyed by route; `Transition::opacity().combined(Transition::offset(0.0, 8.0))` enter with `smooth`, exit opacity 0.15 s |
| M-coin-flip | §5.1; three coins, one parabola and one tween each, start delays 40 / 100 / 0 ms, landed at 0.60 s |
| M-toss-fast | Toss all: flight 0.36 s, one full turn, landed at 0.40 s |
| M-line-draw | §5.2 |
| M-marker | §5.2, `enter_delay(0.18)` + `bouncy` |
| M-complete-hold | 0.5 s pause, then M-matched |
| M-matched | `.matched("cast-figure")` with `matched_motion(matched)`; see `.reference/rune/examples/matched` |
| M-stagger | Reading/detail sections: `Transition::opacity().combined(offset(0, 6))`, `enter_delay(0.04 × index)`, capped at 0.24 s |
| M-hover-lift | Tiles: `.hover_scale(1.02)` (verify name in api-index) + shadow swap, `quick` |
| M-filter | Grid items keyed by number: removed items exit with opacity+scale 0.96, remaining items reflow with `smooth` |
| M-theme | `tx.color_motion(calm)` when appearance changes |
| M-toast | Kit Toast default |

Rules:
- Nothing animates on a window's first frame (a Rune guarantee). The launch is still.
- Under Reduce Motion (`cx.is_reduced_motion()`), Rune swaps spatial springs for a fade. The coin
  also needs its own handling (§5.1).
- An idle window draws nothing. No looping animations except while coins are in the air.

## 7. Window: integrated header (the Hex pattern)

This follows Hex's window (`.reference/hex/docs/images/history.png`; code in
`.reference/hex/src/rune_ui.rs` around the `panel` construction, `sidebar.rs` `title_bar` /
`pane_header` / `TRAFFIC_LIGHTS`, and `controls/rows_v2.rs` `panel_surface`). There is **no
native title bar**. The window chrome is part of the design.

```
┌──────────────┬───────────────────────────────────────────────────────┐
│ ● ● ●        │ ╭───────────────────────────────────────────────────╮ │
│              │ │ Reading            [Copy] Export…      ⋯     │ │ ← pane header (56 pt, drag area)
│ ＋ New reading│ │                                                   │ │
│ ▦ Library    │ │   “Should I take the new job?”                    │ │
│ ⌕ Search     │ │   …page content scrolls under the header…         │ │
│ Today        │ │                                                   │ │
│ ䷂ Should I…  │ │                                                   │ │
│              │ ╰───────────────────────────────────────────────────╯ │
│ ⚙ Settings   │                                                       │
└──────────────┴───────────────────────────────────────────────────────┘
   window bg = `sidebar` tone        raised content panel, 8 pt inset
```

- **Window:** the app draws its own titlebar band (`App::titlebar(Titlebar::new(40))`, `own_frame`
  on Linux). On macOS that is a transparent, full-size title bar with the traffic lights drawn
  over the sidebar at `(14, 14)`. On Windows Rune draws the three caption buttons (46 pt wide,
  40 pt tall) at the window's trailing edge, over the panel's top-right corner. On Linux it draws
  its own frame with the desktop's buttons. The pane header reads `cx.chrome_insets().trailing`
  and pads its right side so its actions (Copy, Export, overflow) clear the buttons;
  on macOS the inset is 0 and the header is unchanged.
  The whole window background is the `sidebar` token (the deep tone).
- **Sidebar:** sits directly on the window background with no surface of its own. Its content
  starts 40 pt from the top, below the traffic lights (and the 40 pt titlebar band elsewhere). Its empty background is a
  window drag area (`El::window_drag()`, as in Hex's `title_bar`) (`El::window_drag()`, as in Hex's `title_bar`).
- **Content panel:** a `col()` that grows to fill the window, with margins 8 pt top, right and
  bottom (0 left: it sits right next to the sidebar).
  - Fill `page`, radius `xl` (16), `.clip_soft(0.0)` so content scrolls inside its corners.
  - Its edge follows the card recipe's rim (a diagonal gradient, faint), plus in **light mode
    only** a soft raised shadow: `0 1 2 #00000008` and `0 8 24 -8 #0000000F`. In dark mode it is
    rim only, and the panel reads as lifted because `page` is lighter than `sidebar`.
  - No solid border.
- **Pane header:** the panel's first row, 56 pt high, with horizontal padding 24 pt (the panel's
  page edge). It is **fixed**: the page scrolls beneath it. Pressing its empty background drags
  the window (`window_drag()`). Layout:
  - **left:** the pane title in `pane_title` (sans 17 / 600 / 22, tracking −0.2, `ink`), then
    an optional view switch 12 pt after it
  - **right:** the pane's actions, 8 pt apart, at most one Contrast button
  - When the page has scrolled, a 1 pt `divider` fades in along the header's bottom edge
    (`opacity_motion(quick)`), and it fades out again at the top. Read the scroll offset with
    `on_scroll_offset`; see the api-index.
- **Per pane:**

  | Route | Title | Beside title | Right side |
  |---|---|---|---|
  | Cast | "New reading" | none | method select, "Start over" |
  | Reading | "Reading" | none | **Copy** (Contrast), Export… (Ghost), ⋯ menu |
  | Library | "Library" | segmented "King Wen order" / "By trigrams" | search field (220 pt) |
  | Hexagram(n) | "{n} · {English name}" with a back IconButton (‹) placed before the title | none | ‹ › prev/next IconButtons, **Copy** (Contrast) |

  The page content under the header begins with that page's own heading block, for example the
  reading's question and meta line, or the hexagram detail's names block. Those headings no
  longer carry action buttons.
- **Page padding inside the panel:** 32 pt sides (24 pt under 980 pt window width), 8 pt top
  below the header, 48 pt bottom. `reading_max_w` and `cast_max_w` stay the centred column
  widths.
- **Sidebar visual details:**
  - nav rows are 32 pt high, radius `md`, with 8 pt side inset
  - the selected row uses the `selection` fill and no other marker
  - history rows use the same treatment
  - **no** coloured indicator bars
