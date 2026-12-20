# Milestones

Work top to bottom. Each milestone ends green:
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --workspace`
- `python3 -I tools/build_data.py --check`
- for UI milestones, snapshots reviewed in both themes

Commit at the end of each milestone (`M3: cast screen with coin flip`). Tick boxes as you go.

## M0: Scaffold
- [ ] Clone the reference checkouts (CLAUDE.md). Read RUNE_NOTES.md and `examples/hello`, `todo`
      and `matched`.
- [ ] Create the workspace exactly as in ARCHITECTURE §1 (`Cargo.toml`, `crates/iching`, `src/`).
      `rust-toolchain.toml` and `.gitignore` already exist.
- [ ] `src/main.rs` shows an empty window titled "Ching-er" at 1120×780 with the `page`
      background. `--snap` works.
- **Done when** `cargo run -- --snap target/m0.png --theme dark` produces a dark page-coloured
  PNG.

## M1: Domain crate
- [ ] `line`, `data`, `cast`, `reading`, `labels`, `guidance`, `search`, `history`, `export`,
      `random`, per DOMAIN.md and RANDOMNESS.md.
- [ ] Every test in TESTING §1 for these modules.
- **Done when** `cargo test -p iching` passes and covers every row of TESTING §1.

## M2: Theme and components
- [ ] `theme/` tokens (palette, typography, metrics, motion) and `Theme::new(dark, &settings)`
      with a cached kit.
- [ ] Palette contrast test.
- [ ] `components/line.rs`, `figure.rs`, `coin.rs` (static faces first), `section.rs`,
      `callout.rs`.
- [ ] A temporary `components` scene showing yang, yin, both changing lines, a figure in each
      role, both coin faces, a line card and the callout. Review it in light and dark, then
      delete the scene at M7.
- **Done when** the component snaps match DESIGN §5 in both themes.

## M3: Cast screen
- [ ] `screens/cast/machine.rs` with its pure tests (ARCHITECTURE §4).
- [ ] Stage, coins with the verified two-face flip, jump, landing pulse, result chip, forming
      figure with line draw and marker pop, captions.
- [ ] Toss, Toss all, Start over (confirm), method select, question area. Manual and yarrow modes.
- [ ] Randomness failure callout.
- [ ] Scenes `cast-*`. Strip review of `docs/scripts/toss.json`.
- **Done when** the strip shows a convincing toss (rise, spin, land, chip, line draw) in both
  themes, and tests 1, 3, 4, 5, 6, 7 and 8 from TESTING §2 pass.

## M4: Reading screen + persistence
- [ ] `actions::complete_cast`, `Reading` creation, route change with the M-matched flight.
- [ ] Reading header, figures, guidance callout, sections, line cards, accordions, relating
      section, the relating-static-line cards for k = 4 and 5, use-of card, notes with
      debounced autosave.
- [ ] **Copy for chat** (primary button, ⇧⌘C; `Tx::copy` with `export::chat`), Copy question,
      Export… (`Tx::save_file`, verified to exist), Delete (confirm). Paste a copied reading
      into a real chat window once and check that it reads well.
- [ ] `store/` disk persistence with async load and save, the corrupt-file backup, and toasts.
- [ ] Scenes `reading-*`.
- **Done when** a full cast persists across an app restart (check it manually and report the
  path), and tests 2, 9, 10 and 16 pass.

## M5: Sidebar and history
- [ ] Sidebar layout with traffic lights, nav rows, search, grouped history list, selection,
      keyboard navigation, context menu, empty states.
- [ ] A new reading row slides in at the top.
- [ ] Scene `history-many`.
- **Done when** the scenes look right and search behaves per SPEC §2.1.

## M6: Library and hexagram detail
- [ ] Grid (King Wen), trigram matrix, search with M-filter, tile hover lift, keyboard focus
      group.
- [ ] Detail screen with prev/next and back routing.
- [ ] Scenes `library*` and `hexagram-3`. Test 12.
- **Done when** all 64 tiles render correctly and the matrix headers are right (spot-check: row
  ☵ Water above × column ☳ Thunder below = 3).

## M7: Settings, menus, shortcuts, polish
- [ ] Settings dialog and About sheet (SPEC §7), persisted via prefs, with the appearance
      override and colour motion.
- [ ] Native menus (SPEC §8), all shortcuts, tooltips with shortcuts.
- [ ] Accessibility labels and announcements (SPEC §9). Tests 11, 13, 14 and 15.
- [ ] Reduce Motion pass: run the app with macOS Reduce Motion on and check it.
- [ ] Remove the temporary components scene. Commit the approved scene PNGs to `docs/screens/`.
- **Done when** every TESTING §2 test passes and every scene in TESTING §3 has been reviewed in
  both themes.

## M8: Release build and bundle
- [ ] Release build launches in under 500 ms to the first frame (`rune::marks` / `process_age`;
      report the number).
- [ ] App icon from `assets/icon.svg`.
- [ ] Install `rune-cli` at the pinned rev:
      `cargo install --git https://github.com/anomalyco/rune --rev ec0f3e3860c2173ff3ccba5252c31725f17052fa rune-cli`.
      Configure `[package.metadata.rune.bundle]` (bundle id `app.ching-er`, name "Ching-er"; read
      `.reference/rune/crates/rune-cli/README.md` for the keys), then run `rune bundle` to
      produce `.app` and `.dmg`.
- [ ] Update README.md with a screenshot, how to run, and the sources and credits.
- **Done when** the `.app` launches from Finder, and casting, reading, history persistence and
  settings all work in the bundled app.
