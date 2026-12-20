use super::*;
use crate::cast::{CastMethod, Toss};
use crate::line::{Coin, LineValue};
use crate::reading::ReadingId;
use std::path::PathBuf;

/// 2027-03-04 09:41 UTC, rendered with a zero offset.
const MS: i64 = 1_804_153_260_000;

fn reading(values: [u8; 6], method: CastMethod, question: &str, notes: &str) -> Reading {
    Reading {
        id: ReadingId("0".repeat(32)),
        created_at_ms: MS,
        question: question.into(),
        method,
        tosses: values.map(|v| match method {
            CastMethod::YarrowOdds => Toss::from_value(LineValue::from_sum(v).unwrap()),
            _ => Toss::from_coins(match v {
                6 => [Coin::Inscribed; 3],
                7 => [Coin::Plain, Coin::Inscribed, Coin::Inscribed],
                8 => [Coin::Plain, Coin::Plain, Coin::Inscribed],
                _ => [Coin::Plain; 3],
            }),
        }),
        notes: notes.into(),
    }
}

/// Compare against `tests/snapshots/<name>`; set `UPDATE_SNAPSHOTS=1` to (re)write.
fn check(name: &str, actual: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, actual).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {name}"));
    assert_eq!(actual, want, "snapshot {name} differs");
}

fn both(name: &str, r: &Reading) {
    let lib = Library::bundled();
    check(&format!("{name}.chat.txt"), &chat(r, lib, 0));
    check(&format!("{name}.md"), &markdown(r, lib, 0));
}

#[test]
fn k0_no_question_no_notes() {
    both(
        "k0",
        &reading([7, 8, 8, 8, 7, 8], CastMethod::ThreeCoins, "", ""),
    );
}

#[test]
fn k1_with_question_and_notes() {
    both(
        "k1",
        &reading(
            [7, 8, 8, 6, 7, 8],
            CastMethod::ThreeCoins,
            "Should I take the new job?",
            "Felt calm.\nWorth sleeping on.",
        ),
    );
}

#[test]
fn k2_yarrow() {
    both(
        "k2",
        &reading(
            [7, 6, 8, 6, 7, 8],
            CastMethod::YarrowOdds,
            "  What now?  ",
            "",
        ),
    );
}

#[test]
fn k4_unchanging_lines() {
    both(
        "k4",
        &reading([9, 8, 8, 6, 9, 6], CastMethod::Manual, "", "A note."),
    );
}

#[test]
fn k5_unchanging_line() {
    both(
        "k5",
        &reading([9, 9, 7, 9, 9, 9], CastMethod::ThreeCoins, "Q", ""),
    );
}

#[test]
fn k6_hex_one_use_of_nines() {
    both(
        "k6-qian",
        &reading([9; 6], CastMethod::ThreeCoins, "Begin?", ""),
    );
}

#[test]
fn k6_hex_two_use_of_sixes() {
    both(
        "k6-kun",
        &reading([6; 6], CastMethod::ThreeCoins, "Wait?", ""),
    );
}

#[test]
fn three_changing_lines_list_format() {
    both(
        "k3",
        &reading([9, 6, 8, 6, 7, 8], CastMethod::ThreeCoins, "Three", ""),
    );
}

#[test]
fn hexagram_detail_chat() {
    let lib = Library::bundled();
    check("hexagram-1.chat.txt", &hexagram_chat(lib, 1));
    check("hexagram-3.chat.txt", &hexagram_chat(lib, 3));
}

#[test]
fn structural_rules() {
    let lib = Library::bundled();
    let k0 = chat(&reading([7; 6], CastMethod::ThreeCoins, "", ""), lib, 0);
    assert!(k0.contains("**Changing lines:** none"));
    assert!(!k0.contains("Relating") && !k0.contains("My notes") && !k0.contains("## Changing"));
    assert!(k0.ends_with(".)\n") && !k0.ends_with("\n\n"));
    let md = markdown(&reading([7; 6], CastMethod::ThreeCoins, "", ""), lib, 0);
    assert!(md.starts_with("# Untitled reading\n\n") && md.ends_with("(1882).*\n"));
    assert!(!md.contains("I consulted"));
}
