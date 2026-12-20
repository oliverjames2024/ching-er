use super::*;
use std::collections::HashSet;

#[test]
fn counts_and_uniqueness() {
    let lib = Library::bundled();
    assert_eq!(lib.all().len(), 64);
    let bits: HashSet<u8> = lib.all().iter().map(|h| h.bits.0).collect();
    assert_eq!(bits.len(), 64);
    let tri: HashSet<u8> = TrigramId::MATRIX_ORDER
        .iter()
        .map(|&t| lib.trigram(t).bits.0)
        .collect();
    assert_eq!(tri.len(), 8);
    for (i, &id) in lib.trigrams_in_matrix_order().iter().enumerate() {
        assert_eq!(lib.trigram(id).id, id, "{i}");
    }
}

#[test]
fn bits_are_lower_then_upper() {
    let lib = Library::bundled();
    for h in lib.all() {
        let lo = lib.trigram(h.lower).bits.0;
        let up = lib.trigram(h.upper).bits.0;
        assert_eq!(h.bits.0, lo | up << 3, "hexagram {}", h.number);
        assert_eq!(h.bits.lower(), lo);
        assert_eq!(h.bits.upper(), up);
    }
}

#[test]
fn known_lookups() {
    let lib = Library::bundled();
    let cases = [
        ("111111", 1),
        ("000000", 2),
        ("100010", 3),
        ("010001", 4),
        ("111000", 11),
        ("000111", 12),
        ("101010", 63),
        ("010101", 64),
    ];
    for (s, n) in cases {
        assert_eq!(lib.by_bits(Bits::parse(s).unwrap()).number, n, "{s}");
        assert_eq!(lib.hexagram(n).bits.to_string_n(6), s);
    }
}

#[test]
fn every_text_is_present() {
    for h in Library::bundled().all() {
        for s in [
            &h.symbol,
            &h.pinyin,
            &h.english,
            &h.legge_name,
            &h.judgment,
            &h.image,
        ] {
            assert!(!s.trim().is_empty(), "hexagram {}", h.number);
        }
        assert_eq!(h.lines.len(), 6);
        assert!(
            h.lines.iter().all(|l| !l.trim().is_empty()),
            "hexagram {}",
            h.number
        );
        let has_use_of = h.use_of.as_ref().is_some_and(|u| !u.trim().is_empty());
        assert_eq!(has_use_of, h.number <= 2, "hexagram {}", h.number);
        assert_eq!(h.use_of.is_some(), h.number <= 2);
    }
    let lib = Library::bundled();
    for &id in &TrigramId::MATRIX_ORDER {
        let t = lib.trigram(id);
        for s in [&t.symbol, &t.pinyin, &t.image, &t.attribute, &t.family] {
            assert!(!s.is_empty());
        }
    }
}

#[test]
fn parse_rejects_bad_data() {
    assert!(Library::parse("").is_err());
    assert!(Library::parse("{}").is_err());
}
