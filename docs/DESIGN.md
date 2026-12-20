# Visual design

The direction is **"ink and paper"**: a calm, warm, modern interface. It uses warm paper tones in
light mode and deep ink tones in dark mode, a single seal-vermilion accent for what is *changing*,
a refined serif for the classical text, and a clean sans for the UI. Motion is physical (springs),
brief, and always explains a change of state; it is never decoration for its own sake.

Everything here is a token in `src/theme/`. Views never contain colour literals, raw springs or
off-scale spacing.

## 1. Principles

1. **The text is the hero.** Reading pages are a single centred column (max 720 pt), with
   generous leading and nothing competing beside them.
2. **One accent, one meaning.** Vermilion marks *change*: changing lines, their markers, the
   transformation arrow, the "changing" tags, and the single primary button per screen. Nothing
   else is vermilion.
3. **Tone, not lines.** Group content with surface tone and spacing. Use hairline borders only
   on cards and inputs.
4. **Motion explains.** A coin spins because it's being tossed, a line draws because it was just
   made, and the figure flies because the cast *became* the reading.
5. **Both themes are first-class.** Every screen is checked in light and dark (TESTING §3).

## 2. Colour tokens (`theme/palette.rs`)

`pub struct Tokens { … }` has one `const LIGHT: Tokens` and one `const DARK: Tokens`. Use
`Color::srgb(0xRRGGBB)` (verified constructor) and `Color::srgba(0xRRGGBBAA)` for alpha.

| Token | Light | Dark | Use |
|---|---|---|---|
| `page` | `#F4EFE6` | `#121110` | window/main background |
| `sidebar` | `#ECE5D8` | `#0D0C0B` | sidebar background |
| `surface` | `#FBF8F2` | `#1A1816` | cards, text areas |
| `surface_raised` | `#FFFFFF` | `#221F1B` | dialogs, popovers, hovered tiles |
| `ink` | `#1E1A15` | `#EEE7DA` | primary text, yang/yin line ink |
| `ink_muted` | `#6A6156` | `#A79E90` | secondary text |
| `ink_faint` | `#9B9183` | `#6E665B` | placeholders, slot numbers, empty slots |
| `hairline` | `#E2D9CA` | `#2D2924` | card borders, dividers |
| `accent` | `#B23A2B` | `#E5664D` | changing lines, primary button, markers |
| `accent_soft` | `#F4DED7` | `#3A1F19` | changing-line card tint, selected row |
| `accent_ink` | `#FFFFFF` | `#1A0E0B` | text on `accent` |
| `jade` | `#3E7A65` | `#73B79D` | "Saved" flash only |
| `selection` | `#E7DDCC` | `#24211D` | sidebar selected row |
| `hover` | `#0000000A` (alpha) | `#FFFFFF0D` | row/tile hover overlay |
| `coin_hi` / `coin_mid` / `coin_lo` | `#E8C77E` / `#B98B3E` / `#7A5722` | `#D9B46A` / `#A87C35` / `#5E431A` | coin bronze gradient |
| `coin_ink` | `#5A3F17` | `#3E2B10` | coin inscription and rim |
| `shadow` | `#3A2A1420` | `#00000066` | elevation shadows |

**Kit mapping:** rune-kit controls (Button, Switch, SegmentedControl, Select, TextInput,
TextArea, Dialog, Menu, Tooltip, Toast, Accordion) get their colours from
`Kit::from_palette(PaletteSeed { bg: page, fg: ink, accent })`, built once per theme. Keep it in
`Theme` and cache it with a `OnceLock` per (dark) bool; don't rebuild it every frame.

**Contrast requirement (tested):** `ink` on `page`/`surface` ≥ 7:1, `ink_muted` on `page` ≥
4.5:1, `accent` on `page` ≥ 4.5:1, `accent_ink` on `accent` ≥ 4.5:1, in both themes. Compute
contrast with WCAG relative luminance in a unit test, `theme::palette::tests` (rune's
`Color::luminance()` exists). If a value fails, adjust its lightness slightly and record the
change in docs/DECISIONS.md.

## 3. Typography (`theme/typography.rs`)

**Families**
- UI: Inter, Rune's default embedded sans (`Family::Sans`).
- Reading serif: `Family::Named("Iowan Old Style, Charter, Georgia")`. This is verified to render
  through Rune on macOS; see `docs/reference/spike-dark.png`.
- Symbols (䷀–䷿ hexagrams, ☰–☷ trigrams): rendered through Rune's default font fallback
  (verified in the spike). No Chinese text appears anywhere in the UI.

Build styles with `TextStyle::new(size, weight).lh(line_height).tracking(t).family(f)`
(verified).

| Token | Family | Size / weight / line height | Tracking | Use |
|---|---|---|---|---|
| `display` | serif | 30 / 500 / 38 | −0.3 | hexagram English name on detail |
| `display_italic` | serif italic | 26 / 400 / 34 | −0.2 | reading question |
| `title` | serif | 20 / 500 / 28 | −0.1 | figure captions' English name, cast prompt |
| `headline` | sans | 15 / 600 / 20 | 0 | card titles (line labels), dialog titles |
| `body_serif` | serif | 16 / 400 / 26 (S 15/24, L 18/29) | 0 | Judgment, Image, line texts |
| `ui` | sans | 13 / 440 / 18 | 0 | controls, rows |
| `ui_strong` | sans | 13 / 560 / 18 | 0 | selected row, buttons |
| `meta` | sans | 11.5 / 450 / 14 | 0 | timestamps, captions; use `font_features("tnum")` for numbers |
| `label_caps` | sans | 11 / 600 / 14 | +0.8, uppercase text | section labels, history groups |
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
| `coin` | 96 | coin diameter (cast stage) |
| `fig_lg` / `fig_md` / `fig_sm` / `fig_xs` | 200 / 168 / 120 / 56 | figure widths: detail / reading / cast forming / tiles |

**Elevation** (`box_shadow`):
- `e1`: 0 1 2 `shadow`
- `e2`: 0 6 18 −6 `shadow` plus 0 1 3 `shadow` (hovered tile, popover)
- `e3`: 0 24 48 −12 `shadow` (dialog)

## 5. Components

### 5.1 Coin (`components/coin.rs`)

This is a Chinese cash coin: a round bronze disc with a square centre hole.

- **Size:** `coin` (96). Two stacked faces of the same size are absolutely positioned at (0, 0)
  inside a 96×96 container.
- **Plain face (yang, 3):** a radial gradient `coin_hi` (centre, 30% from the top-left) →
  `coin_mid` → `coin_lo` at the rim. There's a 3 pt inner rim ring in `coin_ink` at 35% alpha,
  inset 5 pt, and a raised square rim of 30×30 around the hole, also 35% alpha.
- **Inscribed face (yin, 2):** the same base, plus a decorative inscription with no text: four
  small raised marks (rounded 10×4 pt bars, `coin_ink`), placed top/right/bottom/left around
  the hole, each oriented tangentially. It reads as "the marked side" at a glance, which is all
  it needs to do.
- **Square hole:** 22×22, radius 2. Draw it as a `page`-coloured square, or better, punch it out
  with a vector path (`Shape` with even-odd `FillRule`; see `.reference/rune/examples/shapes`).
  Prefer the true cut-out if it works, because the coin then shows the background through the
  hole during flips.
- **Shadow:** an ellipse under the coin (`e1`-like, blurred) that shrinks to 60% and fades while
  the coin is in the air.
- **Flipping (verified approach):** Rune culls faces turned past ±90° about Y (`rotate_y` docs).
  The coin therefore keeps a cumulative angle θ, and the plain face renders at `rotate_y(θ)`
  while the inscribed face renders at `rotate_y(θ + π)`. Only the face toward the viewer draws.
  To land on face F after `n` extra half-turn pairs:
  `θ_new = θ_old + 2π·n + adjust`, where `adjust ∈ {0, π}` makes `θ_new mod 2π` equal 0 for plain
  and π for inscribed. Use `rotate_y_motion(motion.coin_flip)`. Each coin gets n = 3 to 5
  (cosmetic, RANDOMNESS §3). See `docs/reference/spike_main.rs` and
  `spike-coin-flip-strip.png`.
- **Jump:** at the same time, `offset(0, −56)` then back to `offset(0, 0)`. This is two
  retargets, driven by the cast machine (rise on `Flipping` entry with `coin_rise`; fall at 45%
  of flight via a second wake, or use `Curve`/keyframes if `rune_motion` provides a
  sequence — check `El::shadow_sequence` / `Sequence` in the api-index). It is staggered 70 ms
  per coin (`enter_delay` doesn't apply to retargets; delay via per-coin wake times or
  `AnimExt::delay` on the motion; check `opacity_motion` docs mentioning `AnimExt::delay`).
- **Landing:** a scale pulse 1.0 → 1.06 → 1.0 with `bouncy`.
- **Idle (before the first toss):** plain face at 40% opacity, with no hover effect.
- **Manual mode:** the coin is a button (`role("button")`, label "Coin 1: unset"). A press
  flips it one half-turn to the next state. The "?" state is a flat `surface` disc with a dashed
  `hairline` ring and a "?" in `ink_faint`.
- **Reduced motion:** no spin and no jump. The face content cross-fades (opacity 0 → 1, 0.2 s).

### 5.2 Line (`components/line.rs`)

`fn line(value: Option<LineValue>, width: f32, state: LineState) -> El`
- **Height:** `width × 0.09`, rounded to whole points, minimum 4. The radius is height × 0.25.
- **Yang:** one bar the full width.
- **Yin:** two bars, each `(width − gap) / 2`, where `gap = width × 0.16`.
- **Ink:** `ink` for static lines. Changing lines in the primary use `accent`. In the relating
  figure, lines that changed are `accent` at 55% opacity.
- **Changing marker** (primary only), centred to the right of the line at 10 pt distance, sized
  height × 1.6:
  - ○ for old yang: a ring with 2 pt stroke in `accent`.
  - × for old yin: two crossed rounded bars in `accent`.
- **Empty slot (cast forming):** a dashed or `hairline` 1.5 pt outline of a yang bar at 50%
  opacity, with the slot number on the left in `meta` `ink_faint`.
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

- **Section label:** `label_caps` in `ink_muted`, 12 pt below the previous block and 12 pt above
  its content.
- **Text block (Judgment/Image):** a label column (`ui_strong`, `ink_muted`, 96 pt) and a serif
  body column.
- **Line card:** `surface` fill, `hairline` border, radius `md`, padding 16/20, `headline`
  title. A changing card has the `accent_soft` fill, a 3 pt `accent` left edge (a child bar, not
  a border), and a "changing" tag (`meta`, `accent`, radius `sm`, 1 pt `accent` border). A
  "★ leads" badge uses an `accent` fill with `accent_ink` text.
- **Guidance callout:** `surface` fill, a 3 pt `accent` left bar, `body_serif` at 15 pt, and an
  info icon button with a tooltip.
- **Result chip:** a pill, `surface_raised`, `e1`, padding 6/14, `ui` text. A changing result
  gets an `accent` dot of 6 pt.
- **History row:** height 52, radius `md`, `hover` overlay. The selected row uses the
  `selection` fill and `ui_strong` title. The symbol is in `symbol` style.
- **Library tile:** `surface`, radius `lg`, `hairline` border. Hover: `surface_raised`, `e2`,
  scale 1.02 (M-hover-lift).
- **Buttons:** kit `Button`. The one primary action per screen uses `ButtonVariant::Submit`, or
  `Contrast` styled with the accent (check which variant renders the accent fill under
  `Kit::from_palette`, and pick the one that shows `accent`). Others are `Ghost` or `Neutral`.
  Destructive confirmations use `Danger`.

## 6. Motion (`theme/motion.rs`)

Every spring is defined here as `Spring::new(duration_seconds, bounce)` (verified signature), then
divided by the animation-speed factor (Relaxed 0.75, Normal 1, Brisk 1.5) when the `Motion` struct
is built.

| Token | Spring (duration, bounce) | Used by |
|---|---|---|
| `instant_hover` | `Anim::INSTANT` | all hover fills (root `.hover_motion_within`) |
| `quick` | (0.22, 0.0) | press feedback, small toggles |
| `smooth` | (0.42, 0.08) | layout changes, route content, sidebar selection |
| `bouncy` | (0.55, 0.32) | markers, coin landing pulse, "★ leads" badge |
| `coin_flip` | (0.95, 0.12) | coin rotate_y |
| `coin_rise` | (0.45, 0.0) | coin jump up/down |
| `line_draw` | (0.5, 0.18) | new line entrance |
| `matched` | (0.65, 0.14) | cast figure → reading figure flight |
| `calm` | `tok::motion::CALM` | theme colour change (`tx.color_motion`) |

Named motions (referenced from SPEC as M-*):

| ID | Description |
|---|---|
| M-route | Route content keyed by route; `Transition::opacity().combined(Transition::offset(0.0, 8.0))` enter with `smooth`, exit opacity 0.15 s |
| M-coin-flip | §5.1; three coins, 70 ms stagger |
| M-toss-fast | Toss all: `coin_flip` duration ×0.55 and n = 2 to 3 half-turn pairs |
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

## 7. Window

- **Sidebar:** `sidebar` colour. Try `El::system_material(SystemMaterial::Sidebar)` with a
  translucent `sidebar` tint on macOS for native vibrancy. If the snap shows a flat tint (headless
  always does), check it in the real window, and keep it only if it looks right in both themes.
- **Traffic lights:** inset into the sidebar's top-left. The sidebar content starts 52 pt from the
  top, and the main content has a 40 pt top padding where the window drags (see Hex's chrome
  setup and `rune::Chrome`).
- **Main content:** `page` colour.
- **Divider:** none between sidebar and content. The tone change is enough.
