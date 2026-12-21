# Product specification

Ching-er is a quiet, beautiful, native desktop app (macOS, Windows and Linux) for consulting the I Ching (Book of Changes).
You toss three coins six times, watch the hexagram build from the bottom up, and read the full
traditional text. The reading covers the primary hexagram, its changing lines, and the relating
(transformed) hexagram they lead to. Readings are kept in a history with your notes.

Everything runs offline. The text is the Simple I Ching English translation of Richard Wilhelm's 1924 edition (CC0), with his commentary; James Legge's 1882 public-domain translation is a setting. The app is
**English-only** and has a single user. It shows the hexagram and trigram symbols (䷂ ☵) and drawn
figures, but no Chinese text.

**Talking it over.** A reading can be copied to the clipboard in a chat-ready form ("Copy for
chat"): the question plus the whole reading, ready to paste into a chat window to discuss.


## 1. Goals and non-goals

**Goals**
- Casting is honest, using real OS cryptographic randomness (see RANDOMNESS.md).
- Each step is clear: every toss shows its coins, their sum, the line it makes, and whether that
  line is changing.
- The reading is complete and easy to read, with the parts traditionally emphasised gently
  highlighted.
- The interface is modern and pleasing in both light and dark mode, with springy, purposeful
  motion that respects Reduce Motion.
- It's fast: launch to an interactive window in under 500 ms in a release build, and the app is
  idle (draws nothing) when nothing moves.

**Non-goals (v1):** accounts, sync, network access, AI interpretation, commentary beyond Wilhelm's
and the Zhu Xi emphasis note, the yarrow-stalk ritual animation, iOS or other platforms
(Rune could support them later), and other languages. The UI is English only for now, but
every user-facing string lives in `src/copy.rs` so other languages can be added later without
hunting through views.

## 2. Window and navigation

The window uses the integrated-header layout (DESIGN §7): a deep sidebar, a raised rounded
content panel, and a fixed 56 pt pane header that holds each screen's title and actions. Where
sections below place header actions, they go in that pane header.

There is one main window titled "Ching-er". The default size is 1120×780 pt and the minimum is
880×600 pt. The window controls sit in the sidebar's top-left on macOS (traffic lights) and at the
top-right of the window on Windows (caption buttons) and, on Linux, wherever the desktop's button
layout puts them (see DESIGN §Window and the Platforms note below).

```
┌──────────────┬──────────────────────────────────────────────────────┐
│ ● ● ●        │                                                      │
│              │                                                      │
│ ＋ New reading│                 main content (route)                │
│ ▦ Library    │                                                      │
│              │                                                      │
│ ⌕ Search…    │                                                      │
│ TODAY        │                                                      │
│ ䷂ Should I…  │                                                      │
│ ䷾ (no quest… │                                                      │
│ EARLIER      │                                                      │
│ ䷀ …          │                                                      │
│              │                                                      │
│ ⚙︎            │                                                      │
└──────────────┴──────────────────────────────────────────────────────┘
```

The routes, shown in the main content area, are:

| Route | Shown when |
|---|---|
| `Cast` | at launch, after "New reading", and when history is empty |
| `Reading(id)` | after a cast completes, or when a history row is selected |
| `Library` | when "Library" is selected |
| `Hexagram(n)` | when a library tile is opened, or a figure in a reading is clicked |

A route change cross-fades with an 8 pt rise (DESIGN §Motion M-route). `Hexagram(n)` shows a
"‹ Library" or "‹ Reading" back button that returns to where you came from.

### 2.1 Sidebar

- **"New reading"** (⌘N): an icon and label row. It goes to `Cast`. If a cast is under way (1 to
  5 lines), it continues that cast rather than starting a new one; starting over uses "Start
  over" on the cast screen.
- **"Library"** (⌘L): an icon and label row.
- **Search field:** placeholder "Search readings". It filters the history by question text,
  notes, hexagram number, English name and pinyin. Matching ignores case and tone marks, so
  "qian" matches "Qián". ⌘F focuses it, and Esc clears it and then leaves the field.
- **History list:** grouped under "Today", "Yesterday", "Previous 7 days", "Earlier" (section
  labels follow DESIGN type `label-caps`), newest first. Each row is 52 pt tall:
  - leading: the primary hexagram's Unicode symbol (䷂) at 22 pt. If the reading has changing
    lines, a small "→ ䷇" of the relating hexagram follows in muted colour.
  - title: the question, or "Untitled reading" in muted italic when empty, in one line with an
    ellipsis. A multi-line question shows its first line.
  - meta: "3 · Difficulty at the Beginning · 9:41 AM" for today, and "Mar 4" for older readings.
  - Selecting a row opens `Reading(id)`. ↑/↓ move the selection when the list has focus. ⌫
    asks to delete it (see §6). Right-click opens a context menu with "Copy reading", "Copy
    question" (disabled when there's no question) and "Delete…".
  - Empty history shows centred muted text: "Your readings will appear here."
  - No search results shows: "No readings match “{query}”."
- **Footer:** a gear icon button with label "Settings" (⌘,) that opens the Settings dialog.

## 3. Cast screen

```
┌──────────────────────────────────────────────────────────────────────┐
│                                            Three coins ▾   Start over│
│      What is your question?                                          │
│      ┌──────────────────────────────────────────────────────┐        │
│      │ Hold it in mind as you toss. (optional)               │        │
│      └──────────────────────────────────────────────────────┘        │
│                          6  ─────────                                │
│                          5  ─────────                                │
│                          4  ─────────                                │
│                          3  ───   ───                                │
│                          2  ───   ─── ✕                              │
│                          1  ─────────                                │
│                         Lower: ☳ Thunder                             │
│                                                                      │
│                          ●    ●    ◎                                 │
│                   3 + 3 + 2 = 8 · young yin                          │
│                [ Toss the coins ]  Toss all                          │
│                        Line 4 of 6                                   │
└──────────────────────────────────────────────────────────────────────┘
```

**Layout.** One centred column (maximum width 880 pt) on a single axis: the question, then the
**forming hexagram** (the hero, 168 pt wide, shrinking to 120 pt in a short window; the page
scrolls if it still does not fit), then the **coin stage** directly under it. Each new line rises
out of the toss below it.

**Header (right aligned).**
- A method select showing "Three coins", "Yarrow odds" or "Manual entry". The default comes
  from Settings. It is disabled once the first line has been cast; its help text says "Method
  is fixed once casting begins".
- "Start over": a ghost button, disabled when no lines have been cast. It asks "Start over?
  The lines cast so far will be discarded." with the buttons Cancel / "Start over" (danger).

**Question.** The label is "What is your question?" (DESIGN `title`). Below it is a
multi-line text area (3 rows to start, growing to 10, then scrolling inside) with the placeholder "Hold it in mind as you toss
(optional)". It stays editable during the cast and is saved with the reading. Return in the
field inserts a new line and never tosses; ⌘Return (Ctrl+Return off macOS) tosses.

**Coin stage.** There are three coins (DESIGN §Coin), 64 pt each, 24 pt apart.
- Before the first toss, all three show the plain (yang) face at rest, at 40% opacity.
- **"Toss the coins"** is the screen's single primary button (Space or ⌘T when the question
  field isn't focused; ⌘T always works). It is disabled while coins are in the air.
- **"Toss all"** is a ghost button (⇧⌘T). It tosses every remaining line in sequence at a
  quicker pace (M-toss-fast).
- Under the buttons, muted text reads "Line {n} of 6". Before any toss it reads "Six tosses make
  a hexagram, from the bottom line up".
- **One toss:**
  1. When the button is pressed, randomness is drawn at that moment for this one line (never
     precomputed).
  2. Each coin jumps and spins (M-coin-flip) and lands showing its real face, with different start
     delays and heights per coin.
  3. When the last coin lands, the **result chip** appears under the coins: "3 + 2 + 2 = 7 ·
     young yang". Old lines show the label ("old yin") in the accent, for example "2 + 2 + 2 = 6 ·
     old yin".
  4. At the same moment the new line draws into the hexagram (M-line-draw). A changing line's
     marker pops in afterwards (M-marker).
- **Yarrow odds** method: there are no coins. The stage shows a single "stalk bundle" card that
  pulses on toss, and the chip reads "Yarrow odds: 9 · Old yang · changing". See DOMAIN §2.2.
- **Manual entry** method: three coin toggles. Each coin starts as "?", and clicking cycles it to
  inscribed (2) and then plain (3), with a flip animation and no random draw. "Add line" stays
  disabled until all three are set. The keys 6, 7, 8 and 9 add a line with that value directly.
  The chip shows the live sum. This is for people casting physical coins.

**Forming hexagram (above the coins).** It has six slots, numbered 1 to 6 from the bottom (small faint
numbers on the left). Empty slots show a faint dashed placeholder line. Cast lines are drawn as
in DESIGN §Line. Under the figure, once three lines are down, a muted caption names the lower
trigram: "Lower: ☳ Thunder". Once six are down it names both: "☵ Water over ☳ Thunder".

**Completion.** When the sixth line lands:
1. Wait 500 ms (M-complete-hold) so the person sees the whole figure.
2. Save the reading: it is appended to the history and written to disk asynchronously.
3. Go to `Reading(id)`. The forming figure flies into the reading header's primary figure
   (`matched` shared-element transition, M-matched). The new history row slides in at the top
   of the sidebar.

**Leaving mid-cast.** Navigating away keeps the in-progress cast in memory, and "New reading"
resumes it. Quitting the app loses it, without a prompt.

## 4. Reading screen

```
┌──────────────────────────────────────────────────────────────────────┐
│ “Should I take the new job?”          [⎘ Copy]        Export  ⋯  │
│ Thursday, March 4, 2027 · 9:41 AM · Three coins                       │
│                                                                      │
│   ─────  ─────            ─────  ─────    (line 6)                   │
│   ─────────────            ─────────────                             │
│   ─────  ─────  ×          ─────────────    (line 4 changed)         │
│   ─────  ─────      ⟶     ─────  ─────                              │
│   ─────  ─────  ×          ─────────────    (line 2 changed)         │
│   ─────────────            ─────────────    (line 1)                 │
│   ䷂ 3                      ䷹ 58                                     │
│   Difficulty at the        The Joyous                                │
│   Beginning                Duì                                       │
│   Zhūn                                                               │
│   ☵ Water over ☳ Thunder   ☱ Lake over ☱ Lake                        │
│                                                                      │
│   Two changing lines. Read both; the upper one, six in the fourth   │
│   place, leads.                                               (i)   │
│                                                                      │
│ PRIMARY · 3 DIFFICULTY AT THE BEGINNING                              │
│ Judgment   …text…                                              │
│ Image      …                                                         │
│ CHANGING LINES                                                       │
│ ┌ Six in the second place ────────────────────────────── changing ┐  │
│ │ …                                                               │  │
│ └─────────────────────────────────────────────────────────────────┘  │
│ ┌ Six in the fourth place        Leads ·  changing ──────────────────┐│
│ ▸ All six lines of Difficulty at the Beginning                       │
│ RELATING · 58 THE JOYOUS                                             │
│ Judgment … Image …                                                   │
│ ▸ All six lines of Duì                                               │
│ NOTES                                                                │
│ ┌──────────────────────────────────────────────────────────────────┐ │
└──────────────────────────────────────────────────────────────────────┘
```

The whole page scrolls as one column with a maximum reading width of 720 pt, centred.

The wireframe shows structure only. For the visual treatment, follow DESIGN §5.4: sentence-case
section labels, one grouped card per section with faint dividers between rows, no box per line, no solid borders, and no badges.

**Header**
- The question in `question` (sans, semibold), inside curly quotes. If there's no question, the
  header shows "Untitled reading" in muted colour. A long question (more than 80 characters or
  any line break) is not a title: it is shown as body text under a small muted "Your question"
  label, paragraphs and line breaks kept, without quotes.
- Meta line: the full date and time, then the method ("Three coins" / "Yarrow odds" / "Manual
  entry").
- Actions on the right:
  - **"Copy"** (⇧⌘C; the menu item is "Copy Reading", since plain Copy is Edit → Copy; accessible name "Copy reading") is the screen's one primary button. It copies the chat format
    (DOMAIN §7.1, the question plus the whole reading) to the clipboard via `Tx::copy`, and
    shows the toast "Copied. Paste it into a chat to talk it over."
  - "Export…" is a ghost button. It does not save directly: it opens a small menu anchored to
    the button with "Export as PDF…" (⌘E) and "Export as Markdown…" (⇧⌘E). Each opens a native
    save dialog with the default name `Reading 2027-03-04 0941.pdf` / `.md`, filtered to that
    type, and writes the file off the UI thread. The PDF is the booklet page of DOMAIN §7.4;
    the Markdown is DOMAIN §7.2. Both toast "Exported" or "Couldn’t export the reading.".
  - An overflow menu holds "Copy question" (⌥⌘C; copies the question text alone and is disabled
    when there's no question), "Cast again" (goes to a fresh `Cast`), and "Delete reading…"
    (danger, last).

**Figures**
- The primary figure, then an arrow ⟶, then the relating figure. With no changing lines, there
  is only the primary figure, centred, with a muted caption "No changing lines".
- Each figure is 168 pt wide (DESIGN §Hexagram figure). Changing lines are marked on the
  primary; in the relating figure, the lines that changed show the accent tint.
- Under each figure:
  - "{symbol} {number}" (the hexagram's Unicode symbol, for example ䷂, in DESIGN `symbol`
    style)
  - the English name in `title`, then the pinyin small and faint under it (`meta`, `ink_faint`)
  - the trigram caption "☵ Water over ☳ Thunder" (upper first)
- Clicking a figure opens `Hexagram(n)`.

**Guidance** (when "Show traditional emphasis" is on): an unboxed block under the figures (DESIGN §5.4),
with an `(i)` tooltip that explains: "Zhu Xi's (1130–1200) rules for which text carries the most
weight. All of the text is shown either way." The copy for each case is in DOMAIN §5. Text
named by the guidance is marked "Leads" in the sections below (DESIGN §5.4).

**Sections** (section labels use `label-caps`)
1. **PRIMARY · {n} {PINYIN}.** "Judgment" and "Image" blocks: a label column 96 pt wide on the
   left, body text on the right. Under 640 pt of width the label goes above the text.
2. **CHANGING LINES** (only if there are any). One card per changing line, bottom to top.
   - Card title: the line label (DOMAIN §6), for example "Six in the second place". A small
     "changing" tag sits on the right.
   - Body: the line text from the primary hexagram.
   - With six changing lines on hexagram 1 or 2, an extra card follows, titled "All lines
     changing: the use of nines" (or "of sixes"), containing the `use_of` text.
3. **"All six lines of {English name}":** a collapsed `Accordion` listing all six lines (top line
   first, as in the book, each with its label). The changing ones carry the accent border.
4. **RELATING · {n} {PINYIN}** (only if there are changing lines): Judgment and Image, then an
   "All six lines of {English name}" accordion. When the guidance points into the relating hexagram
   (4 or 5 changing lines), the named unchanging lines also appear as cards directly under the
   relating Image, with the title "{label} (unchanging, in {English name})".
5. **NOTES:** a text area with the placeholder "Your reflections". It autosaves 600 ms after
   the last keystroke (latest-wins), and a faint "Saved" flashes in the meta line.

**Entrance.** The figures and sections fade and rise in a stagger (M-stagger). When you arrive
from a cast, the primary figure flies in instead (M-matched).

## 5. Library and hexagram detail

**Library**
- Header: the title "Library", a segmented control ("King Wen order" / "By trigrams"), and a
  search field ("Search hexagrams": matches number, English name, pinyin with or without tones,
  and Legge's name).
- **King Wen order:** a responsive grid of 64 tiles, 132×148 pt each with a 12 pt gap, columns
  filling the width.
  - Each tile shows a mini figure (56 pt wide), the English name (2 lines max, semibold), and
    a faint "{n} · {pinyin}" line under it.
  - Hovering lifts the tile (M-hover-lift). Clicking opens `Hexagram(n)`.
  - Arrow keys move focus between tiles (focus group). Return opens the focused tile.
- **By trigrams:** an 8×8 matrix with column headers for the lower trigram and row headers for
  the upper trigram. Each header shows symbol, image and pinyin, for example "☰ Heaven · Qián".
  Cells are compact tiles with the mini figure and number. Order: Qián, Duì, Lí, Zhèn, Xùn, Kǎn,
  Gèn, Kūn.
- A search narrows the grid with fade (M-filter). The matrix greys out non-matching cells to
  20% opacity instead of removing them.

**Hexagram detail (`Hexagram(n)`)**
- Back button, then the large figure (200 pt wide), and the names block (number, the hexagram
  symbol at 44 pt, the English name large, then a muted "{pinyin} · Legge: {legge_name}"), and the trigram caption.
- Actions: "Copy" (accessible name "Copy hexagram"; copies this hexagram's full text in the chat format's hexagram
  section, DOMAIN §7.1, under the heading "I'm looking at I Ching hexagram {n}, {english} {symbol} ({pinyin}; …)").
- Sections: Judgment, Image, then **all six lines from the top line down** (cards, each
  labelled), and for 1 and 2 the use-of card.
- Footer navigation: "‹ {n-1} {English name}" and "{n+1} {English name} ›" ghost buttons; ← and → keys
  move to the neighbouring hexagram (wrapping 64 to 1).

## 6. Dialogs, toasts and confirmations

- **Delete reading:** the title is "Delete this reading?" and the body is "It will be removed
  from your history. This can’t be undone." Buttons: Cancel, then "Delete" (danger). Afterwards
  go to the next newer reading, or the next older if there is none, or `Cast` if history is
  empty.
- **Toasts** (bottom centre, auto-dismiss after 2.4 s): "Copied. Paste it into a chat to talk
  it over.", "Question copied", "Exported", "Couldn’t save your
  history. Changes are kept until you quit." (danger), "Couldn’t read your history file. A backup
  was kept and a new history started." (warning).
- **Randomness failure:** if the OS random source fails, the toss buttons are disabled and an
  inline danger callout reads "System randomness is unavailable, so coins can’t be tossed. Manual
  entry still works." Manual entry stays usable.

## 7. Settings (dialog, ⌘,)

A 460 pt wide modal with these rows:

| Setting | Control | Default |
|---|---|---|
| Appearance | Segmented: System / Light / Dark | System |
| Casting method | Select: Three coins / Yarrow odds / Manual entry | Three coins |
| Animation | Segmented: Relaxed / Normal / Brisk (speed ×0.75 / 1 / 1.5) | Normal |
| Show traditional emphasis | Switch, with the description "Highlight the text Zhu Xi’s rules give the most weight." | On |
| Translation | Select: Wilhelm (modern English) / Legge (1882). A missing key in an older settings file means Wilhelm | Wilhelm |
| Reading text size | Segmented: Small / Medium / Large (body 15 / 16 / 18 pt) | Medium |

The footer holds "About Ching-er" (a link that opens the About sheet) and a "Done" button (the
default button).

Settings apply immediately and are saved asynchronously via `rune::prefs`. Changing appearance
animates colours (M-theme).

**About sheet:** app name, version, one paragraph about the sources, the randomness paragraph
from RANDOMNESS.md §6, and credits:
- "Default English text: Simple I Ching (simpleiching.netlify.app), Richard Wilhelm's 1924 German
  edition with his commentary, translated by Claude (Anthropic), 2026, edited by Jess Hewitt. CC0 1.0."
- "Alternative English text: James Legge, The Yî King (Sacred Books of the East, vol. 16, 1882), public
  domain."
- "Hexagram structure checked against i-ching-hexagrams by FateTown (fatetown.com), CC BY 4.0."
- "Built with Rune by Anomaly (MIT)."

## 8. Menus and shortcuts

Use `App::standard_menus()` plus a **Reading** menu with these items:

| Item | macOS | Windows / Linux |
|---|---|---|
| New Reading | ⌘N | Ctrl+N |
| Toss Coins | ⌘T | Ctrl+T |
| Toss All | ⇧⌘T | Ctrl+Shift+T |
| Copy Reading | ⇧⌘C | Ctrl+Shift+C |
| Copy Question | ⌥⌘C | Ctrl+Alt+C |
| Export as PDF… | ⌘E | Ctrl+E |
| Export as Markdown… | ⇧⌘E | Ctrl+Shift+E |
| Delete Reading… | ⌘⌫ | Ctrl+Backspace |

and a **View** menu with Library (⌘L), Search (⌘F), and Previous / Next Hexagram (⌘[ / ⌘]).
The rest of this spec writes shortcuts in their macOS form; "⌘" is the platform's primary key
(Ctrl on Windows and Linux), "⌥" is Alt. Accelerators are written once as `mod+…` strings and
the on-screen hints are drawn from them (`src/keys.rs`).

Disabled states follow the current route. Every action has a menu item, and every shortcut is
shown in its tooltip (`.shortcut(..)` on kit buttons).

## 9. Accessibility

- Every control has a role and label. Icon-only buttons need `.label(..)`.
- **Coins:** role "image", label "Coin 1: solid side, 3".
- **Hexagram figure:** label "Hexagram 3, Difficulty at the Beginning, Zhūn. Lines from the
  bottom: nine, changing; six; six; six; nine; six." The relating figure is labelled the same
  way, without "changing".
- After each toss, announce the result chip text (`Tx::announce`).
- Reduce Motion: no spins, jumps or flights. Changes are cross-fades (Rune does this
  automatically for springs; the coin flip must check `cx.is_reduced_motion()` and swap faces
  with a fade instead).
- Everything works by keyboard alone (Tab order: sidebar, then header, then main actions).

## Platforms

Ching-er runs on macOS 13+, Windows 10/11 and Linux (Wayland or X11, with Vulkan). The app is the
same everywhere: one window, the integrated header, the same copy. What differs:

- **Window controls.** macOS keeps its traffic lights; Windows draws minimise, maximise and close
  over the trailing edge of the window; Linux draws Rune's own frame with the buttons the
  desktop's layout asks for. The pane header's actions stop short of them.
- **Shortcuts** use Ctrl where macOS uses ⌘ and Alt where it uses ⌥, in menus and in the hints
  beside buttons ("Ctrl+Shift+C").
- **Type** is Inter (Rune's embedded sans) on every system; there is no serif.
- **Data** lives in the folders each OS expects for `app.ching-er` (ARCHITECTURE §5).
- Wording never names an operating system: "your operating system's random number generator",
  "stored on this computer".
