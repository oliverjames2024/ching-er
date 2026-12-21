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

## 11. Verified in M3 (cast screen)

- ✅ **`AppSpec` is a struct literal with `..AppSpec::new(..)`**; hooks: `poll: Some(fn(&mut S, f64, &mut Tx) -> bool)`,
  `on_key: Some(fn(&mut S, &KeyEvent, &mut Tx) -> bool)`, `min_size`. Build with
  `rune::App::new(spec).chrome(rune::Chrome { traffic_lights: Some((14.0, 14.0)), ..rune::Chrome::DEFAULT })`
  and `.run()`; `App::run` reads `--snap`, `--script` and the other flags itself.
- ✅ `rune_kit::root(body, layer_vec)`; overlays take `&mut Vec<El>`. `Dialog::new(key, title).description(..).width(..).fit().open(bool).on_close(fn(&mut S)).child(el).build(&k, &mut layer)`.
- ✅ `Select::options(key, &[SelectOption::new(id, label)]).current(Some(id)).open_state(&state, |s| &mut s.picker).on_choose(|s, id, tx| ..).disabled(bool).help(..).appearance(SelectAppearance::Field).width(..)`; `SelectState` lives in the app state.
- ✅ `TextArea::new(&edit).placeholder(..).auto_grow(1, 4).width(None).on_edit(|s| &mut s.edit).build(&k)`; `TextEdit::default()`, `.text`, `.replace_text(..)`.
- ✅ `Callout::new().variant(CalloutVariant::Danger).description(..).build(&k)`; `Button::new(..).variant(Contrast).shortcut("..").on_press(fn(&mut S, &mut Tx))`.
- ✅ `Key::Command('t')` + `mods.cmd`/`shift`, `Key::Enter`, `Key::Text(" ")`; `KeyEvent { key, mods }` with `Mods::NONE`. `tx.text_focused()`, `tx.focused()`, `tx.focus(key, ring)`, `tx.clock()`, `tx.wake_at(t)`, `tx.announce(text, LiveRegion::Polite)`.
- ✅ **A press that disables its own button hands focus to the first text field** (digits then type into it). Park focus with `tx.focus("some/focusable/key", false)`.
- ✅ `AnimExt::delay(seconds)` on a `Spring` (`rune::AnimExt`) delays one coin's `rotate_y_motion` / `offset_motion`: a per-coin stagger with no extra timers. The jump is two retargets (rise, then fall) driven by machine wakes.
- ✅ Matched flights: the pair must be in the same commit; ids need no shared key. **`App::headless_runtime` lands them at once**; use `Runtime::new(state, view, size, Env::new(dark, scale))` plus direct action calls to assert a flight (`rt.presented(key)`).
- ✅ Headless: `App::headless_runtime(size, Env::new(false, 1.0))` runs `poll` and `on_key`; `rt.key(KeyEvent)`, `rt.find`, `rt.presented`, `rt.accessibility_json()`, `rt.update(|s, tx| ..)`.
- ✅ `El::window_drag()`, `El::focus_ring(0.0, 0.0, transparent)` hides a ring, `El::scroll(ScrollSpec { stick_bottom: false })`.
- ✅ `--strip` writes a 10 x 2 grid of cells (one per `--every`th frame, 20 maximum) at `--scale 2`; crop and tile it with PIL for review.

## 12. Verified in M4 (reading screen, persistence)

- ✅ `Menu`/`MenuItem`/`MenuState` need the `menu` feature of `rune-kit`. `Menu::new(key).trigger(el).open_state(&state, |s| &mut s.m).item(MenuItem::new(..).key(..).disabled(b).danger(true).on_select(..)).build(&k, &mut layer)`; item keys given with `.key` are the element keys (tappable in tests while open).
- ✅ `Collapsible::new(title, open).arrow_always().arrow_end().control_size(..).title_with(move |_, _| el).child(content).on_toggle(..).build_parts(&k)` gives `(header, Option<content>)` to mount inside your own card.
- ✅ `Toast::new(key, title).lead(el).wrap_title(true).width(w).role("alert")`; `ToastRegion::new().pin(Some(0.0), None, Some(0.0), Some(24.0)).toast(t).build(&k).items_center()` is bottom centre.
- ✅ `TextArea ... .return_inserts_newline(true).on_change(|s, tx| ..)` fires on user edits only. Headless: typing needs the field on screen (use a tall `Runtime`).
- ✅ `App::on_key_capture` hears chords before a focused control; a modal (open menu) blocks it. `rt.key` takes effect on the next `rt.frame`.
- ✅ `App::headless_runtime_with_on_ready` runs `on_ready`; `handle.update_if` results apply on the next frame. `App::init(|| ..)` plus `app.handle()` gives state an `AppHandle`.
- ✅ `rune::task::serve(name, rx, |msg| ControlFlow::Continue(()))` is a single serial worker. `Prefs::at(path)` is what `Prefs::open` uses (`<config>/prefs.json`). `AppDirs::rooted(root, id)`.
- ✅ `rune::is_headless()` is true for `--snap`, `--script` and listings. `FileDialogOptions { title, file_name, ..FileDialogOptions::new() }.filter("Markdown", &["md"])`.

## 13. Verified in M5 and M6 (shell, sidebar, library)

- ✅ **Native context menu:** `El::on_secondary_press(|s, p: PointerPress, tx| tx.popup_menu(PopupMenu::new().item(PopupItem::new(id, title).enabled(b).destructive(b)).separator(), p, |s, picked: Option<&str>, tx| ..))`. Headless: `rt.secondary_down(x, y); rt.secondary_up(x, y); rt.frame(..)`, then `rt.popup_menu()` (inspect `entries()`) and `rt.resolve_popup(Some(id))`.
- ✅ **Source list:** `col().role("list").focus_group().focus_follows()` with `focusable(true)` rows (`.focus_selected(on)`): Up/Down move focus and press the row. Arrows clamp at the ends. `rt.key` + `rt.frame` drives it.
- ✅ `El::directional_focus()` gives 2D arrow navigation by geometry (library grid and matrix).
- ✅ `tx.focus("input", ..)` finds the first key `input`; to focus a kit `TextInput` use `tx.focus_in("sidebar/search", "input", true)` (scope key, then the inner editor's key). `tx.blur()` drops focus. The kit's boxed `TextInput` has no outline when `.plain()`; `.clear_button()` shows even when empty, so add it only with text.
- ✅ `TextInput::on_key_preview(|s, e, tx| bool)` sees Escape/Down before the editor.
- ✅ `El::on_scroll_offset_state(|s, ScrollPos, tx| ..)` (`pos.offset[1]`) drives the header divider. `El::clip_soft(0.0)` clips the panel's contents to its radius.
- ✅ `El::flex_wrap()` on a `row()` wraps keyed tiles; with `.motion(spring)` on each tile and a `Transition::opacity().combined(Transition::scale(0.96))` they reflow and fade as a filter changes.
- ✅ `El::group_opacity(rest, hovered)` + `hover_group()` on the parent fades an `e2` shadow layer in on hover; `hover_scale(1.02)` lifts the tile.
- ✅ Native shadows: the `panel` recipe is two `box_shadow` layers. `window_drag()` on the sidebar and the pane header; kit buttons inside still press.

## 14. Verified in M7 (settings, menus)

- `MenuItem::new(title, fn(&mut S, &mut Tx)).id(..).key_equivalent("cmd+shift+c".parse()?).menu("Reading").enabled(b)`;
  `MenuItem::about(..)`, `MenuItem::separator().menu(..)`, `.keys_first()`. Named keys in accelerators
  are `comma`, `bracketleft`, `bracketright`, `backspace`. Items default to the app menu. Enabled state
  is static, so `AppHandle::set_menu(items)` replaces the whole custom set (call it when the state that
  decides enabling changes). `App::standard_menus()` then `.menu_item(..)` per item at startup.
- Menu key equivalents reach AppKit before any view; a disabled item does not fire. Headless runs do not
  dispatch them: call the item's action (`item.invoke(state, tx)`).
- `Tx::set_color_scheme(ColorScheme::{System, Light, Dark})` plus `Tx::color_motion(spring)`.
  `rune::ColorScheme` is the type. `Cx::reduced_motion(true)` forces Reduce Motion in a view.
- `Dialog::new(..).body_padded(true).footer(el).footer_fill(Color::TRANSPARENT).on_key(..)`;
  `Link::new(label).variant(LinkVariant::Muted).on_press(fn).build(&kit)`; `Switch::new(on).label(..).hide_label().on_toggle(fn(&mut S))`;
  `SegmentedControl::new(&labels, Some(i)).key(..).label(..).fit().on_pick(|s, i, tx| ..)`;
  `SelectState::is_open()`.
- `rt.accessibility_json()` returns Rune's own `Value` (not serde's): round-trip it through
  `to_string()`. Nodes have `role`, `name`, `key`, `description` (the tooltip text), `children`.
