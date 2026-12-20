# Ching-er: instructions for the implementing agent

Ching-er is a native macOS I Ching app written in Rust. Its UI is built with **Rune**
(github.com/anomalyco/rune), Anomaly's GPU-rendered Rust UI framework. The whole design was done
up front, so your job is to implement it faithfully.

## Read first, in this order

1. `docs/SPEC.md`: what the app does, screen by screen, with all copy.
2. `docs/DOMAIN.md`: I Ching rules (lines, casting, transformation, Zhu Xi guidance, labels).
3. `docs/RANDOMNESS.md`: the random source. Don't improvise here.
4. `docs/ARCHITECTURE.md`: crates, modules, state, state machines, persistence.
5. `docs/DESIGN.md`: colours, type, spacing, motion, and the anatomy of each component.
6. `docs/RUNE_NOTES.md`: verified Rune facts and traps. **Read before writing any UI code.**
7. `docs/DATA.md`: `data/hexagrams.json` (already built and validated; don't hand-edit it).
8. `docs/TESTING.md`: tests, headless scenes, and how to check your work visually.
9. `docs/MILESTONES.md`: the build order. Work through it top to bottom and tick items off.

## Hard rules

- **Toolchain:** Rust **1.99.1** (`rust-toolchain.toml`). Older toolchains fail with the
  misleading error "no matching package named `rune` found".
- **Rune pin:** `rev = "ec0f3e3860c2173ff3ccba5252c31725f17052fa"` for every Rune crate (`rune`,
  `rune-kit`). Never bump it, and never point at a branch.
- **Never guess a Rune API.** Clone the reference checkouts (gitignored) once:
  ```sh
  git clone https://github.com/anomalyco/rune .reference/rune
  git -C .reference/rune checkout ec0f3e3860c2173ff3ccba5252c31725f17052fa
  git clone --depth 1 https://github.com/anomalyco/hex .reference/hex
  ```
  Then look methods up with `rg '<name>' .reference/rune/docs/api-index.md` and read the
  examples (`examples/hello`, `todo`, `settings`, `matched`, `kit-gallery`). Hex
  (`.reference/hex/src/rune_ui/`) is the model for how a real app is organised.
  `docs/reference/spike_main.rs` is a small program known to compile against the pin.
- **Domain logic lives in `crates/iching`,** which has no Rune dependency. All I Ching rules and
  their tests go there.
- **Randomness:** production casting uses only `OsRandom` (the OS CSPRNG via `getrandom`). It must
  never fall back to a weaker generator. See `docs/RANDOMNESS.md`.
- **Colours, sizes, type and springs come from `src/theme/`.** Never write a colour literal or a
  `Spring::new` in a view.
- **No file I/O on the UI thread.** Load and save through `rune::task::spawn`, as described in
  ARCHITECTURE §Persistence.
- **Keep files small:** under 500 lines each, with tests in sibling `tests.rs` files or `tests/`.
- **Verify by looking.** After any UI change, render the relevant scenes with `--snap` in
  `--theme light` and `--theme dark`, then open the PNGs and check them against
  `docs/DESIGN.md`. A test that passes is not enough. For motion, render a `--strip`.
- **Before calling a milestone done:** `cargo fmt --check`, `cargo clippy --all-targets -- -D
  warnings`, `cargo test --workspace` and `python3 -I tools/build_data.py --check` all pass.
- When the spec is silent, choose the simplest thing that matches DESIGN.md, and record the
  decision in `docs/DECISIONS.md` (create it if needed). Don't add features the spec doesn't
  list.
- Commit after each milestone with a clear message. Don't push unless the user asks.

## Commands

```sh
cargo run                                   # open the app
cargo test --workspace                      # all tests
cargo run -- --list-scenes                  # headless fixture scenes
cargo run -- --snap target/s.png --scene reading-two --theme dark --settle --scale 2
cargo run -- --script docs/scripts/toss.json --frames 90 --every 6 --strip target/toss.png --theme light
python3 -I tools/build_data.py --check      # data file is current
```
