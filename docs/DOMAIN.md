# Domain rules (crate `iching`)

These are the I Ching rules the app implements. Every rule here has a unit test in
`crates/iching` (see TESTING.md §1).

## 1. Lines

A hexagram has six lines, numbered **1 (bottom) to 6 (top)**. Each line is **yang** (solid ⚊,
"undivided") or **yin** (broken ⚋, "divided"). A cast line has one of four values:

| Value | Name | Kind | Changing? | Becomes | Mark |
|---|---|---|---|---|---|
| 6 | Old yin | yin | yes | yang (7) | × |
| 7 | Young yang | yang | no | itself | |
| 8 | Young yin | yin | no | itself | |
| 9 | Old yang | yang | yes | yin (8) | ○ |

```rust
#[repr(u8)]
pub enum LineValue { OldYin = 6, YoungYang = 7, YoungYin = 8, OldYang = 9 }
impl LineValue {
    pub fn is_yang(self) -> bool;          // 7 | 9
    pub fn is_changing(self) -> bool;      // 6 | 9
    pub fn changed(self) -> LineValue;     // 6→7, 9→8, 7→7, 8→8
    pub fn name(self) -> &'static str;     // "Old yin", "Young yang", …
    pub fn from_sum(sum: u8) -> Option<LineValue>; // 6..=9
}
```

**Bit convention:** `Bits(u8)` uses the low 6 bits, where bit *i* is line *i+1* and yang = 1.
In strings (the data file, tests), bits are written **bottom line first**: `"100010"` means
lines 1 and 5 are yang (hexagram 3).

## 2. Casting methods

### 2.1 Three coins (default)

Each coin has an **inscribed** face (value 2, yin) and a **plain** face (value 3, yang). This is
the traditional assignment: the inscribed side of a Chinese cash coin is yin. The three values
add up to 6, 7, 8 or 9.

| Coins | Sum | Line | Probability |
|---|---|---|---|
| 2+2+2 | 6 | Old yin | 1/8 |
| two 2s, one 3 | 7 | Young yang | 3/8 |
| one 2, two 3s | 8 | Young yin | 3/8 |
| 3+3+3 | 9 | Old yang | 1/8 |

```rust
pub enum Coin { Inscribed /* 2 */, Plain /* 3 */ }
```

The UI never says "heads" or "tails".

### 2.2 Yarrow odds

This gives the classical yarrow-stalk probabilities without the ritual:

| Line | 6 | 7 | 8 | 9 |
|---|---|---|---|---|
| P | 1/16 | 5/16 | 7/16 | 3/16 |

It is implemented by drawing one uniform integer `r` in `0..16` (4 random bits, so there is no
modulo bias) and mapping it: `0 → 6`, `1..=5 → 7`, `6..=12 → 8`, `13..=15 → 9`.

### 2.3 Manual entry

The person casts physical coins and enters them: either three coin faces, which give the sum,
or a value 6 to 9 directly. No randomness is drawn.

### 2.4 Toss record

```rust
pub struct Toss {
    pub value: LineValue,
    pub coins: Option<[Coin; 3]>, // Some for ThreeCoins and coin-based Manual; None for Yarrow / direct value
}
pub enum CastMethod { ThreeCoins, YarrowOdds, Manual }
```

## 3. Hexagrams

- The **primary** hexagram is the bits of the six cast lines.
- The **relating** hexagram (also called transformed or 之卦) is the bits after applying
  `changed()` to every line. It exists only if at least one line is changing.
- **Lookup** goes from the 6-bit pattern to its King Wen number (1 to 64) through a `[u8; 64]`
  table built from `data/hexagrams.json` at startup. Built-in assertions: 64 unique patterns,
  and `bits == lower_trigram_bits | upper_trigram_bits << 3`.
- **Trigrams:** lower = lines 1–3, upper = lines 4–6. The caption reads upper first: "☵ Water
  over ☳ Thunder".

Known lookups, which the tests must cover (bottom first): `111111→1`, `000000→2`, `100010→3`,
`010001→4`, `111000→11`, `000111→12`, `101010→63`, `010101→64`.

## 4. Reading

```rust
pub struct Reading {
    pub id: ReadingId,          // 32 lowercase hex chars from 16 OsRandom bytes
    pub created_at_ms: i64,     // unix epoch milliseconds, UTC
    pub question: String,
    pub method: CastMethod,
    pub tosses: [Toss; 6],      // index 0 = line 1 (bottom)
    pub notes: String,
}
impl Reading {
    pub fn primary(&self) -> Bits;
    pub fn relating(&self) -> Option<Bits>;
    pub fn changing_lines(&self) -> Vec<u8>;    // 1-based positions, ascending
    pub fn guidance(&self, lib: &Library) -> Guidance;
}
```

A cast in progress is `PartialCast { method, tosses: Vec<Toss> /* 0..6 */ }`. It becomes a
`Reading` when the sixth toss is added.

## 5. Traditional emphasis (Zhu Xi, *Yixue Qimeng*, 1186)

Let *k* be the number of changing lines. The guidance says which text "leads". The app always
shows all of the text; guidance only highlights.

```rust
pub enum Guidance {
    PrimaryJudgment,                                 // k = 0
    OneLine { line: u8 },                            // k = 1
    TwoLines { lower: u8, upper: u8 },               // k = 2, upper leads
    BothJudgments,                                   // k = 3, primary leads
    RelatingStaticLines { lower: u8, upper: u8 },    // k = 4, lower leads
    RelatingStaticLine { line: u8 },                 // k = 5
    UseOf { hexagram: u8 },                          // k = 6 and primary is 1 or 2
    RelatingJudgment,                                // k = 6 otherwise
}
```

| k | Copy for the callout (use exactly this; `{…}` filled from labels §6) |
|---|---|
| 0 | "Read the Judgment. No lines are changing." |
| 1 | "Read {label}, the only changing line." (lowercase label) |
| 2 | "Read both changing lines. {Label of upper}, the upper one, leads." |
| 3 | "Read both Judgments: {primary English name} for now, {relating English name} for where it is going." |
| 4 | "Read the two lines that don’t change, in {relating English name}. {Label of lower}, the lower one, leads." |
| 5 | "Read the one line that doesn’t change, in {relating English name}: {label}." |
| 6, hex 1 | "Every line changes. Read the use of nines." |
| 6, hex 2 | "Every line changes. Read the use of sixes." |
| 6, other | "Every line changes. Read the Judgment of {relating English name}." |

For k = 4 and 5, the "unchanging" lines are the positions that were *not* changing. Their text
and label come from the **relating** hexagram. Because those lines didn't change, their nature is
the same in both hexagrams.

## 6. Line labels (Legge/Wilhelm convention)

The label is the number word for the line's nature ("Nine" for yang, "Six" for yin) plus its
place:

| Position | Phrase |
|---|---|
| 1 | "{Nine/Six} at the beginning" |
| 2 | "{Nine/Six} in the second place" |
| 3 | "… in the third place" |
| 4 | "… in the fourth place" |
| 5 | "… in the fifth place" |
| 6 | "{Nine/Six} at the top" |

`fn line_label(is_yang: bool, position: u8) -> String`. The nature is the line's nature *in the
hexagram whose text is being read*. For a changing line read in the primary, that is its nature
before the change (a 9 is "Nine…"). Inside sentences use the lowercase form ("nine in the fourth
place").

## 7. Export formats

Both formats are pure functions in `crates/iching/src/export.rs` with snapshot tests. Derive
every value from the reading; the examples below are for the `7 8 8 6 7 8` cast (3 → 17,
line 4 changing).

### 7.1 Chat format (the "Copy" button, "Copy Reading" in the menu): the main way to share a reading

The aim is that someone can paste this into any chat window (ChatGPT, Claude, Messages and
similar) and the reader, human or AI, has everything needed to talk it through: the question,
the raw cast, both hexagrams, the traditionally emphasised text, and the person's notes. It is
lightly formatted Markdown that still reads fine as plain text. There are no Unicode box
drawings and no tables.

```
I consulted the I Ching and would like to talk the reading over with you.

**My question:** Should I take the new job?

**Cast:** Thursday, March 4, 2027, 9:41 AM, three-coin method
**Lines, bottom to top:** 7, 8, 8, 6, 7, 8
(6 = old yin, changing · 7 = young yang · 8 = young yin · 9 = old yang, changing)

**Primary hexagram:** 3 Difficulty at the Beginning ䷂ (Zhūn; Water over Thunder)
**Changing line:** 4
**Relating hexagram:** 17 Following ䷐ (Suí; Lake over Thunder)
**What to read:** Read six in the fourth place, the only changing line.

## 3 Difficulty at the Beginning (Zhūn)

**Judgment:** …

**Image:** …

## Changing line

**Six in the fourth place:** …

## 17 Following (Suí)

**Judgment:** …

**Image:** …

## My notes

…

(Text: Richard Wilhelm's 1924 German edition, in the CC0 English translation from Simple I Ching.)
```

Rules:
- A multi-line question is written below its label as a Markdown blockquote with every line
  kept (paragraph breaks as a bare `>`): `**My question:**`, a blank line, then `> …` lines. In
  the Markdown file the first line is the `#` title and the remaining lines follow as the
  blockquote. "Copy question" copies the whole text, trimmed.
- If the question is empty: `**My question:** I didn't write one down; I just held the
  situation in mind.`
- Use "Changing line:" for one line and "Changing lines: 2 and 4" / "1, 3 and 5" for several.
  With no changing lines, write `**Changing lines:** none` and omit the relating hexagram, its
  section and the "Changing line(s)" section.
- For k = 4 or 5, add after the relating Image a section `## Unchanging lines (read in 17
  Following)` with each named static line as `**{label}:** {text}`.
- For k = 6 on hexagram 1 or 2, add `## All lines changing: the use of nines` (or sixes) with
  the `use_of` text after the changing lines.
- Omit `## My notes` when the notes are empty.
- The method name is "three-coin method", "yarrow-stalk odds" or "manual entry (physical
  coins)".
- Passages use the selected translation (Settings). Wilhelm's verse is stored with `\n` between
  verse lines; in chat each passage is one paragraph, so breaks become single spaces. The
  credit line for Legge is `(Text: James Legge's translation of the I Ching, 1882.)`.
- Chat text never includes commentary.
- End with a single trailing newline.
- **"Copy question"** copies only the trimmed question text, with no decoration.
- **"Copy" on the hexagram detail screen** (no cast) uses the heading line `I'm
  looking at I Ching hexagram {n}, {english} {symbol} ({pinyin}; {upper image} over {lower
  image}).`, then the Judgment, the Image, all six lines from the bottom up (each as
  `**{label}:** {text}`), the use-of text for 1 and 2, and the credit line.

### 7.2 Markdown file ("Export…")

The same content as 7.1, but with `# {question}` (or `# Untitled reading`) as the title instead
of the opening sentence and the "My question" line, and without the "talk it over" sentence. It
ends with `*Text: Richard Wilhelm's 1924 German edition, in the CC0 English translation from
Simple I Ching.*` (Legge: `*Text: James Legge, The Yî King (1882).*`).

Verse line breaks are kept as Markdown hard breaks (two trailing spaces before the newline).
With Wilhelm selected, his commentary follows the Judgment (primary and relating), each
changing line, the use-of text, and each unchanging line shown, as a blockquote that starts
`> **Commentary:** ` with paragraphs separated by `>` lines. The Image commentary is left out
of the file. With Legge there is no commentary.

### 7.3 Translations

`Translation { Wilhelm, Legge }`, default Wilhelm. Hexagram text accessors take the
translation (`Hexagram::text(t)`); the commentary (`Hexagram::commentary`) exists for Wilhelm
only (`Translation::has_commentary`). Library search matches names, pinyin, Legge's name and
the Judgment, Image and line texts of both translations.

### 7.4 PDF layout ("Export as PDF…")

Built by `crates/ching-pdf`; the content is the Markdown file's (7.2), typeset. The PDF is a
page set, not a screenshot: real text (Inter, subset into the file, selectable and searchable)
and vector shapes. Paper is A4, or US Letter when the system locale's region is US, CA, MX, CL,
CO, VE, PH, GT, CR or PR. Margins 64 pt; every page has a footer "Ching-er · March 4, 2027" on
the left and "n / N" on the right.

Order, top to bottom:
1. A small label "I Ching reading", the question in curly quotes in large semibold (or
   "Untitled reading" muted), and the meta line (date, time, method, as on the reading screen).
   A long question (7.1 rules: a line break or over 80 characters) has no title: the label
   reads "Your question" and the paragraphs follow as body text.
2. The hexagrams, drawn with the app's figure proportions (DESIGN §5.2/§5.3), 168 pt wide each:
   the primary with changing lines in accent and a ○ / ✕ beside them, an arrow, and the relating
   figure with its changed lines in the soft accent. With no changing lines only the primary,
   centred. Under each: number, English name, pinyin, and "Water over Thunder" with drawn
   trigrams.
3. "What to read" and the guidance sentence in italic, centred.
4. Sections, each a muted heading over a hairline, with passages in a two-column grid (label
   column, text column): "Primary · n Name" (Judgment, Image); "Changing line(s)" (each line
   with a small drawn line glyph, a "changing" tag, "Leads" when the guidance names it, and the
   use-of text for six changes on hexagram 1 or 2); "Relating · n Name" (Judgment, Image) and,
   for four or five changing lines, "Unchanging lines (read in n Name)"; then "Notes".
   Verse keeps its line breaks. Wilhelm's commentary follows Judgments, lines and use-of text in
   smaller, softer type under a faint "Commentary" label (not the Image's, as in 7.2). Legge has
   none.
5. The source credit (`Translation::plain_credit`) closes the document.

Pagination keeps a heading with the first two lines under it, never leaves a single line of a
paragraph alone, never splits a passage of six lines or fewer, and starts no heading at the
bottom of a page. Straight quotes in the text are set as curly quotes and `--` as an em dash.
Characters Inter lacks (for example Chinese in a question) print as `?`.

## 8. Search normalisation

`fn fold(s: &str) -> String` lowercases, strips combining marks after NFD decomposition (Qián →
qian, Lǚ → lu), and collapses whitespace. Implement it with the `unicode-normalization` crate.
Queries match on substrings of folded fields. A query that is all digits matches the hexagram
number exactly.
