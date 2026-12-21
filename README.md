<p align="center">
  <img src="assets/icon.svg" width="112" height="112" alt="Ching-er icon">
</p>

<h1 align="center">Ching-er</h1>

<p align="center">
  A quiet, native macOS app for consulting the I Ching.<br>
  Toss the coins, watch the hexagram form, and read what it says in plain modern English.
</p>

<p align="center">
  <a href="../../releases/latest"><b>Download for macOS</b></a> ·
  <a href="#how-to-use-it">How to use it</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

| Light | Dark |
|---|---|
| ![Reading, light](docs/screens/m9-reading-commentary-light.png) | ![Reading, dark](docs/screens/m9-reading-four-dark.png) |

## What it does

- **Cast a hexagram** by tossing three coins six times, with animated coins and the figure
  drawing itself line by line. You can also cast with yarrow-stalk odds, or enter lines from your
  own physical coins.
- **Read the result:** the primary hexagram, its changing lines, and the hexagram it changes
  into, side by side.
- **Know what to focus on.** When several lines change, the app tells you which text carries the
  reading, following Zhu Xi's traditional rules, and highlights it.
- **Plain English text.** The default text is a modern English translation of Richard Wilhelm's
  classic 1924 edition, with Wilhelm's own commentary a click away. James Legge's 1882
  translation is available as an alternative.
- **Copy for chat.** One click puts your question and the whole reading on the clipboard,
  formatted to paste into ChatGPT, Claude or any chat to talk it over.
- **Keep a journal.** Every reading is saved with your question and notes, grouped by date and
  searchable.
- **Browse the library** of all 64 hexagrams, in King Wen order or as an 8 × 8 trigram grid.
- **Private.** No account, no network access. Everything stays on your Mac.

## Install

1. Download `ching-er-macos-aarch64.dmg` from the
   [latest release](../../releases/latest). Ching-er needs a Mac with Apple silicon (M1 or
   later).
2. Open the `.dmg` and drag **Ching-er** into **Applications**.
3. The app is signed ad hoc but not notarised by Apple, so the first launch needs one extra step.
   Open it once, and when macOS says it can't verify the developer, go to
   **System Settings → Privacy & Security**, scroll down and click **Open Anyway**. On older
   macOS versions you can instead right-click the app and choose **Open**. After that it opens
   normally.

## How to use it

### 1. Ask and cast

Choose **New reading** (⌘N). Type your question, or leave it blank if you'd rather just hold the
situation in mind. Then press **Toss the coins** (Space or ⌘T) six times. Each toss throws three
coins and adds one line to the hexagram, from the bottom up. **Toss all** (⇧⌘T) casts the
remaining lines in one go.

Each coin counts 3 for its plain face and 2 for its inscribed face, so three coins give
a total of 6, 7, 8 or 9:

| Total | Line | Changes? |
|---|---|---|
| 6 | Old yin, broken line ⚋ | Yes, becomes solid |
| 7 | Young yang, solid line ⚊ | No |
| 8 | Young yin, broken line ⚋ | No |
| 9 | Old yang, solid line ⚊ | Yes, becomes broken |

Changing lines are marked in vermilion with a ✕ (old yin) or ◯ (old yang). Flip them and you get
the second, **relating** hexagram, which shows where the situation is heading.

The coin tosses use your Mac's cryptographic random number generator, drawn the moment you
press the button. Under **Settings → Casting method** you can switch to yarrow-stalk odds (the
older method, whose probabilities differ slightly) or **Manual entry**, for when you toss real
coins and just want the app to look up the result.

### 2. Read

The reading screen shows:

- **Both hexagrams**, with their names and trigrams (for example "Water over Thunder").
- **Traditional emphasis:** a one-line note telling you which text leads, based on how many lines
  changed:

  | Changing lines | What to read first |
  |---|---|
  | None | The Judgment of the primary hexagram |
  | One | That line |
  | Two | Both, with the upper one leading |
  | Three | The Judgments of both hexagrams |
  | Four | The two lines that didn't change, read in the relating hexagram (the lower one leads) |
  | Five | The one line that didn't change, read in the relating hexagram |
  | Six | For Qián (1) and Kūn (2), their special "all lines" text; otherwise the relating hexagram's Judgment |

- **The text:** the Judgment and Image of each hexagram, and the full text of every changing
  line. Each passage has a **Commentary** toggle that opens Wilhelm's explanation. Expand "All
  six lines" to read the lines that didn't change.
- **Notes:** write your own thoughts underneath. They save automatically.

### 3. Take it to a chat

**Copy for chat** (⇧⌘C) copies a ready-to-paste summary: your question, the date and method,
the lines cast, both hexagrams, the traditional emphasis, and the full text of the Judgments and
changing lines. Paste it into any AI chat and ask about it. **Copy question** (⌥⌘C) copies just
the question, and **Export…** (⌘E) saves the reading, with commentary, as a Markdown file.

### 4. Look back

The sidebar keeps every reading, grouped into Today, Yesterday, Previous 7 days and Earlier.
Search (⌘F) matches questions, notes and hexagram names. Open the **Library** (⌘L) to browse all
64 hexagrams, each with its text, commentary and an introduction.

### Keyboard shortcuts

| Action | Shortcut |
|---|---|
| New reading | ⌘N |
| Toss the coins | Space or ⌘T |
| Toss all remaining lines | ⇧⌘T |
| Copy for chat | ⇧⌘C |
| Copy question | ⌥⌘C |
| Export reading… | ⌘E |
| Delete reading… | ⌘⌫ |
| Library | ⌘L |
| Search | ⌘F |
| Previous / next hexagram (Library) | ⌘[ / ⌘] |
| Settings | ⌘, |

### Settings

| Setting | Options |
|---|---|
| Appearance | System, Light, Dark |
| Casting method | Three coins, Yarrow odds, Manual entry |
| Animation | Relaxed, Normal, Brisk (Ching-er also respects macOS Reduce Motion) |
| Show traditional emphasis | On or off |
| Translation | Wilhelm (modern English) or Legge (1882) |
| Reading text size | Small, Medium, Large |

### Your data

Readings and settings are stored in `~/Library/Application Support/app.ching-er/`. Delete that
folder to start fresh. The app never connects to the internet.

## More screens

| | |
|---|---|
| ![Casting](docs/screens/m7-cast-three-light.png) | ![Library](docs/screens/m7-library-light.png) |
| ![Hexagram page](docs/screens/m9-hexagram-commentary-dark.png) | ![Settings](docs/screens/m9-settings-light.png) |

## Build from source

Ching-er is written in Rust, with its interface built on [Rune](https://github.com/anomalyco/rune),
a GPU-rendered Rust UI framework by Anomaly. The toolchain (Rust 1.99.1) is pinned in
`rust-toolchain.toml`, so `rustup` installs it automatically.

```sh
git clone https://github.com/oliverjames2024/ching-er
cd ching-er
cargo run --release        # build and open the app
cargo test --workspace     # run the tests
```

To build the `.app` and `.dmg`, install the Rune CLI at the pinned revision and bundle:

```sh
cargo install --git https://github.com/anomalyco/rune --rev ec0f3e3860c2173ff3ccba5252c31725f17052fa rune-cli
rune bundle
```

This writes `target/bundle/Ching-er.app` and `target/bundle/ching-er-macos-aarch64.dmg`. Bundle
settings are under `[package.metadata.rune.bundle]` in `Cargo.toml`.

The project layout:

| Path | Contents |
|---|---|
| `crates/iching` | All I Ching logic (casting, transformation, emphasis rules, exports), with no UI dependency |
| `src/` | The Rune app: screens, components, theme, persistence |
| `data/hexagrams.json` | The bundled text, generated by `tools/build_data.py` from `data/sources/` |
| `docs/` | Full specification and design docs (see below) |

### Design documents

The app was specified in full before it was built. These docs describe every screen and rule:

| Doc | Contents |
|---|---|
| [SPEC](docs/SPEC.md) | Screens, flows and copy |
| [DOMAIN](docs/DOMAIN.md) | I Ching rules: lines, odds, transformation, Zhu Xi emphasis, labels, export formats |
| [RANDOMNESS](docs/RANDOMNESS.md) | The random source and its statistical tests |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Crates, state, state machines, persistence |
| [DESIGN](docs/DESIGN.md) | Colours, type, spacing, components, motion |
| [DATA](docs/DATA.md) | Bundled text, provenance and validation |
| [TESTING](docs/TESTING.md) | Unit, headless and visual testing |
| [RUNE_NOTES](docs/RUNE_NOTES.md) | Verified Rune facts and traps |
| [MILESTONES](docs/MILESTONES.md) | Build order with acceptance criteria |
| [DECISIONS](docs/DECISIONS.md) | Judgement calls made during the build |

## Credits

- **Default English text:** [Simple I Ching](https://simpleiching.netlify.app/about), an English
  translation of Richard Wilhelm's 1924 German edition *I Ging: Das Buch der Wandlungen*, with
  his commentary. Translated by Claude (Anthropic), 2026, edited by Jess Hewitt. CC0 1.0.
- **Alternative English text:** James Legge, *The Yî King* (Sacred Books of the East, vol. 16,
  1882). Public domain.
- **Hexagram structure** cross-checked against
  [i-ching-hexagrams](https://github.com/shengyustudio/i-ching-hexagrams) by FateTown
  (fatetown.com), CC BY 4.0.
- **Built with** [Rune](https://github.com/anomalyco/rune) by Anomaly.

## License

The code is released under the [MIT License](LICENSE). The bundled texts keep their own terms,
listed above: both translations are free of copyright restrictions.
