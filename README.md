<img src="assets/icon.svg" width="96" height="96" alt="">

# Ching-er

A native macOS I Ching app. Toss three coins six times, watch the hexagram form, and read the
primary hexagram, its changing lines and the relating hexagram in a modern English translation of Richard Wilhelm's edition, with his commentary (James Legge's 1882 translation is a setting).
"Copy for chat" puts the question and the whole reading on the clipboard, ready to paste into a
chat and talk it over. The app is English-only.

It is written in Rust, with the UI built on [Rune](https://github.com/anomalyco/rune).

**Status: v0.1.0, feature-complete.** Casting, readings, history, library and settings all work,
and `rune bundle` produces a signed `.app` and `.dmg`.

| Light | Dark |
|---|---|
| ![Reading, light](docs/screens/m7-reading-two-light.png) | ![Reading, dark](docs/screens/m7-reading-two-dark.png) |

## Features

- Cast a hexagram by tossing three coins six times (with animation), by yarrow-stalk odds, or by
  entering lines by hand. Randomness comes from the OS CSPRNG only.
- Reading screen: primary hexagram, changing lines, relating hexagram and Zhu Xi guidance, with
  Legge's text. Add a question and notes.
- **Copy for chat** (Shift-Cmd-C) puts the question and the whole reading on the clipboard,
  ready to paste into a chat. Markdown export is also available.
- History in a sidebar, with search, grouping by date and delete.
- Library of all 64 hexagrams with a trigram matrix, search and a detail view.
- Light, dark or system appearance, animation speed and Reduce Motion support, VoiceOver labels.

## Build and run

Rust 1.99.1 is pinned by `rust-toolchain.toml`.

```sh
cargo run                  # open the app
cargo run --release        # optimised build
cargo test --workspace     # tests
```

To make a macOS bundle, install the Rune CLI at the pinned revision and run it:

```sh
cargo install --git https://github.com/anomalyco/rune --rev ec0f3e3860c2173ff3ccba5252c31725f17052fa rune-cli
rune bundle
```

This writes `target/bundle/Ching-er.app` and `target/bundle/ching-er-macos-aarch64.dmg`, ad-hoc
signed and not notarised. The settings are in `[package.metadata.rune.bundle]` in `Cargo.toml`.
The icon is `assets/AppIcon.icns`, rendered from `assets/icon.svg`.

## Data

Readings and settings are stored in `~/Library/Application Support/app.ching-er/`. The app makes no
network requests.

## Docs

| Doc | Contents |
|---|---|
| [SPEC](docs/SPEC.md) | Screens, flows, copy |
| [DOMAIN](docs/DOMAIN.md) | I Ching rules: lines, casting odds, transformation, Zhu Xi emphasis, labels, exports |
| [RANDOMNESS](docs/RANDOMNESS.md) | OS CSPRNG design and statistical tests |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Crates, state, state machine, persistence |
| [DESIGN](docs/DESIGN.md) | Colours, type, spacing, components, motion |
| [RUNE_NOTES](docs/RUNE_NOTES.md) | Verified Rune facts and traps |
| [DATA](docs/DATA.md) | Bundled text, provenance, validation |
| [TESTING](docs/TESTING.md) | Unit, headless and visual verification |
| [MILESTONES](docs/MILESTONES.md) | Build order with acceptance criteria |

## Sources

- English text (default): [Simple I Ching](https://simpleiching.netlify.app), Richard Wilhelm's 1924 German edition with his commentary, translated by Claude (Anthropic) 2026 and edited by Jess Hewitt. CC0 1.0.
- English text (alternative, Settings): James Legge, *The Yî King* (Sacred Books of the East, vol. 16, 1882), public domain.
- Hexagram structure cross-checked against [i-ching-hexagrams](https://github.com/shengyustudio/i-ching-hexagrams) by FateTown (fatetown.com), CC BY 4.0.
- Icon and app design: this project. Built with [Rune](https://github.com/anomalyco/rune) by Anomaly.
