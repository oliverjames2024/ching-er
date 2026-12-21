use super::*;
use crate::cast::{CastMethod, Toss};
use crate::line::LineValue;
use crate::reading::{Reading, ReadingId};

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

fn copy_of(values: [u8; 6]) -> (Guidance, String) {
    let lib = Library::bundled();
    let r = reading(values);
    let g = r.guidance(lib);
    let text = g.copy(lib, r.primary(), r.relating());
    (g, text)
}

#[test]
fn k0() {
    let (g, t) = copy_of([7, 8, 8, 8, 7, 8]);
    assert_eq!(g, Guidance::PrimaryJudgment);
    assert_eq!(
        t,
        "No changing lines. The Judgment of Difficulty at the Beginning speaks for the whole situation."
    );
}

#[test]
fn k1() {
    let (g, t) = copy_of([7, 8, 8, 6, 7, 8]);
    assert_eq!(g, Guidance::OneLine { line: 4 });
    assert_eq!(
        t,
        "One changing line. Its text, six in the fourth place, carries the reading."
    );
}

#[test]
fn k2_upper_leads() {
    let (g, t) = copy_of([7, 6, 8, 6, 7, 8]);
    assert_eq!(g, Guidance::TwoLines { lower: 2, upper: 4 });
    assert_eq!(
        t,
        "Two changing lines. Read both; the upper one, six in the fourth place, leads."
    );
}

#[test]
fn k3() {
    // 3 with lines 1, 2, 4 changing: 9 6 8 6 7 8 -> relating bits 8 7 8 7 7 8 = 100 ... computed below.
    let lib = Library::bundled();
    let r = reading([9, 6, 8, 6, 7, 8]);
    let g = r.guidance(lib);
    assert_eq!(g, Guidance::BothJudgments);
    let rel = lib.by_bits(r.relating().unwrap()).english.clone();
    let text = g.copy(lib, r.primary(), r.relating());
    assert_eq!(
        text,
        format!(
            "Three changing lines. Read the Judgments of both hexagrams; {} describes the present \
             and {rel} where it is heading. Traditions differ for this case.",
            lib.by_bits(r.primary()).english
        )
    );
    assert!(text.starts_with(
        "Three changing lines. Read the Judgments of both hexagrams; Difficulty at the Beginning"
    ));
}

#[test]
fn k4_lower_static_leads_in_relating() {
    let lib = Library::bundled();
    let r = reading([9, 8, 8, 6, 9, 6]); // lines 2 and 3 static
    let g = r.guidance(lib);
    assert_eq!(g, Guidance::RelatingStaticLines { lower: 2, upper: 3 });
    let rel = &lib.by_bits(r.relating().unwrap()).english;
    assert_eq!(
        g.copy(lib, r.primary(), r.relating()),
        format!(
            "Four changing lines. Look to the two lines that did not change, read in {rel}; the \
             lower one, six in the second place, leads."
        )
    );
}

#[test]
fn k5() {
    let lib = Library::bundled();
    let r = reading([9, 9, 7, 9, 9, 9]); // line 3 static yang
    let g = r.guidance(lib);
    assert_eq!(g, Guidance::RelatingStaticLine { line: 3 });
    let rel = &lib.by_bits(r.relating().unwrap()).english;
    assert_eq!(
        g.copy(lib, r.primary(), r.relating()),
        format!(
            "Five changing lines. Look to the one line that did not change, read in {rel}: nine \
             in the third place."
        )
    );
}

#[test]
fn k6_hex_one() {
    let (g, t) = copy_of([9; 6]);
    assert_eq!(g, Guidance::UseOf { hexagram: 1 });
    assert_eq!(
        t,
        "All six lines change. Read the use of nines, the special text for The Creative."
    );
}

#[test]
fn k6_hex_two() {
    let (g, t) = copy_of([6; 6]);
    assert_eq!(g, Guidance::UseOf { hexagram: 2 });
    assert_eq!(
        t,
        "All six lines change. Read the use of sixes, the special text for The Receptive."
    );
}

#[test]
fn k6_other() {
    // 6 on lines 1-3, 9 on 4-6 flips 11 (qian below, kun above is 11? build and check).
    let lib = Library::bundled();
    let r = reading([9, 9, 9, 6, 6, 6]);
    assert_eq!(lib.by_bits(r.primary()).number, 11);
    assert_eq!(lib.by_bits(r.relating().unwrap()).number, 12);
    let g = r.guidance(lib);
    assert_eq!(g, Guidance::RelatingJudgment);
    assert_eq!(
        g.copy(lib, r.primary(), r.relating()),
        "All six lines change. The Judgment of Standstill carries the reading."
    );
}
