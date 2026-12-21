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

/// Wilhelm snapshots are `<name>.*`, Legge ones `<name>.legge.*`.
fn both(name: &str, r: &Reading) {
    let lib = Library::bundled();
    check(
        &format!("{name}.chat.txt"),
        &chat(r, lib, Translation::Wilhelm, 0),
    );
    check(
        &format!("{name}.md"),
        &markdown(r, lib, Translation::Wilhelm, 0),
    );
    check(
        &format!("{name}.legge.chat.txt"),
        &chat(r, lib, Translation::Legge, 0),
    );
    check(
        &format!("{name}.legge.md"),
        &markdown(r, lib, Translation::Legge, 0),
    );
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
    for (tr, infix) in [(Translation::Wilhelm, ""), (Translation::Legge, ".legge")] {
        check(
            &format!("hexagram-1{infix}.chat.txt"),
            &hexagram_chat(lib, tr, 1),
        );
        check(
            &format!("hexagram-3{infix}.chat.txt"),
            &hexagram_chat(lib, tr, 3),
        );
    }
}

#[test]
fn structural_rules() {
    let lib = Library::bundled();
    let plain = reading([7; 6], CastMethod::ThreeCoins, "", "");
    for tr in Translation::ALL {
        let k0 = chat(&plain, lib, tr, 0);
        assert!(k0.contains("**Changing lines:** none"));
        assert!(
            !k0.contains("Relating") && !k0.contains("My notes") && !k0.contains("## Changing")
        );
        assert!(k0.ends_with(".)\n") && !k0.ends_with("\n\n"));
        let md = markdown(&plain, lib, tr, 0);
        assert!(md.starts_with("# Untitled reading\n\n") && md.ends_with(".*\n"));
        assert!(!md.contains("I consulted"));
    }
    let md = markdown(&plain, lib, Translation::Legge, 0);
    assert!(md.ends_with("(1882).*\n"));
}

#[test]
fn credits_follow_the_translation() {
    let lib = Library::bundled();
    let r = reading([7, 8, 8, 6, 7, 8], CastMethod::ThreeCoins, "", "");
    let w = chat(&r, lib, Translation::Wilhelm, 0);
    assert!(w.ends_with(
        "(Text: Richard Wilhelm's 1924 German edition, in the CC0 English translation from Simple I Ching.)\n"
    ));
    let l = chat(&r, lib, Translation::Legge, 0);
    assert!(l.ends_with("(Text: James Legge's translation of the I Ching, 1882.)\n"));
}

#[test]
fn verse_breaks_and_commentary() {
    let lib = Library::bundled();
    let r = reading([9; 6], CastMethod::ThreeCoins, "", "");
    let chat_w = chat(&r, lib, Translation::Wilhelm, 0);
    // One paragraph per passage: no verse break, and no commentary.
    assert!(chat_w.contains(
        "**Judgment:** The Creative effects sublime success, furthered by perseverance."
    ));
    assert!(!chat_w.contains("Commentary"));
    let md_w = markdown(&r, lib, Translation::Wilhelm, 0);
    assert!(md_w.contains("success,  \nfurthered by perseverance."));
    assert!(md_w.contains("> **Commentary:**"));
    // Commentary is Wilhelm's: Legge's file has none, and no hard breaks.
    let md_l = markdown(&r, lib, Translation::Legge, 0);
    assert!(!md_l.contains("Commentary") && !md_l.contains("  \n"));
    let chat_l = chat(&r, lib, Translation::Legge, 0);
    assert!(!chat_l.contains("Wilhelm"));
}

#[test]
fn multi_line_question_keeps_its_paragraphs() {
    let q = "I have two offers.\n\nOne pays more but travels.\nThe other is close to home.\n";
    let r = reading([7, 8, 8, 6, 7, 8], CastMethod::ThreeCoins, q, "");
    both("k7-long-question", &r);
    let lib = Library::bundled();
    let chat = chat(&r, lib, Translation::Wilhelm, 0);
    assert!(chat.contains(
        "**My question:**\n\n> I have two offers.\n>\n> One pays more but travels.\n> The other is close to home.\n\n"
    ));
    let md = markdown(&r, lib, Translation::Wilhelm, 0);
    assert!(md.starts_with(
        "# I have two offers.\n\n> One pays more but travels.\n> The other is close to home.\n\n"
    ));
}
