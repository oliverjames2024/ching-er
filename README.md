<img src="assets/icon.svg" width="64" height="64" alt="">

# Ching-er

A native macOS I Ching app. Toss three coins six times, watch the hexagram form, and read the
primary hexagram, its changing lines and the relating hexagram in James Legge's 1882 translation.
"Copy for chat" puts the question and the whole reading on the clipboard, ready to paste into a
chat and talk it over. The app is English-only.

It is written in Rust, with the UI built on [Rune](https://github.com/anomalyco/rune).

**Status: specified, not yet implemented.** Start with [`CLAUDE.md`](CLAUDE.md) and
[`docs/MILESTONES.md`](docs/MILESTONES.md).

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

- English text: James Legge, *The Yî King* (Sacred Books of the East, vol. 16, 1882), public domain.
- Hexagram structure cross-checked against [i-ching-hexagrams](https://github.com/shengyustudio/i-ching-hexagrams) by FateTown (fatetown.com), CC BY 4.0.
