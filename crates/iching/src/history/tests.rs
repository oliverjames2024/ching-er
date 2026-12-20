use super::*;

fn reading(id: char, values: [u8; 6], with_coins: bool) -> Reading {
    let coins = [
        [Coin::Inscribed; 3],
        [Coin::Plain, Coin::Inscribed, Coin::Inscribed],
        [Coin::Plain, Coin::Plain, Coin::Inscribed],
        [Coin::Plain; 3],
    ];
    Reading {
        id: ReadingId(id.to_string().repeat(32)),
        created_at_ms: 1_772_617_260_000,
        question: "Why \"this\"?\nNewline ✓".into(),
        method: if with_coins {
            CastMethod::ThreeCoins
        } else {
            CastMethod::YarrowOdds
        },
        tosses: values.map(|v| {
            if with_coins {
                Toss::from_coins(coins[v as usize - 6])
            } else {
                Toss::from_value(LineValue::from_sum(v).unwrap())
            }
        }),
        notes: "some notes".into(),
    }
}

#[test]
fn round_trip() {
    let file = HistoryFile {
        readings: vec![
            reading('a', [7, 8, 8, 6, 7, 8], true),
            reading('b', [9, 9, 9, 9, 9, 9], false),
        ],
    };
    let text = file.serialize();
    assert_eq!(HistoryFile::parse(&text).unwrap(), file);
    assert!(text.contains("\"schema\": 1"));
    assert!(text.contains("\"three_coins\""));
    assert!(text.contains("\"inscribed\""));
}

#[test]
fn mixed_manual_coins_round_trip() {
    let mut r = reading('c', [7, 8, 8, 6, 7, 8], true);
    r.method = CastMethod::Manual;
    r.tosses[1] = Toss::from_value(LineValue::YoungYin);
    let file = HistoryFile { readings: vec![r] };
    assert_eq!(parse(&serialize(&file)).unwrap(), file);
}

#[test]
fn empty_history_round_trips() {
    let f = HistoryFile::default();
    assert_eq!(parse(&serialize(&f)).unwrap(), f);
}

#[test]
fn accepts_documented_shape() {
    let s = r#"{ "schema": 1, "readings": [ { "id": "00112233445566778899aabbccddeeff",
      "created_at_ms": 1772617260000, "question": "q", "method": "three_coins",
      "lines": [7,8,8,6,7,8],
      "coins": [["plain","inscribed","inscribed"],["plain","plain","inscribed"],
        ["plain","plain","inscribed"],["inscribed","inscribed","inscribed"],
        ["plain","inscribed","inscribed"],["plain","plain","inscribed"]], "notes": "" } ] }"#;
    let f = parse(s).unwrap();
    assert_eq!(f.readings[0].values(), [7, 8, 8, 6, 7, 8]);
    let no_coins = s.replace("\"coins\": [[", "\"coins\": null, \"x\": [[");
    assert!(parse(&no_coins).is_ok());
}

#[test]
fn unknown_schema_is_an_error() {
    assert_eq!(
        parse(r#"{"schema": 2, "readings": []}"#),
        Err(HistoryError::UnsupportedSchema(2))
    );
}

#[test]
fn garbage_and_empty_are_errors_not_panics() {
    assert_eq!(parse(""), Err(HistoryError::Empty));
    assert_eq!(parse("  \n"), Err(HistoryError::Empty));
    for s in [
        "garbage",
        "{",
        "[]",
        "null",
        "{}",
        "\u{0}",
        r#"{"schema":1}"#,
        r#"{"schema":"1"}"#,
    ] {
        assert!(parse(s).is_err(), "{s:?}");
    }
    let bad_value = r#"{"schema":1,"readings":[{"id":"00112233445566778899aabbccddeeff",
      "created_at_ms":0,"question":"","method":"manual","lines":[5,8,8,6,7,8],"coins":null}]}"#;
    assert!(matches!(parse(bad_value), Err(HistoryError::Invalid(_))));
    let bad_id = bad_value.replace("0011", "XX11").replace("[5,", "[7,");
    assert!(matches!(parse(&bad_id), Err(HistoryError::Invalid(_))));
    let short = bad_value.replace("[5,8,8,6,7,8]", "[7,8]");
    assert!(matches!(parse(&short), Err(HistoryError::Invalid(_))));
}
