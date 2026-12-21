# Rune notes: verified facts and traps

Rune (github.com/anomalyco/rune, MIT, by Anomaly) is a GPU-rendered Rust UI framework. Views are
plain Rust functions returning an element tree. It has its own layout (flex/grid), text, springs,
an accessibility bridge, and a **headless mode** that renders PNGs, element trees, strips and
videos without a display. Hex (github.com/anomalyco/hex) is Anomaly's production app built on it,
and the best example of app structure.

Everything marked ✅ was verified in a spike against the pinned revision on 2026-12-20 (see
`docs/reference/spike_main.rs`). Everything else comes from the docs; verify it in
`.reference/rune/docs/api-index.md` before use.

## 1. Setup

- ✅ **Toolchain 1.99.1 is required** (Rune's own `rust-toolchain.toml`). With 1.96, Cargo fails
  with `no matching package named 'rune' found`. Our `rust-toolchain.toml` pins `1.99.1`.
- ✅ **Pin:** `rev = "ec0f3e3860c2173ff3ccba5252c31725f17052fa"` on `dev`. No
  `[patch.crates-io]` entries are needed at this revision (Hex's older pin needed them; ignore
  that part of Hex's Cargo.toml).
- ✅ `rune-kit` with `default-features = false` compiles and provides `Button`, `Kit`,
  `PaletteSeed` and the rest. Add features only if a component needs them (for example
  `markdown`, which we don't need).
- The first build compiles about 100 crates and takes several minutes. Incremental builds take
  about 3 s.

## 2. Core model

```rust
use rune::{AppSpec, Cx, El, Tx, col, row, el, text};
fn view(s: &Ui, cx: &mut Cx<Ui>) -> El { /* build tree */ }
fn main() {
    rune::run(AppSpec::<Ui> {
        scenes: &[("name", |s| { /* mutate into fixture */ })],
        ..AppSpec::new("Title", (w, h), Ui::default, view)
    });
}
```
- ✅ Handlers: `.on_press(|s: &mut Ui| ..)` or `.on_press(|s: &mut Ui, tx: &mut Tx| ..)`. These
  queue a mutation, then `view` re-runs and springs retarget.
- `.key("…")` gives retained identity. **Key everything that animates, and every list row.** Use
  scoped keys (`"history/row/{id}"`) so they don't collide with kit internals.
- `AppSpec` fields (from Hex): `title, size, min_size, init, view, scenes, fonts, families,
  setup, poll, on_key`. `poll: fn(&mut S, now: f64, &mut Tx) -> bool` returns true only when
  visible state changed.
- Timers: `tx.wake_at(t)` / `tx.wake_after(Duration)` wake `poll`.
- Background work: `rune::task::spawn("name", move || ..)`, then reply with
  `handle.update_if(move |s, tx| { ..; true })`. `AppHandle` comes from `App::handle()` (see
  Hex's `fn build`). For an example, see `.reference/rune/examples/settings/src/main.rs`,
  `toggle_launch_at_login`.

## 3. Layout traps

- Every element is flex. `col()` is a column; `row()`, `el()` and `text()` are rows.
- **Items don't shrink by default** (`flex-shrink: 0`). Use `.shrink()`, `.grow(1.0)` or
  `.truncate()` explicitly. Content-hugging children need `.max_w_full()`.
- ✅ **Text is single-line until `.wrap()`.** Give wrapped text a width (`.w(..)`,
  `.max_w(..)`, or a stretched parent).
- A scroll view inside flex columns needs a bounded ancestor height (`.h_full()`) and
  `.min_h(0.0)` on every intermediate column.
- `.items_center()` / `.center_y()` act on the **cross** axis. In a `col()` that is horizontal.
  `.center()` centres both axes. Read the "Centering & alignment traps" section in
  `crates/rune/README.md`.
- `.absolute(x, y)` positions a child out of flow. ✅ It is used for the stacked coin faces.
- Borders draw inside the box with zero layout width unless `.border_layout()` is set.

## 4. Styling

- ✅ `Color::srgb(0xRRGGBB)`, `Color::srgba(0xRRGGBBAA)`, `Color::srgb_u8(r, g, b)`. There is
  **no** `Color::rgb`. OKLCH helpers are in `rune::color` (`oklch(l, c, h)`).
- `.fill(c)`, `.radius(r)`, `.border(..)`, `.box_shadow(Shadow)`,
  `.linear_gradient(angle, &[(t, c)])`, `.radial_gradient(center, radius, &[(t, c)])`,
  `.opacity(o)`, `.backdrop_blur(..)`, `.system_material(..)`.
- ✅ `TextStyle::new(size, weight).lh(line_height).tracking(t).family(Family::Named("A, B, C"))`
  in `rune::tok`. `Family::Named` accepts a CSS-style list and falls back to Sans.
- ✅ CJK characters and the Unicode hexagram (䷀–䷿) and trigram (☰–☷) symbols render with the
  default font fallback on macOS.
- `tok::theme(dark)` gives Rune's demo palette. We don't use it; we use our own `Tokens` plus
  `Kit::from_palette`.

## 5. rune-kit

- ✅ Builders end in `.build(&kit)` and return `El`. **`Button` has no `.key()` builder: call
  `.key("…")` on the returned `El`** (`Button::new("Toss").build(&k).key("toss")`).
- ✅ `ButtonVariant` is one of `Neutral` (default), `Danger`, `Warning`, `Outline`, `Contrast`,
  `Submit`, `Ghost`, `GhostMuted`, `GhostFaint`, `Loading`. There is **no** `Primary`.
- ✅ `Kit::from_palette(PaletteSeed { bg, fg, accent })` derives a full kit. `Kit::neutral(dark)`
  also exists.
- ✅ The kit palette is `k.c.*`, with fields `page, bg_base, bg_deep, layer_01..layer_04,
  text_base, text_muted, text_faint, text_accent, border_muted, border_base, border_strong,
  border_focus, hover, pressed, scrim, success/warning/danger/info: StateColors`, and others.
  There is **no** `background_base` or `surface_raised_base`.
- Overlays (`Select`, `Menu`, `Popover`, `Dialog`, `Tooltip`) take `.build(&k, &mut layer)`, and
  the root must be `rune_kit::root(body, layer)`.
- The component list is in `.reference/rune/crates/rune-kit/README.md`, and every story is in
  `examples/kit-gallery` (`cargo run -p kit-gallery -- --explorer` inside the reference checkout).
- Hex wraps kit tokens in a `Paint` helper (`.reference/hex/src/rune_ui/controls.rs`). Our
  `Theme` plays the same role.

## 6. Motion

- ✅ `Spring::new(duration_s, bounce)`.
- ✅ `.rotate_y(radians)` plus `.rotate_y_motion(spring)`: a 3-D turn with perspective. **Faces
  turned past ±90° are culled** (not drawn and not hit-tested). That's why the coin uses two
  stacked faces (θ and θ + π). Large cumulative angles (6π and more) animate correctly.
- `.motion(spring)` sets the layout spring. There are per-property variants: `offset_motion`,
  `opacity_motion` (accepts `AnimExt::delay`), `scale_motion`, `matched_motion`,
  `transition_motion(enter, exit)`.
- Presence: `.transition(Transition::opacity() | ::scale(k) | ::offset(x, y) | ::slide() |
  ::draw() | ::reveal(edge) | ::push(edge) | ::blur(σ))`. Combine with `.combined(..)`. Use
  `.enter_delay(s)` / `.exit_delay(s)` for stagger.
- Shared element: `.matched("id")` on both the old and the new element (the same id across a
  route change). Example: `.reference/rune/examples/matched`.
- ✅ (api-index) Clipboard: `tx.copy(text)` requests a write after the handler. A save dialog
  is `tx.save_file(FileDialogOptions, |s, result, tx| ..)`. Screen-reader announcements use
  `tx.announce(text, LiveRegion::..)`, which takes a second argument.
- `tx.instant()` snaps a change. `tx.color_motion(spring)` animates a theme change.
  `cx.is_reduced_motion()` reports Reduce Motion.
- **Nothing animates on frame 1.** A scene that sets state before the first frame shows the end
  pose.

## 7. State machines

`rune::machine::{Attempt, Effects, Seq}`. Pattern: one `enum` of phases, one `step(seq, state,
event) -> Effects<Effect>`, and timers as events carrying an `Attempt` (stale attempts are
ignored). Read `.reference/rune/crates/rune-core/src/machine.rs` (its module doc has a complete
example).

## 8. Headless tooling (debug builds)

- ✅ `--snap out.png [--scene NAME] [--theme light|dark] [--settle] [--at SECONDS] [--size WxH]
  [--scale 2]`. **Always pass `--theme`**, because the default follows the machine's appearance.
- ✅ `--script file.json --frames N --every K --strip strip.png` renders a filmstrip. Script
  steps look like `{"t": 0.2, "type": "tap", "key": "cast/toss"}`. Taps target **keys**, so key
  your buttons.
- `--tree tree.json` dumps the element tree and accessibility tree. `--list-scenes`. `--video
  out.mp4`.
- ✅ Headless test API (in `cargo test`):
  ```rust
  use rune::{Env, Runtime};
  let mut rt = Runtime::new(state, view, (1120.0, 780.0), Env { system_dark: false, scale: 2.0 });
  rt.frame(0.0);
  let (x, y) = rt.find("cast/toss").unwrap();
  rt.pointer_down(x, y); rt.pointer_up(x, y);
  for _ in 0..90 { rt.frame(1.0 / 60.0); }
  assert_eq!(rt.state.cast.partial.tosses.len(), 1);
  ```
  `rt.presented("key")` returns the animated rect, so you can assert motion.
  `Runtime::accessibility_json()` returns the a11y tree. A full app with `poll`/`on_key` may
  need `App::headless_runtime(..)`; look it up in the api-index.

## 9. Performance rules worth following (from Rune's AGENTS.md)

- `poll` returns `true` only when visible state changed. Idle windows draw nothing.
- No file I/O on the UI thread during frames, input or animation.
- Read sizes with `Cx::layout_size` rather than whole rects.
- Use `rune::memo` / `region` for subtrees that rarely change. Library tiles are good
  candidates.
- In `main`, call `rune::prewarm_gpu()` first.

## 10. Verified in M2 (visual components)

- ✅ **True cut-out coin:** `Shape::new().fill_path_gradient_with(&path, FillRule::EvenOdd,
  rune::ShapeGradient::radial(center, radius, stops))` with the outer polygon and the hole as
  two subpaths in one `Path` (`Path::new().move_to().line_to()...close().move_to()...`). Paint it
  with `El::shape(shape)` on a sized element (shape coordinates are the element's points). The
  background shows through the hole in both themes. Prefer polygons: SVG-arc compound gradient
  fills left specks. `Shape::stroke_svg(d, width, LineCap, colour)` works for rims.
- ✅ `Color` is linear sRGB internally; `Color::luminance()` is WCAG relative luminance, so
  contrast = `(max+0.05)/(min+0.05)`. `Color::alpha(a)` sets alpha. `Color::srgb` is not const.
- ✅ `El::box_shadow(Shadow { x, y, blur, spread, color, inset })`, `rune::Shadow`. Elevation
  tokens are one `box_shadow` call per layer. Do not put a box shadow on an element with a hole:
  it fills the hole.
- ✅ `TextStyle::italic()`, `.features("'tnum' 1")` (const). No uppercase transform: call
  `.to_uppercase()` on the string.
- ✅ `El::border_dash(dash, gap)` after `.border(..)` for dashed rings; `El::help(text)` is the
  tooltip (no kit overlay layer needed); `.role("image").label(..)` on a container labels it.
- ✅ `El::rotate_y(a)` without motion renders a static mid-flip (0.6 rad looks right).
- ✅ Absolute children (`.absolute(x, y)`) may overhang the parent (line markers) unclipped.
- ✅ `--size WxH` on `--snap` for scenes taller than the window.
