# Randomness

The cast has to be honest, and it has to be *visibly* honest. Below are the requirements, the
design, and the tests.

## 1. Requirements

1. **Cryptographic-quality, unpredictable source:** the operating system's CSPRNG.
2. **Zero bias:** each coin face is exactly 1/2, so 6/7/8/9 are exactly 1/8, 3/8, 3/8, 1/8. Yarrow
   odds are exactly 1/16, 5/16, 7/16, 3/16. No modulo bias and no floating point.
3. **Drawn at the moment of the toss:** randomness for a line is drawn when the person presses
   Toss, never precomputed, cached or pooled for later lines.
4. **The animation never decides the outcome.** The result is drawn first and the animation then
   lands on it.
5. **No silent fallback.** If the OS source fails, tossing is disabled and the error is shown (SPEC
   §6). Never substitute a time-seeded or other weaker PRNG.
6. **Deterministic in tests and scenes,** through an injected seeded source that production code
   paths can't select.

## 2. Design (`crates/iching/src/random.rs`)

```rust
pub trait RandomSource {
    /// Fill `buf` with uniformly random bytes.
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), RandomError>;
}

#[derive(Debug, Clone, thiserror::Error)]          // or a hand-written Display impl
#[error("system randomness is unavailable: {0}")]
pub struct RandomError(pub String);

/// The OS CSPRNG via `getrandom` 0.3 (`getrandom::fill`). On macOS this is
/// `getentropy(2)`, on Windows `ProcessPrng`, on Linux `getrandom(2)`.
pub struct OsRandom;

/// SplitMix64, for tests and headless scenes only. Deterministic from `seed`.
pub struct SeededRandom { state: u64 }
```

- `OsRandom` holds no state: every call goes to the OS. Don't wrap it in a buffered or
  user-space PRNG.
- `SeededRandom` is `pub` (headless scenes in the app crate need it) but carries
  `#[doc = "Never use for real casts."]`. The app picks the source in exactly one place,
  `Ui::random()` (ARCHITECTURE §State), which returns `OsRandom` unless
  `Ui.random_override: Option<SeededRandom>` is set. Only `scenes.rs` and tests set it. A unit
  test greps `src/` to check that `SeededRandom` appears only in `scenes.rs` and test files (see
  TESTING §1).

## 3. Sampling

```rust
/// One toss of three coins: draws ONE fresh byte and uses its low three bits, one per coin.
/// bit = 1 → Plain (3), bit = 0 → Inscribed (2). Each bit of a uniform byte is an independent
/// fair coin, so this is exact.
pub fn toss_three_coins(src: &mut impl RandomSource) -> Result<Toss, RandomError>;

/// Yarrow odds: draws ONE fresh byte, takes its low 4 bits as r in 0..16 (exactly uniform),
/// and maps 0→6, 1..=5→7, 6..=12→8, 13..=15→9.
pub fn toss_yarrow(src: &mut impl RandomSource) -> Result<Toss, RandomError>;

/// A random reading id: 16 fresh bytes, lowercase hex.
pub fn new_id(src: &mut impl RandomSource) -> Result<ReadingId, RandomError>;
```

Throwing away the unused high bits of the byte is deliberate. The simplicity is worth more than
saving entropy.

**Animation detail (not randomness):** each coin's number of spins (3 to 5 half-turn pairs) and
its small sideways drift *may* use `SeededRandom` seeded from the toss result and the line index,
so a reading always replays identically. This variety is purely cosmetic and has no effect on
the outcome.

## 4. Tests (`crates/iching/src/random/tests.rs`)

1. **Exact mapping, exhaustive:** feed `toss_three_coins` a scripted source returning each byte
   `0..=255`, and assert the counts per sum are exactly 32, 96, 96, 32. Do the same for
   `toss_yarrow`: exactly 16, 80, 112, 48 per 256.
2. **Seeded distribution:** with `SeededRandom::new(0xC0FFEE)` and 1,000,000 tosses, the
   chi-square against the expected probabilities, with 3 degrees of freedom, is below 16.27
   (p = 0.001). This holds for both methods.
3. **OS smoke test:** `OsRandom`, 200,000 three-coin tosses, chi-square below 16.27. Mark it
   `#[ignore]` only if it takes over 2 s in debug, which it shouldn't.
4. **Independence of coins:** over 100,000 seeded tosses, each coin position comes up Plain with
   frequency in [0.49, 0.51], and the three positions' pairwise agreement rate is in
   [0.49, 0.51].
5. **Failure path:** a `FailingRandom` source makes `toss_three_coins` return `Err`, and the app
   test `random_failure_disables_toss` checks the UI state (TESTING §2).
6. **No precomputation:** an app-level test with a counting source asserts that exactly 1 byte
   is drawn per toss press and 16 per completed reading id. Nothing is drawn when the cast screen
   opens.

## 5. Dependencies

- `getrandom = "0.3"` (verified to compile against the pinned toolchain in the spike).
- No `rand` crate is needed.

## 6. User-facing explanation (About sheet; keep this copy)

> Each toss draws fresh randomness from your operating system's cryptographic random number generator at the
> moment you press Toss. Every coin is an independent fair coin, so the four kinds of line appear
> with their traditional odds: 1 in 8 for old yin and old yang, 3 in 8 for the young lines. The
> animation only shows a result that has already been drawn.
