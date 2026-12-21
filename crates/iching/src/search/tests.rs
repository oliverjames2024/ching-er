use super::*;
use crate::cast::{CastMethod, Toss};
use crate::line::LineValue;
use crate::reading::ReadingId;

fn numbers(q: &str) -> Vec<u8> {
    Library::bundled()
        .all()
        .iter()
        .filter(|h| matches_hexagram(h, q))
        .map(|h| h.number)
        .collect()
}

#[test]
fn fold_strips_marks_and_case() {
    assert_eq!(fold("Qián"), "qian");
    assert_eq!(fold("Lǚ"), "lu");
    assert_eq!(fold("  The   Creative \n"), "the creative");
    assert_eq!(fold("Zhūn"), "zhun");
}

#[test]
fn digit_query_matches_number_exactly() {
    assert_eq!(numbers("64"), vec![64]);
    assert_eq!(numbers("6"), vec![6]);
    assert_eq!(numbers(" 3 "), vec![3]);
    assert!(numbers("65").is_empty());
}

#[test]
fn name_substring_matches() {
    assert_eq!(numbers("").len(), 64);
    let kun = numbers("kun");
    assert!(kun.contains(&2) && kun.contains(&47), "{kun:?}");
    assert!(numbers("creative").contains(&1));
    assert!(numbers("KHIEN").contains(&1));
    assert!(numbers("zhun").contains(&3));
    assert!(numbers("zzzz").is_empty());
}

#[test]
fn text_matches_in_either_translation() {
    // Wilhelm's Judgment of 1 spans a verse break; Legge's Image of 1 has other words.
    assert!(numbers("sublime success, furthered").contains(&1));
    assert!(numbers("host of dragons").contains(&1));
    let lib = Library::bundled();
    let legge_only = lib.hexagram(1).text(Translation::Legge).judgment.clone();
    let probe: String = legge_only
        .split_whitespace()
        .take(4)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(numbers(&probe).contains(&1), "{probe}");
}

#[test]
fn reading_search_fields() {
    let lib = Library::bundled();
    let r = Reading {
        id: ReadingId("0".repeat(32)),
        created_at_ms: 0,
        question: "Should I take the new job?".into(),
        method: CastMethod::YarrowOdds,
        tosses: [7, 8, 8, 8, 7, 8].map(|v| Toss::from_value(LineValue::from_sum(v).unwrap())),
        notes: "Felt calm afterwards".into(),
    };
    for q in ["JOB", "calm", "3", "difficulty", "zhun", ""] {
        assert!(matches_reading(&r, lib, q), "{q}");
    }
    for q in ["4", "elephant"] {
        assert!(!matches_reading(&r, lib, q), "{q}");
    }
}
