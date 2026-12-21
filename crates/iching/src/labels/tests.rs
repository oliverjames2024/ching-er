use super::*;
use crate::line::Bits;

#[test]
fn all_twelve_labels() {
    let places = [
        "at the beginning",
        "in the second place",
        "in the third place",
        "in the fourth place",
        "in the fifth place",
        "at the top",
    ];
    for (i, place) in places.iter().enumerate() {
        let p = i as u8 + 1;
        assert_eq!(line_label(true, p), format!("Nine {place}"));
        assert_eq!(line_label(false, p), format!("Six {place}"));
        assert_eq!(line_label_lower(true, p), format!("nine {place}"));
    }
}

#[test]
fn captions_for_hexagram_three() {
    let lib = Library::bundled();
    let h = lib.hexagram(3);
    assert_eq!(trigram_caption(lib, h), "☵ Water over ☳ Thunder");
    assert_eq!(lower_caption(lib, h), "Lower: ☳ Thunder");
    assert_eq!(image_caption(lib, h), "Water over Thunder");
    assert_eq!(lib.by_bits(Bits::parse("100010").unwrap()).number, 3);
}

#[test]
fn method_names() {
    assert_eq!(method_title(CastMethod::ThreeCoins), "Three coins");
    assert_eq!(
        method_export_name(CastMethod::YarrowOdds),
        "yarrow-stalk odds"
    );
    assert_eq!(
        method_export_name(CastMethod::Manual),
        "manual entry (physical coins)"
    );
}

#[test]
fn civil_time() {
    // 2027-03-04 09:41 UTC is a Thursday? Verify with a known anchor: 1970-01-01 is Thursday.
    let c = Civil::from_ms(0, 0);
    assert_eq!((c.year, c.month, c.day, c.weekday), (1970, 1, 1, 4));
    assert_eq!(c.day_number(), 0);
    // 2027-03-04 09:41 local, offset +1h: UTC 08:41.
    let days = Civil {
        year: 2027,
        month: 3,
        day: 4,
        weekday: 0,
        hour: 0,
        minute: 0,
    }
    .day_number();
    let ms = (days * 86_400 + 8 * 3600 + 41 * 60) * 1000;
    let c = Civil::from_ms(ms, 3600);
    assert_eq!(
        (c.year, c.month, c.day, c.hour, c.minute),
        (2027, 3, 4, 9, 41)
    );
    assert_eq!(c.weekday, 4); // Thursday
    assert_eq!(c.time(), "9:41 AM");
    assert_eq!(c.short_date(), "Mar 4");
    assert_eq!(long_datetime(ms, 3600), "Thursday, March 4, 2027, 9:41 AM");
}

#[test]
fn civil_edge_cases() {
    let c = Civil::from_ms(-1, 0);
    assert_eq!(
        (c.year, c.month, c.day, c.hour, c.minute),
        (1969, 12, 31, 23, 59)
    );
    let leap = Civil::from_ms(951_782_400_000, 0); // 2000-02-29
    assert_eq!((leap.year, leap.month, leap.day), (2000, 2, 29));
    let noon = Civil::from_ms(12 * 3600 * 1000, 0);
    assert_eq!(noon.time(), "12:00 PM");
    assert_eq!(Civil::from_ms(0, 0).time(), "12:00 AM");
}

#[test]
fn date_groups_follow_local_days() {
    let day = |d: u8, h: u8| {
        let c = Civil {
            year: 2027,
            month: 3,
            day: d,
            weekday: 0,
            hour: h,
            minute: 0,
        };
        (c.day_number() * 86_400 + h as i64 * 3600) * 1000
    };
    let now = day(10, 9);
    let g = |d, h| date_group(now, day(d, h), 0);
    assert_eq!(g(10, 0), DateGroup::Today);
    assert_eq!(g(11, 5), DateGroup::Today, "future counts as today");
    assert_eq!(g(9, 23), DateGroup::Yesterday);
    assert_eq!(g(8, 12), DateGroup::Previous7);
    assert_eq!(g(3, 0), DateGroup::Previous7, "seven days back");
    assert_eq!(g(2, 23), DateGroup::Earlier);
    // The offset moves midnight: 23:30 UTC on the 9th is already the 10th at +1 h.
    assert_eq!(
        date_group(now, day(9, 23) + 1_800_000, 3600),
        DateGroup::Today
    );
}
