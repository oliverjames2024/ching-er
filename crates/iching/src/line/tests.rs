use super::*;

#[test]
fn changed_table() {
    assert_eq!(LineValue::OldYin.changed(), LineValue::YoungYang);
    assert_eq!(LineValue::OldYang.changed(), LineValue::YoungYin);
    assert_eq!(LineValue::YoungYang.changed(), LineValue::YoungYang);
    assert_eq!(LineValue::YoungYin.changed(), LineValue::YoungYin);
}

#[test]
fn yang_and_changing() {
    use LineValue::*;
    let yang = [
        (OldYin, false),
        (YoungYang, true),
        (YoungYin, false),
        (OldYang, true),
    ];
    for (v, y) in yang {
        assert_eq!(v.is_yang(), y, "{v:?}");
    }
    let changing = [
        (OldYin, true),
        (YoungYang, false),
        (YoungYin, false),
        (OldYang, true),
    ];
    for (v, c) in changing {
        assert_eq!(v.is_changing(), c, "{v:?}");
    }
}

#[test]
fn from_sum_only_six_to_nine() {
    for sum in 0..=255u8 {
        let got = LineValue::from_sum(sum);
        if (6..=9).contains(&sum) {
            assert_eq!(got.map(|v| v.value()), Some(sum));
        } else {
            assert!(got.is_none(), "{sum}");
        }
    }
    assert_eq!(LineValue::OldYin.name(), "Old yin");
    assert_eq!(LineValue::YoungYang.name(), "Young yang");
}

#[test]
fn bits_round_trip_bottom_first() {
    let b = Bits::parse("100010").unwrap();
    assert!(b.line(1) && !b.line(2) && b.line(5) && !b.line(6));
    assert_eq!(b.to_string_n(6), "100010");
    assert_eq!(b.lower(), 0b001);
    assert_eq!(b.upper(), 0b010);
    assert_eq!(Bits::from_trigrams(b.lower(), b.upper()), b);
    assert!(Bits::parse("").is_none());
    assert!(Bits::parse("1000100").is_none());
    assert!(Bits::parse("10x").is_none());
}
