<p align="center">
  <img src="assets/icon.svg" width="112" height="112" alt="Ching-er icon">
</p>

<h1 align="center">Ching-er</h1>

<p align="center">
  <a href="https://github.com/oliverjames2024/ching-er/actions/workflows/ci.yml"><img src="https://github.com/oliverjames2024/ching-er/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
</p>

<p align="center">
  A quiet, native desktop app for consulting the I Ching, on macOS, Windows and Linux.<br>
  Toss the coins, watch the hexagram form, and read what it says in plain modern English.
</p>

<p align="center">
  <a href="../../releases/latest"><b>Download</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#how-to-use-it">How to use it</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

| Light | Dark |
|---|---|
| ![Reading, light](docs/screens/m10-reading-commentary-light.png) | ![Reading, dark](docs/screens/m10-reading-four-dark.png) |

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
- **Copy.** One click puts your question and the whole reading on the clipboard,
  formatted to paste into ChatGPT, Claude or any chat to talk it over.
- **Keep a journal.** Every reading is saved with your question and notes, grouped by date and
  searchable.
- **Browse the library** of all 64 hexagrams, in King Wen order or as an 8 × 8 trigram grid.
- **Private.** No account, no network access. Everything stays on your computer.

## Install

Download the file for your system from the [latest release](../../releases/latest). None of the
builds is code-signed, so each system asks for one extra confirmation the first time.

### macOS

1. Download `ching-er-macos-aarch64.dmg` (Apple silicon) or `ching-er-macos-x86_64.dmg`
   (Intel). macOS 13 or later.
2. Open the `.dmg` and drag **Ching-er** into **Applications**.
3. The app is signed ad hoc but not notarised by Apple. Open it once, and when macOS says it
   can't verify the developer, go to **System Settings → Privacy & Security**, scroll down and
   click **Open Anyway**. On older macOS versions you can instead right-click the app and choose
   **Open**. After that it opens normally.

### Windows

1. Download `ching-er-windows-x86_64.zip` (Windows 10 or 11, 64-bit) and extract it anywhere.
2. Run `ching-er.exe`. Windows SmartScreen may say it protected your PC: click **More info**,
   then **Run anyway**.

There is also an unsigned `.msix` package in the release. It only installs on a machine that has
developer mode or sideloading switched on, so most people want the `.zip`.

### Linux

Ching-er needs a desktop with Wayland or X11, and Vulkan graphics drivers (any recent Mesa or
proprietary driver). 64-bit x86.

- **AppImage:** `chmod +x ching-er-linux-x86_64.AppImage`, then run it.
- **Debian, Ubuntu and relatives:** `sudo apt install ./ching_er_0.2.0_amd64.deb` (use the exact
  file name you downloaded).
- **Tarball:** `ching-er-linux-x86_64.tar.gz` unpacks to a folder with `usr/bin/ching-er`.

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
- **What to read:** a one-line note telling you which text leads, based on how many lines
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

**Copy** (⇧⌘C) copies a ready-to-paste summary: your question, the date and method,
the lines cast, both hexagrams, the traditional emphasis, and the full text of the Judgments and
changing lines. Paste it into any AI chat and ask about it. **Copy question** (⌥⌘C) copies just
the question. **Export…** opens a small menu: **Export as PDF…** (⌘E) saves a typeset booklet
page of the reading (the question, both hexagrams drawn large, the emphasis, every passage with
Wilhelm's commentary, and your notes), and **Export as Markdown…** (⇧⌘E) saves the same content
as a Markdown file.

### 4. Look back

The sidebar keeps every reading, grouped into Today, Yesterday, Previous 7 days and Earlier.
Search (⌘F) matches questions, notes and hexagram names. Open the **Library** (⌘L) to browse all
64 hexagrams, each with its text, commentary and an introduction.

### Keyboard shortcuts

| Action | macOS | Windows / Linux |
|---|---|---|
| New reading | ⌘N | Ctrl+N |
| Toss the coins | Space or ⌘T | Space or Ctrl+T |
| Toss all remaining lines | ⇧⌘T | Ctrl+Shift+T |
| Copy (the reading) | ⇧⌘C | Ctrl+Shift+C |
| Copy question | ⌥⌘C | Ctrl+Alt+C |
| Export as PDF… | ⌘E | Ctrl+E |
| Export as Markdown… | ⇧⌘E | Ctrl+Shift+E |
| Delete reading… | ⌘⌫ | Ctrl+Backspace |
| Library | ⌘L | Ctrl+L |
| Search | ⌘F | Ctrl+F |
| Previous / next hexagram (Library) | ⌘[ / ⌘] | Ctrl+[ / Ctrl+] |
| Settings | ⌘, | Ctrl+, |

The shortcuts are also in the **Reading** and **View** menus. The app shows the ones for your
system next to its buttons.

### Settings

| Setting | Options |
|---|---|
| Appearance | System, Light, Dark |
| Casting method | Three coins, Yarrow odds, Manual entry |
| Animation | Relaxed, Normal, Brisk (Ching-er also respects your system's reduce-motion setting) |
| Show traditional emphasis | On or off |
| Translation | Wilhelm (modern English) or Legge (1882) |
| Reading text size | Small, Medium, Large |

### Your data

| | Readings (`history.json`) | Settings (`prefs.json`) |
|---|---|---|
| macOS | `~/Library/Application Support/app.ching-er/` | the same folder |
| Windows | `%APPDATA%\app.ching-er\` | the same folder |
| Linux | `~/.local/share/app.ching-er/` (`$XDG_DATA_HOME`) | `~/.config/app.ching-er/` (`$XDG_CONFIG_HOME`) |

Delete the folder to start fresh. The app never connects to the internet.

## More screens

| | |
|---|---|
| ![Casting](docs/screens/m10-question-cast-light.png) | ![Library](docs/screens/m10-library-light.png) |
| ![Hexagram page](docs/screens/m10-hexagram-3-dark.png) | ![Settings](docs/screens/m10-settings-light.png) |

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

What each system needs first:

- **macOS:** the Xcode command line tools (`xcode-select --install`).
- **Windows:** [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with
  the "Desktop development with C++" workload (MSVC and the Windows SDK), and `rustup` with the
  default MSVC toolchain.
- **Linux:** a C toolchain and the Wayland and xkbcommon headers. On Debian or Ubuntu:
  `sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev`. To run it you
  also need Vulkan drivers (`libvulkan1` and, for a machine without a GPU, `mesa-vulkan-drivers`).

To build installable bundles, install the Rune CLI at the pinned revision and bundle:

```sh
cargo install --git https://github.com/anomalyco/rune --rev ec0f3e3860c2173ff3ccba5252c31725f17052fa rune-cli
rune bundle --format dmg                                                       # macOS
rune bundle --format win-zip --icon assets/icons/ching-er-256.png              # Windows
rune bundle --format appimage,deb,tar-gz --icon assets/icons/ching-er-512.png \
  --category "Utility;Education;"                                              # Linux
```

Output goes to `target/bundle/`. The `.AppImage` format needs
[`appimagetool`](https://github.com/AppImage/appimagetool) on your `PATH`. Bundle settings are
under `[package.metadata.rune.bundle]` in `Cargo.toml`. Pushing a `v*` tag builds all of them
in GitHub Actions and attaches them to the release (`.github/workflows/release.yml`).

The project layout:

| Path | Contents |
|---|---|
| `crates/ching-pdf` | The PDF export: layout, vector hexagram figures and the PDF writer ([krilla](https://github.com/LaurenzV/krilla)) |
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

- **Made by** [Oliver James](https://github.com/oliverjames2024).
- **Default English text:** [Simple I Ching](https://simpleiching.netlify.app/about), an English
  translation of Richard Wilhelm's 1924 German edition *I Ging: Das Buch der Wandlungen*, with
  his commentary. Translated by Claude (Anthropic), 2026, edited by Jess Hewitt. CC0 1.0.
- **Alternative English text:** James Legge, *The Yî King* (Sacred Books of the East, vol. 16,
  1882). Public domain.
- **Hexagram structure** cross-checked against
  [i-ching-hexagrams](https://github.com/shengyustudio/i-ching-hexagrams) by FateTown
  (fatetown.com), CC BY 4.0.
- **Typeface:** [Inter](https://rsms.me/inter/) by Rasmus Andersson, SIL Open Font License 1.1,
  bundled with Rune. The static Inter Regular, Italic and SemiBold (v4.1) are also embedded in
  exported PDFs (`assets/fonts/`, with `OFL.txt`).
- **Built with** [Rune](https://github.com/anomalyco/rune) by Anomaly.

## License

The code is released under the [MIT License](LICENSE). The bundled texts keep their own terms,
listed above: both translations are free of copyright restrictions.
