//! Pure I Ching domain logic for Ching-er. No UI dependencies.

pub mod cast;
pub mod data;
pub mod export;
pub mod guidance;
pub mod history;
pub mod labels;
pub mod line;
pub mod random;
pub mod reading;
pub mod search;
pub mod translation;

pub use cast::{CastError, CastMethod, PartialCast, Toss};
pub use data::{Commentary, Hexagram, Library, Passages, Trigram, TrigramId};
pub use guidance::Guidance;
pub use history::{HistoryError, HistoryFile};
pub use line::{Bits, Coin, LineValue};
pub use random::{
    OsRandom, RandomError, RandomSource, SeededRandom, new_id, toss_three_coins, toss_yarrow,
};
pub use reading::{Reading, ReadingId};
pub use translation::Translation;
