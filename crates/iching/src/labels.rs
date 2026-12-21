//! Line labels, trigram captions, method names and date formatting.

use crate::cast::CastMethod;
use crate::data::{Hexagram, Library};

mod headings;
pub use headings::*;

const PLACES: [&str; 6] = [
    "at the beginning",
    "in the second place",
    "in the third place",
    "in the fourth place",
    "in the fifth place",
    "at the top",
];

/// "Nine at the beginning", "Six in the fourth place" (positions 1..=6).
pub fn line_label(is_yang: bool, position: u8) -> String {
    let number = if is_yang { "Nine" } else { "Six" };
    format!("{number} {}", PLACES[position as usize - 1])
}

/// Lowercase form for use inside sentences.
pub fn line_label_lower(is_yang: bool, position: u8) -> String {
    line_label(is_yang, position).to_lowercase()
}

/// "☵ Water over ☳ Thunder" (upper first).
pub fn trigram_caption(lib: &Library, hex: &Hexagram) -> String {
    let (u, l) = (lib.trigram(hex.upper), lib.trigram(hex.lower));
    format!("{} {} over {} {}", u.symbol, u.image, l.symbol, l.image)
}

/// "Lower: ☳ Thunder".
pub fn lower_caption(lib: &Library, hex: &Hexagram) -> String {
    let l = lib.trigram(hex.lower);
    format!("Lower: {} {}", l.symbol, l.image)
}

/// "Water over Thunder" (no symbols).
pub fn image_caption(lib: &Library, hex: &Hexagram) -> String {
    format!(
        "{} over {}",
        lib.trigram(hex.upper).image,
        lib.trigram(hex.lower).image
    )
}

/// UI names: "Three coins", "Yarrow odds", "Manual entry".
pub fn method_title(m: CastMethod) -> &'static str {
    match m {
        CastMethod::ThreeCoins => "Three coins",
        CastMethod::YarrowOdds => "Yarrow odds",
        CastMethod::Manual => "Manual entry",
    }
}

/// Export names: "three-coin method", "yarrow-stalk odds", "manual entry (physical coins)".
pub fn method_export_name(m: CastMethod) -> &'static str {
    match m {
        CastMethod::ThreeCoins => "three-coin method",
        CastMethod::YarrowOdds => "yarrow-stalk odds",
        CastMethod::Manual => "manual entry (physical coins)",
    }
}

const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A calendar date and time-of-day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Civil {
    pub year: i64,
    pub month: u8, // 1..=12
    pub day: u8,
    pub weekday: u8, // 0 = Sunday
    pub hour: u8,
    pub minute: u8,
}

impl Civil {
    /// Convert unix milliseconds plus a UTC offset in seconds to local civil time.
    pub fn from_ms(ms: i64, utc_offset_secs: i32) -> Civil {
        let secs = ms.div_euclid(1000) + utc_offset_secs as i64;
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400);
        // Howard Hinnant's civil_from_days.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = yoe + era * 400 + (month <= 2) as i64;
        Civil {
            year,
            month,
            day,
            weekday: (days + 4).rem_euclid(7) as u8, // 1970-01-01 was a Thursday
            hour: (rem / 3600) as u8,
            minute: (rem % 3600 / 60) as u8,
        }
    }

    /// Days since 1970-01-01 of this date (for "Today"/"Yesterday" grouping).
    pub fn day_number(&self) -> i64 {
        let y = self.year - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// "9:41 AM".
    pub fn time(&self) -> String {
        let h = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        let ampm = if self.hour < 12 { "AM" } else { "PM" };
        format!("{h}:{:02} {ampm}", self.minute)
    }

    /// "Mar 4".
    pub fn short_date(&self) -> String {
        format!("{} {}", &MONTHS[self.month as usize - 1][..3], self.day)
    }

    /// "March 4, 2027".
    pub fn medium_date(&self) -> String {
        format!(
            "{} {}, {}",
            MONTHS[self.month as usize - 1],
            self.day,
            self.year
        )
    }

    /// "Tuesday, March 4, 2027".
    pub fn long_date(&self) -> String {
        format!(
            "{}, {} {}, {}",
            WEEKDAYS[self.weekday as usize],
            MONTHS[self.month as usize - 1],
            self.day,
            self.year
        )
    }
}

/// "Tuesday, March 4, 2027, 9:41 AM" (used in exports).
pub fn long_datetime(ms: i64, utc_offset_secs: i32) -> String {
    let c = Civil::from_ms(ms, utc_offset_secs);
    format!("{}, {}", c.long_date(), c.time())
}

/// The history list's date groups (SPEC §2.1), newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DateGroup {
    Today,
    Yesterday,
    /// Two to seven days ago.
    Previous7,
    Earlier,
}

/// The group of a reading made at `then_ms`, seen at `now_ms`, both in the same UTC offset.
/// A reading from the future counts as today.
pub fn date_group(now_ms: i64, then_ms: i64, utc_offset_secs: i32) -> DateGroup {
    let today = Civil::from_ms(now_ms, utc_offset_secs).day_number();
    let then = Civil::from_ms(then_ms, utc_offset_secs).day_number();
    match today - then {
        ..=0 => DateGroup::Today,
        1 => DateGroup::Yesterday,
        2..=7 => DateGroup::Previous7,
        _ => DateGroup::Earlier,
    }
}

#[cfg(test)]
mod tests;
