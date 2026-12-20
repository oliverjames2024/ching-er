use super::*;
use crate::line::LineValue;

fn reading(values: [u8; 6]) -> Reading {
    Reading {
        id: ReadingId("0".repeat(32)),
        created_at_ms: 0,
        question: String::new(),
        method: CastMethod::YarrowOdds,
        tosses: values.map(|v| Toss::from_value(LineValue::from_sum(v).unwrap())),
        notes: String::new(),
    }
}

fn number(lib: &Library, b: Bits) -> u8 {
    lib.by_bits(b).number
}

#[test]
fn all_young_have_no_relating() {
    let lib = Library::bundled();
    for values in [[7; 6], [8; 6], [7, 8, 7, 8, 8, 7]] {
        let r = reading(values);
        assert!(r.relating().is_none());
        assert!(r.changing_lines().is_empty());
    }
    assert_eq!(number(lib, reading([7; 6]).primary()), 1);
    assert_eq!(number(lib, reading([8; 6]).primary()), 2);
}

#[test]
fn all_nines_on_hexagram_one_relate_to_two() {
    let lib = Library::bundled();
    let r = reading([9; 6]);
    assert_eq!(number(lib, r.primary()), 1);
    assert_eq!(number(lib, r.relating().unwrap()), 2);
    assert_eq!(r.changing_lines(), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn all_sixes_on_hexagram_two_relate_to_one() {
    let lib = Library::bundled();
    let r = reading([6; 6]);
    assert_eq!(number(lib, r.primary()), 2);
    assert_eq!(number(lib, r.relating().unwrap()), 1);
}

#[test]
fn example_three_to_seventeen() {
    let lib = Library::bundled();
    let r = reading([7, 8, 8, 6, 7, 8]);
    assert_eq!(number(lib, r.primary()), 3);
    assert_eq!(number(lib, r.relating().unwrap()), 17);
    assert_eq!(r.changing_lines(), vec![4]);
    assert_eq!(r.guidance(lib), Guidance::OneLine { line: 4 });
}

#[test]
fn three_to_fifty_eight() {
    let lib = Library::bundled();
    let r = reading([7, 6, 8, 6, 7, 8]);
    assert_eq!(number(lib, r.primary()), 3);
    assert_eq!(number(lib, r.relating().unwrap()), 58);
    assert_eq!(r.changing_lines(), vec![2, 4]);
    assert_eq!(r.values(), [7, 6, 8, 6, 7, 8]);
}
